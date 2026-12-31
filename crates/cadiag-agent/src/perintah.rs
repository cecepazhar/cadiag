//! Penerimaan perintah server oleh agen (FR-37).
//!
//! Perintah hanya boleh berasal dari daftar tertutup di `cadiag-proto` dan
//! hanya diproses setelah sesi terautentikasi. Agen memeriksa batas
//! keselamatan sendiri, menampilkan pemberitahuan lokal di PC sebelum perintah
//! dijalankan, dan mencatat audit. Pesan dengan perintah asing, teks bebas,
//! path, atau URL ditolak sebelum ada aksi apa pun.

use cadiag_proto::{Galat, IdPesan, IsiPesan, Perintah, Pesan};

use crate::teks::TeksDua;

use crate::audit::{AuditAgen, HasilAudit};
use crate::galat::GalatAgen;
use crate::keamanan::{KonteksKeamanan, periksa_keamanan};
use crate::pemberitahuan::{Pemberitahuan, PemberitahuanLokal};

/// Perintah server yang sudah diurai beserta ID pesannya (untuk ack).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PerintahServer {
    /// ID pesan perintah yang harus dikutip saat mengirim `ack`.
    pub id: IdPesan,
    /// Perintah tertutup dari server.
    pub perintah: Perintah,
}

fn galat_bukan_perintah(jenis: &str) -> GalatAgen {
    GalatAgen::Protokol(Galat::NilaiTidakValid {
        medan: "message.type".to_string(),
        alasan: format!("bukan command melainkan {jenis}"),
    })
}

/// Mengurai bingkai server yang sudah terautentikasi menjadi ID pesan dan
/// [`Perintah`] tertutup. Perintah asing, medan asing, teks, path, atau URL
/// ditolak sebelum ada aksi apa pun.
pub fn pesan_perintah_dari_bingkai_server(
    sesi_sah: bool,
    bingkai: &[u8],
) -> Result<PerintahServer, GalatAgen> {
    if !sesi_sah {
        return Err(GalatAgen::SesiBelumAda);
    }
    let pesan = Pesan::dari_bingkai_server(bingkai).map_err(GalatAgen::Protokol)?;
    match pesan.isi {
        IsiPesan::Perintah(perintah) => Ok(PerintahServer {
            id: pesan.id,
            perintah,
        }),
        lain => Err(galat_bukan_perintah(lain.jenis())),
    }
}

/// Mengurai bingkai server yang sudah terautentikasi menjadi ID pesan dan
/// [`Perintah`] dari daftar tertutup.
pub fn perintah_dan_id_dari_bingkai_server(
    sesi_sah: bool,
    bingkai: &[u8],
) -> Result<(IdPesan, Perintah), GalatAgen> {
    pesan_perintah_dari_bingkai_server(sesi_sah, bingkai).map(|server| (server.id, server.perintah))
}

/// Mengurai bingkai server yang sudah terautentikasi menjadi [`Perintah`].
pub fn perintah_dari_bingkai_server(sesi_sah: bool, bingkai: &[u8]) -> Result<Perintah, GalatAgen> {
    pesan_perintah_dari_bingkai_server(sesi_sah, bingkai).map(|server| server.perintah)
}

/// Perintah yang sudah lolos validasi, batas keselamatan, dan pemberitahuan.
///
/// Pemanggil baru boleh menjalankan [`PerintahSiap::perintah`] setelah nilai
/// ini dikembalikan; pemberitahuan lokal sudah ditampilkan sebelumnya.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PerintahSiap {
    /// ID pesan perintah yang harus dikutip saat mengirim `ack`.
    pub id: IdPesan,
    /// Perintah tertutup yang aman dijalankan.
    pub perintah: Perintah,
    /// Pemberitahuan lokal yang sudah ditampilkan di PC.
    pub pemberitahuan: Pemberitahuan,
}

/// Memproses bingkai perintah server: validasi daftar tertutup, periksa batas
/// keselamatan mesin, tampilkan pemberitahuan lokal, dan catat audit.
///
/// Urutan:
/// 1. sesi wajib sah;
/// 2. bingkai dan pesan wajib sah dengan perintah tertutup (perintah asing
///    ditolak sebagai galat protokol);
/// 3. batas keselamatan diperiksa agen sendiri (stres CPU, RAM, interval);
/// 4. pemberitahuan lokal ditampilkan; bila gagal, perintah tidak dijalankan;
/// 5. keputusan diterima/ditolak dicatat di [`AuditAgen`].
pub fn proses_perintah(
    sesi_sah: bool,
    bingkai: &[u8],
    konteks: &KonteksKeamanan,
    notifikasi: &mut dyn PemberitahuanLokal,
    audit: &mut AuditAgen,
) -> Result<PerintahSiap, GalatAgen> {
    if !sesi_sah {
        audit.catat(
            None,
            None,
            HasilAudit::Ditolak,
            TeksDua::baru(
                "perintah ditolak: sesi agen belum terautentikasi",
                "command rejected: agent session is not authenticated yet",
            ),
        );
        return Err(GalatAgen::SesiBelumAda);
    }
    let pesan = match Pesan::dari_bingkai_server(bingkai) {
        Ok(pesan) => pesan,
        Err(galat) => {
            audit.catat(
                None,
                None,
                HasilAudit::Ditolak,
                TeksDua::baru(
                    format!("bingkai perintah ditolak: {}", galat.pesan_id()),
                    format!("command frame rejected: {}", galat.pesan_en()),
                ),
            );
            return Err(GalatAgen::Protokol(galat));
        }
    };
    let id = pesan.id.clone();
    let perintah = match pesan.isi {
        IsiPesan::Perintah(perintah) => perintah,
        lain => {
            let jenis = lain.jenis();
            audit.catat(
                Some(id.as_str()),
                None,
                HasilAudit::Ditolak,
                TeksDua::baru(
                    format!("pesan bukan command melainkan {jenis}"),
                    format!("message is not command but {jenis}"),
                ),
            );
            return Err(galat_bukan_perintah(jenis));
        }
    };
    if let Err(keamanan) = periksa_keamanan(&perintah, konteks) {
        audit.catat(
            Some(id.as_str()),
            Some(perintah.nama()),
            HasilAudit::Ditolak,
            TeksDua::baru(
                format!(
                    "perintah {} ditolak batas keselamatan: {}",
                    perintah.nama(),
                    keamanan.pesan_id()
                ),
                format!(
                    "command {} rejected by safety limits: {}",
                    perintah.nama(),
                    keamanan.pesan_en()
                ),
            ),
        );
        return Err(GalatAgen::Keamanan(keamanan));
    }
    let pemberitahuan = Pemberitahuan::untuk_perintah(&perintah);
    if let Err(galat) = notifikasi.tampilkan(&pemberitahuan) {
        audit.catat(
            Some(id.as_str()),
            Some(perintah.nama()),
            HasilAudit::Ditolak,
            TeksDua::baru(
                format!(
                    "perintah {} dibatalkan: pemberitahuan lokal gagal: {}",
                    perintah.nama(),
                    galat.pesan_id()
                ),
                format!(
                    "command {} cancelled: local notification failed: {}",
                    perintah.nama(),
                    galat.pesan_en()
                ),
            ),
        );
        return Err(galat);
    }
    audit.catat(
        Some(id.as_str()),
        Some(perintah.nama()),
        HasilAudit::Diterima,
        TeksDua::baru(
            format!(
                "perintah {} disetujui; pemberitahuan lokal ditampilkan sebelum dijalankan",
                perintah.nama()
            ),
            format!(
                "command {} approved; local notification shown before execution",
                perintah.nama()
            ),
        ),
    );
    Ok(PerintahSiap {
        id,
        perintah,
        pemberitahuan,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    use cadiag_proto::{IdPesan, Perintah};
    use flate2::Compression;
    use flate2::write::ZlibEncoder;

    fn bingkai_mentah(json: &str) -> Result<Vec<u8>, GalatAgen> {
        let mut pemampat = ZlibEncoder::new(Vec::new(), Compression::new(6));
        pemampat
            .write_all(json.as_bytes())
            .map_err(|e| GalatAgen::Data(format!("kompresi uji gagal: {e}")))?;
        let termampat = pemampat
            .finish()
            .map_err(|e| GalatAgen::Data(format!("kompresi uji gagal: {e}")))?;
        let panjang = u32::try_from(json.len())
            .map_err(|_| GalatAgen::Data("panjang uji terlalu besar".to_string()))?;
        let mut bingkai = Vec::new();
        bingkai.extend_from_slice(b"CDGP");
        bingkai.push(1);
        bingkai.push(1);
        bingkai.extend_from_slice(&panjang.to_be_bytes());
        bingkai.extend_from_slice(&termampat);
        Ok(bingkai)
    }

    #[test]
    fn perintah_sah_diterima_dan_perintah_asing_ditolak() {
        let pesan = match IdPesan::new("perintah-1") {
            Ok(id) => Pesan::new(id, IsiPesan::Perintah(Perintah::RescanAll)),
            Err(e) => panic!("id gagal: {e}"),
        };
        let bingkai = match pesan.ke_bingkai() {
            Ok(b) => b,
            Err(e) => panic!("bingkai gagal: {e}"),
        };
        assert!(matches!(
            perintah_dari_bingkai_server(false, &bingkai),
            Err(GalatAgen::SesiBelumAda)
        ));
        assert!(matches!(
            perintah_dari_bingkai_server(true, &bingkai),
            Ok(Perintah::RescanAll)
        ));

        for perintah in ["Shell", "Exec", "RescanAll ", "rescanall", "Run", ""] {
            let json = format!(
                r#"{{"protocol":1,"id":"p1","message":{{"type":"command","command":"{perintah}"}}}}"#
            );
            let bingkai = match bingkai_mentah(&json) {
                Ok(b) => b,
                Err(e) => panic!("bingkai mentah gagal: {e}"),
            };
            let hasil = perintah_dari_bingkai_server(true, &bingkai);
            assert!(
                matches!(
                    hasil,
                    Err(GalatAgen::Protokol(Galat::PerintahTidakDikenal { .. }))
                ),
                "perintah {perintah:?} harus ditolak, dapat {:?}",
                hasil.map(|p| p.nama())
            );
        }

        for medan in ["text", "path", "url", "args"] {
            let json = format!(
                r#"{{"protocol":1,"id":"p1","message":{{"type":"command","command":"RescanAll","{medan}":"whoami"}}}}"#
            );
            let bingkai = match bingkai_mentah(&json) {
                Ok(b) => b,
                Err(e) => panic!("bingkai mentah gagal: {e}"),
            };
            let hasil = perintah_dari_bingkai_server(true, &bingkai);
            assert!(
                matches!(
                    hasil,
                    Err(GalatAgen::Protokol(Galat::MedanTidakDikenal { .. }))
                ),
                "medan {medan} harus ditolak"
            );
        }
    }
}

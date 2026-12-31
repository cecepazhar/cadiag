//! Penerimaan perintah server oleh agen.
//!
//! Perintah hanya boleh berasal dari daftar tertutup di `cadiag-proto` dan
//! hanya diproses setelah sesi terautentikasi. Pesan dengan perintah asing,
//! teks bebas, path, atau URL ditolak sebelum ada aksi apa pun.

use cadiag_proto::{Galat, IsiPesan, Perintah, Pesan};

use crate::galat::GalatAgen;

/// Mengurai bingkai server yang sudah terautentikasi menjadi [`Perintah`].
pub fn perintah_dari_bingkai_server(sesi_sah: bool, bingkai: &[u8]) -> Result<Perintah, GalatAgen> {
    if !sesi_sah {
        return Err(GalatAgen::SesiBelumAda);
    }
    let pesan = Pesan::dari_bingkai_server(bingkai).map_err(GalatAgen::Protokol)?;
    match pesan.isi {
        IsiPesan::Perintah(perintah) => Ok(perintah),
        lain => Err(GalatAgen::Protokol(Galat::NilaiTidakValid {
            medan: "message.type".to_string(),
            alasan: format!("bukan command melainkan {}", lain.jenis()),
        })),
    }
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

//! Bingkai protokol: kepala 10 bita, zlib, dan batas ukuran 5 MiB.
//!
//! Bentuk bingkai (semua angka besar, big-endian):
//!
//! ```text
//! 0..4   sihir   "CDGP"
//! 4      versi   u8  (versi protokol yang sedang dipakai)
//! 5      metode  u8  (1 = zlib)
//! 6..10  panjang u32 (panjang JSON setelah dekompresi)
//! 10..   isi     zlib(JSON)
//! ```
//!
//! Batas 5 MiB berlaku untuk JSON setelah dekompresi dan untuk isi
//! terkompresi. Bita yang didekompresi dibaca paling banyak
//! `panjang + 1`, sehingga bom kompresi berhenti tanpa menghabiskan memori.

use std::io::{Read, Write};

use flate2::Compression;
use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;

use crate::galat::Galat;

/// Versi protokol agen dan server saat ini.
pub const VERSI_PROTOKOL: u32 = 1;

/// Panjang maksimum pesan, baik setelah dekompresi maupun isi terkompresi.
pub const BATAS_PESAN_BITA: usize = 5 * 1024 * 1024;

/// Panjang kepala bingkai dalam bita.
pub const PANJANG_KEPALA: usize = 10;

/// Penanda empat bita di awal bingkai.
pub const SIHIR: &[u8; 4] = b"CDGP";

/// Kode metode kompresi zlib (RFC 1950).
pub const METODE_ZLIB: u8 = 1;

/// Apakah `versi` dilayani oleh protokol versi `kini`.
///
/// Server melayani versi saat ini dan satu versi sebelumnya. Versi 0 tidak
/// pernah diterbitkan sehingga selalu ditolak.
pub(crate) const fn dukung(kini: u32, versi: u32) -> bool {
    versi >= 1 && versi <= kini && kini - versi <= 1
}

/// Apakah `versi` dilayani oleh [`VERSI_PROTOKOL`].
pub const fn versi_didukung(versi: u32) -> bool {
    dukung(VERSI_PROTOKOL, versi)
}

/// Versi tertua yang masih dilayani.
pub const fn versi_minimum_didukung() -> u32 {
    let calon = VERSI_PROTOKOL.saturating_sub(1);
    if calon < 1 { 1 } else { calon }
}

/// Menolak versi yang terlalu lama, terlalu baru, atau berada di luar dukungan.
pub(crate) fn periksa_versi(versi: u32) -> Result<(), Galat> {
    if versi < versi_minimum_didukung() {
        return Err(Galat::VersiTerlaluLama { versi });
    }
    if versi > VERSI_PROTOKOL {
        return Err(Galat::VersiTerlaluBaru { versi });
    }
    if !versi_didukung(versi) {
        return Err(Galat::VersiTidakDidukung { versi });
    }
    Ok(())
}

/// Membungkus JSON menjadi bingkai terkompresi dengan pemeriksaan ukuran.
pub(crate) fn bungkus(json: &str) -> Result<Vec<u8>, Galat> {
    if json.is_empty() {
        return Err(Galat::JsonKosong);
    }
    if json.len() > BATAS_PESAN_BITA {
        return Err(Galat::PesanTerlaluBesar {
            panjang: json.len(),
            batas: BATAS_PESAN_BITA,
        });
    }
    let panjang_json = u32::try_from(json.len()).map_err(|_| Galat::PesanTerlaluBesar {
        panjang: json.len(),
        batas: BATAS_PESAN_BITA,
    })?;
    let versi = u8::try_from(VERSI_PROTOKOL).map_err(|_| Galat::VersiTidakDidukung {
        versi: VERSI_PROTOKOL,
    })?;

    let mut pemampat = ZlibEncoder::new(Vec::new(), Compression::new(6));
    pemampat
        .write_all(json.as_bytes())
        .map_err(|_| Galat::KompresiGagal)?;
    let termampat = pemampat.finish().map_err(|_| Galat::KompresiGagal)?;
    if termampat.len() > BATAS_PESAN_BITA {
        return Err(Galat::PesanTerlaluBesar {
            panjang: termampat.len(),
            batas: BATAS_PESAN_BITA,
        });
    }

    let mut bingkai = Vec::with_capacity(PANJANG_KEPALA.saturating_add(termampat.len()));
    bingkai.extend_from_slice(SIHIR);
    bingkai.push(versi);
    bingkai.push(METODE_ZLIB);
    bingkai.extend_from_slice(&panjang_json.to_be_bytes());
    bingkai.extend_from_slice(&termampat);
    Ok(bingkai)
}

/// Memeriksa kepala bingkai dan membuka JSON-nya dengan batas ukuran ketat.
pub(crate) fn buka(data: &[u8]) -> Result<(u32, String), Galat> {
    if data.len() < PANJANG_KEPALA {
        return Err(Galat::BingkaiTerlaluPendek {
            panjang: data.len(),
            minimal: PANJANG_KEPALA,
        });
    }
    let batas_bingkai = PANJANG_KEPALA.saturating_add(BATAS_PESAN_BITA);
    if data.len() > batas_bingkai {
        return Err(Galat::BingkaiTerlaluBesar {
            panjang: data.len(),
            batas: batas_bingkai,
        });
    }
    if !data.starts_with(SIHIR) {
        return Err(Galat::SihirSalah);
    }
    let versi_bit = data.get(4).copied().ok_or(Galat::BingkaiTerlaluPendek {
        panjang: data.len(),
        minimal: PANJANG_KEPALA,
    })?;
    let versi = u32::from(versi_bit);
    periksa_versi(versi)?;

    let metode = data.get(5).copied().ok_or(Galat::BingkaiTerlaluPendek {
        panjang: data.len(),
        minimal: PANJANG_KEPALA,
    })?;
    if metode != METODE_ZLIB {
        return Err(Galat::KompresiTidakDidukung { metode });
    }

    let panjang_mentah = data
        .get(6..PANJANG_KEPALA)
        .ok_or(Galat::BingkaiTerlaluPendek {
            panjang: data.len(),
            minimal: PANJANG_KEPALA,
        })?;
    let larik: [u8; 4] = panjang_mentah
        .try_into()
        .map_err(|_| Galat::BingkaiTerlaluPendek {
            panjang: data.len(),
            minimal: PANJANG_KEPALA,
        })?;
    let dinyatakan = u32::from_be_bytes(larik);
    if u64::from(dinyatakan) > BATAS_PESAN_BITA as u64 {
        return Err(Galat::DeklarasiTerlaluBesar {
            dinyatakan,
            batas: BATAS_PESAN_BITA,
        });
    }
    let dinyatakan_bita =
        usize::try_from(dinyatakan).map_err(|_| Galat::DeklarasiTerlaluBesar {
            dinyatakan,
            batas: BATAS_PESAN_BITA,
        })?;

    let termampat = data
        .get(PANJANG_KEPALA..)
        .ok_or(Galat::BingkaiTerlaluPendek {
            panjang: data.len(),
            minimal: PANJANG_KEPALA,
        })?;
    if termampat.is_empty() {
        return Err(Galat::DekompresiGagal);
    }

    // Baca paling banyak satu bita lebih dari yang dinyatakan; bita tambahan
    // itu cukup untuk membuktikan bom kompresi tanpa menghabiskan memori.
    let batas_baca = dinyatakan_bita.saturating_add(1);
    let batas_baca_u64 = u64::try_from(batas_baca).unwrap_or(u64::MAX);
    let mut dekoder = ZlibDecoder::new(termampat);
    let mut keluaran = Vec::new();
    let hasil_baca = {
        let mut terbatas = (&mut dekoder).take(batas_baca_u64);
        terbatas.read_to_end(&mut keluaran)
    };
    if hasil_baca.is_err() {
        return Err(Galat::DekompresiGagal);
    }

    let nyata = keluaran.len();
    if nyata > dinyatakan_bita {
        return Err(Galat::DekompresiMelebihiDeklarasi {
            dinyatakan,
            dibaca: nyata,
        });
    }
    if nyata < dinyatakan_bita {
        return Err(Galat::DekompresiTerpotong { dinyatakan, nyata });
    }
    let terpakai = dekoder.total_in();
    let tersedia = u64::try_from(termampat.len()).unwrap_or(u64::MAX);
    if terpakai != tersedia {
        return Err(Galat::SisaKompresi {
            terpakai: usize::try_from(terpakai).unwrap_or(usize::MAX),
            tersedia: termampat.len(),
        });
    }

    String::from_utf8(keluaran)
        .map_err(|_| Galat::Utf8TidakValid)
        .map(|json| (versi, json))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dukungan_versi_saat_ini_dan_satu_sebelumnya() {
        assert!(dukung(1, 1));
        assert!(!dukung(1, 0));
        assert!(!dukung(1, 2));
        assert!(dukung(2, 1));
        assert!(dukung(2, 2));
        assert!(!dukung(2, 0));
        assert!(!dukung(2, 3));
        assert!(!dukung(3, 1));
        assert!(dukung(3, 2));
        assert!(dukung(3, 3));
    }

    #[test]
    fn versi_minimum_tidak_pernah_nol() {
        assert_eq!(versi_minimum_didukung(), 1);
        assert_eq!(versi_minimum_didukung().max(1), 1);
        assert!(versi_didukung(1));
        assert!(!versi_didukung(0));
        assert!(!versi_didukung(2));
    }

    #[test]
    fn periksa_versi_membedakan_lama_dan_baru() {
        assert_eq!(periksa_versi(0), Err(Galat::VersiTerlaluLama { versi: 0 }));
        assert_eq!(periksa_versi(1), Ok(()));
        assert_eq!(periksa_versi(2), Err(Galat::VersiTerlaluBaru { versi: 2 }));
    }

    #[test]
    fn bungkus_buka_bolak_balik() {
        let json = r#"{"halo":"dunia"}"#;
        let bingkai = match bungkus(json) {
            Ok(bingkai) => bingkai,
            Err(e) => panic!("bungkus gagal: {e}"),
        };
        assert_eq!(
            bingkai.get(..4),
            Some(SIHIR.as_slice()),
            "penanda bingkai harus CDGP"
        );
        match buka(&bingkai) {
            Ok((versi, isi)) => {
                assert_eq!(versi, VERSI_PROTOKOL);
                assert_eq!(isi, json);
            }
            Err(e) => panic!("buka gagal: {e}"),
        }
    }

    #[test]
    fn bingkai_terpotong_dan_sihir_salah_ditolak() {
        let bingkai = match bungkus("{}") {
            Ok(bingkai) => bingkai,
            Err(e) => panic!("bungkus gagal: {e}"),
        };
        let pendek = bingkai.get(..PANJANG_KEPALA - 1).unwrap_or_default();
        assert!(matches!(
            buka(pendek),
            Err(Galat::BingkaiTerlaluPendek { .. })
        ));
        let mut salah = bingkai.clone();
        if let Some(bit) = salah.first_mut() {
            *bit = b'X';
        }
        assert!(matches!(buka(&salah), Err(Galat::SihirSalah)));
    }

    #[test]
    fn metode_kompresi_asing_ditolak() {
        let mut bingkai = match bungkus("{}") {
            Ok(bingkai) => bingkai,
            Err(e) => panic!("bungkus gagal: {e}"),
        };
        if let Some(metode) = bingkai.get_mut(5) {
            *metode = 0;
        }
        assert!(matches!(
            buka(&bingkai),
            Err(Galat::KompresiTidakDidukung { metode: 0 })
        ));
    }

    #[test]
    fn bingkai_terlalu_besar_ditolak_sebelum_dibaca() {
        let data = vec![0_u8; PANJANG_KEPALA + BATAS_PESAN_BITA + 1];
        assert!(matches!(
            buka(&data),
            Err(Galat::BingkaiTerlaluBesar { .. })
        ));
    }
}

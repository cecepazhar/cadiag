//! EDID mentah: penyamaran nomor seri dan hitung ulang checksum.
//!
//! Satu blok EDID panjangnya 128 bita dan bita terakhirnya adalah checksum:
//! jumlah semua bita modulo 256 harus nol. Penggantian nomor seri di sini
//! selalu diikuti hitung ulang checksum, jadi panjang blok tidak berubah dan
//! checksum tetap sah.
//!
//! Yang disamarkan: nomor seri 32 bit (bita 12..16) dan string nomor seri pada
//! deskriptor bertanda `0xFF`. Nama tampilan (`0xFC`) dan kode produk dibiarkan
//! karena bukan pengenal unik.

use crate::anon::{self, AWALAN_SERIAL, Jenis, PengenalSet};
use crate::galat::FixtureError;

/// Panjang satu blok EDID.
pub const BLOK: usize = 128;
/// Bita pertama nomor seri 32 bit.
pub const OFFSET_SERIAL: usize = 12;
/// Tanda nomor seri 32 bit sintetis: bita tertinggi `0xCA`.
pub const SERIAL_TANDA: u8 = 0xCA;
/// Awal empat deskriptor 18 bita.
pub const OFFSET_DESKRIPTOR: usize = 54;

/// Apakah checksum blok ini sah (jumlah semua bita modulo 256 = 0).
pub fn checksum_sah(blok: &[u8]) -> bool {
    blok.len() == BLOK && blok.iter().fold(0u8, |a, b| a.wrapping_add(*b)) == 0
}

/// Mengatur bita terakhir blok agar checksum sah.
pub fn perbaiki_checksum(blok: &mut [u8]) {
    if blok.len() != BLOK {
        return;
    }
    let mut jumlah: u8 = 0;
    for b in blok.get(..BLOK - 1).unwrap_or(&[]).iter() {
        jumlah = jumlah.wrapping_add(*b);
    }
    let perlu = jumlah.wrapping_neg();
    if let Some(last) = blok.get_mut(BLOK - 1) {
        *last = perlu;
    }
}

/// Hasil penyamaran satu berkas EDID.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LaporanEdid {
    /// Jumlah blok 128 bita.
    pub blok: usize,
    /// Jumlah nomor seri yang diganti.
    pub serial: usize,
}

/// Nomor seri 32 bit yang dianggap "tidak ada".
fn serial_kosong(nilai: u32) -> bool {
    matches!(nilai, 0 | 0x0101_0101 | 0xFFFF_FFFF)
}

fn baca_u32(bita: &[u8], posisi: usize) -> Option<u32> {
    let bagian = bita.get(posisi..posisi + 4)?;
    let mut kotak = [0u8; 4];
    kotak.copy_from_slice(bagian);
    Some(u32::from_le_bytes(kotak))
}

fn tulis_u32(bita: &mut [u8], posisi: usize, nilai: u32) {
    if let Some(bagian) = bita.get_mut(posisi..posisi + 4) {
        bagian.copy_from_slice(&nilai.to_le_bytes());
    }
}

/// Nomor seri sintetis dengan tanda [`SERIAL_TANDA`], panjang 32 bit.
pub fn serial_sintetis(asli: u32) -> u32 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for b in asli.to_le_bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    let isi = (h & 0x00FF_FFFF) as u32;
    (u32::from(SERIAL_TANDA) << 24) | isi
}

/// Menyamarkan nomor seri di seluruh blok EDID.
///
/// Gagal bila panjang bukan kelipatan 128, kepala blok dasar bukan tanda EDID,
/// atau checksum masukan tidak sah.
pub fn samarkan(data: &mut [u8], ids: &mut PengenalSet) -> Result<LaporanEdid, FixtureError> {
    if data.is_empty() || !data.len().is_multiple_of(BLOK) {
        return Err(FixtureError::EdidPanjang(data.len()));
    }
    let jumlah_blok = data.len() / BLOK;
    for i in 0..jumlah_blok {
        let blok = data
            .get(i * BLOK..(i + 1) * BLOK)
            .ok_or(FixtureError::EdidPanjang(data.len()))?;
        if !checksum_sah(blok) {
            return Err(FixtureError::EdidChecksumTidakSah(i));
        }
    }
    const KEPALA: [u8; 8] = [0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x00];
    let dasar = data
        .get(..BLOK)
        .ok_or(FixtureError::EdidPanjang(data.len()))?;
    if dasar.get(..8) != Some(KEPALA.as_slice()) {
        return Err(FixtureError::EdidRusak);
    }

    let mut laporan = LaporanEdid {
        blok: jumlah_blok,
        serial: 0,
    };

    if let Some(asli) = baca_u32(dasar, OFFSET_SERIAL)
        && !serial_kosong(asli)
    {
        let baru = serial_sintetis(asli);
        tulis_u32(data, OFFSET_SERIAL, baru);
        ids.tambah(Jenis::Serial, &format!("{asli:08x}"));
        laporan.serial += 1;
    }

    let panjang_data = data.len();
    let dasar = data
        .get_mut(..BLOK)
        .ok_or(FixtureError::EdidPanjang(panjang_data))?;
    for i in 0..4 {
        let awal = OFFSET_DESKRIPTOR + i * 18;
        let desc = match dasar.get(awal..awal + 18) {
            Some(x) => x.to_vec(),
            None => continue,
        };
        if desc.get(..3) != Some(&[0u8, 0, 0]) || desc.get(3).copied() != Some(0xFF) {
            continue;
        }
        let isi = match desc.get(5..18) {
            Some(x) => x,
            None => continue,
        };
        let akhir = isi
            .iter()
            .position(|b| *b == 0x0A || *b == 0x00)
            .unwrap_or(isi.len());
        let teks = String::from_utf8_lossy(isi.get(..akhir).unwrap_or(&[])).to_string();
        if teks.trim().is_empty() || anon::umum(&teks) {
            continue;
        }
        let baru = anon::teks_sintetis(Jenis::Serial, &teks);
        if baru.len() != akhir {
            continue;
        }
        if let Some(tujuan) = dasar.get_mut(awal + 5..awal + 5 + akhir) {
            tujuan.copy_from_slice(baru.as_bytes());
            ids.tambah(Jenis::Serial, &teks);
            laporan.serial += 1;
        }
    }

    perbaiki_checksum(dasar);
    for i in 0..jumlah_blok {
        let blok = data
            .get(i * BLOK..(i + 1) * BLOK)
            .ok_or(FixtureError::EdidPanjang(data.len()))?;
        if !checksum_sah(blok) {
            return Err(FixtureError::EdidChecksumTidakSah(i));
        }
    }
    Ok(laporan)
}

/// Memeriksa EDID yang sudah disamarkan: checksum sah dan nomor seri bertanda
/// sintetis.
pub fn periksa(data: &[u8]) -> Result<LaporanEdid, FixtureError> {
    if data.is_empty() || !data.len().is_multiple_of(BLOK) {
        return Err(FixtureError::EdidPanjang(data.len()));
    }
    let jumlah_blok = data.len() / BLOK;
    for i in 0..jumlah_blok {
        let blok = data
            .get(i * BLOK..(i + 1) * BLOK)
            .ok_or(FixtureError::EdidPanjang(data.len()))?;
        if !checksum_sah(blok) {
            return Err(FixtureError::EdidChecksumTidakSah(i));
        }
    }
    let dasar = data
        .get(..BLOK)
        .ok_or(FixtureError::EdidPanjang(data.len()))?;
    let mut laporan = LaporanEdid {
        blok: jumlah_blok,
        serial: 0,
    };
    if let Some(nilai) = baca_u32(dasar, OFFSET_SERIAL)
        && !serial_kosong(nilai)
    {
        if (nilai >> 24) as u8 != SERIAL_TANDA {
            return Err(FixtureError::BelumDisamarkan {
                apa: "nomor seri EDID",
            });
        }
        laporan.serial += 1;
    }
    for i in 0..4 {
        let awal = OFFSET_DESKRIPTOR + i * 18;
        let desc = match dasar.get(awal..awal + 18) {
            Some(x) => x,
            None => continue,
        };
        if desc.get(..3) != Some(&[0u8, 0, 0]) || desc.get(3).copied() != Some(0xFF) {
            continue;
        }
        let isi = match desc.get(5..18) {
            Some(x) => x,
            None => continue,
        };
        let akhir = isi
            .iter()
            .position(|b| *b == 0x0A || *b == 0x00)
            .unwrap_or(isi.len());
        let teks = String::from_utf8_lossy(isi.get(..akhir).unwrap_or(&[])).to_string();
        if teks.trim().is_empty() || anon::umum(&teks) {
            continue;
        }
        if !teks.starts_with(AWALAN_SERIAL) {
            return Err(FixtureError::BelumDisamarkan {
                apa: "string serial EDID",
            });
        }
        laporan.serial += 1;
    }
    Ok(laporan)
}

#[cfg(test)]
pub mod uji {
    use super::*;

    /// Blok EDID tiruan dengan nomor seri 32 bit dan string serial.
    pub fn blok_uji() -> Vec<u8> {
        let mut b = vec![0u8; BLOK];
        let kepala: [u8; 8] = [0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x00];
        if let Some(k) = b.get_mut(..8) {
            k.copy_from_slice(&kepala);
        }
        if let Some(m) = b.get_mut(8..10) {
            m.copy_from_slice(&[0x10, 0xAC]);
        }
        if let Some(p) = b.get_mut(10..12) {
            p.copy_from_slice(&0xA07Au16.to_le_bytes());
        }
        if let Some(s) = b.get_mut(OFFSET_SERIAL..OFFSET_SERIAL + 4) {
            s.copy_from_slice(&0x4B41_4B45u32.to_le_bytes());
        }
        if let Some(w) = b.get_mut(16..20) {
            w.copy_from_slice(&[5, 29, 0x01, 0x03]);
        }
        // Deskriptor 0: batas rentang (bukan pengenal).
        if let Some(d) = b.get_mut(OFFSET_DESKRIPTOR..OFFSET_DESKRIPTOR + 18) {
            d.copy_from_slice(&[
                0, 0, 0, 0xFD, 0, 0x38, 0x4C, 0x1E, 0x53, 0x11, 0x00, 0x0A, 0x20, 0x20, 0x20, 0x20,
                0x20, 0x20,
            ]);
        }
        // Deskriptor 1: string nomor seri.
        let mut d1 = [0u8; 18];
        d1[3] = 0xFF;
        let teks = b"FAKEMON00001\n";
        d1[5..18].copy_from_slice(teks);
        if let Some(d) = b.get_mut(OFFSET_DESKRIPTOR + 18..OFFSET_DESKRIPTOR + 36) {
            d.copy_from_slice(&d1);
        }
        // Deskriptor 2: nama tampilan.
        let mut d2 = [0u8; 18];
        d2[3] = 0xFC;
        d2[5..18].copy_from_slice(b"DELL U2412M\n ");
        if let Some(d) = b.get_mut(OFFSET_DESKRIPTOR + 36..OFFSET_DESKRIPTOR + 54) {
            d.copy_from_slice(&d2);
        }
        perbaiki_checksum(&mut b);
        b
    }

    #[test]
    fn blok_uji_checksum_sah() {
        let b = blok_uji();
        assert!(checksum_sah(&b));
    }

    #[test]
    fn checksum_dihitung_ulang_dan_panjang_tetap() {
        let asli = blok_uji();
        let mut b = asli.clone();
        let mut ids = PengenalSet::new();
        let Ok(lap) = samarkan(&mut b, &mut ids) else {
            panic!("penyamaran harus jalan");
        };
        assert_eq!(b.len(), asli.len());
        assert!(checksum_sah(&b));
        assert!(lap.serial >= 2);
        let teks = String::from_utf8_lossy(&b).to_string();
        assert!(!teks.contains("FAKEMON00001"));
        assert!(teks.contains("DELL U2412M"));
        // Nomor seri 32 bit berubah dan bertanda.
        let nilai = baca_u32(&b, OFFSET_SERIAL).unwrap_or_default();
        assert_ne!(nilai, 0x4B41_4B45);
        assert_eq!((nilai >> 24) as u8, SERIAL_TANDA);
        assert!(periksa(&b).is_ok());
    }

    #[test]
    fn checksum_rusak_ditolak() {
        let mut b = blok_uji();
        if let Some(x) = b.get_mut(40) {
            *x ^= 0x01;
        }
        let mut ids = PengenalSet::new();
        assert!(matches!(
            samarkan(&mut b, &mut ids),
            Err(FixtureError::EdidChecksumTidakSah(0))
        ));
    }

    #[test]
    fn periksa_menolak_edid_asli() {
        let b = blok_uji();
        assert!(periksa(&b).is_err());
    }

    #[test]
    fn serial_kosong_dilewati() {
        let mut b = blok_uji();
        if let Some(s) = b.get_mut(OFFSET_SERIAL..OFFSET_SERIAL + 4) {
            s.copy_from_slice(&0x0101_0101u32.to_le_bytes());
        }
        if let Some(d) = b.get_mut(OFFSET_DESKRIPTOR + 18 + 5..OFFSET_DESKRIPTOR + 36) {
            d.copy_from_slice(b"None\n        ");
        }
        perbaiki_checksum(&mut b);
        let mut ids = PengenalSet::new();
        let Ok(lap) = samarkan(&mut b, &mut ids) else {
            panic!("penyamaran harus jalan");
        };
        assert_eq!(lap.serial, 0);
        assert!(periksa(&b).is_ok());
    }
}

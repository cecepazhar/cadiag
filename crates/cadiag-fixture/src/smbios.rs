//! Tabel SMBIOS mentah: penelusuran struktur dan penyamaran pengenal.
//!
//! Berkas `smbios.bin` adalah apa yang dikembalikan
//! `GetSystemFirmwareTable('RSMB')`: 8 bita kepala `RawSMBIOSData` lalu tabel
//! struktur SMBIOS. Tabel ini tidak punya checksum sendiri (checksum hanya ada
//! di entry point, yang tidak ikut tersimpan), jadi yang dijaga adalah
//! panjangnya: setiap string pengganti sama panjang, sehingga offset semua
//! struktur tetap.
//!
//! Pengenal yang disamarkan: serial dan asset tag di tipe 1, 2, 3, 17; UUID di
//! tipe 1; semua string OEM di tipe 11.

use crate::anon::{self, AWALAN_SERIAL, Jenis, PengenalSet};
use crate::galat::FixtureError;

/// Panjang kepala `RawSMBIOSData` sebelum tabel struktur.
pub const OFFSET_TABEL: usize = 8;

/// Satu struktur SMBIOS beserta letak string-nya.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struktur {
    /// Jenis struktur (offset 0).
    pub jenis: u8,
    /// Awal struktur di dalam berkas (termasuk kepala).
    pub awal: usize,
    /// Panjang bagian tetap.
    pub panjang: usize,
    /// Letak dan panjang setiap string di bagian string (indeks 1 = `string[0]`).
    pub string: Vec<(usize, usize)>,
}

/// Hasil penyamaran tabel SMBIOS.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LaporanSmbios {
    /// Jumlah struktur yang terbaca.
    pub struktur: usize,
    /// Jumlah string pengenal yang diganti.
    pub serial: usize,
    /// Jumlah UUID yang diganti.
    pub uuid: usize,
}

fn bita(buf: &[u8], i: usize) -> Option<u8> {
    buf.get(i).copied()
}

/// Menelusuri semua struktur di tabel SMBIOS.
///
/// Gagal bila tabel terpotong di tengah struktur atau tidak diakhiri struktur
/// jenis 127. Tabel kosong juga ditolak.
pub fn struktur(buf: &[u8]) -> Result<Vec<Struktur>, FixtureError> {
    let tabel = buf
        .get(OFFSET_TABEL..)
        .ok_or(FixtureError::SmbiosTerpotong)?;
    let mut hasil: Vec<Struktur> = Vec::new();
    let mut pos = 0usize;
    loop {
        if pos >= tabel.len() {
            return Err(FixtureError::SmbiosTerpotong);
        }
        let jenis = dan(bita(tabel, pos), FixtureError::SmbiosTerpotong)?;
        let panjang = usize::from(dan(bita(tabel, pos + 1), FixtureError::SmbiosTerpotong)?);
        if panjang < 4 {
            return Err(FixtureError::SmbiosTerpotong);
        }
        let akhir = pos
            .checked_add(panjang)
            .ok_or(FixtureError::SmbiosTerpotong)?;
        if akhir > tabel.len() {
            return Err(FixtureError::SmbiosTerpotong);
        }
        let mut string: Vec<(usize, usize)> = Vec::new();
        let mut j = akhir;
        // String-set kosong ditulis sebagai dua NUL.
        if bita(tabel, j) == Some(0) && bita(tabel, j + 1) == Some(0) {
            j += 2;
        } else {
            loop {
                let mulai = j;
                while bita(tabel, j).is_some_and(|x| x != 0) {
                    j += 1;
                }
                if bita(tabel, j).is_none() {
                    return Err(FixtureError::SmbiosTerpotong);
                }
                string.push((OFFSET_TABEL + mulai, j - mulai));
                j += 1;
                // NUL kedua menutup string-set; bila tidak ada, string lain menyusul.
                if bita(tabel, j) == Some(0) {
                    j += 1;
                    break;
                }
            }
        }
        hasil.push(Struktur {
            jenis,
            awal: OFFSET_TABEL + pos,
            panjang,
            string,
        });
        pos = j;
        if jenis == 127 {
            break;
        }
    }
    if hasil.last().map(|s| s.jenis) != Some(127) {
        return Err(FixtureError::SmbiosTerpotong);
    }
    Ok(hasil)
}

fn dan<T>(nilai: Option<T>, galat: FixtureError) -> Result<T, FixtureError> {
    nilai.ok_or(galat)
}

/// String ke-`indeks` (mulai 1) milik sebuah struktur.
fn ambil_string(s: &Struktur, indeks: u8) -> Option<(usize, usize)> {
    if indeks == 0 {
        return None;
    }
    let i = usize::from(indeks) - 1;
    s.string.get(i).copied()
}

/// Medan string pengenal per jenis struktur: (offset medan, jenis).
fn medan_pengenal(jenis: u8) -> &'static [(usize, Jenis)] {
    match jenis {
        1 => &[(0x07, Jenis::Serial)],
        2 => &[(0x07, Jenis::Serial), (0x08, Jenis::Serial)],
        3 => &[(0x07, Jenis::Serial), (0x08, Jenis::Serial)],
        17 => &[(0x18, Jenis::Serial), (0x19, Jenis::Serial)],
        _ => &[],
    }
}

/// Apakah UUID di 16 bita ini berarti "tidak ada" atau bawaan papan.
pub fn uuid_kosong(mentah: &[u8]) -> bool {
    if mentah.len() != 16 {
        return true;
    }
    let nol = mentah.iter().all(|b| *b == 0x00);
    let semua_f = mentah.iter().all(|b| *b == 0xFF);
    const BAWAAN_AMI: [u8; 16] = [
        0x00, 0x03, 0x00, 0x02, 0x04, 0x00, 0x05, 0x00, 0x06, 0x00, 0x07, 0x00, 0x08, 0x00, 0x09,
        0x00,
    ];
    nol || semua_f || mentah == BAWAAN_AMI
}

/// UUID dalam bentuk teks bertanda hubung (urutan bita apa adanya).
pub fn uuid_teks(mentah: &[u8]) -> Option<String> {
    if mentah.len() != 16 {
        return None;
    }
    let mut keluar = String::with_capacity(36);
    for (i, b) in mentah.iter().enumerate() {
        if matches!(i, 4 | 6 | 8 | 10) {
            keluar.push('-');
        }
        keluar.push_str(&format!("{b:02x}"));
    }
    Some(keluar)
}

/// Menyamarkan pengenal di tabel SMBIOS.
pub fn samarkan(buf: &mut [u8], ids: &mut PengenalSet) -> Result<LaporanSmbios, FixtureError> {
    let daftar = struktur(buf)?;
    let mut laporan = LaporanSmbios {
        struktur: daftar.len(),
        serial: 0,
        uuid: 0,
    };

    for s in &daftar {
        let medan = medan_pengenal(s.jenis);
        let mut ditangani: Vec<usize> = Vec::new();
        if s.jenis == 11 {
            for (urutan, _) in s.string.iter().enumerate() {
                ditangani.push(urutan);
            }
        } else {
            for (offset, _) in medan {
                let posisi = s.awal + offset;
                let indeks = match bita(buf, posisi) {
                    Some(x) => x,
                    None => continue,
                };
                if ambil_string(s, indeks).is_some()
                    && let Some(i) = usize::from(indeks).checked_sub(1)
                    && !ditangani.contains(&i)
                {
                    ditangani.push(i);
                }
            }
        }
        for i in ditangani {
            let (awal, panjang) = match s.string.get(i).copied() {
                Some(x) => x,
                None => continue,
            };
            let asli = buf
                .get(awal..awal + panjang)
                .and_then(|x| std::str::from_utf8(x).ok())
                .unwrap_or("")
                .to_string();
            if asli.is_empty() || anon::umum(&asli) {
                continue;
            }
            let baru = anon::teks_sintetis(Jenis::Serial, &asli);
            if baru.len() != panjang {
                continue;
            }
            if let Some(tujuan) = buf.get_mut(awal..awal + panjang) {
                tujuan.copy_from_slice(baru.as_bytes());
                ids.tambah(Jenis::Serial, &asli);
                laporan.serial += 1;
            }
        }
        if s.jenis == 1 {
            let posisi = s.awal + 0x08;
            if let Some(mentah) = buf.get(posisi..posisi + 16).map(|x| x.to_vec())
                && !uuid_kosong(&mentah)
            {
                if let Some(teks) = uuid_teks(&mentah) {
                    ids.tambah(Jenis::Uuid, &teks);
                }
                let baru = anon::bita_sintetis(Jenis::Uuid, &mentah);
                if let Some(tujuan) = buf.get_mut(posisi..posisi + 16) {
                    tujuan.copy_from_slice(&baru);
                    laporan.uuid += 1;
                }
            }
        }
    }
    Ok(laporan)
}

/// Memeriksa tabel yang sudah disamarkan: struktur utuh dan semua serial
/// pengenal bertanda sintetis.
pub fn periksa(buf: &[u8]) -> Result<LaporanSmbios, FixtureError> {
    let daftar = struktur(buf)?;
    let mut laporan = LaporanSmbios {
        struktur: daftar.len(),
        serial: 0,
        uuid: 0,
    };
    for s in &daftar {
        for (offset, _) in medan_pengenal(s.jenis) {
            let indeks = match bita(buf, s.awal + offset) {
                Some(x) => x,
                None => continue,
            };
            let (awal, panjang) = match ambil_string(s, indeks) {
                Some(x) => x,
                None => continue,
            };
            let teks = buf
                .get(awal..awal + panjang)
                .and_then(|x| std::str::from_utf8(x).ok())
                .unwrap_or("");
            if teks.is_empty() || anon::umum(teks) {
                continue;
            }
            if !teks.starts_with(AWALAN_SERIAL) {
                return Err(FixtureError::BelumDisamarkan {
                    apa: "serial SMBIOS",
                });
            }
            laporan.serial += 1;
        }
        if s.jenis == 1
            && let Some(mentah) = buf.get(s.awal + 0x08..s.awal + 0x18)
            && !uuid_kosong(mentah)
            && mentah.get(0..2) != Some(anon::UUID_TANDA.as_slice())
        {
            return Err(FixtureError::BelumDisamarkan { apa: "UUID SMBIOS" });
        }
    }
    Ok(laporan)
}

#[cfg(test)]
pub mod uji {
    use super::*;

    /// Menyusun tabel SMBIOS tiruan: tipe 0, 1, 2, 3, 17, lalu 127.
    pub fn tabel_uji() -> Vec<u8> {
        let mut tabel: Vec<u8> = Vec::new();
        let mut sisip = |jenis: u8, isi: Vec<u8>, strings: &[&str]| {
            let panjang = 4 + isi.len();
            tabel.push(jenis);
            tabel.push(panjang as u8);
            tabel.push(0);
            tabel.push(0);
            tabel.extend_from_slice(&isi);
            for s in strings {
                tabel.extend_from_slice(s.as_bytes());
                tabel.push(0);
            }
            tabel.push(0);
            if strings.is_empty() {
                tabel.push(0);
            }
        };
        // Tipe 0: BIOS, 0x10 bita isi.
        sisip(
            0,
            vec![1, 2, 0, 0, 3, 0xFF, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            &["LENOVO", "N25ET72W (1.58 )", "10/07/2025"],
        );
        // Tipe 1: manufacturer=1 product=2 version=3 serial=4 uuid sku=5 family=6.
        let mut t1 = vec![1, 2, 3, 4];
        t1.extend_from_slice(&[
            0x43, 0x32, 0x21, 0x10, 0x65, 0x54, 0x87, 0x76, 0x98, 0xa9, 0xba, 0xcb, 0xdc, 0xed,
            0xfe, 0x0f,
        ]);
        t1.extend_from_slice(&[3, 5, 6, 0, 0, 0, 0]); // wake, sku, family, 4 bita sisa
        sisip(
            1,
            t1,
            &[
                "LENOVO",
                "20LES30000",
                "ThinkPad X1 Yoga 3rd",
                "1S20FAKE0000R90VR9FQ",
                "LENOVO_MT_20LE_BU_Think_FM_ThinkPad X1 Yoga 3rd",
                "ThinkPad X1 Yoga 3rd",
            ],
        );
        // Tipe 2: board, serial=4 asset=5.
        sisip(
            2,
            vec![1, 2, 3, 4, 5, 0, 0, 0, 0, 3, 0],
            &[
                "LENOVO",
                "20LES30000",
                "SDK0J40697 WIN",
                "FAKE97P10GD",
                "No Asset Information",
                "Not Available",
            ],
        );
        // Tipe 3: chassis, serial=3 asset=4.
        sisip(
            3,
            vec![1, 1, 2, 3, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            &[
                "LENOVO",
                "None",
                "1S20FAKE0000R90VR9FQ",
                "No Asset Information",
                "LENOVO_MT_20LE_ThinkPad X1 Yoga 3rd",
            ],
        );
        // Tipe 17: memori, serial di 0x18 (=4), asset di 0x19 (=5).
        let mut t17 = vec![0u8; 0x1C];
        for (posisi, indeks) in [
            (0x10usize, 1u8),
            (0x11, 2),
            (0x17, 3),
            (0x18, 4),
            (0x19, 5),
            (0x1A, 6),
        ] {
            if let Some(b) = t17.get_mut(posisi - 4) {
                *b = indeks;
            }
        }
        sisip(
            17,
            t17,
            &[
                "ChannelA-DIMM0",
                "BANK 0",
                "Samsung",
                "55000099",
                "None",
                "K4EBE304EB-EGCG   ",
            ],
        );
        // Penutup.
        sisip(127, Vec::new(), &[]);
        let mut berkas = vec![0u8; OFFSET_TABEL];
        let panjang = tabel.len() as u32;
        berkas.extend_from_slice(&tabel);
        if let Some(t) = berkas.get_mut(4..8) {
            t.copy_from_slice(&panjang.to_le_bytes());
        }
        berkas
    }

    #[test]
    fn struktur_terbaca_berurutan() {
        let tabel = tabel_uji();
        let Ok(daftar) = struktur(&tabel) else {
            panic!("tabel uji harus terbaca");
        };
        let jenis: Vec<u8> = daftar.iter().map(|s| s.jenis).collect();
        assert_eq!(jenis, vec![0, 1, 2, 3, 17, 127]);
        let Some(t1) = daftar.iter().find(|s| s.jenis == 1) else {
            panic!("tipe 1 harus ada");
        };
        assert_eq!(t1.string.len(), 6);
    }

    #[test]
    fn tabel_terpotong_ditolak() {
        let tabel = tabel_uji();
        for potong in [10usize, 40, 90, 200] {
            let sebagian = tabel.get(..potong).unwrap_or(&[]);
            assert!(struktur(sebagian).is_err(), "potong {potong} harus gagal");
        }
    }

    #[test]
    fn samarkan_menghapus_serial_dan_uuid_tanpa_mengubah_panjang() {
        let asli = tabel_uji();
        let mut tabel = asli.clone();
        let mut ids = PengenalSet::new();
        let Ok(lap) = samarkan(&mut tabel, &mut ids) else {
            panic!("penyamaran harus jalan");
        };
        assert_eq!(tabel.len(), asli.len(), "panjang tabel harus sama");
        assert_eq!(lap.struktur, 6);
        assert_eq!(lap.uuid, 1);
        assert!(lap.serial >= 4, "serial terganti: {}", lap.serial);

        // Tidak ada string asli yang tersisa.
        let teks = String::from_utf8_lossy(&tabel).to_string();
        for asli_str in ["1S20FAKE0000R90VR9FQ", "FAKE97P10GD", "55000099"] {
            assert!(!teks.contains(asli_str), "{asli_str} masih ada");
        }
        // String umum tidak diubah.
        assert!(teks.contains("Not Available"));
        assert!(teks.contains("No Asset Information"));
        assert!(teks.contains("ThinkPad X1 Yoga 3rd"));
        // Tipe 17 (memori) hanya serial dan asset tag yang diganti.
        assert!(teks.contains("ChannelA-DIMM0"));
        assert!(teks.contains("BANK 0"));
        assert!(teks.contains("Samsung"));
        assert!(teks.contains("K4EBE304EB-EGCG"));
        // Struktur tetap terbaca dan sama jumlahnya.
        let Ok(daftar) = struktur(&tabel) else {
            panic!("tabel tetap utuh");
        };
        assert_eq!(daftar.len(), 6);
        assert_eq!(tabel.get(4..8), asli.get(4..8));
        // Semua pengenal asli sudah tercatat.
        assert!(ids.jumlah() >= 4);
        assert_eq!(ids.residu(&[tabel.as_slice()]), 0);
        // Pemeriksa menerima hasilnya.
        assert!(periksa(&tabel).is_ok());
    }

    #[test]
    fn tipe_11_oem_string_disamarkan() {
        let mut tabel: Vec<u8> = Vec::new();
        tabel.extend_from_slice(&[11, 5, 0, 0, 2]);
        tabel.extend_from_slice(b"OEMTOKEN123456\0GUID-abc\0\0");
        tabel.extend_from_slice(&[127, 4, 0, 0, 0, 0]);
        let mut berkas = vec![0u8; OFFSET_TABEL];
        let panjang = tabel.len() as u32;
        berkas.extend_from_slice(&tabel);
        if let Some(t) = berkas.get_mut(4..8) {
            t.copy_from_slice(&panjang.to_le_bytes());
        }
        let mut ids = PengenalSet::new();
        let Ok(lap) = samarkan(&mut berkas, &mut ids) else {
            panic!("penyamaran harus jalan");
        };
        assert_eq!(lap.serial, 2);
        let teks = String::from_utf8_lossy(&berkas).to_string();
        assert!(!teks.contains("OEMTOKEN123456"));
        assert!(!teks.contains("GUID-abc"));
        assert!(teks.contains("CADX"));
    }

    #[test]
    fn periksa_menolak_tabel_asli() {
        let tabel = tabel_uji();
        assert!(matches!(
            periksa(&tabel),
            Err(FixtureError::BelumDisamarkan { .. })
        ));
    }

    #[test]
    fn uuid_kosong_dilewati() {
        let mut buf = tabel_uji();
        let Ok(daftar) = struktur(&buf) else {
            panic!("tabel uji harus terbaca");
        };
        let Some(t1) = daftar.iter().find(|s| s.jenis == 1) else {
            panic!("tipe 1 harus ada");
        };
        if let Some(b) = buf.get_mut(t1.awal + 0x08..t1.awal + 0x18) {
            b.copy_from_slice(&[0xFFu8; 16]);
        }
        let mut ids = PengenalSet::new();
        let Ok(lap) = samarkan(&mut buf, &mut ids) else {
            panic!("penyamaran harus jalan");
        };
        assert_eq!(lap.uuid, 0, "UUID 0xFF tidak diganti");
        assert!(periksa(&buf).is_ok());
    }
}

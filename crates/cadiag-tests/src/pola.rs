//! Pola data uji RAM kosong: tetap, acak, dan alamat (FR-14).
//!
//! Semua pola deterministik: pengisian dan pemeriksaan menghasilkan urutan
//! data yang sama tanpa menyimpan salinan pembanding, sehingga RAM yang
//! dipakai tidak berlipat dua.

use crate::teks::Bahasa;

/// Pola bita yang ditulis ke RAM kosong.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pola {
    /// Semua bita berisi nilai tetap yang sama.
    Tetap {
        /// Nilai bita yang diulang.
        bita: u8,
    },
    /// Aliran kata semu-acak deterministik dari benih.
    Acak {
        /// Benih pembangkit.
        benih: u64,
    },
    /// Kata dibentuk dari alamat selnya sendiri, dicampur benih.
    Alamat {
        /// Benih pencampur.
        benih: u64,
    },
}

impl Pola {
    /// Nama pola untuk pengguna dalam bahasa yang dipilih.
    pub fn label(self, bahasa: Bahasa) -> &'static str {
        match (self, bahasa) {
            (Pola::Tetap { .. }, Bahasa::Indonesia) => "tetap",
            (Pola::Tetap { .. }, Bahasa::Inggris) => "fixed",
            (Pola::Acak { .. }, Bahasa::Indonesia) => "acak",
            (Pola::Acak { .. }, Bahasa::Inggris) => "random",
            (Pola::Alamat { .. }, Bahasa::Indonesia) => "alamat",
            (Pola::Alamat { .. }, Bahasa::Inggris) => "address",
        }
    }
}

/// Pencampur SplitMix64: deterministik, tanpa status, tanpa dependensi luar.
fn campur(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

/// Kata 64-bit yang diharapkan pada indeks kata tertentu.
fn kata_ke(pola: Pola, indeks: u64) -> u64 {
    match pola {
        Pola::Tetap { bita } => u64::from_le_bytes([bita; 8]),
        Pola::Acak { benih } => {
            campur(benih.wrapping_add(indeks.wrapping_mul(0x9E37_79B9_7F4A_7C15)))
        }
        Pola::Alamat { benih } => {
            let alamat = indeks.wrapping_mul(8);
            alamat.rotate_left(13) ^ benih
        }
    }
}

/// Satu ketidakcocokan yang ditemukan saat memeriksa pola.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kesalahan {
    /// Offset bita dari awal penyangga.
    pub offset: u64,
    /// Nilai yang diharapkan (kata 64-bit, atau bita rendah untuk sisa).
    pub diharapkan: u64,
    /// Nilai yang terbaca.
    pub terbaca: u64,
    /// Lebar satuan yang diperiksa: 8 (kata) atau 1 (sisa bita).
    pub lebar: u8,
}

/// Jumlah contoh kesalahan yang disimpan di laporan (total tetap dihitung).
pub const MAKS_CONTOH: usize = 16;

/// Hasil pemeriksaan satu pola pada satu penyangga.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HasilPola {
    /// Total ketidakcocokan (bisa lebih banyak dari contoh yang disimpan).
    pub jumlah_kesalahan: u64,
    /// Contoh ketidakcocokan pertama, paling banyak [`MAKS_CONTOH`].
    pub kesalahan: Vec<Kesalahan>,
}

impl HasilPola {
    /// Benar bila tidak ada ketidakcocokan.
    pub fn lulus(&self) -> bool {
        self.jumlah_kesalahan == 0
    }
}

/// Mengisi seluruh penyangga dengan pola.
pub fn isi_pola(penyangga: &mut [u8], pola: Pola) {
    let (kata_penuh, sisa) = penyangga.as_chunks_mut::<8>();
    let jumlah_kata = kata_penuh.len() as u64;
    for (indeks, potongan) in kata_penuh.iter_mut().enumerate() {
        *potongan = kata_ke(pola, indeks as u64).to_le_bytes();
    }
    let kata = kata_ke(pola, jumlah_kata).to_le_bytes();
    for (tujuan, sumber) in sisa.iter_mut().zip(kata.iter()) {
        *tujuan = *sumber;
    }
}

/// Memeriksa isi penyangga terhadap pola tanpa mengalokasikan penyangga
/// pembanding.
pub fn periksa_pola(penyangga: &[u8], pola: Pola) -> HasilPola {
    let mut hasil = HasilPola::default();
    let (kata_penuh, sisa) = penyangga.as_chunks::<8>();

    for (indeks, potongan) in kata_penuh.iter().enumerate() {
        let diharapkan = kata_ke(pola, indeks as u64);
        let terbaca = u64::from_le_bytes(*potongan);
        if terbaca != diharapkan {
            hasil.jumlah_kesalahan = hasil.jumlah_kesalahan.saturating_add(1);
            if hasil.kesalahan.len() < MAKS_CONTOH {
                hasil.kesalahan.push(Kesalahan {
                    offset: (indeks as u64).saturating_mul(8),
                    diharapkan,
                    terbaca,
                    lebar: 8,
                });
            }
        }
    }

    let jumlah_kata = kata_penuh.len() as u64;
    let diharapkan_kata = kata_ke(pola, jumlah_kata).to_le_bytes();
    for (indeks_sisa, (terbaca, harap)) in sisa.iter().zip(diharapkan_kata.iter()).enumerate() {
        if terbaca != harap {
            hasil.jumlah_kesalahan = hasil.jumlah_kesalahan.saturating_add(1);
            if hasil.kesalahan.len() < MAKS_CONTOH {
                hasil.kesalahan.push(Kesalahan {
                    offset: jumlah_kata
                        .saturating_mul(8)
                        .saturating_add(indeks_sisa as u64),
                    diharapkan: u64::from(*harap),
                    terbaca: u64::from(*terbaca),
                    lebar: 1,
                });
            }
        }
    }

    hasil
}

/// Membalik satu bit pada offset bita tertentu di penyangga milik pemanggil.
///
/// Dipakai untuk membuktikan bahwa pemeriksa menemukan kesalahan buatan
/// (uji dan alat bukti). Hanya menyentuh penyangga yang diberikan pemanggil;
/// offset di luar penyangga menghasilkan `false` tanpa panic.
pub fn suntik_kesalahan_bita(penyangga: &mut [u8], offset: u64) -> bool {
    let indeks = match usize::try_from(offset) {
        Ok(indeks) => indeks,
        Err(_) => return false,
    };
    match penyangga.get_mut(indeks) {
        Some(bita) => {
            *bita ^= 0x01;
            true
        }
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pola_uji() -> [Pola; 3] {
        [
            Pola::Tetap { bita: 0xAA },
            Pola::Acak {
                benih: 0x4341_4449_4147_3230,
            },
            Pola::Alamat {
                benih: 0x4341_4449_4147_3230,
            },
        ]
    }

    #[test]
    fn isi_dan_periksa_bersih_untuk_semua_pola_dan_ukuran() {
        for ukuran in [1usize, 7, 8, 9, 15, 16, 4096, 4099] {
            let mut penyangga = vec![0u8; ukuran];
            for pola in pola_uji() {
                isi_pola(&mut penyangga, pola);
                let hasil = periksa_pola(&penyangga, pola);
                assert!(hasil.lulus(), "pola {pola:?} ukuran {ukuran}: {hasil:?}");
                assert!(hasil.kesalahan.is_empty());
            }
        }
    }

    #[test]
    fn pola_berbeda_tidak_sama_satu_dengan_lain() {
        let mut a = vec![0u8; 256];
        let mut b = vec![0u8; 256];
        isi_pola(&mut a, Pola::Tetap { bita: 0xAA });
        for pola in [
            Pola::Acak { benih: 1 },
            Pola::Acak { benih: 2 },
            Pola::Alamat { benih: 1 },
            Pola::Alamat { benih: 2 },
        ] {
            isi_pola(&mut b, pola);
            let benar = periksa_pola(&a, pola);
            assert!(!benar.lulus(), "{pola:?} tidak terdeteksi berbeda");
            assert!(periksa_pola(&b, pola).lulus());
        }
    }

    #[test]
    fn kesalahan_buatan_terdeteksi_dengan_offset_tepat() {
        for pola in pola_uji() {
            let ukuran = 1024usize + 3;
            let mut penyangga = vec![0u8; ukuran];
            isi_pola(&mut penyangga, pola);
            for offset in [0u64, 1, 7, 8, 511, 1023, 1024, 1025, 1026] {
                isi_pola(&mut penyangga, pola);
                assert!(suntik_kesalahan_bita(&mut penyangga, offset));
                let hasil = periksa_pola(&penyangga, pola);
                assert!(!hasil.lulus(), "pola {pola:?} offset {offset}");
                assert_eq!(hasil.jumlah_kesalahan, 1, "pola {pola:?} offset {offset}");
                let pertama = hasil.kesalahan.first();
                assert!(pertama.is_some());
                if let Some(k) = pertama {
                    let awal_satuan = if k.lebar == 8 { offset / 8 * 8 } else { offset };
                    assert_eq!(k.offset, awal_satuan);
                }
            }
        }
    }

    #[test]
    fn suntik_di_luar_penyangga_ditolak_tanpa_panic() {
        let mut penyangga = vec![0u8; 4];
        assert!(!suntik_kesalahan_bita(&mut penyangga, 4));
        assert!(!suntik_kesalahan_bita(&mut penyangga, u64::MAX));
    }

    #[test]
    fn total_kesalahan_dihitung_penuh_walau_contoh_dibatasi() {
        let ukuran = 8 * (MAKS_CONTOH + 5);
        let mut penyangga = vec![0u8; ukuran];
        let pola = Pola::Acak { benih: 7 };
        isi_pola(&mut penyangga, pola);
        for bita in penyangga.iter_mut() {
            *bita ^= 0xFF;
        }
        let hasil = periksa_pola(&penyangga, pola);
        assert_eq!(hasil.jumlah_kesalahan, (MAKS_CONTOH + 5) as u64);
        assert_eq!(hasil.kesalahan.len(), MAKS_CONTOH);
    }

    #[test]
    fn label_pola_dua_bahasa() {
        for pola in pola_uji() {
            for bahasa in [Bahasa::Indonesia, Bahasa::Inggris] {
                assert!(!pola.label(bahasa).is_empty());
            }
        }
        assert_eq!(Pola::Tetap { bita: 0 }.label(Bahasa::Inggris), "fixed");
        assert_eq!(Pola::Alamat { benih: 0 }.label(Bahasa::Indonesia), "alamat");
    }
}

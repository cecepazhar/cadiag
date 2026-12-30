//! Kode keluar tetap CLI CADiag (02-Arsitektur bagian 7).
//!
//! | Kode | Arti |
//! |---|---|
//! | 0 | sehat |
//! | 1 | ada peringatan |
//! | 2 | ada masalah |
//! | 3 | butuh hak lebih |
//! | 4 | butuh lisensi |
//! | 10 | kesalahan program |
//!
//! Kode 3 dipaksa oleh kegagalan pembacaan yang sebabnya hak administrator
//! ([`SebabGagal::TanpaIzin`]); kode 4 dipaksa oleh perintah paket Pro yang
//! belum punya lisensi. Selain itu kode mengikuti nilai kesehatan
//! ([`Nilai`]): `A` → 0, `B` → 1, `C` dan `D` → 2, `?` → 1 karena data utama
//! yang kurang tidak boleh dilaporkan sehat.

use std::fmt;

use cadiag_probe::{Gagal, SebabGagal};
use cadiag_rules::{Nilai, Penilaian};

/// Kode keluar tetap CLI CADiag.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum KodeKeluar {
    /// 0: sehat.
    Sehat = 0,
    /// 1: ada peringatan.
    Peringatan = 1,
    /// 2: ada masalah.
    Masalah = 2,
    /// 3: butuh hak lebih (hak administrator).
    ButuhHak = 3,
    /// 4: butuh lisensi.
    ButuhLisensi = 4,
    /// 10: kesalahan program, argumen salah, atau perintah belum tersedia.
    GalatProgram = 10,
}

impl KodeKeluar {
    /// Semua kode, urut menurut angkanya.
    pub const SEMUA: [KodeKeluar; 6] = [
        KodeKeluar::Sehat,
        KodeKeluar::Peringatan,
        KodeKeluar::Masalah,
        KodeKeluar::ButuhHak,
        KodeKeluar::ButuhLisensi,
        KodeKeluar::GalatProgram,
    ];

    /// Angka kode yang diberikan ke sistem operasi.
    pub fn kode(self) -> u8 {
        self as u8
    }

    /// Kode dari angkanya; `None` bila angkanya bukan kode yang dikenal.
    pub fn dari_kode(angka: u8) -> Option<KodeKeluar> {
        KodeKeluar::SEMUA.into_iter().find(|k| k.kode() == angka)
    }
}

impl fmt::Display for KodeKeluar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.kode())
    }
}

/// Kode keluar untuk nilai kesehatan suatu snapshot.
pub fn kode_dari_nilai(nilai: Nilai) -> KodeKeluar {
    match nilai {
        Nilai::A => KodeKeluar::Sehat,
        Nilai::B | Nilai::TidakCukup => KodeKeluar::Peringatan,
        Nilai::C | Nilai::D => KodeKeluar::Masalah,
    }
}

/// Kode yang dipaksa kegagalan pembacaan: ada `TanpaIzin` → butuh hak.
pub fn kode_dari_gagal(gagal: &[Gagal]) -> Option<KodeKeluar> {
    gagal
        .iter()
        .any(|g| matches!(g.sebab, SebabGagal::TanpaIzin { .. }))
        .then_some(KodeKeluar::ButuhHak)
}

/// Kode keluar akhir satu jalan: hak lebih dulu, lalu nilai kesehatan.
pub fn kode_dari_hasil(penilaian: &Penilaian, gagal: &[Gagal]) -> KodeKeluar {
    kode_dari_gagal(gagal).unwrap_or_else(|| kode_dari_nilai(penilaian.nilai))
}

#[cfg(test)]
mod tests {
    use super::*;
    use cadiag_probe::Bagian;
    use cadiag_rules::VERSI_ATURAN;

    fn penilaian(nilai: Nilai) -> Penilaian {
        Penilaian {
            versi_aturan: VERSI_ATURAN,
            nilai,
            temuan: Vec::new(),
            kekosongan: Vec::new(),
        }
    }

    fn gagal(sebab: SebabGagal) -> Gagal {
        Gagal {
            bagian: Bagian::Cpu,
            sebab,
        }
    }

    #[test]
    fn angka_kode_keluar_sesuai_02_bagian_7() {
        assert_eq!(KodeKeluar::Sehat.kode(), 0);
        assert_eq!(KodeKeluar::Peringatan.kode(), 1);
        assert_eq!(KodeKeluar::Masalah.kode(), 2);
        assert_eq!(KodeKeluar::ButuhHak.kode(), 3);
        assert_eq!(KodeKeluar::ButuhLisensi.kode(), 4);
        assert_eq!(KodeKeluar::GalatProgram.kode(), 10);
    }

    #[test]
    fn semua_kode_terdaftar_dan_bolak_balik() {
        assert_eq!(KodeKeluar::SEMUA.len(), 6);
        for k in KodeKeluar::SEMUA {
            assert_eq!(KodeKeluar::dari_kode(k.kode()), Some(k));
            assert_eq!(k.to_string(), k.kode().to_string());
        }
        assert_eq!(KodeKeluar::dari_kode(5), None);
        assert_eq!(KodeKeluar::dari_kode(11), None);
        assert_eq!(KodeKeluar::dari_kode(101), None);
    }

    #[test]
    fn nilai_kesehatan_menjadi_kode_keluar() {
        assert_eq!(kode_dari_nilai(Nilai::A), KodeKeluar::Sehat);
        assert_eq!(kode_dari_nilai(Nilai::B), KodeKeluar::Peringatan);
        assert_eq!(kode_dari_nilai(Nilai::C), KodeKeluar::Masalah);
        assert_eq!(kode_dari_nilai(Nilai::D), KodeKeluar::Masalah);
        // Data utama kurang tidak boleh dilaporkan sehat.
        assert_eq!(kode_dari_nilai(Nilai::TidakCukup), KodeKeluar::Peringatan);
    }

    #[test]
    fn hanya_sebab_tanpa_izin_yang_memaksa_kode_3() {
        assert_eq!(kode_dari_gagal(&[]), None);
        let izin = gagal(SebabGagal::TanpaIzin {
            bagian: Bagian::Cpu,
        });
        assert_eq!(kode_dari_gagal(&[izin]), Some(KodeKeluar::ButuhHak));
        let lain = gagal(SebabGagal::TanpaHasil);
        assert_eq!(kode_dari_gagal(&[lain]), None);
    }

    #[test]
    fn kode_hasil_mendahulukan_hak_lalu_nilai() {
        let bersih = penilaian(Nilai::A);
        let izin = gagal(SebabGagal::TanpaIzin {
            bagian: Bagian::Cpu,
        });
        let macet = gagal(SebabGagal::BatasWaktu {
            batas: std::time::Duration::from_secs(5),
        });

        assert_eq!(kode_dari_hasil(&bersih, &[]), KodeKeluar::Sehat);
        assert_eq!(
            kode_dari_hasil(&penilaian(Nilai::B), &[]),
            KodeKeluar::Peringatan
        );
        assert_eq!(
            kode_dari_hasil(&penilaian(Nilai::C), &[]),
            KodeKeluar::Masalah
        );
        assert_eq!(
            kode_dari_hasil(&penilaian(Nilai::D), &[]),
            KodeKeluar::Masalah
        );
        assert_eq!(
            kode_dari_hasil(&penilaian(Nilai::TidakCukup), &[]),
            KodeKeluar::Peringatan
        );
        // Kegagalan karena hak menang atas nilai apa pun.
        assert_eq!(
            kode_dari_hasil(&penilaian(Nilai::A), std::slice::from_ref(&izin)),
            KodeKeluar::ButuhHak
        );
        assert_eq!(
            kode_dari_hasil(&penilaian(Nilai::D), &[izin]),
            KodeKeluar::ButuhHak
        );
        // Kegagalan lain tidak mengubah kode dari nilai.
        assert_eq!(
            kode_dari_hasil(&penilaian(Nilai::A), &[macet]),
            KodeKeluar::Sehat
        );
    }
}

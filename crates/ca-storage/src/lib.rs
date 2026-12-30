//! Pembacaan SMART NVMe dan data mentah storage lain untuk CADiag dan CADisk.
//!
//! Crate ini tidak bergantung pada crate CADiag lain agar dapat dipakai ulang
//! oleh CADisk. Tahap 2 (CD-011) memuat pembacaan NVMe: Identify Controller
//! dan SMART/Health Information log, di Windows dan Linux.
//!
//! Prinsip:
//!
//! - Hanya membaca. Perangkat dibuka tanpa hak tulis: di Windows lewat
//!   `CreateFileW` tanpa hak apa pun (atau `GENERIC_READ`), di Linux lewat
//!   `File::open` (`O_RDONLY`). Tidak ada jalur tulis ke disk, MSR, SMBus,
//!   atau firmware.
//! - Nilai yang tidak terbaca menjadi tidak tersedia dengan alasan, bukan 0
//!   atau kosong. Nilai yang tidak dilaporkan pengendali (suhu 0 K, sensor 0)
//!   menjadi `None`.
//! - Tidak ada `unsafe` di luar pembungkus kecil berkomentar `SAFETY`.
//!
//! Pemakaian:
//!
//! ```no_run
//! for p in ca_storage::semua_nvme()? {
//!     println!("NVMe {}: {:?}", p.nomor, p.identitas);
//! }
//! # Ok::<(), ca_storage::Galat>(())
//! ```

mod galat;

pub mod nvme;

#[cfg(windows)]
mod win;
#[cfg(windows)]
use win as platform;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
use linux as platform;

#[cfg(not(any(windows, target_os = "linux")))]
mod lain;
#[cfg(not(any(windows, target_os = "linux")))]
use lain as platform;

pub use galat::Galat;

/// Bacaan satu bagian pengendali: ada nilainya, atau tidak tersedia beserta
/// alasannya.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Bacaan<T> {
    /// Nilai terbaca.
    Ada(T),
    /// Tidak terbaca; teks menyebut sebabnya.
    Tiada(String),
}

impl<T> Bacaan<T> {
    /// Nilainya bila ada.
    pub fn nilai(&self) -> Option<&T> {
        match self {
            Bacaan::Ada(nilai) => Some(nilai),
            Bacaan::Tiada(_) => None,
        }
    }

    /// Alasan bila tidak ada.
    pub fn alasan(&self) -> Option<&str> {
        match self {
            Bacaan::Ada(_) => None,
            Bacaan::Tiada(alasan) => Some(alasan),
        }
    }
}

/// Satu pengendali NVMe yang ada di PC ini beserta hasil bacaannya.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PengendaliNvme {
    /// Nomor pengendali: `PhysicalDriveN` di Windows, `/dev/nvmeN` di Linux.
    pub nomor: u32,
    /// Identify Controller.
    pub identitas: Bacaan<nvme::Identitas>,
    /// SMART/Health Information log (LID `0x02`).
    pub kesehatan: Bacaan<nvme::Kesehatan>,
}

/// Semua pengendali NVMe yang ada di PC ini.
///
/// Daftar kosong berarti PC tidak punya pengendali NVMe (bukan galat). Galat
/// hanya untuk kegagalan tingkat sistem, misalnya direktori sysfs Linux tidak
/// bisa dibaca.
pub fn semua_nvme() -> Result<Vec<PengendaliNvme>, Galat> {
    platform::semua()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bacaan_membawa_nilai_atau_alasan() {
        let ada: Bacaan<u8> = Bacaan::Ada(7);
        assert_eq!(ada.nilai(), Some(&7));
        assert_eq!(ada.alasan(), None);
        let tiada: Bacaan<u8> = Bacaan::Tiada("tidak ada perangkat".to_string());
        assert_eq!(tiada.nilai(), None);
        assert_eq!(tiada.alasan(), Some("tidak ada perangkat"));
    }

    #[test]
    fn galat_menyebut_panjang_dan_alasan() {
        let g = Galat::Panjang {
            nama: "SMART/Health log",
            dapat: 100,
            harus: 512,
        };
        assert_eq!(
            g.to_string(),
            "SMART/Health log panjangnya 100 bita, harus 512 bita"
        );
        assert_eq!(
            Galat::Sistem("tidak terbaca".to_string()).to_string(),
            "tidak terbaca"
        );
    }
}

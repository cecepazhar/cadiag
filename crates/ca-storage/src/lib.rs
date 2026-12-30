//! Pembacaan SMART NVMe dan SATA/ATA mentah untuk CADiag dan CADisk.
//!
//! Crate ini tidak bergantung pada crate CADiag lain agar dapat dipakai ulang
//! oleh CADisk. Tahap 2 memuat pembacaan NVMe (CD-011: Identify Controller dan
//! SMART/Health Information log), SATA/ATA (CD-012: IDENTIFY DEVICE, SMART
//! READ DATA, dan SMART READ THRESHOLDS), dan jembatan USB (CD-013: SAT lewat
//! SCSI pass-through lebih dulu, lalu metode chip yang terdokumentasi), di
//! Windows dan Linux.
//!
//! Prinsip:
//!
//! - Hanya membaca. Di Windows perangkat NVMe dibuka lewat `CreateFileW`
//!   tanpa hak apa pun (atau `GENERIC_READ`). Untuk SATA, `IOCTL_ATA_PASS_THROUGH`
//!   menurut CTL_CODE-nya mensyaratkan hak baca dan hak tulis (`AKSES_SMART`),
//!   tetapi perintah ATA yang dikirim hanya IDENTIFY DEVICE, SMART READ DATA,
//!   dan SMART READ THRESHOLDS (semua PIO data-in, tanpa bendera data-out).
//!   Di Linux `File::open` (`O_RDONLY`). Tidak ada jalur tulis ke disk, MSR,
//!   SMBus, atau firmware.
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

pub mod ata;
pub mod atribut;
pub mod nvme;
pub mod usb;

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

/// Satu pengendali ATA/SATA yang ada di PC ini beserta hasil bacaannya.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PengendaliAta {
    /// Nama perangkat: `PhysicalDriveN` di Windows, `/dev/sdX` di Linux.
    pub perangkat: String,
    /// IDENTIFY DEVICE.
    pub identitas: Bacaan<ata::Identitas>,
    /// SMART READ DATA.
    pub kesehatan: Bacaan<ata::Kesehatan>,
    /// SMART READ THRESHOLDS.
    pub ambang: Bacaan<ata::Ambang>,
}

/// Semua pengendali ATA/SATA yang ada di PC ini.
///
/// Daftar kosong berarti PC tidak punya pengendali ATA/SATA (bukan galat).
/// Galat hanya untuk kegagalan tingkat sistem, misalnya direktori sysfs Linux
/// tidak bisa dibaca. Perangkat USB yang memakai jembatan SATA tidak termasuk
/// di sini; setiap perangkat membawa ketiga bacaan masing-masing sehingga satu
/// yang gagal tidak menghapus yang lain.
pub fn semua_ata() -> Result<Vec<PengendaliAta>, Galat> {
    platform::semua_ata()
}

/// Satu pengendali di balik jembatan USB (enclosure, adapter, pembaca kartu)
/// beserta hasil bacaannya.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PengendaliUsb {
    /// Nama perangkat: `PhysicalDriveN` di Windows, `/dev/sdX` di Linux.
    pub perangkat: String,
    /// Jawaban SCSI INQUIRY jembatan (vendor, produk, revisi).
    pub inquiry: Bacaan<usb::IdentitasScsi>,
    /// Jembatan yang dikenali dari VID:PID beserta metodenya, atau alasan bila
    /// jembatan tak dikenal.
    pub jembatan: Bacaan<usb::Jembatan>,
    /// Metode yang benar-benar menghasilkan data: SAT, metode chip, atau
    /// `None` bila semua metode gagal.
    pub metode: Option<usb::Metode>,
    /// IDENTIFY DEVICE.
    pub identitas: Bacaan<ata::Identitas>,
    /// SMART READ DATA.
    pub kesehatan: Bacaan<ata::Kesehatan>,
    /// SMART READ THRESHOLDS.
    pub ambang: Bacaan<ata::Ambang>,
}

impl PengendaliUsb {
    /// Apakah pengendali ini boleh disebut sehat?
    ///
    /// Hanya bila SMART benar-benar terbaca dan tidak ada atribut yang gagal
    /// menurut ambang. Jembatan yang tidak dikenal tidak punya bacaan SMART,
    /// jadi selalu `false`: ia tidak pernah dilaporkan sehat.
    pub fn sehat(&self) -> bool {
        match (&self.kesehatan, &self.ambang) {
            (Bacaan::Ada(k), Bacaan::Ada(a)) => a.gagal(k).is_empty(),
            _ => false,
        }
    }
}

/// Semua pengendali di balik jembatan USB yang ada di PC ini.
///
/// Daftar kosong berarti PC tidak punya perangkat penyimpanan USB (bukan
/// galat). Galat hanya untuk kegagalan tingkat sistem. Setiap pengendali
/// dibaca dengan SAT lebih dulu, lalu metode chip yang terdokumentasi bila
/// jembatan dikenali; jembatan yang tidak dikenal menghasilkan bacaan tidak
/// tersedia dengan alasan.
pub fn semua_usb() -> Result<Vec<PengendaliUsb>, Galat> {
    platform::semua_usb()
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

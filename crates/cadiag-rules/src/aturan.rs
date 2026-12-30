//! Daftar aturan kesehatan tahap 1.
//!
//! Aturan dan ambang mengikuti 02-Arsitektur bagian 6. **Ambang di sini usulan
//! rancangan**, belum dikalibrasi dengan data lapangan. Setiap aturan punya ID
//! tetap, tingkat nilai, ambang, dan saran dalam Bahasa Indonesia dan Inggris.

use crate::penilaian::Nilai;
use crate::teks::Teks;

/// Ambang yang memicu sebuah aturan.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Ambang {
    /// Terpicu bila nilai lebih besar atau sama dengan batas.
    Minimal(f64),
    /// Terpicu bila nilai lebih besar dari batas.
    LebihDari(f64),
    /// Terpicu bila nilai bukan nol.
    SelainNol,
    /// Terpicu bila nilai boolean benar (dikirim sebagai 1.0).
    Ya,
}

impl Ambang {
    /// Benar bila nilai memenuhi ambang.
    pub fn terpicu(self, nilai: f64) -> bool {
        match self {
            Ambang::Minimal(batas) => nilai >= batas,
            Ambang::LebihDari(batas) => nilai > batas,
            Ambang::SelainNol | Ambang::Ya => nilai != 0.0,
        }
    }
}

/// Metrik yang dibaca sebuah aturan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Bacaan {
    /// `battery.wear_percent`.
    KeausanBaterai,
    /// `storage.disks[].critical_warning` pada disk NVMe.
    PeringatanKritisNvme,
    /// `storage.disks[].percentage_used` pada disk NVMe.
    TerpakaiNvme,
    /// `storage.disks[].reallocated_sectors` pada disk SATA.
    SektorDialokasikanUlang,
    /// `storage.disks[].pending_sectors` pada disk SATA.
    SektorMenunggu,
    /// `storage.disks[].uncorrectable_sectors` pada disk SATA.
    SektorTidakTerkoreksi,
    /// Kesalahan yang ditemukan uji RAM.
    KesalahanRam,
    /// Throttling termal yang tercatat saat uji stres.
    ThrottlingTermal,
}

/// Satu aturan kesehatan.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aturan {
    /// ID tetap aturan, misalnya `BAT-WEAR-20`.
    pub id: &'static str,
    /// Judul singkat dua bahasa.
    pub judul: Teks,
    /// Saran perbaikan dua bahasa.
    pub saran: Teks,
    /// Nilai yang diberikan bila aturan terpicu.
    pub nilai: Nilai,
    /// Ambang pemicu.
    pub ambang: Ambang,
    /// Metrik yang dinilai aturan ini.
    pub bacaan: Bacaan,
}

/// Semua aturan kesehatan tahap 1, urut dari ambang baterai ke uji.
pub static ATURAN: &[Aturan] = &[
    Aturan {
        id: "BAT-WEAR-20",
        judul: Teks::new("Keausan baterai ≥ 20%", "Battery wear ≥ 20%"),
        saran: Teks::new(
            "Keausan baterai sudah mencapai 20%; rencanakan penggantian dan hindari menyimpan baterai pada 100% terus-menerus.",
            "Battery wear has reached 20%; plan a replacement and avoid keeping the battery at 100% for long periods.",
        ),
        nilai: Nilai::B,
        ambang: Ambang::Minimal(20.0),
        bacaan: Bacaan::KeausanBaterai,
    },
    Aturan {
        id: "BAT-WEAR-40",
        judul: Teks::new("Keausan baterai ≥ 40%", "Battery wear ≥ 40%"),
        saran: Teks::new(
            "Baterai sudah aus berat; ganti baterai agar daya tahan tidak terus turun.",
            "The battery is heavily worn; replace it so runtime does not keep dropping.",
        ),
        nilai: Nilai::C,
        ambang: Ambang::Minimal(40.0),
        bacaan: Bacaan::KeausanBaterai,
    },
    Aturan {
        id: "NVME-CRIT-WARN",
        judul: Teks::new(
            "Peringatan kritis NVMe aktif",
            "NVMe critical warning is set",
        ),
        saran: Teks::new(
            "Segera cadangkan data dan periksa kesehatan disk; peringatan kritis NVMe menandakan risiko kehilangan data.",
            "Back up data now and check disk health; an NVMe critical warning signals a risk of data loss.",
        ),
        nilai: Nilai::D,
        ambang: Ambang::SelainNol,
        bacaan: Bacaan::PeringatanKritisNvme,
    },
    Aturan {
        id: "NVME-USED-80",
        judul: Teks::new(
            "Pemakaian endurance NVMe ≥ 80%",
            "NVMe endurance used ≥ 80%",
        ),
        saran: Teks::new(
            "Pemakaian endurance NVMe sudah 80%; siapkan cadangan dan rencanakan penggantian disk.",
            "NVMe endurance used is at 80%; prepare backups and plan a disk replacement.",
        ),
        nilai: Nilai::B,
        ambang: Ambang::Minimal(80.0),
        bacaan: Bacaan::TerpakaiNvme,
    },
    Aturan {
        id: "NVME-USED-100",
        judul: Teks::new(
            "Pemakaian endurance NVMe ≥ 100%",
            "NVMe endurance used ≥ 100%",
        ),
        saran: Teks::new(
            "Pemakaian endurance NVMe sudah habis menurut perkiraan pabrik; cadangkan data dan ganti disk.",
            "NVMe endurance used is at the manufacturer's estimate; back up data and replace the disk.",
        ),
        nilai: Nilai::C,
        ambang: Ambang::Minimal(100.0),
        bacaan: Bacaan::TerpakaiNvme,
    },
    Aturan {
        id: "SATA-REALLOC",
        judul: Teks::new("Sektor dialokasikan ulang > 0", "Reallocated sectors > 0"),
        saran: Teks::new(
            "Ada sektor yang dialokasikan ulang; cadangkan data dan pantau nilai SMART ini pada pemeriksaan berikutnya.",
            "Sectors have been reallocated; back up data and watch this SMART value on the next check.",
        ),
        nilai: Nilai::B,
        ambang: Ambang::LebihDari(0.0),
        bacaan: Bacaan::SektorDialokasikanUlang,
    },
    Aturan {
        id: "SATA-PENDING",
        judul: Teks::new("Sektor menunggu > 0", "Pending sectors > 0"),
        saran: Teks::new(
            "Ada sektor yang menunggu pemeriksaan; segera cadangkan data dan jalankan pemeriksaan permukaan disk.",
            "Sectors are waiting for re-examination; back up data now and run a surface scan.",
        ),
        nilai: Nilai::D,
        ambang: Ambang::LebihDari(0.0),
        bacaan: Bacaan::SektorMenunggu,
    },
    Aturan {
        id: "SATA-UNCORR",
        judul: Teks::new("Sektor tidak terkoreksi > 0", "Uncorrectable sectors > 0"),
        saran: Teks::new(
            "Ada sektor yang tidak bisa dikoreksi; risiko kehilangan data tinggi, segera cadangkan data dan ganti disk.",
            "Sectors cannot be corrected; the risk of data loss is high, back up data now and replace the disk.",
        ),
        nilai: Nilai::D,
        ambang: Ambang::LebihDari(0.0),
        bacaan: Bacaan::SektorTidakTerkoreksi,
    },
    Aturan {
        id: "RAM-TEST-ERR",
        judul: Teks::new("Uji RAM menemukan kesalahan", "RAM test found errors"),
        saran: Teks::new(
            "Pasang modul RAM satu per satu dan ulangi uji untuk menemukan modul yang rusak, lalu ganti modul itu.",
            "Test RAM modules one at a time to find the faulty module, then replace it.",
        ),
        nilai: Nilai::D,
        ambang: Ambang::Ya,
        bacaan: Bacaan::KesalahanRam,
    },
    Aturan {
        id: "THERM-THROTTLE",
        judul: Teks::new(
            "Throttling termal saat uji stres",
            "Thermal throttling during stress test",
        ),
        saran: Teks::new(
            "Bersihkan pendingin dan periksa pasta termal; throttling termal menandakan CPU menurunkan kecepatan karena panas.",
            "Clean the cooling system and check the thermal paste; thermal throttling means the CPU is slowing down from heat.",
        ),
        nilai: Nilai::B,
        ambang: Ambang::Ya,
        bacaan: Bacaan::ThrottlingTermal,
    },
];

/// Semua aturan kesehatan tahap 1.
pub fn semua_aturan() -> &'static [Aturan] {
    ATURAN
}

/// Aturan menurut ID, bila ada.
pub fn cari(id: &str) -> Option<&'static Aturan> {
    ATURAN.iter().find(|aturan| aturan.id == id)
}

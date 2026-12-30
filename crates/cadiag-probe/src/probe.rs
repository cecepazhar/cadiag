//! Trait `Probe`: satu probe mengisi satu bagian snapshot.
//!
//! Tahap 1 hanya menetapkan bentuk kontraknya. Backend pembaca nyata untuk
//! Windows dan Linux ditambahkan pada tugas bagian data (CD-007 ke atas).
//!
//! ```no_run
//! use cadiag_model::Reason;
//! use cadiag_probe::{Bagian, DataBagian, Konteks, Probe};
//!
//! struct ProbeKosong {
//!     alasan: Reason,
//! }
//!
//! impl Probe for ProbeKosong {
//!     fn bagian(&self) -> Bagian {
//!         Bagian::Cpu
//!     }
//!
//!     fn nama(&self) -> &'static str {
//!         "cpu-kosong"
//!     }
//!
//!     fn baca(&self, _konteks: &Konteks) -> Result<DataBagian, Reason> {
//!         Err(self.alasan.clone())
//!     }
//! }
//! ```

use std::fmt;

use cadiag_model::{
    Battery, Board, Cpu, Crash, Gpu, Os, Ports, Ram, Reason, Sensors, Software, Storage,
};

/// Keadaan lingkungan yang diketahui sebelum probe berjalan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Konteks {
    /// Benar bila proses berjalan dengan hak administrator.
    pub elevated: bool,
}

impl Konteks {
    /// Konteks untuk proses dengan hak administrator.
    pub fn admin() -> Self {
        Konteks { elevated: true }
    }

    /// Konteks untuk proses tanpa hak administrator.
    pub fn biasa() -> Self {
        Konteks { elevated: false }
    }
}

/// Bagian snapshot yang diisi satu probe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Bagian {
    /// CPU.
    Cpu,
    /// RAM.
    Ram,
    /// Board dan BIOS.
    Board,
    /// GPU dan monitor.
    Gpu,
    /// Disk dan SMART.
    Storage,
    /// Baterai.
    Battery,
    /// Port dan perangkat.
    Ports,
    /// Sensor.
    Sensors,
    /// Software, driver, dan update.
    Software,
    /// Sistem operasi.
    Os,
    /// Kejadian crash.
    Crash,
}

impl Bagian {
    /// Semua bagian, urut sama seperti medan [`Sections`](cadiag_model::Sections).
    pub const SEMUA: [Bagian; 11] = [
        Bagian::Cpu,
        Bagian::Ram,
        Bagian::Board,
        Bagian::Gpu,
        Bagian::Storage,
        Bagian::Battery,
        Bagian::Ports,
        Bagian::Sensors,
        Bagian::Software,
        Bagian::Os,
        Bagian::Crash,
    ];

    /// Kunci bagian seperti di JSON snapshot, misalnya `cpu`.
    pub fn kunci(self) -> &'static str {
        match self {
            Bagian::Cpu => "cpu",
            Bagian::Ram => "ram",
            Bagian::Board => "board",
            Bagian::Gpu => "gpu",
            Bagian::Storage => "storage",
            Bagian::Battery => "battery",
            Bagian::Ports => "ports",
            Bagian::Sensors => "sensors",
            Bagian::Software => "software",
            Bagian::Os => "os",
            Bagian::Crash => "crash",
        }
    }
}

impl fmt::Display for Bagian {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.kunci())
    }
}

/// Data yang dihasilkan satu probe: selalu cocok dengan bagiannya.
#[derive(Debug, Clone, PartialEq)]
pub enum DataBagian {
    /// Isi bagian CPU.
    Cpu(Cpu),
    /// Isi bagian RAM.
    Ram(Ram),
    /// Isi bagian board dan BIOS.
    Board(Board),
    /// Isi bagian GPU dan monitor.
    Gpu(Gpu),
    /// Isi bagian penyimpanan.
    Storage(Storage),
    /// Isi bagian baterai.
    Battery(Battery),
    /// Isi bagian port dan perangkat.
    Ports(Ports),
    /// Isi bagian sensor.
    Sensors(Sensors),
    /// Isi bagian software.
    Software(Software),
    /// Isi bagian sistem operasi.
    Os(Os),
    /// Isi bagian crash.
    Crash(Crash),
}

impl DataBagian {
    /// Bagian tempat data ini milik.
    pub fn bagian(&self) -> Bagian {
        match self {
            DataBagian::Cpu(_) => Bagian::Cpu,
            DataBagian::Ram(_) => Bagian::Ram,
            DataBagian::Board(_) => Bagian::Board,
            DataBagian::Gpu(_) => Bagian::Gpu,
            DataBagian::Storage(_) => Bagian::Storage,
            DataBagian::Battery(_) => Bagian::Battery,
            DataBagian::Ports(_) => Bagian::Ports,
            DataBagian::Sensors(_) => Bagian::Sensors,
            DataBagian::Software(_) => Bagian::Software,
            DataBagian::Os(_) => Bagian::Os,
            DataBagian::Crash(_) => Bagian::Crash,
        }
    }
}

/// Satu bagian snapshot dibaca oleh satu probe.
///
/// Engine menjalankan setiap probe di thread sendiri, serentak, dengan batas
/// waktu per bagian (lihat [`BATAS_BAKU`](crate::BATAS_BAKU)). Panic dan
/// batas waktu menjadi bagian `unavailable` dengan alasan; probe lain tidak
/// ikut gagal.
///
/// `Probe` wajib `Send + Sync` karena dijalankan di thread terpisah dan boleh
/// dipanggil berulang.
pub trait Probe: Send + Sync {
    /// Bagian snapshot yang diisi probe ini.
    fn bagian(&self) -> Bagian;

    /// Nama pendek probe untuk laporan, misalnya `smbios` atau `baterai`.
    fn nama(&self) -> &'static str;

    /// Benar bila probe hanya boleh berjalan dengan hak administrator.
    ///
    /// Probe yang butuh hak administrator tidak dijalankan sama sekali bila
    /// proses tanpa hak itu; bagiannya menjadi `unavailable` dengan alasan.
    fn butuh_admin(&self) -> bool {
        false
    }

    /// Membaca bagian. `Err` menjadi bagian `unavailable` dengan alasan itu.
    ///
    /// Data yang dikembalikan harus cocok dengan [`Probe::bagian`]; bila tidak,
    /// engine menolaknya sebagai kegagalan.
    fn baca(&self, konteks: &Konteks) -> Result<DataBagian, Reason>;
}

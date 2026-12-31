//! Trait `Probe` serta backend Windows dan Linux.
//!
//! Tahap 1: kontrak [`Probe`], daftar [`Bagian`] dan [`DataBagian`], penjalan
//! serentak [`jalankan_semua`] dengan batas waktu per bagian dan isolasi
//! panic, serta deteksi hak administrator [`adalah_admin`]. Backend pembaca
//! nyata ditambahkan di tugas bagian data (CD-007 ke atas).
//!
//! Tahap 2 (CD-007): parser SMBIOS sendiri ([`smbios`]) dan pembaca CPUID
//! ([`cpuid`]); probe CPU ([`cpu`]), RAM ([`ram`]), board/BIOS ([`papan`]), dan
//! sistem operasi ([`sistem`]); sumber data Windows ([`plat_windows`]) dan
//! Linux ([`plat_linux`]).
//!
//! Tahap 2 (CD-008): parser EDID ([`edid`], blok dasar dan ekstensi CEA-861)
//! dan probe GPU/monitor ([`gpu`]).
//!
//! Tahap 2 (CD-009): bagian baterai dan daya ([`baterai`], `IOCTL_BATTERY_*`
//! dan `/sys/class/power_supply`).
//!
//! Tahap 2 (CD-010): bagian port dan perangkat ([`ports`], `GetIfTable2`,
//! enumerasi SetupAPI, `IOCTL_USB_GET_NODE_CONNECTION_INFORMATION_EX`, dan
//! sysfs `/sys/class/net`, `/sys/bus/usb`, `/sys/bus/pci`).
//!
//! Tahap 2 (CD-014): bagian software ([`software`], registry `Uninstall`
//! 64/32-bit dan HKCU, dpkg, RPM lewat [`rpmdb`], driver `Control\Class` atau
//! modul kernel, dan penanda restart update).
//!
//! Tahap 2 (CD-015): bagian sensor lewat crate `cadiag-sensors` (hwmon dan
//! `thermal_throttle` Linux).
//!
//! Tahap 2 (CD-016): sensor Windows tanpa driver di crate `cadiag-sensors`
//! (zona termal ACPI lewat PDH, suhu GPU NVIDIA lewat NVML).
//!
//! Aturan yang dijaga crate ini:
//!
//! - Batas waktu baku tiap bagian [`BATAS_BAKU`] = 5 detik.
//! - Satu probe gagal, macet, atau panic tidak menggagalkan probe lain; bagian
//!   itu menjadi `unavailable` dengan alasan.
//! - Probe yang butuh hak administrator tidak dijalankan tanpa hak itu; alasannya
//!   menyebut hak administrator.
//! - Semua jalur baca saja: tidak ada tulis ke disk, MSR, SMBus, atau firmware.

#![deny(unsafe_code)]

pub mod baterai;
pub mod cpu;
pub mod cpuid;
pub mod edid;
pub mod gpu;
mod hak;
#[cfg(unix)]
mod hak_unix;
#[cfg(windows)]
#[allow(unsafe_code)]
mod hak_windows;
mod jalankan;
mod nilai;
pub mod papan;
#[cfg(not(any(windows, target_os = "linux")))]
mod plat_lain;
#[cfg(not(any(windows, target_os = "linux")))]
use plat_lain as plat;
#[cfg(target_os = "linux")]
mod plat_linux;
#[cfg(target_os = "linux")]
use plat_linux as plat;
#[cfg(windows)]
#[allow(unsafe_code)]
mod plat_windows;
#[cfg(windows)]
use plat_windows as plat;
pub mod ports;
mod probe;
mod probes;
pub mod ram;
pub mod rpmdb;
pub mod sistem;
pub mod smbios;
pub mod software;
pub mod storage;
mod tabel;

pub use hak::adalah_admin;
pub use jalankan::{BATAS_BAKU, Gagal, HasilProbe, SebabGagal, jalankan_semua};
pub use probe::{Bagian, DataBagian, Konteks, Probe};
pub use probes::{
    ProbeBaterai, ProbeCpu, ProbeGpu, ProbeOs, ProbePapan, ProbePorts, ProbeRam, ProbeSensors,
    ProbeSoftware, ProbeStorage, probe_tahap2,
};

/// Tabel SMBIOS mentah dari platform, hanya baca.
///
/// Dipakai pemanggil yang perlu menghitung identitas mesin (03 bagian 1);
/// parser dan probe tetap memakai [`smbios`].
pub fn tabel_smbios_mentah() -> Result<Vec<u8>, cadiag_model::Reason> {
    crate::plat::tabel_smbios()
}

//! Sensor suhu, kipas, tegangan, dan throttling (FR-08).
//!
//! Tahap 2 (CD-015): pembacaan hwmon Linux (`/sys/class/hwmon/hwmon*`) dan
//! `thermal_throttle` (`/sys/devices/system/cpu/cpu*/thermal_throttle`).
//!
//! Tahap 2 (CD-016): sensor Windows tanpa driver di [`windows`]: zona termal
//! ACPI lewat performance counter PDH (berlabel ACPI, bukan suhu CPU), suhu GPU
//! NVIDIA lewat NVML resmi, dan alasan untuk kipas, tegangan, throttling, serta
//! API AMD/Intel yang belum didukung.
//!
//! Tahap 2 (CD-017): PawnIO **opsional** di [`pawnio`] (Windows): deteksi
//! pemasangan tanpa memasang driver, [`SITUS_PAWNIO`] dan
//! [`buka_situs_resmi`] untuk situs resminya, serta baca MSR saja (suhu paket
//! CPU dan throttling) lewat modul resmi bertanda tangan `IntelMSR`. Tanpa
//! PawnIO semua fitur lain tetap berjalan.
//!
//! Aturan yang dijaga modul ini:
//!
//! - Semua bacaan hanya membaca berkas sysfs atau API OS; tidak ada jalur tulis
//!   dan tidak ada program luar yang dijalankan.
//! - Nilai mustahil dibuang: bacaannya tetap tercatat, nilainya [`Value::Absent`]
//!   dengan alasan yang menyebut berkas, angka, dan rentang yang dipakai.
//! - Nama chip hwmon umum diberi label yang bisa dibaca manusia; chip lain
//!   memakai nama yang dilaporkan kernel apa adanya.
//! - Tidak ada nilai karangan: chip tanpa berkas `temp*_input` tidak
//!   menghasilkan bacaan suhu; sensor yang tidak tersedia membawa alasan.
//!
//! ```no_run
//! use cadiag_sensors::baca;
//!
//! let sensors = baca()?; // Linux: hwmon; Windows: ACPI (PDH) dan NVML
//! # Ok::<(), cadiag_model::Reason>(())
//! ```

#![cfg_attr(not(windows), deny(unsafe_code))]

mod hwmon;
#[cfg(windows)]
#[allow(unsafe_code)]
mod pawnio;
mod throttle;
#[cfg(windows)]
#[allow(unsafe_code)]
mod windows;

use std::path::Path;

use cadiag_model::{Reason, Sensors, Source, Value};

pub use hwmon::{KIPAS_MAKS_RPM, SUHU_MAKS_C, SUHU_MIN_C, TEGANGAN_MAKS_V, nama_chip};
#[cfg(windows)]
pub use pawnio::{SITUS_PAWNIO, buka_situs_resmi};
#[cfg(windows)]
pub use windows::JEDA_SAMPEL_MS;

/// Akar sysfs Linux.
pub const AKAR_SYSFS: &str = "/sys";

/// Alasan tidak tersedia dengan teks yang disusun modul ini.
pub(crate) fn alasan(teks: impl Into<String>) -> Reason {
    Reason::dari_teks(teks)
}

/// Sumber nilai dengan teks yang disusun modul ini.
pub(crate) fn sumber(teks: impl Into<String>) -> Source {
    Source::dari_teks(teks)
}

/// Sensor platform ini.
///
/// Di Linux membaca `/sys/class/hwmon` dan `thermal_throttle`; di Windows
/// membaca zona termal ACPI lewat PDH dan suhu GPU NVIDIA lewat NVML; di
/// platform lain belum ada pembaca, jadi hasilnya [`Err`] dengan alasan yang
/// jelas.
#[cfg(target_os = "linux")]
pub fn baca() -> Result<Sensors, Reason> {
    sysfs(Path::new(AKAR_SYSFS))
}

/// Sensor platform ini.
///
/// Di Windows tanpa driver: zona termal ACPI lewat performance counter PDH,
/// suhu GPU NVIDIA lewat NVML resmi, dan PawnIO opsional (bila dipasang
/// pengguna) untuk suhu paket CPU serta throttling lewat MSR. Kipas, tegangan,
/// dan medan yang tidak terbaca `tidak tersedia` dengan alasan yang menyebut
/// PawnIO opsional dan situs resminya.
#[cfg(windows)]
pub fn baca() -> Result<Sensors, Reason> {
    windows::baca()
}

/// Sensor platform ini.
///
/// Platform ini belum punya pembaca sensor tanpa driver, jadi hasilnya [`Err`]
/// dengan alasan yang jelas.
#[cfg(not(any(target_os = "linux", windows)))]
pub fn baca() -> Result<Sensors, Reason> {
    Err(alasan(
        "sensor hwmon membaca sysfs /sys/class/hwmon yang hanya ada di Linux; platform ini belum punya pembaca sensor tanpa driver",
    ))
}

/// Sensor dari satu pohon sysfs.
///
/// Dipakai [`baca`] dengan `/sys`, dan oleh uji dengan pohon sysfs tiruan.
/// Folder `class/hwmon` yang tidak terbaca atau tanpa satu pun chip hwmon
/// menjadi galat; chip tanpa berkas sensor tertentu menghasilkan medan
/// `tidak tersedia` dengan alasan, bukan galat.
pub fn sysfs(akar: &Path) -> Result<Sensors, Reason> {
    let hwmon = hwmon::baca(akar)?;
    Ok(Sensors {
        temperatures: daftar(
            hwmon.temperatures,
            "tidak ada sensor suhu (berkas temp*_input) di chip hwmon yang terbaca",
            "sysfs hwmon temp*_input",
        ),
        fans: daftar(
            hwmon.fans,
            "tidak ada sensor kipas (berkas fan*_input) di chip hwmon yang terbaca",
            "sysfs hwmon fan*_input",
        ),
        voltages: daftar(
            hwmon.voltages,
            "tidak ada sensor tegangan (berkas in*_input) di chip hwmon yang terbaca",
            "sysfs hwmon in*_input",
        ),
        throttling: throttle::baca(akar),
    })
}

/// Daftar bacaan yang terbaca, atau `tidak tersedia` dengan alasan bila kosong.
fn daftar<T>(isi: Vec<T>, alasan_kosong: &str, asal: &str) -> Value<Vec<T>> {
    if isi.is_empty() {
        Value::absent(alasan(alasan_kosong))
    } else {
        Value::reported(isi, sumber(asal))
    }
}

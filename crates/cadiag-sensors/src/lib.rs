//! Sensor suhu, kipas, tegangan, dan throttling (FR-08).
//!
//! Tahap 2 (CD-015): pembacaan hwmon Linux (`/sys/class/hwmon/hwmon*`) dan
//! `thermal_throttle` (`/sys/devices/system/cpu/cpu*/thermal_throttle`).
//! Sensor Windows tanpa driver ada di CD-016 dan PawnIO opsional di CD-017.
//!
//! Aturan yang dijaga modul ini:
//!
//! - Semua bacaan hanya membaca berkas sysfs; tidak ada jalur tulis dan tidak
//!   ada program luar yang dijalankan.
//! - Nilai mustahil dibuang: bacaannya tetap tercatat, nilainya [`Value::Absent`]
//!   dengan alasan yang menyebut berkas, angka, dan rentang yang dipakai.
//! - Nama chip hwmon umum diberi label yang bisa dibaca manusia; chip lain
//!   memakai nama yang dilaporkan kernel apa adanya.
//! - Tidak ada nilai karangan: chip tanpa berkas `temp*_input` tidak
//!   menghasilkan bacaan suhu.
//!
//! ```no_run
//! use cadiag_sensors::baca;
//!
//! let sensors = baca()?; // di Linux: hwmon sungguhan; di platform lain: Err beralasan
//! # Ok::<(), cadiag_model::Reason>(())
//! ```

#![deny(unsafe_code)]

mod hwmon;
mod throttle;

use std::path::Path;

use cadiag_model::{Reason, Sensors, Source, Value};

pub use hwmon::{KIPAS_MAKS_RPM, SUHU_MAKS_C, SUHU_MIN_C, TEGANGAN_MAKS_V, nama_chip};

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
/// Di Linux membaca `/sys/class/hwmon` dan `thermal_throttle`; di platform lain
/// belum ada pembaca, jadi hasilnya [`Err`] dengan alasan yang jelas.
#[cfg(target_os = "linux")]
pub fn baca() -> Result<Sensors, Reason> {
    sysfs(Path::new(AKAR_SYSFS))
}

/// Sensor platform ini.
///
/// Di Linux membaca `/sys/class/hwmon` dan `thermal_throttle`; di platform lain
/// belum ada pembaca, jadi hasilnya [`Err`] dengan alasan yang jelas.
#[cfg(not(target_os = "linux"))]
pub fn baca() -> Result<Sensors, Reason> {
    Err(alasan(
        "sensor hwmon membaca sysfs /sys/class/hwmon yang hanya ada di Linux; sensor platform ini tanpa driver belum punya pembaca (CD-016)",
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

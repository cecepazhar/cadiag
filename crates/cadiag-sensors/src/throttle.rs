//! Throttling termal dari `/sys/devices/system/cpu/cpu*/thermal_throttle`.
//!
//! Kernel `x86` mencatat penghitung per kejadian di
//! `cpuN/thermal_throttle/core_throttle_count` dan `package_throttle_count`.
//! Throttling dianggap pernah terjadi bila salah satu penghitung lebih dari
//! nol. Folder `thermal_throttle` yang tidak ada berarti kernel atau CPU ini
//! tidak melaporkannya, jadi nilainya `tidak tersedia` dengan alasan.

use std::fs;
use std::path::{Path, PathBuf};

use cadiag_model::Value;

use crate::{alasan, sumber};

/// Berkas penghitung throttling yang dibaca.
const BERKAS: [&str; 2] = ["core_throttle_count", "package_throttle_count"];

/// Sumber nilai throttling.
const SUMBER: &str = "sysfs thermal_throttle core_throttle_count / package_throttle_count";

/// Throttling termal dari satu pohon sysfs.
pub(crate) fn baca(akar: &Path) -> Value<bool> {
    let folder = akar.join("devices").join("system").join("cpu");
    let Ok(entri) = fs::read_dir(&folder) else {
        return Value::absent(alasan(
            "sysfs /sys/devices/system/cpu tidak terbaca; throttling tidak bisa dinilai",
        ));
    };
    let mut cpu: Vec<PathBuf> = entri
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            p.is_dir()
                && p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(adalah_cpu)
        })
        .collect();
    cpu.sort();

    let mut ada_folder = false;
    let mut angka_terbaca = 0_u32;
    let mut throttling = false;
    for dir in cpu {
        let tt = dir.join("thermal_throttle");
        if !tt.is_dir() {
            continue;
        }
        ada_folder = true;
        for nama in BERKAS {
            let Ok(teks) = fs::read_to_string(tt.join(nama)) else {
                continue;
            };
            if let Ok(hitung) = teks.trim().parse::<u64>() {
                angka_terbaca += 1;
                if hitung > 0 {
                    throttling = true;
                }
            }
        }
    }

    if angka_terbaca == 0 {
        let pesan = if ada_folder {
            "berkas thermal_throttle ada tetapi penghitungnya tidak terbaca"
        } else {
            "berkas thermal_throttle tidak ada di sysfs /sys/devices/system/cpu (kernel atau CPU ini tidak melaporkan penghitung throttling)"
        };
        return Value::absent(alasan(pesan));
    }
    Value::reported(throttling, sumber(SUMBER))
}

/// Benar bila nama folder berbentuk `cpuN` dengan N berupa angka.
fn adalah_cpu(nama: &str) -> bool {
    nama.strip_prefix("cpu")
        .is_some_and(|sisa| !sisa.is_empty() && sisa.bytes().all(|b| b.is_ascii_digit()))
}

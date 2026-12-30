//! Bagian GPU dan monitor (FR-04): adaptor grafis dan monitor beserta EDID.
//!
//! Adaptor dan EDID mentah berasal dari platform: DXGI + registry kelas
//! Display dan SetupAPI (Windows), sysfs DRM (Linux). Semua nilai monitor
//! diurai sendiri dari EDID dan bermutu `dilaporkan`: itu klaim pabrik, bukan
//! hasil ukur.
//!
//! Bagian gagal (`Err`) hanya bila adaptor maupun monitor sama-sama tidak
//! terbaca. Bila hanya satu yang gagal, medan itu `Absent` dengan alasan dan
//! medan lain tetap terisi.

use cadiag_model::{Gpu, Monitor, Reason, Value};

use crate::edid::{self, Edid};
use crate::nilai::{alasan, sumber};
use crate::plat;

/// EDID satu monitor mentah dari platform.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MentahEdid {
    /// EDID terbaca dari platform.
    Ada(Vec<u8>),
    /// Platform mengenali monitor ini tetapi EDID-nya tidak terbaca.
    Gagal(String),
}

/// Sumber daftar adaptor menurut platform.
fn sumber_adaptor() -> &'static str {
    if cfg!(windows) {
        "DXGI IDXGIAdapter1 + registry kelas Display (SetupAPI)"
    } else if cfg!(target_os = "linux") {
        "sysfs DRM /sys/class/drm/card*"
    } else {
        "platform belum didukung"
    }
}

/// Sumber daftar monitor menurut platform.
fn sumber_monitor() -> &'static str {
    if cfg!(windows) {
        "SetupAPI kelas Monitor + EDID registry Enum\\DISPLAY\\*\\*\\Device Parameters"
    } else if cfg!(target_os = "linux") {
        "sysfs DRM /sys/class/drm/*/edid"
    } else {
        "platform belum didukung"
    }
}

/// Membaca bagian GPU dan monitor.
pub fn baca_gpu() -> Result<Gpu, Reason> {
    let adaptor = plat::adaptor_gpu();
    let monitor = plat::monitor_edid();

    let adapters = match &adaptor {
        Ok(daftar) if !daftar.is_empty() => {
            Value::reported(daftar.clone(), sumber(sumber_adaptor()))
        }
        Ok(_) => Value::absent(alasan("platform tidak melaporkan adaptor grafis")),
        Err(e) => Value::absent(e.clone()),
    };
    let monitors = match &monitor {
        Ok(daftar) if !daftar.is_empty() => Value::reported(
            daftar.iter().map(monitor_dari).collect::<Vec<_>>(),
            sumber(sumber_monitor()),
        ),
        Ok(_) => Value::absent(alasan("tidak ada monitor yang terdeteksi")),
        Err(e) => Value::absent(e.clone()),
    };

    if matches!(adapters, Value::Absent { .. }) && matches!(monitors, Value::Absent { .. }) {
        return Err(match adaptor {
            Err(e) => e,
            Ok(_) => match monitor {
                Err(e) => e,
                Ok(_) => alasan("GPU dan monitor tidak terbaca"),
            },
        });
    }
    Ok(Gpu { adapters, monitors })
}

/// Satu monitor menurut isi EDID-nya.
fn monitor_dari(mentah: &MentahEdid) -> Monitor {
    match mentah {
        MentahEdid::Gagal(sebab) => {
            monitor_kosong(alasan(format!("EDID monitor tidak tersedia: {sebab}")))
        }
        MentahEdid::Ada(bit) => match edid::urai(bit) {
            Err(e) => monitor_kosong(alasan(format!("EDID monitor rusak: {e}"))),
            Ok(edid) => dari_edid(&edid),
        },
    }
}

/// Monitor dengan semua medan tidak tersedia karena satu alasan.
fn monitor_kosong(reason: Reason) -> Monitor {
    Monitor {
        name: Value::absent(reason.clone()),
        resolution_x: Value::absent(reason.clone()),
        resolution_y: Value::absent(reason.clone()),
        diagonal_mm: Value::absent(reason.clone()),
        gamut_claim: Value::absent(reason),
    }
}

/// Monitor dari EDID yang sudah terurai; medan kosong menjadi tidak tersedia.
fn dari_edid(edid: &Edid) -> Monitor {
    let name = match &edid.nama {
        Some(n) => Value::reported(n.clone(), sumber("EDID deskriptor 0xFC")),
        None => Value::absent(alasan("EDID tidak memuat deskriptor nama (0xFC)")),
    };
    let (resolution_x, resolution_y) = match edid.resolusi() {
        Some((t, asal)) => (
            Value::reported(t.lebar, sumber(format!("{asal} (lebar aktif)"))),
            Value::reported(t.tinggi, sumber(format!("{asal} (tinggi aktif)"))),
        ),
        None => {
            let reason = alasan("EDID tidak memuat timing terperinci (DTD)");
            (Value::absent(reason.clone()), Value::absent(reason))
        }
    };
    let diagonal_mm = match edid.diagonal_mm() {
        Some(mm) => Value::reported(mm, sumber("EDID ukuran tampak bita 21-22 (cm)")),
        None => Value::absent(alasan(
            "EDID tidak melaporkan ukuran bidang tampak (bita 21-22 bernilai 0)",
        )),
    };
    let gamut_claim = match edid.klaim_gamut() {
        Some(g) => Value::reported(
            g,
            sumber("EDID kromatisitas bita 25-34 dan Colorimetry CTA-861"),
        ),
        None => Value::absent(alasan(
            "EDID tidak memuat koordinat kromatisitas maupun klaim warna CTA-861",
        )),
    };
    Monitor {
        name,
        resolution_x,
        resolution_y,
        diagonal_mm,
        gamut_claim,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edid_rusak_menjadi_monitor_tanpa_medan_bukan_panic() {
        let rusak = MentahEdid::Ada(vec![0u8; 128]);
        let m = monitor_dari(&rusak);
        assert!(m.name.value().is_none());
        assert!(m.resolution_x.value().is_none());
        assert!(m.gamut_claim.value().is_none());
        let alasan_nama = match &m.name {
            Value::Absent { reason } => reason.as_str().to_string(),
            Value::Present { .. } => String::new(),
        };
        assert!(alasan_nama.contains("EDID monitor rusak"), "{alasan_nama}");
    }

    #[test]
    fn edid_tidak_tersedia_menjadi_monitor_tanpa_medan() {
        let m = monitor_dari(&MentahEdid::Gagal("uji".to_string()));
        assert!(m.diagonal_mm.value().is_none());
        let alasan_m = match &m.diagonal_mm {
            Value::Absent { reason } => reason.as_str().to_string(),
            Value::Present { .. } => String::new(),
        };
        assert!(
            alasan_m.contains("EDID monitor tidak tersedia"),
            "{alasan_m}"
        );
    }

    #[cfg(windows)]
    #[test]
    fn gpu_dan_monitor_terbaca_di_windows() {
        let gpu = baca_gpu().unwrap_or_else(|e| panic!("GPU harus terbaca: {e}"));
        let adapters = gpu.adapters.value().cloned().unwrap_or_default();
        assert!(
            !adapters.is_empty(),
            "harus ada minimal satu adaptor grafis"
        );
        assert!(
            adapters
                .iter()
                .any(|a| a.name.value().is_some_and(|n| !n.trim().is_empty())),
            "satu adaptor harus punya nama"
        );
        let monitors = gpu.monitors.value().cloned().unwrap_or_default();
        assert!(!monitors.is_empty(), "harus ada minimal satu monitor");
        assert!(
            monitors
                .iter()
                .any(|m| m.resolution_x.value().is_some_and(|x| *x >= 640)),
            "satu monitor harus punya resolusi dari EDID"
        );
    }
}

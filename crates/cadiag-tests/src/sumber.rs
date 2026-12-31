//! Sumber sensor sistem untuk tes stres CPU.
//!
//! - Suhu: dari crate `cadiag-sensors`. Hanya bacaan berlabel `CPU ...` yang
//!   dipakai; suhu ACPI berlabel "bukan pengganti suhu CPU" tidak pernah
//!   dianggap suhu CPU. Bacaan paket (`Package id`, `suhu paket`, `Tctl`,
//!   `Tdie`, `Tccd`) diutamakan.
//! - Throttling: dari bagian `sensors` crate `cadiag-sensors` (Linux
//!   `thermal_throttle`, Windows lewat PawnIO opsional bila pengguna
//!   memasangnya).
//! - Frekuensi: Windows lewat `CallNtPowerInformation(ProcessorInformation)`
//!   (hanya membaca), Linux lewat `/proc/cpuinfo` baris `cpu MHz`.
//! - Batas suhu CPU (TjMax) belum diekspos `cadiag-sensors`; nilainya
//!   `tidak tersedia` dengan alasan sehingga batas henti memakai 95 °C.
//!
//! Semua jalur hanya membaca; tidak ada penulisan MSR, register, atau disk.

use cadiag_model::{Reason, Value};
use cadiag_model::{Sensors, TemperatureReading};

use crate::stres::{NilaiSensor, SumberStres};

/// Sumber sensor sistem yang sebenarnya.
#[derive(Debug, Clone, Copy, Default)]
pub struct SumberSistem;

impl SumberSistem {
    /// Sumber sensor sistem baru.
    pub fn baru() -> Self {
        Self
    }
}

impl SumberStres for SumberSistem {
    fn batas_cpu_c(&mut self) -> Value<f64> {
        Value::absent(Reason::dari_teks(
            "batas suhu CPU (TjMax) tidak tersedia: cadiag-sensors tidak mengekspos batas; batas henti memakai 95 °C",
        ))
    }

    fn sampel(&mut self) -> NilaiSensor {
        let frekuensi_mhz = frekuensi_sistem();
        match cadiag_sensors::baca() {
            Ok(sensors) => {
                let suhu_c = pilih_suhu_cpu(&sensors);
                let throttling = sensors.throttling.clone();
                NilaiSensor {
                    suhu_c,
                    frekuensi_mhz,
                    throttling,
                }
            }
            Err(sebab) => {
                let alasan = format!("sensor platform gagal: {sebab}");
                NilaiSensor {
                    suhu_c: Value::absent(Reason::dari_teks(alasan.clone())),
                    frekuensi_mhz,
                    throttling: Value::absent(Reason::dari_teks(alasan)),
                }
            }
        }
    }
}

/// Memilih suhu CPU dari bagian `sensors`.
///
/// Hanya label berawalan `CPU ` yang dianggap suhu CPU; suhu ACPI, GPU, dan
/// disk diabaikan. Label paket diutamakan; bila tidak ada, bacaan CPU pertama
/// yang tersedia dipakai. Tanpa bacaan CPU, hasilnya `tidak tersedia` dengan
/// alasan.
pub fn pilih_suhu_cpu(sensors: &Sensors) -> Value<f64> {
    let daftar = match &sensors.temperatures {
        Value::Present { value, .. } => value,
        Value::Absent { reason } => {
            return Value::absent(Reason::dari_teks(format!(
                "sensor suhu platform tidak tersedia: {reason}"
            )));
        }
    };
    let mut cadangan: Option<Value<f64>> = None;
    let mut alasan_cpu: Option<String> = None;
    for bacaan in daftar {
        let Some(label) = bacaan.label.value() else {
            continue;
        };
        if !label.starts_with("CPU ") {
            continue;
        }
        if diutamakan(bacaan, label) && bacaan.celsius.is_available() {
            return bacaan.celsius.clone();
        }
        if bacaan.celsius.is_available() {
            if cadangan.is_none() {
                cadangan = Some(bacaan.celsius.clone());
            }
        } else if alasan_cpu.is_none() {
            let sebab = bacaan.celsius.reason().map_or_else(
                || "nilai tidak tersedia".to_string(),
                |r| r.as_str().to_string(),
            );
            alasan_cpu = Some(format!("{label}: {sebab}"));
        }
    }
    if let Some(nilai) = cadangan {
        return nilai;
    }
    if let Some(alasan) = alasan_cpu {
        return Value::absent(Reason::dari_teks(alasan));
    }
    Value::absent(Reason::dari_teks(
        "tidak ada sensor suhu CPU berlabel CPU; suhu ACPI bukan pengganti suhu CPU",
    ))
}

fn diutamakan(bacaan: &TemperatureReading, label: &str) -> bool {
    if !bacaan.celsius.is_available() {
        return false;
    }
    label.contains("Package id")
        || label.contains("suhu paket")
        || label.contains("Tctl")
        || label.contains("Tdie")
        || label.contains("Tccd")
}

/// Frekuensi CPU pada platform ini, atau alasan tidak tersedia.
fn frekuensi_sistem() -> Value<f64> {
    #[cfg(windows)]
    {
        crate::frekuensi_windows::baca()
    }
    #[cfg(target_os = "linux")]
    {
        crate::frekuensi_linux::baca()
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        Value::absent(Reason::dari_teks(
            "frekuensi CPU langsung belum punya pembaca di platform ini",
        ))
    }
}

/// Membantu uji: mendaftar label bacaan untuk pemeriksaan.
#[cfg(test)]
mod tests {
    use super::*;
    use cadiag_model::{Reason, Source, TemperatureReading};

    fn sumber() -> Source {
        Source::dari_teks("uji")
    }

    fn bacaan(label: &str, celsius: Value<f64>) -> TemperatureReading {
        TemperatureReading {
            label: Value::reported(label.to_string(), sumber()),
            celsius,
        }
    }

    fn sensors(daftar: Vec<TemperatureReading>) -> Sensors {
        Sensors {
            temperatures: Value::reported(daftar, sumber()),
            fans: Value::absent(Reason::dari_teks("tidak ada")),
            voltages: Value::absent(Reason::dari_teks("tidak ada")),
            throttling: Value::absent(Reason::dari_teks("tidak ada")),
        }
    }

    #[test]
    fn memilih_paket_cpu_dan_mengabaikan_acpi() {
        let s = sensors(vec![
            bacaan(
                "Zona termal ACPI (\\_TZ.THM0; bukan pengganti suhu CPU)",
                Value::reported(60.0, sumber()),
            ),
            bacaan(
                "CPU Intel (coretemp): Core 0",
                Value::reported(55.0, sumber()),
            ),
            bacaan(
                "CPU Intel (coretemp): Package id 0",
                Value::reported(62.5, sumber()),
            ),
        ]);
        assert_eq!(pilih_suhu_cpu(&s).value().copied(), Some(62.5));
    }

    #[test]
    fn hanya_acpi_menjadi_tidak_tersedia() {
        let s = sensors(vec![bacaan(
            "Zona termal ACPI (\\_TZ.THM0; bukan pengganti suhu CPU)",
            Value::reported(60.0, sumber()),
        )]);
        let hasil = pilih_suhu_cpu(&s);
        let alasan = hasil
            .reason()
            .map(|r| r.as_str().to_string())
            .unwrap_or_default();
        assert!(alasan.contains("ACPI"), "{alasan}");
        assert!(hasil.value().is_none());
    }

    #[test]
    fn bacaan_cpu_tanpa_nilai_membawa_alasan() {
        let s = sensors(vec![bacaan(
            "CPU (PawnIO MSR): suhu paket",
            Value::absent(Reason::dari_teks("PawnIO tidak terpasang")),
        )]);
        let hasil = pilih_suhu_cpu(&s);
        let alasan = hasil
            .reason()
            .map(|r| r.as_str().to_string())
            .unwrap_or_default();
        assert!(alasan.contains("PawnIO tidak terpasang"), "{alasan}");
    }

    #[test]
    fn satu_sampel_sistem_membawa_nilai_atau_alasan() {
        let mut sumber_sistem = SumberSistem::baru();
        let batas = sumber_sistem.batas_cpu_c();
        assert!(batas.reason().is_some());
        assert!(!batas.reason().map_or("", |r| r.as_str()).is_empty());

        let sampel = sumber_sistem.sampel();
        for alasan in [
            sampel.suhu_c.reason().map(|r| r.as_str().to_string()),
            sampel
                .frekuensi_mhz
                .reason()
                .map(|r| r.as_str().to_string()),
            sampel.throttling.reason().map(|r| r.as_str().to_string()),
        ]
        .into_iter()
        .flatten()
        {
            assert!(!alasan.is_empty());
        }
    }
}

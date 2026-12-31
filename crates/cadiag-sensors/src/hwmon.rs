//! Pembacaan `/sys/class/hwmon`: suhu, kipas, dan tegangan.
//!
//! Tata letak sysfs hwmon yang dibaca (antarmuka baku `Documentation/hwmon/
//! sysfs-interface`):
//!
//! - `hwmon*/name`: nama chip, misalnya `coretemp` atau `nct6775`;
//! - `tempN_input` (miliderajat Celsius) dengan `tempN_label` bila ada;
//! - `fanN_input` (RPM) dengan `fanN_label` bila ada;
//! - `inN_input` (milivolt) dengan `inN_label` bila ada.
//!
//! Nilai di luar rentang wajar dibuang dengan alasan; berkas yang rusak atau
//! hilang juga menjadi alasan, bukan nol.

use std::fs;
use std::path::{Path, PathBuf};

use cadiag_model::{FanReading, Reason, TemperatureReading, Value, VoltageReading};

use crate::{alasan, sumber};

/// Batas bawah suhu wajar dalam derajat Celsius.
pub const SUHU_MIN_C: f64 = -40.0;
/// Batas atas suhu wajar dalam derajat Celsius.
pub const SUHU_MAKS_C: f64 = 150.0;
/// Batas atas putaran kipas wajar dalam RPM.
pub const KIPAS_MAKS_RPM: u32 = 30_000;
/// Batas atas tegangan wajar dalam volt.
pub const TEGANGAN_MAKS_V: f64 = 25.0;

/// Hasil baca hwmon sebelum disusun menjadi bagian `sensors`.
#[derive(Debug, Default)]
pub(crate) struct BacaanHwmon {
    /// Bacaan suhu.
    pub temperatures: Vec<TemperatureReading>,
    /// Bacaan kipas.
    pub fans: Vec<FanReading>,
    /// Bacaan tegangan.
    pub voltages: Vec<VoltageReading>,
}

/// Label chip hwmon umum; `None` bila chip tidak dikenal.
///
/// Label menyebut fungsi chip dan nama modulnya, misalnya
/// `CPU Intel (coretemp)`. Chip `acpitz` diberi label bahwa suhu ACPI sering
/// bukan suhu CPU (02-Arsitektur bagian 4).
pub fn nama_chip(nama: &str) -> Option<&'static str> {
    match nama.trim() {
        "coretemp" => Some("CPU Intel (coretemp)"),
        "k10temp" => Some("CPU AMD (k10temp)"),
        "k8temp" => Some("CPU AMD (k8temp)"),
        "zenpower" => Some("CPU AMD (zenpower)"),
        "cpu_thermal" | "soc_thermal" => Some("CPU SoC (cpu_thermal)"),
        "acpitz" => Some("Zona termal ACPI (acpitz; bukan pengganti suhu CPU)"),
        "thinkpad" => Some("Laptop ThinkPad / EC (thinkpad)"),
        "nct6775" | "nct6776" | "nct6779" | "nct6791" | "nct6792" | "nct6793" | "nct6795"
        | "nct6796" | "nct6797" | "nct6798" | "nct6683" | "nct6686" | "nct6687" => {
            Some("Pemantau board Nuvoton (nct)")
        }
        "it87" | "it8603" | "it8620" | "it8623" | "it8628" | "it8665" | "it8686" | "it8688"
        | "it8689" | "it8712" | "it8716" | "it8718" | "it8720" | "it8721" | "it8728" | "it8732"
        | "it8772" => Some("Pemantau board ITE (it87)"),
        "f71808e" | "f71869a" | "f71882fg" => Some("Pemantau board Fintek (f7x)"),
        "amdgpu" => Some("GPU AMD (amdgpu)"),
        "radeon" => Some("GPU AMD (radeon)"),
        "nouveau" => Some("GPU NVIDIA (nouveau)"),
        "nvme" => Some("SSD NVMe (nvme)"),
        "drivetemp" => Some("Disk SATA (drivetemp)"),
        "iwlwifi_1" => Some("WiFi Intel (iwlwifi)"),
        _ => None,
    }
}

/// Jenis medan sensor hwmon.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Jenis {
    Suhu,
    Kipas,
    Tegangan,
}

impl Jenis {
    /// Awalan nama berkas medan, misalnya `temp` untuk `temp1_input`.
    fn awalan(self) -> &'static str {
        match self {
            Jenis::Suhu => "temp",
            Jenis::Kipas => "fan",
            Jenis::Tegangan => "in",
        }
    }
}

/// Semua chip hwmon di bawah `akar/class/hwmon`, terurut nama folder.
///
/// Folder yang tidak terbaca atau tanpa chip hwmon menjadi galat.
pub(crate) fn baca(akar: &Path) -> Result<BacaanHwmon, Reason> {
    let folder = akar.join("class").join("hwmon");
    let entri = fs::read_dir(&folder)
        .map_err(|e| alasan(format!("sysfs /sys/class/hwmon tidak terbaca: {e}")))?;
    let mut chips: Vec<PathBuf> = entri
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_dir() && nama_berkas(p).is_some_and(|n| nama_berkas_mulai(&n, "hwmon")))
        .collect();
    chips.sort();
    if chips.is_empty() {
        return Err(alasan(
            "tidak ada chip hwmon (folder hwmon*) di sysfs /sys/class/hwmon",
        ));
    }
    let mut hasil = BacaanHwmon::default();
    for chip in chips {
        baca_chip(&chip, &mut hasil);
    }
    Ok(hasil)
}

/// Membaca satu chip hwmon ke dalam kumpulan bacaan.
fn baca_chip(dir: &Path, hasil: &mut BacaanHwmon) {
    let mut chip = nama_berkas(dir).unwrap_or_else(|| "hwmon".to_string());
    if let Some(isi) = baca_teks(&dir.join("name")) {
        chip = isi;
    }
    let label_chip = nama_chip(&chip).map_or(chip.clone(), str::to_string);

    let Ok(entri) = fs::read_dir(dir) else {
        return;
    };
    let mut medan: Vec<(Jenis, u32, String)> = entri
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_file())
        .filter_map(|e| e.file_name().into_string().ok())
        .filter_map(|nama| pecah(&nama).map(|(jenis, indeks)| (jenis, indeks, nama)))
        .collect();
    medan.sort_by_key(|m| (m.0, m.1));

    for (jenis, indeks, nama) in medan {
        let label_sensor = baca_teks(&dir.join(format!("{}{indeks}_label", jenis.awalan())))
            .unwrap_or_else(|| format!("{}{indeks}", jenis.awalan()));
        let label = Value::reported(
            format!("{label_chip}: {label_sensor}"),
            sumber(format!("sysfs hwmon/{chip} label")),
        );
        let jalur = format!("sysfs hwmon/{chip}/{nama}");
        let berkas = dir.join(&nama);
        match jenis {
            Jenis::Suhu => hasil.temperatures.push(TemperatureReading {
                label,
                celsius: nilai_suhu(&berkas, &jalur, &nama),
            }),
            Jenis::Kipas => hasil.fans.push(FanReading {
                label,
                rpm: nilai_kipas(&berkas, &jalur, &nama),
            }),
            Jenis::Tegangan => hasil.voltages.push(VoltageReading {
                label,
                volts: nilai_tegangan(&berkas, &jalur, &nama),
            }),
        }
    }
}

/// Mengurai nama berkas medan menjadi (jenis, indeks).
///
/// Hanya `tempN_input`, `fanN_input`, dan `inN_input` yang dikenali.
fn pecah(nama: &str) -> Option<(Jenis, u32)> {
    let inti = nama.strip_suffix("_input")?;
    let (jenis, angka) = if let Some(sisa) = inti.strip_prefix("temp") {
        (Jenis::Suhu, sisa)
    } else if let Some(sisa) = inti.strip_prefix("fan") {
        (Jenis::Kipas, sisa)
    } else {
        (Jenis::Tegangan, inti.strip_prefix("in")?)
    };
    if angka.is_empty() || !angka.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some((jenis, angka.parse().ok()?))
}

/// Nilai suhu dari `tempN_input` (miliderajat Celsius) atau alasan.
fn nilai_suhu(berkas: &Path, jalur: &str, nama: &str) -> Value<f64> {
    match angka_pecahan(berkas, nama) {
        Ok(milik) => {
            let celsius = bulat(milik / 1000.0, 2);
            if (SUHU_MIN_C..=SUHU_MAKS_C).contains(&celsius) {
                Value::reported(celsius, sumber(jalur.to_string()))
            } else {
                Value::absent(alasan(format!(
                    "nilai mustahil: {nama} = {celsius} °C di luar rentang {SUHU_MIN_C} sampai {SUHU_MAKS_C} °C"
                )))
            }
        }
        Err(galat) => Value::absent(alasan(galat)),
    }
}

/// Nilai kipas dari `fanN_input` (RPM) atau alasan.
fn nilai_kipas(berkas: &Path, jalur: &str, nama: &str) -> Value<u32> {
    match angka_bulat(berkas, nama) {
        Ok(rpm) if (0..=i64::from(KIPAS_MAKS_RPM)).contains(&rpm) => {
            // Rentang sudah dijaga 0..=KIPAS_MAKS_RPM (u32), jadi penyempitan aman.
            let rpm = u32::try_from(rpm).unwrap_or(KIPAS_MAKS_RPM);
            Value::reported(rpm, sumber(jalur.to_string()))
        }
        Ok(rpm) => Value::absent(alasan(format!(
            "nilai mustahil: {nama} = {rpm} rpm di luar rentang 0 sampai {KIPAS_MAKS_RPM} rpm"
        ))),
        Err(galat) => Value::absent(alasan(galat)),
    }
}

/// Nilai tegangan dari `inN_input` (milivolt) atau alasan.
fn nilai_tegangan(berkas: &Path, jalur: &str, nama: &str) -> Value<f64> {
    match angka_pecahan(berkas, nama) {
        Ok(milik) => {
            let volt = bulat(milik / 1000.0, 3);
            if volt > 0.0 && volt <= TEGANGAN_MAKS_V {
                Value::reported(volt, sumber(jalur.to_string()))
            } else if volt <= 0.0 {
                Value::absent(alasan(format!(
                    "nilai mustahil: {nama} = {volt} V tidak masuk akal untuk rel tegangan"
                )))
            } else {
                Value::absent(alasan(format!(
                    "nilai mustahil: {nama} = {volt} V di luar rentang 0 sampai {TEGANGAN_MAKS_V} V"
                )))
            }
        }
        Err(galat) => Value::absent(alasan(galat)),
    }
}

/// Angka pecahan dari berkas sensor; galat menyebut nama berkasnya.
fn angka_pecahan(berkas: &Path, nama: &str) -> Result<f64, String> {
    let teks = teks_berkas(berkas, nama)?;
    let angka: f64 = teks
        .parse()
        .map_err(|_| format!("{nama} bukan angka: {teks}"))?;
    if !angka.is_finite() {
        return Err(format!("{nama} bukan angka berhingga: {teks}"));
    }
    Ok(angka)
}

/// Bilangan bulat dari berkas sensor; galat menyebut nama berkasnya.
fn angka_bulat(berkas: &Path, nama: &str) -> Result<i64, String> {
    let teks = teks_berkas(berkas, nama)?;
    teks.parse()
        .map_err(|_| format!("{nama} bukan bilangan bulat: {teks}"))
}

/// Isi berkas tanpa spasi tepi; kosong dan gagal baca menjadi galat bertulisan.
fn teks_berkas(berkas: &Path, nama: &str) -> Result<String, String> {
    let teks = fs::read_to_string(berkas).map_err(|e| format!("{nama} tidak terbaca: {e}"))?;
    let teks = teks.trim().to_string();
    if teks.is_empty() {
        return Err(format!("{nama} kosong"));
    }
    Ok(teks)
}

/// Isi berkas teks opsional tanpa spasi tepi; kosong dianggap tidak ada.
fn baca_teks(berkas: &Path) -> Option<String> {
    let teks = fs::read_to_string(berkas).ok()?;
    let teks = teks.trim().to_string();
    (!teks.is_empty()).then_some(teks)
}

/// Nama berkas atau folder terakhir dari sebuah jalur.
fn nama_berkas(jalur: &Path) -> Option<String> {
    jalur.file_name().map(|n| n.to_string_lossy().into_owned())
}

/// Benar bila `nama` diawali `awalan`.
fn nama_berkas_mulai(nama: &str, awalan: &str) -> bool {
    nama.starts_with(awalan)
}

/// Membulatkan ke sejumlah angka di belakang koma.
fn bulat(nilai: f64, desimal: i32) -> f64 {
    let faktor = 10_f64.powi(desimal);
    (nilai * faktor).round() / faktor
}

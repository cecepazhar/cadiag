//! Sensor Windows tanpa driver (CD-016).
//!
//! Yang dibaca tanpa memasang driver:
//!
//! - **Zona termal ACPI** lewat performance counter Windows
//!   `\Thermal Zone Information(*)\High Precision Temperature` (sepuluh Kelvin)
//!   atau `\Thermal Zone Information(*)\Temperature` (Kelvin) dengan PDH API
//!   (`pdh.dll`). Label tiap bacaan menyebut ACPI dan bahwa suhu itu bukan
//!   pengganti suhu CPU (02-Arsitektur bagian 4).
//! - **Suhu GPU NVIDIA** lewat NVML resmi (`nvml.dll`, dimuat dinamis dengan
//!   `LoadLibraryW`; hanya `nvmlInit_v2`, `nvmlDeviceGetCount_v2`,
//!   `nvmlDeviceGetHandleByIndex_v2`, `nvmlDeviceGetTemperature`,
//!   `nvmlDeviceGetName`, dan `nvmlShutdown`).
//! - **Kipas, tegangan, dan throttling**: tanpa driver tidak ada API resmi
//!   Windows untuk ketiganya, jadi nilainya `tidak tersedia` dengan alasan
//!   yang menyebut PawnIO opsional dan situs resminya.
//! - **PawnIO opsional (CD-017)**: bila pengguna memasang PawnIO sendiri,
//!   modul resmi `IntelMSR` dibaca lewat MSR: suhu paket CPU dan throttling
//!   termal. Tanpa PawnIO semua tetap berjalan dan alasannya menyebut
//!   <https://pawnio.eu/>. Hanya operasi baca; CADiag tidak memasang driver.
//! - **GPU AMD (ADL) dan Intel (IGCL)**: API resminya belum didukung di tugas
//!   ini; bacaannya `tidak tersedia` dengan alasan.
//!
//! Nilai yang tidak pernah berubah: dua sampel berjarak [`JEDA_SAMPEL_MS`]
//! dibandingkan; bacaan yang sama persis ditandai `meragukan` pada labelnya.
//! Suhu ACPI yang beku adalah kasus yang dikenal (02-Arsitektur bagian 4).
//!
//! Semua panggilan hanya membaca: tidak ada tulis ke disk, MSR, SMBus, atau
//! firmware, tidak ada driver yang dipasang, dan tidak ada program luar yang
//! dijalankan.

use std::ffi::c_void;
use std::mem::size_of;
use std::ptr;
use std::time::Duration;

use cadiag_model::{Reason, Sensors, TemperatureReading, Value};

use crate::{SUHU_MAKS_C, SUHU_MIN_C, alasan, sumber};

/// Jeda dua sampel untuk menandai nilai yang tidak berubah, dalam milidetik.
pub const JEDA_SAMPEL_MS: u64 = 1000;

/// Label dasar zona termal ACPI.
const LABEL_ACPI: &str = "Zona termal ACPI";
/// Label dasar suhu GPU NVIDIA.
const LABEL_NVML: &str = "GPU NVIDIA (NVML)";
/// Label dasar suhu GPU AMD.
const LABEL_ADL: &str = "GPU AMD (ADL)";
/// Label dasar suhu GPU Intel.
const LABEL_IGCL: &str = "GPU Intel (IGCL)";

/// Alasan kipas tanpa driver.
const ALASAN_KIPAS: &str = "tanpa driver tidak ada API resmi Windows untuk kecepatan kipas; PawnIO opsional bisa membacanya, pasang manual dari https://pawnio.eu/ (CADiag tidak memasang driver)";
/// Alasan kipas saat PawnIO terpasang tetapi belum didukung.
const ALASAN_KIPAS_TERPASANG: &str = "PawnIO terpasang, tetapi pembacaan kecepatan kipas lewat modul resmi PawnIO belum didukung CADiag";
/// Alasan tegangan tanpa driver.
const ALASAN_TEGANGAN: &str = "tanpa driver tidak ada API resmi Windows untuk tegangan rel; PawnIO opsional bisa membacanya, pasang manual dari https://pawnio.eu/ (CADiag tidak memasang driver)";
/// Alasan tegangan saat PawnIO terpasang tetapi belum didukung.
const ALASAN_TEGANGAN_TERPASANG: &str = "PawnIO terpasang, tetapi pembacaan tegangan rel lewat modul resmi PawnIO belum didukung CADiag";
/// Alasan throttling tanpa driver.
const ALASAN_THROTTLING: &str = "tanpa driver tidak ada API resmi Windows untuk penghitung throttling (MSR); PawnIO opsional bisa membacanya, pasang manual dari https://pawnio.eu/ (CADiag tidak memasang driver)";
/// Label dasar suhu CPU lewat PawnIO.
const LABEL_PAWNIO: &str = "CPU (PawnIO MSR)";
/// Sumber suhu CPU lewat PawnIO.
const SUMBER_PAWNIO: &str = "PawnIO modul resmi IntelMSR: ioctl_read_msr(0x1A2, 0x1B1)";
/// Sumber throttling lewat PawnIO.
const SUMBER_THROTTLING_PAWNIO: &str = "PawnIO modul resmi IntelMSR: ioctl_read_msr(0x1B1) bit 0-1";

/// Sumber nilai ACPI tanpa presisi tinggi.
const SUMBER_ACPI: &str = "PDH \\Thermal Zone Information(*)\\Temperature (ACPI)";
/// Sumber nilai ACPI berpresisi tinggi.
const SUMBER_ACPI_HALUS: &str =
    "PDH \\Thermal Zone Information(*)\\High Precision Temperature (ACPI)";
/// Sumber nilai GPU NVIDIA.
const SUMBER_NVML: &str = "NVML nvmlDeviceGetTemperature(NVML_TEMPERATURE_GPU)";
/// Sumber nilai GPU AMD (belum didukung).
const SUMBER_ADL: &str = "API resmi AMD ADL (atiadlxx.dll)";
/// Sumber nilai GPU Intel (belum didukung).
const SUMBER_IGCL: &str = "API resmi Intel IGCL (ControlLib.dll)";

/// Satu zona termal ACPI mentah: nama instans dan suhu dalam Kelvin.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ZonaAcpi {
    /// Nama instans ACPI, misalnya `\_TZ.THM0`.
    pub nama: String,
    /// Suhu dalam Kelvin.
    pub kelvin: f64,
    /// Sumber bacaan (counter PDH mana).
    pub sumber: &'static str,
}

/// Sensor Windows tanpa driver (plus PawnIO opsional bila dipasang pengguna):
/// ACPI lewat PDH, suhu GPU NVIDIA lewat NVML, dan PawnIO MSR bila ada.
///
/// Semua panggilan hanya membaca. Galat bagian hanya bila tidak satu pun suhu
/// terbaca (tanpa PawnIO); selain itu tiap medan kosong membawa alasannya.
/// Tanpa PawnIO semua jalur lain tetap berjalan.
pub(crate) fn baca() -> Result<Sensors, Reason> {
    let acpi0 = pdh::sampel();
    let nvml = nvml::Nvml::muat();
    let gpu0 = match &nvml {
        Ok(unit) => unit.sampel(),
        Err(sebab) => Err(sebab.clone()),
    };
    let pawnio = crate::pawnio::baca();
    std::thread::sleep(Duration::from_millis(JEDA_SAMPEL_MS));
    let acpi1 = pdh::sampel();
    let gpu1 = match &nvml {
        Ok(unit) => unit.sampel(),
        Err(sebab) => Err(sebab.clone()),
    };
    susun(acpi0, acpi1, gpu0, gpu1, pawnio)
}

/// Menyusun bagian `sensors` dari dua sampel tiap sumber dan bacaan PawnIO.
///
/// Dipisah dari panggilan sistem supaya bisa diuji dengan sampel tiruan.
pub(crate) fn susun(
    acpi0: Result<Vec<ZonaAcpi>, String>,
    acpi1: Result<Vec<ZonaAcpi>, String>,
    gpu0: Result<Vec<nvml::GpuNvml>, String>,
    gpu1: Result<Vec<nvml::GpuNvml>, String>,
    pawnio: crate::pawnio::Bacaan,
) -> Result<Sensors, Reason> {
    let mut suhu: Vec<TemperatureReading> = Vec::new();
    let mut terbaca = false;
    let mut sebab_acpi = String::new();
    let mut sebab_gpu = String::new();

    match &acpi0 {
        Ok(zona) if !zona.is_empty() => {
            for z in zona {
                let pasangan = acpi1
                    .as_ref()
                    .ok()
                    .and_then(|daftar| daftar.iter().find(|z1| z1.nama == z.nama))
                    .map(|z1| z1.kelvin);
                let sama = pasangan.is_some_and(|k| (k - z.kelvin).abs() < 0.001);
                let bacaan = bacaan_acpi(z, sama);
                if bacaan.celsius.is_available() {
                    terbaca = true;
                }
                suhu.push(bacaan);
            }
            if !terbaca {
                sebab_acpi =
                    "semua suhu ACPI di luar rentang wajar dan dibuang dengan alasan".to_string();
            }
        }
        Ok(_) => {
            sebab_acpi =
                "Windows tidak melaporkan zona termal ACPI (tanpa instans \\Thermal Zone Information)"
                    .to_string();
            suhu.push(bacaan_kosong(LABEL_ACPI, &sebab_acpi, SUMBER_ACPI));
        }
        Err(sebab) => {
            sebab_acpi.clone_from(sebab);
            suhu.push(bacaan_kosong(LABEL_ACPI, sebab, SUMBER_ACPI));
        }
    }

    match &gpu0 {
        Ok(daftar) if !daftar.is_empty() => {
            let mut ada = false;
            for g in daftar {
                let pasangan = gpu1
                    .as_ref()
                    .ok()
                    .and_then(|d| d.iter().find(|g1| g1.nama == g.nama))
                    .map(|g1| g1.celsius);
                let sama = pasangan.is_some_and(|c| (c - g.celsius).abs() < 0.001);
                let bacaan = bacaan_gpu(g, sama);
                if bacaan.celsius.is_available() {
                    ada = true;
                }
                suhu.push(bacaan);
            }
            if ada {
                terbaca = true;
            } else {
                sebab_gpu =
                    "suhu GPU NVIDIA di luar rentang wajar dan dibuang dengan alasan".to_string();
            }
        }
        Ok(_) => {
            sebab_gpu = "NVML tidak melaporkan GPU NVIDIA".to_string();
            suhu.push(bacaan_kosong(LABEL_NVML, &sebab_gpu, SUMBER_NVML));
        }
        Err(sebab) => {
            sebab_gpu.clone_from(sebab);
            suhu.push(bacaan_kosong(LABEL_NVML, sebab, SUMBER_NVML));
        }
    }

    // API AMD dan Intel belum didukung: tetap dicatat dengan alasan.
    suhu.push(bacaan_kosong(
        LABEL_ADL,
        "API resmi AMD (ADL) belum didukung CADiag; suhu GPU AMD tidak tersedia tanpa driver",
        SUMBER_ADL,
    ));
    suhu.push(bacaan_kosong(
        LABEL_IGCL,
        "API resmi Intel (IGCL) belum didukung CADiag; suhu GPU Intel tidak tersedia tanpa driver",
        SUMBER_IGCL,
    ));

    // PawnIO opsional: suhu paket CPU dan throttling lewat MSR (hanya baca).
    let suhu_pawnio = match &pawnio.sampel {
        Ok(s) => match &s.celsius {
            Ok(c) => {
                terbaca = true;
                TemperatureReading {
                    label: Value::reported(
                        format!("{LABEL_PAWNIO}: suhu paket"),
                        sumber("label PawnIO IntelMSR"),
                    ),
                    celsius: Value::reported(*c, sumber(SUMBER_PAWNIO)),
                }
            }
            Err(sebab) => bacaan_kosong(LABEL_PAWNIO, &format!("PawnIO: {sebab}"), SUMBER_PAWNIO),
        },
        Err(sebab) => bacaan_kosong(LABEL_PAWNIO, sebab, SUMBER_PAWNIO),
    };
    suhu.push(suhu_pawnio);

    if !terbaca {
        let sebab_pawnio = match &pawnio.sampel {
            Ok(s) => match &s.celsius {
                Ok(_) => "terbaca".to_string(),
                Err(sebab) => sebab.clone(),
            },
            Err(sebab) => sebab.clone(),
        };
        return Err(alasan(format!(
            "tidak ada suhu yang terbaca tanpa driver: ACPI: {sebab_acpi}; GPU NVIDIA: {sebab_gpu}; PawnIO: {sebab_pawnio}"
        )));
    }

    let (fans, voltages) = if pawnio.terpasang {
        (
            Value::absent(alasan(ALASAN_KIPAS_TERPASANG)),
            Value::absent(alasan(ALASAN_TEGANGAN_TERPASANG)),
        )
    } else {
        (
            Value::absent(alasan(ALASAN_KIPAS)),
            Value::absent(alasan(ALASAN_TEGANGAN)),
        )
    };
    let throttling = if pawnio.terpasang {
        match &pawnio.sampel {
            Ok(s) => Value::reported(s.throttling, sumber(SUMBER_THROTTLING_PAWNIO)),
            Err(sebab) => Value::absent(alasan(format!(
                "PawnIO terpasang tetapi pembacaan throttling lewat MSR gagal: {sebab}"
            ))),
        }
    } else {
        Value::absent(alasan(ALASAN_THROTTLING))
    };

    Ok(Sensors {
        temperatures: Value::reported(
            suhu,
            sumber(
                "API Windows: PDH \\Thermal Zone Information (ACPI), NVML (GPU NVIDIA), dan PawnIO opsional (MSR)",
            ),
        ),
        fans,
        voltages,
        throttling,
    })
}

/// Satu bacaan suhu ACPI beserta label yang menyebut ACPI.
fn bacaan_acpi(z: &ZonaAcpi, tidak_berubah: bool) -> TemperatureReading {
    let mut teks = format!("{LABEL_ACPI} ({}; bukan pengganti suhu CPU)", z.nama);
    if tidak_berubah {
        teks.push_str(&penanda_tak_berubah());
    }
    let label = Value::reported(teks, sumber("label zona termal ACPI (PDH)"));
    let celsius = match celsius_wajar_kelvin(z.kelvin) {
        Ok(c) => Value::reported(c, sumber(z.sumber)),
        Err(sebab) => Value::absent(alasan(sebab)),
    };
    TemperatureReading { label, celsius }
}

/// Satu bacaan suhu GPU NVIDIA.
fn bacaan_gpu(g: &nvml::GpuNvml, tidak_berubah: bool) -> TemperatureReading {
    let mut teks = format!("{LABEL_NVML}: {}", g.nama);
    if tidak_berubah {
        teks.push_str(&penanda_tak_berubah());
    }
    let label = Value::reported(teks, sumber("NVML nvmlDeviceGetName"));
    let celsius = match celsius_wajar(g.celsius) {
        Ok(c) => Value::reported(c, sumber(SUMBER_NVML)),
        Err(sebab) => Value::absent(alasan(sebab)),
    };
    TemperatureReading { label, celsius }
}

/// Bacaan tanpa nilai: label tetap ada, suhu tidak tersedia dengan alasan.
fn bacaan_kosong(label: &str, alasan_teks: &str, asal: &str) -> TemperatureReading {
    TemperatureReading {
        label: Value::reported(label.to_string(), sumber(asal)),
        celsius: Value::absent(alasan(alasan_teks.to_string())),
    }
}

/// Penanda label untuk nilai yang sama persis pada dua sampel.
fn penanda_tak_berubah() -> String {
    format!("; meragukan: nilai tidak berubah pada dua bacaan berjarak {JEDA_SAMPEL_MS} ms")
}

/// Celsius wajar dari Kelvin, atau alasan nilai mustahil.
fn celsius_wajar_kelvin(kelvin: f64) -> Result<f64, String> {
    if !kelvin.is_finite() {
        return Err(format!("nilai Kelvin bukan angka berhingga: {kelvin}"));
    }
    let celsius = bulat(kelvin - 273.15, 2);
    if (SUHU_MIN_C..=SUHU_MAKS_C).contains(&celsius) {
        Ok(celsius)
    } else {
        Err(format!(
            "nilai mustahil: {kelvin} K = {celsius} °C di luar rentang {SUHU_MIN_C} sampai {SUHU_MAKS_C} °C"
        ))
    }
}

/// Celsius wajar (dibulatkan dua desimal), atau alasan nilai mustahil.
fn celsius_wajar(celsius: f64) -> Result<f64, String> {
    if !celsius.is_finite() {
        return Err(format!("nilai suhu bukan angka berhingga: {celsius}"));
    }
    let celsius = bulat(celsius, 2);
    if (SUHU_MIN_C..=SUHU_MAKS_C).contains(&celsius) {
        Ok(celsius)
    } else {
        Err(format!(
            "nilai mustahil: {celsius} °C di luar rentang {SUHU_MIN_C} sampai {SUHU_MAKS_C} °C"
        ))
    }
}

/// Membulatkan ke sejumlah angka di belakang koma.
fn bulat(nilai: f64, desimal: i32) -> f64 {
    let faktor = 10_f64.powi(desimal);
    (nilai * faktor).round() / faktor
}

/// Teks berakhiran NUL dalam UTF-16.
pub(crate) fn lebar_utf16(teks: &str) -> Vec<u16> {
    teks.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Teks UTF-16 berakhiran NUL dari pointer; panjang dibatasi [`MAKS_TEKS_UTF16`].
fn teks_utf16(mulai: *const u16) -> String {
    const MAKS_TEKS_UTF16: usize = 512;
    if mulai.is_null() {
        return String::new();
    }
    let mut panjang = 0usize;
    while panjang < MAKS_TEKS_UTF16 {
        // SAFETY: pointer berasal dari buffer PDH yang berakhiran NUL; pembacaan dibatasi MAKS_TEKS_UTF16.
        let kode = unsafe { *mulai.add(panjang) };
        if kode == 0 {
            break;
        }
        panjang += 1;
    }
    if panjang == 0 {
        return String::new();
    }
    // SAFETY: `panjang` satuan u16 sudah dibaca di atas dan tidak melewati MAKS_TEKS_UTF16.
    let potong = unsafe { std::slice::from_raw_parts(mulai, panjang) };
    String::from_utf16_lossy(potong)
}

/// Pembacaan zona termal ACPI lewat performance counter Windows (PDH).
mod pdh {
    use super::*;

    /// `PDH_MORE_DATA` (pdhmsg.h): buffer lebih kecil dari yang dibutuhkan.
    const PDH_MORE_DATA: u32 = 0x8000_07D2;
    /// `PDH_FMT_DOUBLE` (pdh.h): nilai dikembalikan sebagai `double`.
    const PDH_FMT_DOUBLE: u32 = 0x0000_0200;
    /// `PDH_FMT_NOCAP100` (pdh.h): nilai di atas 100 tidak dipotong.
    const PDH_FMT_NOCAP100: u32 = 0x0000_8000;
    /// `PDH_CSTATUS_VALID_DATA` (pdhmsg.h).
    const PDH_CSTATUS_VALID: u32 = 0x0000_0000;
    /// `PDH_CSTATUS_NEW_DATA` (pdhmsg.h).
    const PDH_CSTATUS_NEW: u32 = 0x0000_0001;
    /// Jalur counter suhu zona termal (Kelvin).
    const JALUR_SUHU: &str = "\\Thermal Zone Information(*)\\Temperature";
    /// Jalur counter suhu zona termal berpresisi tinggi (sepuluh Kelvin).
    const JALUR_SUHU_HALUS: &str = "\\Thermal Zone Information(*)\\High Precision Temperature";

    /// `PDH_FMT_COUNTERVALUE_ITEM_W` versi x64: `szName` lalu `PDH_FMT_COUNTERVALUE`
    /// (`CStatus` 4 bita, 4 bita padding, lalu union 8 bita yang dibaca `double`).
    #[repr(C)]
    struct PdhButir {
        nama: *const u16,
        status: u32,
        _pad: u32,
        nilai: f64,
    }

    // SAFETY: deklarasi FFI ini mengikuti tanda tangan resmi pdh (pdh.h);
    // semua panggilan hanya membaca counter performa.
    #[link(name = "pdh")]
    unsafe extern "system" {
        fn PdhOpenQueryW(
            sumber_data: *const u16,
            data_pengguna: usize,
            kueri: *mut *mut c_void,
        ) -> i32;
        fn PdhAddEnglishCounterW(
            kueri: *mut c_void,
            jalur: *const u16,
            data_pengguna: usize,
            penghitung: *mut *mut c_void,
        ) -> i32;
        fn PdhCollectQueryData(kueri: *mut c_void) -> i32;
        fn PdhGetFormattedCounterArrayW(
            penghitung: *mut c_void,
            format: u32,
            ukuran: *mut u32,
            jumlah: *mut u32,
            butir: *mut PdhButir,
        ) -> i32;
        fn PdhCloseQuery(kueri: *mut c_void) -> i32;
    }

    /// Kueri PDH yang menutup dirinya sendiri.
    struct Kueri(*mut c_void);

    impl Kueri {
        fn buka() -> Result<Kueri, String> {
            let mut kueri: *mut c_void = ptr::null_mut();
            // SAFETY: sumber data NULL berarti kueri lokal yang baru; kueri diisi handle miliknya.
            let status = unsafe { PdhOpenQueryW(ptr::null(), 0, &mut kueri) };
            if status != 0 || kueri.is_null() {
                return Err(format!(
                    "PdhOpenQueryW gagal (kode 0x{:08X})",
                    status as u32
                ));
            }
            Ok(Kueri(kueri))
        }

        fn tambah(&self, jalur: &str) -> Result<*mut c_void, String> {
            let lebar = lebar_utf16(jalur);
            let mut penghitung: *mut c_void = ptr::null_mut();
            // SAFETY: kueri masih terbuka; jalur UTF-16 berakhiran NUL; penghitung diisi handle.
            let status =
                unsafe { PdhAddEnglishCounterW(self.0, lebar.as_ptr(), 0, &mut penghitung) };
            if status != 0 || penghitung.is_null() {
                return Err(format!(
                    "counter {jalur} tidak tersedia (PdhAddEnglishCounterW 0x{:08X})",
                    status as u32
                ));
            }
            Ok(penghitung)
        }

        fn kumpulkan(&self) -> Result<(), String> {
            // SAFETY: kueri masih terbuka dan hanya dibaca.
            let status = unsafe { PdhCollectQueryData(self.0) };
            if status != 0 {
                return Err(format!(
                    "PdhCollectQueryData gagal (kode 0x{:08X})",
                    status as u32
                ));
            }
            Ok(())
        }
    }

    impl Drop for Kueri {
        fn drop(&mut self) {
            if !self.0.is_null() {
                // SAFETY: self.0 handle terbuka dari PdhOpenQueryW dan ditutup sekali di sini.
                unsafe {
                    PdhCloseQuery(self.0);
                }
            }
        }
    }

    /// Satu sampel semua instans zona termal ACPI.
    pub(super) fn sampel() -> Result<Vec<ZonaAcpi>, String> {
        let kueri = Kueri::buka()?;
        let kasar = kueri.tambah(JALUR_SUHU)?;
        let halus = kueri.tambah(JALUR_SUHU_HALUS).ok();
        kueri.kumpulkan()?;

        let mut hasil: Vec<ZonaAcpi> = Vec::new();
        if let Some(p) = halus
            && let Ok(daftar) = baca_array(p)
        {
            for (nama, persepuluh) in daftar {
                hasil.push(ZonaAcpi {
                    nama,
                    kelvin: persepuluh / 10.0,
                    sumber: SUMBER_ACPI_HALUS,
                });
            }
        }
        if hasil.is_empty() {
            for (nama, kelvin) in baca_array(kasar)? {
                hasil.push(ZonaAcpi {
                    nama,
                    kelvin,
                    sumber: SUMBER_ACPI,
                });
            }
        }
        Ok(hasil)
    }

    /// Isi array counter PDH: daftar (nama instans, nilai).
    fn baca_array(penghitung: *mut c_void) -> Result<Vec<(String, f64)>, String> {
        let mut ukuran: u32 = 0;
        let mut jumlah: u32 = 0;
        // SAFETY: tanpa buffer hanya ukuran dan jumlah yang ditulis PDH; keduanya variabel milik kita.
        let status = unsafe {
            PdhGetFormattedCounterArrayW(
                penghitung,
                PDH_FMT_DOUBLE | PDH_FMT_NOCAP100,
                &mut ukuran,
                &mut jumlah,
                ptr::null_mut(),
            )
        };
        if status == 0 && jumlah == 0 {
            return Ok(Vec::new());
        }
        if status as u32 != PDH_MORE_DATA {
            return Err(format!(
                "PdhGetFormattedCounterArrayW gagal (kode 0x{:08X})",
                status as u32
            ));
        }
        let kata = (ukuran as usize).div_ceil(size_of::<u64>()).max(1);
        let mut buf: Vec<u64> = vec![0; kata];
        // SAFETY: buf sekurangnya `ukuran` bita dengan perataan 8 bita, sama seperti
        // PDH_FMT_COUNTERVALUE_ITEM_W di Windows x64; ukuran dan jumlah ditulis ulang PDH.
        let status = unsafe {
            PdhGetFormattedCounterArrayW(
                penghitung,
                PDH_FMT_DOUBLE | PDH_FMT_NOCAP100,
                &mut ukuran,
                &mut jumlah,
                buf.as_mut_ptr().cast::<PdhButir>(),
            )
        };
        if status != 0 {
            return Err(format!(
                "PdhGetFormattedCounterArrayW gagal saat mengisi buffer (kode 0x{:08X})",
                status as u32
            ));
        }
        let mut hasil = Vec::new();
        let dasar = buf.as_ptr().cast::<PdhButir>();
        for i in 0..jumlah as usize {
            // SAFETY: PDH melaporkan `jumlah` butir dan buf cukup untuk semua butirnya.
            let butir = unsafe { &*dasar.add(i) };
            if butir.status != PDH_CSTATUS_VALID && butir.status != PDH_CSTATUS_NEW {
                continue;
            }
            if !butir.nilai.is_finite() {
                continue;
            }
            let nama = teks_utf16(butir.nama);
            if nama.is_empty() {
                continue;
            }
            hasil.push((nama, butir.nilai));
        }
        Ok(hasil)
    }
}

/// Suhu GPU NVIDIA lewat NVML resmi yang dimuat dinamis.
mod nvml {
    use super::*;

    /// `NVML_SUCCESS` (nvml.h).
    const NVML_SUCCESS: i32 = 0;
    /// `NVML_TEMPERATURE_GPU` (nvml.h): sensor die GPU.
    const NVML_TEMPERATURE_GPU: u32 = 0;
    /// `NVML_DEVICE_NAME_BUFFER_SIZE` (nvml.h).
    const NVML_NAMA_MAKS: u32 = 96;

    // SAFETY: tipe fungsi NVML berikut mengikuti tanda tangan nvml.h; pemanggilannya
    // hanya dari pembungkus kecil berkomentar SAFETY yang memeriksa status.
    type FnInit = unsafe extern "system" fn() -> i32;
    type FnJumlah = unsafe extern "system" fn(*mut u32) -> i32;
    type FnIndeks = unsafe extern "system" fn(u32, *mut *mut c_void) -> i32;
    type FnSuhu = unsafe extern "system" fn(*mut c_void, u32, *mut u32) -> i32;
    type FnNama = unsafe extern "system" fn(*mut c_void, *mut i8, u32) -> i32;

    /// Satu GPU NVIDIA mentah: nama dan suhu Celsius.
    #[derive(Debug, Clone, PartialEq)]
    pub(crate) struct GpuNvml {
        /// Nama GPU dari `nvmlDeviceGetName`.
        pub nama: String,
        /// Suhu die dalam Celsius.
        pub celsius: f64,
    }

    // SAFETY: deklarasi FFI ini mengikuti tanda tangan resmi kernel32 (libloaderapi.h);
    // pustaka NVML dimuat dari jalur resmi dan fungsi diambil namanya.
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn LoadLibraryW(nama: *const u16) -> *mut c_void;
        fn GetProcAddress(modul: *mut c_void, nama: *const u8) -> *const c_void;
        fn FreeLibrary(modul: *mut c_void) -> i32;
    }

    /// NVML yang sudah dimuat; dibongkar saat nilai ini dibuang.
    pub(super) struct Nvml {
        modul: *mut c_void,
        init: FnInit,
        shutdown: FnInit,
        jumlah: FnJumlah,
        indeks: FnIndeks,
        suhu: FnSuhu,
        nama: FnNama,
    }

    impl Drop for Nvml {
        fn drop(&mut self) {
            if !self.modul.is_null() {
                // SAFETY: modul dimuat LoadLibraryW di `muat` dan dibebaskan sekali di sini.
                unsafe {
                    FreeLibrary(self.modul);
                }
            }
        }
    }

    impl Nvml {
        /// Memuat `nvml.dll` dari System32 (driver DCH) atau NVSMI (driver standar).
        pub(super) fn muat() -> Result<Nvml, String> {
            let modul = muat_modul().ok_or_else(|| {
                "nvml.dll tidak ada di System32 maupun %ProgramFiles%\\NVIDIA Corporation\\NVSMI (tidak ada driver GPU NVIDIA)"
                    .to_string()
            })?;

            macro_rules! wajib {
                ($nama:literal, $tipe:ty) => {
                    match alamat(modul, $nama) {
                        Some(p) => {
                            // SAFETY: alamat dari GetProcAddress untuk fungsi bernama $nama;
                            // tanda tangannya mengikuti nvml.h resmi.
                            unsafe { std::mem::transmute::<*const c_void, $tipe>(p) }
                        }
                        None => {
                            // SAFETY: modul dimuat di atas dan belum dibebaskan pada jalur galat ini.
                            unsafe {
                                FreeLibrary(modul);
                            }
                            return Err(format!("nvml.dll tidak memuat fungsi {}", $nama));
                        }
                    }
                };
            }

            let init: FnInit = wajib!("nvmlInit_v2", FnInit);
            let shutdown: FnInit = wajib!("nvmlShutdown", FnInit);
            let jumlah: FnJumlah = wajib!("nvmlDeviceGetCount_v2", FnJumlah);
            let indeks: FnIndeks = wajib!("nvmlDeviceGetHandleByIndex_v2", FnIndeks);
            let suhu: FnSuhu = wajib!("nvmlDeviceGetTemperature", FnSuhu);
            let nama: FnNama = wajib!("nvmlDeviceGetName", FnNama);
            Ok(Nvml {
                modul,
                init,
                shutdown,
                jumlah,
                indeks,
                suhu,
                nama,
            })
        }

        /// Satu sampel suhu semua GPU NVIDIA.
        pub(super) fn sampel(&self) -> Result<Vec<GpuNvml>, String> {
            // SAFETY: nvmlInit_v2 tanpa argumen; hanya membaca status inisialisasi.
            let status = unsafe { (self.init)() };
            if status != NVML_SUCCESS {
                return Err(format!("nvmlInit_v2 gagal (kode {status})"));
            }
            let hasil = self.daftar_suhu();
            // SAFETY: nvmlInit_v2 berhasil di atas; nvmlShutdown menutup sesi yang sama.
            unsafe {
                (self.shutdown)();
            }
            hasil
        }

        fn daftar_suhu(&self) -> Result<Vec<GpuNvml>, String> {
            let mut jumlah: u32 = 0;
            // SAFETY: jumlah adalah satu uint milik kita yang ditulis NVML.
            let status = unsafe { (self.jumlah)(&mut jumlah) };
            if status != NVML_SUCCESS {
                return Err(format!("nvmlDeviceGetCount_v2 gagal (kode {status})"));
            }
            let mut hasil: Vec<GpuNvml> = Vec::new();
            let mut sebab: Option<String> = None;
            for i in 0..jumlah {
                let mut perangkat: *mut c_void = ptr::null_mut();
                // SAFETY: indeks i kurang dari jumlah; handle perangkat ditulis NVML.
                let status = unsafe { (self.indeks)(i, &mut perangkat) };
                if status != NVML_SUCCESS || perangkat.is_null() {
                    sebab.get_or_insert_with(|| {
                        format!("nvmlDeviceGetHandleByIndex_v2 gagal (kode {status})")
                    });
                    continue;
                }
                let mut suhu: u32 = 0;
                // SAFETY: perangkat handle NVML yang sah; sensor NVML_TEMPERATURE_GPU = 0.
                let status = unsafe { (self.suhu)(perangkat, NVML_TEMPERATURE_GPU, &mut suhu) };
                if status != NVML_SUCCESS {
                    sebab.get_or_insert_with(|| {
                        format!("nvmlDeviceGetTemperature gagal (kode {status})")
                    });
                    continue;
                }
                let mut buf = [0u8; NVML_NAMA_MAKS as usize];
                // SAFETY: buf milik kita sepanjang NVML_NAMA_MAKS; NVML menulis paling banyak sepanjang itu.
                let status_nama = unsafe {
                    (self.nama)(perangkat, buf.as_mut_ptr().cast::<i8>(), NVML_NAMA_MAKS)
                };
                let nama = if status_nama == NVML_SUCCESS {
                    nama_dari_buf(&buf, i)
                } else {
                    nama_tanpa_bacaan(i)
                };
                hasil.push(GpuNvml {
                    nama,
                    celsius: f64::from(suhu),
                });
            }
            if hasil.is_empty() {
                return Err(sebab.unwrap_or_else(|| "NVML tidak melaporkan GPU NVIDIA".to_string()));
            }
            Ok(hasil)
        }
    }

    /// Jalur kandidat `nvml.dll`: System32 (driver DCH) lalu folder NVSMI
    /// (driver standar). Nama telanjang tidak dipakai agar pencarian DLL
    /// mengikuti direktori aplikasi tidak bisa membajak pemuatan.
    fn muat_modul() -> Option<*mut c_void> {
        for jalur in kandidat_modul() {
            let lebar = lebar_utf16(&jalur);
            // SAFETY: jalur UTF-16 berakhiran NUL milik kita; LoadLibraryW hanya membacanya.
            let modul = unsafe { LoadLibraryW(lebar.as_ptr()) };
            if !modul.is_null() {
                return Some(modul);
            }
        }
        None
    }

    /// Daftar jalur kandidat `nvml.dll` dari variabel lingkungan yang diberikan.
    pub(super) fn kandidat_modul_dari(
        sysroot: Option<&str>,
        program_w6432: Option<&str>,
        program_files: Option<&str>,
    ) -> Vec<String> {
        let mut kandidat = Vec::new();
        if let Some(dasar) = sysroot.map(str::trim).filter(|s| !s.is_empty()) {
            kandidat.push(format!("{dasar}\\System32\\nvml.dll"));
        }
        for dasar in [program_w6432, program_files] {
            if let Some(dasar) = dasar.map(str::trim).filter(|s| !s.is_empty()) {
                let jalur = format!("{dasar}\\NVIDIA Corporation\\NVSMI\\nvml.dll");
                if !kandidat.contains(&jalur) {
                    kandidat.push(jalur);
                }
            }
        }
        kandidat
    }

    /// Kandidat `nvml.dll` pada mesin ini.
    fn kandidat_modul() -> Vec<String> {
        let sysroot = std::env::var("SystemRoot").ok();
        let program_w6432 = std::env::var("ProgramW6432").ok();
        let program_files = std::env::var("ProgramFiles").ok();
        kandidat_modul_dari(
            sysroot.as_deref(),
            program_w6432.as_deref(),
            program_files.as_deref(),
        )
    }

    /// Alamat fungsi di modul, atau `None`.
    fn alamat(modul: *mut c_void, nama: &str) -> Option<*const c_void> {
        let mut lebar: Vec<u8> = nama.bytes().collect();
        lebar.push(0);
        // SAFETY: nama fungsi ASCII berakhiran NUL; GetProcAddress hanya membacanya.
        let p = unsafe { GetProcAddress(modul, lebar.as_ptr()) };
        (!p.is_null()).then_some(p)
    }

    /// Nama pengganti yang jujur bila NVML tidak memberi nama GPU.
    pub(super) fn nama_tanpa_bacaan(indeks: u32) -> String {
        format!("GPU NVIDIA #{indeks} (nama tidak terbaca)")
    }

    /// Nama GPU dari buffer `nvmlDeviceGetName` (ASCII berakhiran NUL).
    pub(super) fn nama_dari_buf(buf: &[u8], indeks: u32) -> String {
        let akhir = buf.iter().position(|b| *b == 0).unwrap_or(buf.len());
        let potong = buf.get(..akhir).unwrap_or(&[]);
        let nama = String::from_utf8_lossy(potong).trim().to_string();
        if nama.is_empty() {
            nama_tanpa_bacaan(indeks)
        } else {
            nama
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cadiag_model::Quality;

    type Galat = Box<dyn std::error::Error>;

    fn zona(nama: &str, kelvin: f64) -> ZonaAcpi {
        ZonaAcpi {
            nama: nama.to_string(),
            kelvin,
            sumber: SUMBER_ACPI_HALUS,
        }
    }

    fn gpu(nama: &str, celsius: f64) -> nvml::GpuNvml {
        nvml::GpuNvml {
            nama: nama.to_string(),
            celsius,
        }
    }

    fn tanpa_pawnio() -> crate::pawnio::Bacaan {
        crate::pawnio::Bacaan {
            terpasang: false,
            sampel: Err(
                "PawnIO tidak terpasang atau PawnIOLib.dll tidak ada; pasang manual dari https://pawnio.eu/"
                    .to_string(),
            ),
        }
    }

    fn pawnio_ok(celsius: Result<f64, String>, throttling: bool) -> crate::pawnio::Bacaan {
        crate::pawnio::Bacaan {
            terpasang: true,
            sampel: Ok(crate::pawnio::Sampel {
                celsius,
                throttling,
            }),
        }
    }

    fn suhu_dari(sensors: &Sensors, indeks: usize) -> Result<&TemperatureReading, Galat> {
        let daftar = match &sensors.temperatures {
            Value::Present { value, .. } => value,
            Value::Absent { reason } => return Err(format!("suhu tidak tersedia: {reason}").into()),
        };
        daftar
            .get(indeks)
            .ok_or_else(|| format!("bacaan suhu #{indeks} tidak ada").into())
    }

    fn label(r: &TemperatureReading) -> String {
        r.label.value().cloned().unwrap_or_default()
    }

    fn alasan_kosong<T>(v: &Value<T>) -> String {
        match v {
            Value::Absent { reason } => reason.as_str().to_string(),
            Value::Present { .. } => String::new(),
        }
    }

    #[test]
    fn suhu_acpi_berlabel_acpi_dan_bukan_suhu_cpu() -> Result<(), Galat> {
        let s = susun(
            Ok(vec![zona("\\_TZ.THM0", 367.2)]),
            Ok(vec![zona("\\_TZ.THM0", 366.2)]),
            Err("nvml.dll tidak ada".to_string()),
            Err("nvml.dll tidak ada".to_string()),
            tanpa_pawnio(),
        )
        .map_err(|e| format!("susun: {}", e.as_str()))?;
        let r = suhu_dari(&s, 0)?;
        let teks = label(r);
        assert!(teks.contains("ACPI"), "label: {teks}");
        assert!(teks.contains("bukan pengganti suhu CPU"), "label: {teks}");
        assert!(
            !teks.contains("meragukan"),
            "nilai berubah tidak ditandai: {teks}"
        );
        assert_eq!(r.celsius.value().copied(), Some(94.05));
        assert_eq!(r.celsius.quality(), Some(Quality::Reported));
        assert!(
            r.celsius
                .source()
                .is_some_and(|a| a.as_str().contains("Thermal Zone Information")),
            "sumber ACPI"
        );
        Ok(())
    }

    #[test]
    fn nilai_yang_tidak_berubah_ditandai_meragukan() -> Result<(), Galat> {
        let s = susun(
            Ok(vec![zona("\\_TZ.THM0", 366.2)]),
            Ok(vec![zona("\\_TZ.THM0", 366.2)]),
            Ok(vec![gpu("GeForce GTX 1050", 45.0)]),
            Ok(vec![gpu("GeForce GTX 1050", 45.0)]),
            tanpa_pawnio(),
        )
        .map_err(|e| format!("susun: {}", e.as_str()))?;
        let acpi = label(suhu_dari(&s, 0)?);
        assert!(acpi.contains("meragukan"), "ACPI beku: {acpi}");
        let gpu_teks = label(suhu_dari(&s, 1)?);
        assert!(
            gpu_teks.contains("GPU NVIDIA (NVML): GeForce GTX 1050"),
            "{gpu_teks}"
        );
        assert!(gpu_teks.contains("meragukan"), "GPU beku: {gpu_teks}");
        Ok(())
    }

    #[test]
    fn acpi_tidak_terbaca_menjadi_alasan_bukan_nol() -> Result<(), Galat> {
        let sebab = "counter \\Thermal Zone Information tidak tersedia (0xC0000BB8)";
        let s = susun(
            Err(sebab.to_string()),
            Err(sebab.to_string()),
            Ok(vec![gpu("GeForce GTX 1050", 45.0)]),
            Ok(vec![gpu("GeForce GTX 1050", 45.0)]),
            tanpa_pawnio(),
        )
        .map_err(|e| format!("susun: {}", e.as_str()))?;
        let r = suhu_dari(&s, 0)?;
        assert!(label(r).contains("ACPI"), "{}", label(r));
        let alasan = alasan_kosong(&r.celsius);
        assert!(alasan.contains("Thermal Zone Information"), "{alasan}");
        assert!(
            r.celsius.value().is_none(),
            "tidak boleh ada nilai karangan"
        );
        Ok(())
    }

    #[test]
    fn tanpa_suhu_terbaca_menjadi_galat_beralasan() {
        let hasil = susun(
            Err("PdhOpenQueryW gagal (kode 0xC0000BC6)".to_string()),
            Err("PdhOpenQueryW gagal (kode 0xC0000BC6)".to_string()),
            Err("nvml.dll tidak ada".to_string()),
            Err("nvml.dll tidak ada".to_string()),
            tanpa_pawnio(),
        );
        let Err(galat) = hasil else {
            panic!("tanpa suhu apa pun harus galat");
        };
        let teks = galat.as_str();
        assert!(teks.contains("ACPI"), "{teks}");
        assert!(teks.contains("GPU NVIDIA"), "{teks}");
        assert!(teks.contains("nvml.dll"), "{teks}");
    }

    #[test]
    fn suhu_mustahil_dibuang_dengan_alasan() -> Result<(), Galat> {
        let s = susun(
            Ok(vec![
                zona("\\_TZ.THM0", 100.0),
                zona("\\_TZ.THM1", 500.0),
                zona("\\_TZ.THM2", 367.2),
            ]),
            Ok(vec![
                zona("\\_TZ.THM0", 100.0),
                zona("\\_TZ.THM1", 500.0),
                zona("\\_TZ.THM2", 367.2),
            ]),
            Err("nvml.dll tidak ada".to_string()),
            Err("nvml.dll tidak ada".to_string()),
            tanpa_pawnio(),
        )
        .map_err(|e| format!("susun: {}", e.as_str()))?;
        let mustahil = alasan_kosong(&suhu_dari(&s, 0)?.celsius);
        assert!(mustahil.contains("mustahil"), "{mustahil}");
        assert!(mustahil.contains("100"), "nilai Kelvin disebut: {mustahil}");
        let mustahil2 = alasan_kosong(&suhu_dari(&s, 1)?.celsius);
        assert!(mustahil2.contains("mustahil"), "{mustahil2}");
        assert_eq!(suhu_dari(&s, 2)?.celsius.value().copied(), Some(94.05));
        Ok(())
    }

    #[test]
    fn semua_medan_kosong_membawa_alasan() -> Result<(), Galat> {
        let s = susun(
            Ok(vec![zona("\\_TZ.THM0", 367.2)]),
            Ok(vec![zona("\\_TZ.THM0", 367.2)]),
            Err("nvml.dll tidak ada".to_string()),
            Err("nvml.dll tidak ada".to_string()),
            tanpa_pawnio(),
        )
        .map_err(|e| format!("susun: {}", e.as_str()))?;

        let kipas = alasan_kosong(&s.fans);
        assert!(
            kipas.contains("kipas") && kipas.contains("PawnIO"),
            "{kipas}"
        );
        let tegangan = alasan_kosong(&s.voltages);
        assert!(
            tegangan.contains("tegangan") && tegangan.contains("PawnIO"),
            "{tegangan}"
        );
        let throttling = alasan_kosong(&s.throttling);
        assert!(
            throttling.contains("throttling") && throttling.contains("PawnIO"),
            "{throttling}"
        );

        // Setiap bacaan suhu: nilai terbaca dengan sumber, atau tidak tersedia dengan alasan.
        let daftar = suhu_dari(&s, 0)
            .map(|_| ())
            .and_then(|()| match &s.temperatures {
                Value::Present { value, .. } => Ok(value),
                Value::Absent { reason } => Err(format!("{reason}").into()),
            })?;
        assert!(daftar.len() >= 4, "ACPI, NVML, ADL, IGCL: {}", daftar.len());
        for r in daftar {
            let teks = label(r);
            assert!(!teks.is_empty(), "label kosong");
            if r.celsius.is_available() {
                assert_eq!(r.celsius.quality(), Some(Quality::Reported), "{teks}");
                assert!(r.celsius.source().is_some(), "sumber {teks}");
            } else {
                assert!(!alasan_kosong(&r.celsius).is_empty(), "alasan {teks}");
            }
        }
        // GPU NVIDIA tidak ada: alasannya disebut, bukan nilai nol.
        let nvml = daftar
            .iter()
            .find(|r| label(r).contains("GPU NVIDIA (NVML)"))
            .ok_or("bacaan NVML harus ada")?;
        assert!(
            alasan_kosong(&nvml.celsius).contains("nvml.dll"),
            "{}",
            alasan_kosong(&nvml.celsius)
        );
        Ok(())
    }

    #[test]
    fn label_gpu_nvml_dan_alasan_adl_igcl() -> Result<(), Galat> {
        let s = susun(
            Ok(vec![zona("\\_TZ.THM0", 360.0)]),
            Ok(vec![zona("\\_TZ.THM0", 361.0)]),
            Ok(vec![gpu("GeForce RTX 3060", 52.5)]),
            Ok(vec![gpu("GeForce RTX 3060", 53.0)]),
            tanpa_pawnio(),
        )
        .map_err(|e| format!("susun: {}", e.as_str()))?;
        let g = suhu_dari(&s, 1)?;
        assert_eq!(label(g), "GPU NVIDIA (NVML): GeForce RTX 3060");
        assert_eq!(g.celsius.value().copied(), Some(52.5));
        assert_eq!(g.celsius.quality(), Some(Quality::Reported));
        let adl = suhu_dari(&s, 2)?;
        assert!(label(adl).contains("GPU AMD (ADL)"), "{}", label(adl));
        assert!(alasan_kosong(&adl.celsius).contains("belum didukung"));
        let igcl = suhu_dari(&s, 3)?;
        assert!(label(igcl).contains("GPU Intel (IGCL)"), "{}", label(igcl));
        assert!(alasan_kosong(&igcl.celsius).contains("belum didukung"));
        Ok(())
    }

    #[test]
    fn zona_acpi_kosong_memberi_alasan_dan_galat_bila_tanpa_gpu() {
        let hasil = susun(
            Ok(Vec::new()),
            Ok(Vec::new()),
            Err("nvml.dll tidak ada".to_string()),
            Err("nvml.dll tidak ada".to_string()),
            tanpa_pawnio(),
        );
        let Err(galat) = hasil else {
            panic!("tanpa zona dan tanpa GPU harus galat");
        };
        assert!(
            galat.as_str().contains("tidak melaporkan zona termal ACPI"),
            "{}",
            galat.as_str()
        );

        let s = susun(
            Ok(Vec::new()),
            Ok(Vec::new()),
            Ok(vec![gpu("GeForce MX150", 40.0)]),
            Ok(vec![gpu("GeForce MX150", 41.0)]),
            tanpa_pawnio(),
        );
        let Ok(s) = s else {
            panic!("mustahil: ada GPU");
        };
        let acpi = suhu_dari(&s, 0);
        let Ok(acpi) = acpi else {
            panic!("bacaan ACPI harus ada");
        };
        assert!(alasan_kosong(&acpi.celsius).contains("tidak melaporkan zona termal ACPI"));
    }

    #[test]
    fn pawnio_tidak_terpasang_memberi_alasan_dan_tautan() -> Result<(), Galat> {
        let s = susun(
            Ok(vec![zona("\\_TZ.THM0", 360.0)]),
            Ok(vec![zona("\\_TZ.THM0", 361.0)]),
            Err("nvml.dll tidak ada".to_string()),
            Err("nvml.dll tidak ada".to_string()),
            tanpa_pawnio(),
        )
        .map_err(|e| format!("susun: {}", e.as_str()))?;
        let daftar = match &s.temperatures {
            Value::Present { value, .. } => value,
            Value::Absent { reason } => return Err(format!("suhu tidak tersedia: {reason}").into()),
        };
        let pawnio = daftar
            .iter()
            .find(|r| label(r).contains("PawnIO"))
            .ok_or("bacaan PawnIO harus ada walau tanpa PawnIO")?;
        let alasan = alasan_kosong(&pawnio.celsius);
        assert!(alasan.contains("PawnIO"), "{alasan}");
        assert!(alasan.contains("https://pawnio.eu"), "{alasan}");
        let kipas = alasan_kosong(&s.fans);
        assert!(kipas.contains("https://pawnio.eu"), "{kipas}");
        let tegangan = alasan_kosong(&s.voltages);
        assert!(tegangan.contains("https://pawnio.eu"), "{tegangan}");
        let throttling = alasan_kosong(&s.throttling);
        assert!(throttling.contains("https://pawnio.eu"), "{throttling}");
        Ok(())
    }

    #[test]
    fn pawnio_terpasang_membaca_suhu_dan_throttling() -> Result<(), Galat> {
        let s = susun(
            Ok(vec![zona("\\_TZ.THM0", 360.0)]),
            Ok(vec![zona("\\_TZ.THM0", 361.0)]),
            Err("nvml.dll tidak ada".to_string()),
            Err("nvml.dll tidak ada".to_string()),
            pawnio_ok(Ok(70.0), true),
        )
        .map_err(|e| format!("susun: {}", e.as_str()))?;
        let daftar = match &s.temperatures {
            Value::Present { value, .. } => value,
            Value::Absent { reason } => return Err(format!("suhu tidak tersedia: {reason}").into()),
        };
        let pawnio = daftar
            .iter()
            .find(|r| label(r).contains("PawnIO"))
            .ok_or("bacaan PawnIO harus ada")?;
        assert_eq!(label(pawnio), "CPU (PawnIO MSR): suhu paket");
        assert_eq!(pawnio.celsius.value().copied(), Some(70.0));
        assert_eq!(pawnio.celsius.quality(), Some(Quality::Reported));
        assert!(
            pawnio
                .celsius
                .source()
                .is_some_and(|a| a.as_str().contains("PawnIO modul resmi IntelMSR")),
            "sumber PawnIO"
        );
        assert_eq!(s.throttling.value().copied(), Some(true));
        assert_eq!(s.throttling.quality(), Some(Quality::Reported));
        assert!(
            s.throttling
                .source()
                .is_some_and(|a| a.as_str().contains("PawnIO")),
            "sumber throttling PawnIO"
        );
        assert!(alasan_kosong(&s.fans).contains("belum didukung"));
        assert!(alasan_kosong(&s.voltages).contains("belum didukung"));
        Ok(())
    }

    #[test]
    fn pawnio_terpasang_gagal_membaca_tidak_menyembunyikan_alasan() -> Result<(), Galat> {
        let sebab = "ioctl_read_msr(0x1B1) gagal (0x80004005)".to_string();
        let s = susun(
            Ok(vec![zona("\\_TZ.THM0", 360.0)]),
            Ok(vec![zona("\\_TZ.THM0", 361.0)]),
            Err("nvml.dll tidak ada".to_string()),
            Err("nvml.dll tidak ada".to_string()),
            crate::pawnio::Bacaan {
                terpasang: true,
                sampel: Err(sebab),
            },
        )
        .map_err(|e| format!("susun: {}", e.as_str()))?;
        let daftar = match &s.temperatures {
            Value::Present { value, .. } => value,
            Value::Absent { reason } => return Err(format!("suhu tidak tersedia: {reason}").into()),
        };
        let pawnio = daftar
            .iter()
            .find(|r| label(r).contains("PawnIO"))
            .ok_or("bacaan PawnIO harus ada")?;
        let alasan = alasan_kosong(&pawnio.celsius);
        assert!(alasan.contains("ioctl_read_msr"), "{alasan}");
        let throttling = alasan_kosong(&s.throttling);
        assert!(throttling.contains("PawnIO"), "{throttling}");
        assert!(throttling.contains("ioctl_read_msr"), "{throttling}");
        assert!(alasan_kosong(&s.fans).contains("PawnIO terpasang"));
        Ok(())
    }

    #[test]
    fn pawnio_saja_cukup_untuk_bagian_terbaca() -> Result<(), Galat> {
        let s = susun(
            Err("zona termal ACPI tidak tersedia".to_string()),
            Err("zona termal ACPI tidak tersedia".to_string()),
            Err("nvml.dll tidak ada".to_string()),
            Err("nvml.dll tidak ada".to_string()),
            pawnio_ok(Ok(65.0), false),
        )
        .map_err(|e| format!("susun: {}", e.as_str()))?;
        let daftar = match &s.temperatures {
            Value::Present { value, .. } => value,
            Value::Absent { reason } => return Err(format!("suhu tidak tersedia: {reason}").into()),
        };
        assert!(
            daftar
                .iter()
                .any(|r| r.celsius.value().copied() == Some(65.0)),
            "suhu PawnIO harus terbaca"
        );
        assert_eq!(s.throttling.value().copied(), Some(false));
        Ok(())
    }

    #[test]
    fn kandidat_nvml_memakai_system32_dan_bukan_nama_telanjang() {
        let k = nvml::kandidat_modul_dari(Some(r"C:\Windows"), Some(r"C:\Program Files"), None);
        assert_eq!(
            k.first().map(String::as_str),
            Some(r"C:\Windows\System32\nvml.dll")
        );
        assert_eq!(
            k.len(),
            2,
            "folder ProgramFiles sama tidak diduplikasi: {k:?}"
        );
        assert!(
            k.iter()
                .all(|p| p.to_ascii_lowercase().contains("nvml.dll"))
        );
        assert!(
            !k.iter().any(|p| p.eq_ignore_ascii_case("nvml.dll")),
            "nama telanjang tidak boleh dipakai: {k:?}"
        );
        let kosong = nvml::kandidat_modul_dari(None, None, None);
        assert!(kosong.is_empty());
    }

    #[test]
    fn nama_gpu_tanpa_bacaan_tidak_mengarang_nama() {
        let kosong = nvml::nama_dari_buf(&[0u8; 96], 2);
        assert!(kosong.contains("#2"), "{kosong}");
        assert!(kosong.contains("tidak terbaca"), "{kosong}");
        assert!(!kosong.contains("GeForce"), "{kosong}");
        let isi = b"NVIDIA GeForce RTX 3060\0";
        assert_eq!(nvml::nama_dari_buf(isi, 0), "NVIDIA GeForce RTX 3060");
    }
}

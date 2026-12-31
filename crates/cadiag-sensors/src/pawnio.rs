//! PawnIO opsional (CD-017): deteksi, situs resmi, dan baca MSR saja.
//!
//! PawnIO adalah driver kernel pihak ketiga (<https://pawnio.eu/>) yang
//! dipasang **pengguna sendiri**; CADiag tidak pernah membundel, memasang,
//! atau menulis apa pun lewat driver itu. Keputusan lisensi lengkap ada di
//! bukti tugas CD-017 (`LISENSI-PAWNIO.md`).
//!
//! Yang dilakukan modul ini:
//!
//! - **Deteksi** tanpa memasang apa pun: kunci registry Uninstall
//!   `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\PawnIO`
//!   (`InstallLocation`), lalu cadangan `%ProgramW6432%\PawnIO` dan
//!   `%ProgramFiles%\PawnIO`; dianggap ada bila `PawnIOLib.dll` ada di sana.
//! - **Situs resmi**: [`SITUS_PAWNIO`] dan [`buka_situs_resmi`] untuk membuka
//!   <https://pawnio.eu/> di browser bawaan pengguna (dipanggil UI atas
//!   kehendak pengguna, bukan dari jalur baca sensor).
//! - **Baca saja**: `PawnIOLib.dll` dimuat dinamis dengan `LoadLibraryW`, lalu
//!   modul resmi bertanda tangan `IntelMSR` (versi 0.2.12, LGPL-2.1-or-later,
//!   ada di `assets/pawnio/`) dijalankan lewat `pawnio_open`/`pawnio_load`/
//!   `pawnio_execute`/`pawnio_close`. CADiag hanya memanggil
//!   `ioctl_read_msr` untuk MSR di daftar baca [`MSR_DIIZINKAN`] dan tidak
//!   pernah memanggil `ioctl_write_msr` atau fungsi tulis lain.
//! - **Tanpa PawnIO** semua tetap berjalan: fungsi ini hanya mengembalikan
//!   alasan yang menyebut PawnIO opsional dan tautan situs resminya.
//!
//! Nilai yang dibaca:
//!
//! - `IA32_PACKAGE_THERM_STATUS` (`0x1B1`): bit 0 (throttling termal aktif)
//!   dan bit 1 (log status termal); bit 16-22 = digital readout.
//! - `IA32_TEMPERATURE_TARGET` (`0x1A2`): bit 23-16 = TjMax (°C); suhu paket =
//!   TjMax - digital readout (SDM Intel Vol. 4).
//!
//! TjMax atau suhu di luar rentang wajar menjadi alasan, bukan angka nol.

use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::ptr;

use cadiag_model::Reason;

use crate::windows::lebar_utf16;
use crate::{SUHU_MAKS_C, SUHU_MIN_C, alasan};

/// Situs resmi PawnIO (unduhan dan penjelasan).
pub const SITUS_PAWNIO: &str = "https://pawnio.eu/";

/// Kunci registry Uninstall PawnIO (dokumentasi wiki PawnIO.Modules).
const KUNCI_UNINSTALL: &str = "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\PawnIO";
/// Nama nilai registry berisi lokasi pemasangan PawnIO.
const NILAI_LOKASI: &str = "InstallLocation";
/// Nama pustaka PawnIO yang dimuat dinamis.
const PAWNIO_DLL: &str = "PawnIOLib.dll";
/// `RRF_RT_REG_SZ` (winreg.h): hanya nilai string yang diterima.
const RRF_RT_REG_SZ: u32 = 0x0000_0002;
/// `HKLM` (winreg.h): kunci registry mesin lokal.
const HKLM: usize = 0x8000_0002;
/// Batas ukuran nilai registry yang mau dibaca, dalam bita.
const MAKS_NILAI_REG: u32 = 4096;

/// MSR `IA32_TEMPERATURE_TARGET`: TjMax di bit 23-16.
const MSR_TEMPERATURE_TARGET: u32 = 0x0000_01A2;
/// MSR `IA32_PACKAGE_THERM_STATUS`: bit status termal dan digital readout.
const MSR_PACKAGE_THERM_STATUS: u32 = 0x0000_01B1;
/// Daftar MSR yang boleh dibaca CADiag (hanya baca, tidak pernah tulis).
const MSR_DIIZINKAN: [u32; 2] = [MSR_TEMPERATURE_TARGET, MSR_PACKAGE_THERM_STATUS];
/// Nama fungsi modul IntelMSR yang dipanggil.
const IOCTL_BACA_MSR: &str = "ioctl_read_msr";
/// Rentang TjMax wajar dalam derajat Celsius.
const TJMAX_MIN_C: u32 = 50;
/// Rentang TjMax wajar dalam derajat Celsius.
const TJMAX_MAKS_C: u32 = 125;

/// Modul resmi bertanda tangan `IntelMSR.bin` versi 0.2.12 (LGPL-2.1-or-later).
///
/// Berkas tidak diubah; asal, versi, dan SHA-256 tercatat di
/// `assets/pawnio/README.md`.
const MODUL_INTEL_MSR: &[u8] = include_bytes!("../assets/pawnio/IntelMSR.bin");

/// Satu sampel bacaan PawnIO (hanya baca).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Sampel {
    /// Suhu paket CPU dalam derajat Celsius, atau alasan bila tidak terbaca.
    pub celsius: Result<f64, String>,
    /// Benar bila throttling termal terdeteksi (bit aktif atau log).
    pub throttling: bool,
}

/// Hasil deteksi dan pembacaan PawnIO untuk satu kali `baca()` sensor.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Bacaan {
    /// Benar bila PawnIO terpasang di PC ini (PawnIOLib.dll ditemukan).
    pub terpasang: bool,
    /// Sampel bacaan; `Err` berisi alasan yang menyebut sebabnya.
    pub sampel: Result<Sampel, String>,
}

/// Hasil deteksi pemasangan PawnIO.
struct Deteksi {
    terpasang: bool,
    lokasi: Option<PathBuf>,
    alasan: String,
}

/// Mendeteksi PawnIO lalu membaca satu sampel MSR bila memungkinkan.
///
/// Tidak pernah memasang driver, tidak menulis registry, dan tidak menjalankan
/// program luar. Bila PawnIO tidak ada, hasilnya `terpasang: false` dengan
/// alasan yang menyebut situs resminya.
pub(crate) fn baca() -> Bacaan {
    let det = deteksi();
    if !det.terpasang {
        return Bacaan {
            terpasang: false,
            sampel: Err(det.alasan),
        };
    }
    let Some(lokasi) = det.lokasi else {
        return Bacaan {
            terpasang: true,
            sampel: Err("PawnIO terpasang tetapi lokasi pemasangannya tidak ditemukan".to_string()),
        };
    };
    match PawnIo::muat(&lokasi) {
        Ok(unit) => {
            let sampel = unit.sampel();
            drop(unit);
            Bacaan {
                terpasang: true,
                sampel,
            }
        }
        Err(sebab) => Bacaan {
            terpasang: true,
            sampel: Err(sebab),
        },
    }
}

/// Deteksi pemasangan PawnIO lewat registry lalu folder bawaan installer.
fn deteksi() -> Deteksi {
    let mut kandidat: Vec<PathBuf> = Vec::new();
    if let Some(reg) = baca_reg_sz(KUNCI_UNINSTALL, NILAI_LOKASI) {
        kandidat.push(PathBuf::from(reg));
    }
    for var in ["ProgramW6432", "ProgramFiles"] {
        if let Some(dasar) = std::env::var_os(var) {
            kandidat.push(PathBuf::from(dasar).join("PawnIO"));
        }
    }
    if let Some(lokasi) = cari_lokasi(&kandidat) {
        return Deteksi {
            terpasang: true,
            lokasi: Some(lokasi),
            alasan: String::new(),
        };
    }
    Deteksi {
        terpasang: false,
        lokasi: None,
        alasan: format!(
            "PawnIO tidak terpasang atau PawnIOLib.dll tidak ada; PawnIO opsional dan dipasang manual dari {SITUS_PAWNIO} (CADiag tidak memasang driver)"
        ),
    }
}

/// Folder pertama yang memuat `PawnIOLib.dll`.
fn cari_lokasi(kandidat: &[PathBuf]) -> Option<PathBuf> {
    kandidat
        .iter()
        .find(|dir| dir.join(PAWNIO_DLL).is_file())
        .cloned()
}

/// Membaca nilai string registry (REG_SZ) dari `HKLM\<subkey>`.
fn baca_reg_sz(subkey: &str, nilai: &str) -> Option<String> {
    let sub = lebar_utf16(subkey);
    let nama = lebar_utf16(nilai);
    let mut ukuran: u32 = 0;
    // SAFETY: kunci dan nama UTF-16 berakhiran NUL; tanpa buffer hanya ukuran
    // yang ditulis Registry ke variabel milik kita.
    let status = unsafe {
        RegGetValueW(
            HKLM as *mut c_void,
            sub.as_ptr(),
            nama.as_ptr(),
            RRF_RT_REG_SZ,
            ptr::null_mut(),
            ptr::null_mut(),
            &mut ukuran,
        )
    };
    // ERROR_SUCCESS = 0, ERROR_MORE_DATA = 234.
    if (status != 0 && status != 234) || ukuran == 0 || ukuran > MAKS_NILAI_REG {
        return None;
    }
    let jumlah = (ukuran as usize).div_ceil(2);
    let mut buf: Vec<u16> = vec![0; jumlah];
    let mut ukuran_isi = ukuran;
    // SAFETY: buf cukup untuk `ukuran` bita sesuai jawaban Registry sebelumnya;
    // Registry menulis paling banyak ukuran_isi bita ke buffer milik kita.
    let status = unsafe {
        RegGetValueW(
            HKLM as *mut c_void,
            sub.as_ptr(),
            nama.as_ptr(),
            RRF_RT_REG_SZ,
            ptr::null_mut(),
            buf.as_mut_ptr().cast::<c_void>(),
            &mut ukuran_isi,
        )
    };
    if status != 0 {
        return None;
    }
    let panjang = ((ukuran_isi as usize) / 2).min(buf.len());
    let potong = buf.get(..panjang)?;
    let teks = String::from_utf16_lossy(potong);
    let teks = teks.trim_end_matches('\0').trim().to_string();
    if teks.is_empty() { None } else { Some(teks) }
}

/// Benar bila MSR ada di daftar baca CADiag (tidak pernah tulis).
fn msr_diizinkan(msr: u32) -> bool {
    MSR_DIIZINKAN.contains(&msr)
}

/// Throttling termal dari `IA32_PACKAGE_THERM_STATUS`: bit 0 (aktif) atau
/// bit 1 (log sejak terakhir dihapus).
fn throttling_terdeteksi(status_msr: u64) -> bool {
    (status_msr & 0b11) != 0
}

/// Suhu paket (°C) dari `IA32_TEMPERATURE_TARGET` dan
/// `IA32_PACKAGE_THERM_STATUS`, atau alasan nilai mustahil.
fn tafsir_suhu(tjmax_msr: u64, status_msr: u64) -> Result<f64, String> {
    let tjmax = u32::try_from((tjmax_msr >> 16) & 0xFF).unwrap_or(u32::MAX);
    if tjmax == 0 {
        return Err("MSR 0x1A2 tidak melaporkan TjMax (nilai 0)".to_string());
    }
    if !(TJMAX_MIN_C..=TJMAX_MAKS_C).contains(&tjmax) {
        return Err(format!(
            "TjMax {tjmax} °C dari MSR 0x1A2 di luar rentang wajar {TJMAX_MIN_C}..{TJMAX_MAKS_C} °C"
        ));
    }
    let digital = u32::try_from((status_msr >> 16) & 0x7F).unwrap_or(u32::MAX);
    let celsius = f64::from(tjmax) - f64::from(digital);
    if !(SUHU_MIN_C..=SUHU_MAKS_C).contains(&celsius) {
        return Err(format!(
            "suhu paket {celsius} °C di luar rentang wajar {SUHU_MIN_C}..{SUHU_MAKS_C} °C"
        ));
    }
    Ok(celsius)
}

/// Membuka situs resmi PawnIO di browser bawaan pengguna.
///
/// Hanya dipanggil UI atas kehendak pengguna; bukan bagian jalur baca sensor.
/// Di Windows memakai `ShellExecuteW` dengan operasi `open` dan URL [`SITUS_PAWNIO`].
pub fn buka_situs_resmi() -> Result<(), Reason> {
    let operasi = lebar_utf16("open");
    let url = lebar_utf16(SITUS_PAWNIO);
    // SAFETY: kedua string UTF-16 berakhiran NUL dan hidup selama panggilan;
    // parameter lain NULL/jendela 0 adalah perilaku baku ShellExecuteW.
    let hasil = unsafe {
        ShellExecuteW(
            ptr::null_mut(),
            operasi.as_ptr(),
            url.as_ptr(),
            ptr::null(),
            ptr::null(),
            1,
        )
    };
    if (hasil as usize) <= 32 {
        return Err(alasan(format!(
            "ShellExecuteW gagal membuka {SITUS_PAWNIO} (kode {})",
            hasil as usize
        )));
    }
    Ok(())
}

// SAFETY: tipe fungsi berikut mengikuti tanda tangan PawnIOLib.h; pemanggilannya
// hanya dari pembungkus kecil berkomentar SAFETY yang memeriksa hasilnya.
type FnBuka = unsafe extern "system" fn(*mut *mut c_void) -> i32;
type FnMuat = unsafe extern "system" fn(*mut c_void, *const u8, usize) -> i32;
type FnJalankan = unsafe extern "system" fn(
    *mut c_void,
    *const i8,
    *const u64,
    usize,
    *mut u64,
    usize,
    *mut usize,
) -> i32;
// SAFETY: tanda tangan `pawnio_close` mengikuti PawnIOLib.h.
type FnTutup = unsafe extern "system" fn(*mut c_void) -> i32;

// SAFETY: deklarasi FFI ini mengikuti tanda tangan resmi advapi32 (winreg.h);
// RegGetValueW hanya membaca nilai string dari registry.
#[link(name = "advapi32")]
unsafe extern "system" {
    fn RegGetValueW(
        hkey: *mut c_void,
        subkey: *const u16,
        nilai: *const u16,
        flags: u32,
        jenis: *mut u32,
        data: *mut c_void,
        ukuran: *mut u32,
    ) -> i32;
}

// SAFETY: deklarasi FFI ini mengikuti tanda tangan resmi kernel32 (libloaderapi.h);
// pustaka dimuat dari folder PawnIO milik pengguna dan fungsi diambil namanya.
#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(nama: *const u16) -> *mut c_void;
    fn GetProcAddress(modul: *mut c_void, nama: *const u8) -> *const c_void;
    fn FreeLibrary(modul: *mut c_void) -> i32;
}

// SAFETY: deklarasi FFI ini mengikuti tanda tangan resmi shell32 (shellapi.h);
// ShellExecuteW hanya dipanggil untuk membuka URL situs resmi atas kehendak pengguna.
#[link(name = "shell32")]
unsafe extern "system" {
    fn ShellExecuteW(
        jendela: *mut c_void,
        operasi: *const u16,
        berkas: *const u16,
        parameter: *const u16,
        direktori: *const u16,
        tampil: i32,
    ) -> *mut c_void;
}

/// `PawnIOLib` yang sudah dimuat beserta handle PawnIO terbuka.
///
/// Menutup handle dan membebaskan pustaka saat dibuang.
struct PawnIo {
    modul: *mut c_void,
    handle: *mut c_void,
    jalankan: FnJalankan,
    tutup: FnTutup,
}

impl Drop for PawnIo {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            // SAFETY: handle berasal dari pawnio_open yang berhasil dan ditutup sekali di sini.
            unsafe {
                (self.tutup)(self.handle);
            }
        }
        if !self.modul.is_null() {
            // SAFETY: modul dimuat LoadLibraryW di `muat` dan dibebaskan sekali di sini.
            unsafe {
                FreeLibrary(self.modul);
            }
        }
    }
}

impl PawnIo {
    /// Memuat `PawnIOLib.dll` dari folder PawnIO lalu membuka handle dan
    /// memuat modul resmi `IntelMSR`.
    fn muat(lokasi: &Path) -> Result<PawnIo, String> {
        let jalur = lokasi.join(PAWNIO_DLL);
        let teks_jalur = jalur.to_string_lossy();
        let lebar = lebar_utf16(&teks_jalur);
        // SAFETY: jalur UTF-16 berakhiran NUL milik kita; LoadLibraryW hanya membacanya.
        let modul = unsafe { LoadLibraryW(lebar.as_ptr()) };
        if modul.is_null() {
            return Err(format!("PawnIOLib.dll tidak bisa dimuat dari {teks_jalur}"));
        }

        macro_rules! wajib {
            ($nama:expr, $tipe:ty) => {
                match alamat(modul, $nama) {
                    Some(p) => {
                        // SAFETY: alamat dari GetProcAddress untuk fungsi bernama $nama;
                        // tanda tangannya mengikuti PawnIOLib.h resmi.
                        unsafe { std::mem::transmute::<*const c_void, $tipe>(p) }
                    }
                    None => {
                        // SAFETY: modul dimuat di atas dan belum dibebaskan pada jalur galat ini.
                        unsafe {
                            FreeLibrary(modul);
                        }
                        return Err(format!("PawnIOLib.dll tidak memuat fungsi {}", $nama));
                    }
                }
            };
        }

        let buka: FnBuka = wajib!("pawnio_open", FnBuka);
        let muat_modul: FnMuat = wajib!("pawnio_load", FnMuat);
        let jalankan: FnJalankan = wajib!("pawnio_execute", FnJalankan);
        let tutup: FnTutup = wajib!("pawnio_close", FnTutup);

        let mut handle: *mut c_void = ptr::null_mut();
        // SAFETY: buka adalah pawnio_open dari PawnIOLib.h; handle diisi milik kita.
        let status = unsafe { buka(&mut handle) };
        if status < 0 || handle.is_null() {
            // SAFETY: modul dimuat di atas dan belum dibebaskan pada jalur galat ini.
            unsafe {
                FreeLibrary(modul);
            }
            return Err(format!(
                "pawnio_open gagal (0x{:08X}); pastikan driver PawnIO resmi terpasang dan berjalan",
                status as u32
            ));
        }

        // SAFETY: handle sah dari pawnio_open; blob modul resmi hidup statis.
        let status = unsafe { muat_modul(handle, MODUL_INTEL_MSR.as_ptr(), MODUL_INTEL_MSR.len()) };
        if status < 0 {
            // SAFETY: handle sudah dibuka dan ditutup sekali di jalur galat ini; modul dimuat di atas.
            unsafe {
                tutup(handle);
                FreeLibrary(modul);
            }
            return Err(format!(
                "modul resmi PawnIO IntelMSR ditolak (0x{:08X}); CADiag hanya memakai modul resmi bertanda tangan untuk CPU Intel",
                status as u32
            ));
        }

        Ok(PawnIo {
            modul,
            handle,
            jalankan,
            tutup,
        })
    }

    /// Satu sampel suhu paket dan throttling lewat `ioctl_read_msr`.
    fn sampel(&self) -> Result<Sampel, String> {
        let status = self.baca_msr(MSR_PACKAGE_THERM_STATUS)?;
        let celsius = match self.baca_msr(MSR_TEMPERATURE_TARGET) {
            Ok(tjmax) => tafsir_suhu(tjmax, status),
            Err(sebab) => Err(sebab),
        };
        Ok(Sampel {
            celsius,
            throttling: throttling_terdeteksi(status),
        })
    }

    /// Membaca satu MSR lewat modul IntelMSR (`ioctl_read_msr`), hanya baca.
    fn baca_msr(&self, msr: u32) -> Result<u64, String> {
        if !msr_diizinkan(msr) {
            return Err(format!("MSR 0x{msr:X} tidak ada di daftar baca CADiag"));
        }
        let masukan: [u64; 1] = [u64::from(msr)];
        let mut keluaran: [u64; 1] = [0];
        let mut ditulis: usize = 0;
        // SAFETY: handle dan nama fungsi sah; masukan/keluaran buffer milik kita
        // berukuran sesuai kontrak ioctl_read_msr (in_size 1, out_size 1).
        let status = unsafe {
            (self.jalankan)(
                self.handle,
                c"ioctl_read_msr".as_ptr(),
                masukan.as_ptr(),
                1,
                keluaran.as_mut_ptr(),
                1,
                &mut ditulis,
            )
        };
        if status < 0 {
            return Err(format!(
                "{IOCTL_BACA_MSR}(0x{msr:X}) gagal (0x{:08X})",
                status as u32
            ));
        }
        if ditulis < 1 {
            return Err(format!(
                "{IOCTL_BACA_MSR}(0x{msr:X}) tidak menulis nilai (return_size {ditulis})"
            ));
        }
        match keluaran.first() {
            Some(nilai) => Ok(*nilai),
            None => Err(format!("{IOCTL_BACA_MSR}(0x{msr:X}) tanpa nilai")),
        }
    }
}

/// Alamat fungsi di modul, atau `None`.
fn alamat(modul: *mut c_void, nama: &str) -> Option<*const c_void> {
    let mut lebar: Vec<u8> = nama.bytes().collect();
    lebar.push(0);
    // SAFETY: nama fungsi ASCII berakhiran NUL; GetProcAddress hanya membacanya.
    let p = unsafe { GetProcAddress(modul, lebar.as_ptr()) };
    (!p.is_null()).then_some(p)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tjmax_msr(nilai: u32) -> u64 {
        u64::from(nilai) << 16
    }

    fn status_msr(digital: u32, bit: u64) -> u64 {
        (u64::from(digital) << 16) | bit
    }

    #[test]
    fn suhu_paket_dari_tjmax_dan_digital_readout() {
        assert_eq!(tafsir_suhu(tjmax_msr(100), status_msr(30, 0)), Ok(70.0));
        assert_eq!(tafsir_suhu(tjmax_msr(85), status_msr(0, 0)), Ok(85.0));
    }

    #[test]
    fn throttling_dari_bit_status_termal() {
        assert!(!throttling_terdeteksi(status_msr(30, 0)));
        assert!(throttling_terdeteksi(status_msr(30, 0b01)));
        assert!(throttling_terdeteksi(status_msr(30, 0b10)));
        assert!(throttling_terdeteksi(status_msr(30, 0b11)));
    }

    #[test]
    fn tjmax_nol_atau_tidak_wajar_menjadi_alasan() {
        let nol = tafsir_suhu(0, status_msr(30, 0));
        assert!(nol.is_err(), "TjMax 0 harus galat");
        if let Err(sebab) = nol {
            assert!(sebab.contains("0x1A2"), "sebab: {sebab}");
        }
        let kecil = tafsir_suhu(tjmax_msr(30), status_msr(0, 0));
        assert!(kecil.is_err(), "TjMax 30 di luar rentang");
        if let Err(sebab) = kecil {
            assert!(sebab.contains("TjMax"), "sebab: {sebab}");
        }
        let besar = tafsir_suhu(tjmax_msr(130), status_msr(0, 0));
        assert!(besar.is_err(), "TjMax 130 di luar rentang");
    }

    #[test]
    fn suhu_paket_di_luar_rentang_menjadi_alasan() {
        let hasil = tafsir_suhu(tjmax_msr(50), status_msr(127, 0));
        assert!(hasil.is_err(), "suhu -77 harus galat");
        if let Err(sebab) = hasil {
            assert!(sebab.contains("di luar rentang"), "sebab: {sebab}");
            assert!(sebab.contains("-77"), "sebab: {sebab}");
        }
    }

    #[test]
    fn daftar_baca_msr_hanya_dua_msr_termal() {
        assert!(msr_diizinkan(0x1A2));
        assert!(msr_diizinkan(0x1B1));
        assert!(!msr_diizinkan(0x19C));
        assert!(!msr_diizinkan(0x199));
        assert!(!msr_diizinkan(0x1A0));
    }

    #[test]
    fn situs_resmi_menunjuk_pawnio() {
        assert!(SITUS_PAWNIO.starts_with("https://pawnio.eu"));
    }

    #[test]
    fn cari_lokasi_memilih_folder_dengan_pawniolib() {
        let dasar = std::env::temp_dir().join(format!(
            "cadiag-pawnio-uji-{}-{}",
            std::process::id(),
            std::thread::current().name().unwrap_or("uji").len()
        ));
        let ada = dasar.join("ada");
        let kosong = dasar.join("kosong");
        let siap = std::fs::create_dir_all(&ada).is_ok()
            && std::fs::create_dir_all(&kosong).is_ok()
            && std::fs::write(ada.join(PAWNIO_DLL), b"uji").is_ok();
        assert!(siap, "folder uji sementara gagal disiapkan");
        assert_eq!(cari_lokasi(&[kosong.clone(), ada.clone()]), Some(ada));
        assert_eq!(cari_lokasi(&[kosong]), None);
        let _ = std::fs::remove_dir_all(&dasar);
    }
}

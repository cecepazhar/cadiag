//! Sumber data Windows: tabel SMBIOS, total RAM, dan bagian sistem operasi.
//!
//! Semua panggilan sistem di berkas ini hanya membaca: tabel firmware
//! (`GetSystemFirmwareTable`), status memori (`GlobalMemoryStatusEx`), versi
//! (`RtlGetVersion`), dan nilai registry `CurrentVersion`. Tidak ada satu pun
//! panggilan yang menulis ke disk, MSR, SMBus, atau firmware.

use std::ffi::c_void;
use std::ptr;

use cadiag_model::{Os, Reason, Value};

use crate::nilai::{alasan, sumber};

type Hkey = usize;

/// `RSMB` dalam little-endian: tanda penyedia `RawSMBIOSData`.
const SIG_RSMB: u32 = 0x5253_4D42;
const KEY_READ: u32 = 0x0002_0019;
const REG_SZ: u32 = 1;
const REG_EXPAND_SZ: u32 = 2;
const REG_DWORD: u32 = 4;
const SUBKUNCI: &str = "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion";

#[cfg(target_pointer_width = "64")]
const HKLM: Hkey = 0xFFFF_FFFF_8000_0002;
#[cfg(not(target_pointer_width = "64"))]
const HKLM: Hkey = 0x8000_0002;

/// Sumber total RAM.
pub const SUMBER_MEMORI_TOTAL: &str = "GlobalMemoryStatusEx.ullTotalPhys";

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetSystemFirmwareTable(sig: u32, id: u32, buf: *mut c_void, ukuran: u32) -> u32;
    fn GlobalMemoryStatusEx(status: *mut MemoryStatusEx) -> i32;
}

#[link(name = "ntdll")]
unsafe extern "system" {
    fn RtlGetVersion(info: *mut OsVersionInfoW) -> i32;
}

#[link(name = "advapi32")]
unsafe extern "system" {
    fn RegOpenKeyExW(kunci: Hkey, sub: *const u16, opsi: u32, akses: u32, hasil: *mut Hkey) -> i32;
    fn RegQueryValueExW(
        kunci: Hkey,
        nama: *const u16,
        cadang: *mut u32,
        jenis: *mut u32,
        data: *mut u8,
        panjang: *mut u32,
    ) -> i32;
    fn RegCloseKey(kunci: Hkey) -> i32;
}

#[repr(C)]
struct MemoryStatusEx {
    panjang: u32,
    beban_memori: u32,
    total_fisik: u64,
    fisik_tersedia: u64,
    total_halaman: u64,
    halaman_tersedia: u64,
    total_virtual: u64,
    virtual_tersedia: u64,
    extended_tersedia: u64,
}

#[repr(C)]
struct OsVersionInfoW {
    ukuran: u32,
    mayor: u32,
    minor: u32,
    build: u32,
    platform: u32,
    csd: [u16; 128],
}

/// Tabel `RawSMBIOSData` apa adanya.
///
/// Gagal bila Windows menolak memberi tabel (kode galat disebut di alasan).
pub fn tabel_smbios() -> Result<Vec<u8>, Reason> {
    // SAFETY: panggilan baca murni. Panggilan pertama dengan penunjuk nol
    // hanya menanyakan ukuran; tidak ada bita yang ditulis.
    let ukuran = unsafe { GetSystemFirmwareTable(SIG_RSMB, 0, ptr::null_mut(), 0) };
    if ukuran == 0 {
        return Err(alasan(format!(
            "GetSystemFirmwareTable('RSMB') gagal: {}",
            std::io::Error::last_os_error()
        )));
    }
    let mut buf = vec![0u8; ukuran as usize];
    // SAFETY: buffer milik kita sepanjang `ukuran` bita yang baru diminta;
    // API menulis paling banyak sepanjang itu dan mengembalikan jumlah bita.
    let dapat = unsafe { GetSystemFirmwareTable(SIG_RSMB, 0, buf.as_mut_ptr().cast(), ukuran) };
    if dapat == 0 {
        return Err(alasan(format!(
            "GetSystemFirmwareTable('RSMB') gagal: {}",
            std::io::Error::last_os_error()
        )));
    }
    if dapat > ukuran {
        return Err(alasan(
            "GetSystemFirmwareTable mengembalikan panjang melebihi buffer",
        ));
    }
    buf.truncate(dapat as usize);
    Ok(buf)
}

/// Total RAM fisik dalam byte.
pub fn memori_total() -> Result<u64, Reason> {
    let mut status = MemoryStatusEx {
        panjang: u32::try_from(std::mem::size_of::<MemoryStatusEx>()).unwrap_or(0),
        beban_memori: 0,
        total_fisik: 0,
        fisik_tersedia: 0,
        total_halaman: 0,
        halaman_tersedia: 0,
        total_virtual: 0,
        virtual_tersedia: 0,
        extended_tersedia: 0,
    };
    // SAFETY: `status` milik kita dengan `panjang` sesuai ukuran struct;
    // API hanya menulis isi struct itu.
    let ok = unsafe { GlobalMemoryStatusEx(&mut status) };
    if ok == 0 {
        return Err(alasan(format!(
            "GlobalMemoryStatusEx gagal: {}",
            std::io::Error::last_os_error()
        )));
    }
    Ok(status.total_fisik)
}

/// Versi Windows dari `RtlGetVersion`: (mayor, minor, build).
fn versi_windows() -> Option<(u32, u32, u32)> {
    let ukuran = u32::try_from(std::mem::size_of::<OsVersionInfoW>()).ok()?;
    let mut info = OsVersionInfoW {
        ukuran,
        mayor: 0,
        minor: 0,
        build: 0,
        platform: 0,
        csd: [0u16; 128],
    };
    // SAFETY: `info` milik kita dengan ukuran struct yang benar; API menulis
    // isi struct itu dan mengembalikan 0 bila berhasil.
    let rc = unsafe { RtlGetVersion(&mut info) };
    if rc != 0 {
        return None;
    }
    Some((info.mayor, info.minor, info.build))
}

/// String UTF-16 berakhiran nol untuk nama nilai registry.
fn lebar(teks: &str) -> Vec<u16> {
    teks.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Nilai registry apa adanya: jenis dan isinya.
fn reg_nilai(nama: &str) -> Option<(u32, Vec<u8>)> {
    let sub = lebar(SUBKUNCI);
    let mut kunci: Hkey = 0;
    // SAFETY: `sub` berakhiran nol dan hidup selama panggilan; `kunci` milik kita.
    let rc = unsafe { RegOpenKeyExW(HKLM, sub.as_ptr(), 0, KEY_READ, &mut kunci) };
    if rc != 0 || kunci == 0 {
        return None;
    }
    let nama_lebar = lebar(nama);
    let mut jenis: u32 = 0;
    let mut panjang: u32 = 0;
    // SAFETY: panggilan dengan penunjuk data nol hanya menanyakan panjang.
    let rc = unsafe {
        RegQueryValueExW(
            kunci,
            nama_lebar.as_ptr(),
            ptr::null_mut(),
            &mut jenis,
            ptr::null_mut(),
            &mut panjang,
        )
    };
    if rc != 0 || panjang == 0 || panjang > 65_536 {
        // SAFETY: `kunci` dibuka di atas dan belum ditutup.
        unsafe {
            RegCloseKey(kunci);
        }
        return None;
    }
    let mut isi = vec![0u8; panjang as usize];
    // SAFETY: buffer sepanjang `panjang` bita; API menulis paling banyak itu.
    let rc = unsafe {
        RegQueryValueExW(
            kunci,
            nama_lebar.as_ptr(),
            ptr::null_mut(),
            &mut jenis,
            isi.as_mut_ptr(),
            &mut panjang,
        )
    };
    // SAFETY: `kunci` masih sah dan hanya ditutup sekali di sini.
    unsafe {
        RegCloseKey(kunci);
    }
    if rc != 0 {
        return None;
    }
    isi.truncate(panjang as usize);
    Some((jenis, isi))
}

/// Nilai registry bertipe teks.
fn reg_teks(nama: &str) -> Option<String> {
    let (jenis, isi) = reg_nilai(nama)?;
    if jenis != REG_SZ && jenis != REG_EXPAND_SZ {
        return None;
    }
    let mut kata: Vec<u16> = Vec::with_capacity(isi.len() / 2);
    let (pasangan, _) = isi.as_chunks::<2>();
    for dua in pasangan {
        kata.push(u16::from_le_bytes(*dua));
    }
    let teks = String::from_utf16(&kata).ok()?;
    let teks = teks.trim_matches('\0').trim().to_string();
    (!teks.is_empty()).then_some(teks)
}

/// Nilai registry bertipe DWORD.
fn reg_u32(nama: &str) -> Option<u32> {
    let (jenis, isi) = reg_nilai(nama)?;
    if jenis != REG_DWORD || isi.len() < 4 {
        return None;
    }
    let mut kotak = [0u8; 4];
    kotak.copy_from_slice(isi.get(..4)?);
    Some(u32::from_le_bytes(kotak))
}

/// Nama pemasaran Windows; `ProductName` di Windows 11 masih tertulis
/// "Windows 10", jadi awalan disesuaikan dengan nomor build.
pub fn nama_windows(product: &str, build: u32) -> String {
    if build >= 22_000
        && let Some(sisa) = product.strip_prefix("Windows 10")
    {
        return format!("Windows 11{sisa}");
    }
    product.to_string()
}

/// Tanggal dan jam UTC dari detik epoch Unix, bentuk RFC 3339.
///
/// Contoh: `0` menjadi `1970-01-01T00:00:00Z`.
pub fn tanggal_utc(detik: i64) -> String {
    let hari = detik.div_euclid(86_400);
    let sisa = detik.rem_euclid(86_400);
    let (tahun, bulan, tanggal) = tanggal_dari_hari(hari);
    format!(
        "{tahun:04}-{bulan:02}-{tanggal:02}T{:02}:{:02}:{:02}Z",
        sisa / 3600,
        (sisa % 3600) / 60,
        sisa % 60
    )
}

/// (tahun, bulan, tanggal) dari jumlah hari sejak 1970-01-01.
///
/// Algoritma `civil_from_days` (Howard Hinnant); berlaku untuk semua tahun
/// Gregorian.
fn tanggal_dari_hari(hari: i64) -> (i64, u32, u32) {
    let z = hari + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097; // 0..=146096
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; // 0..=399
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // 0..=365
    let mp = (5 * doy + 2) / 153; // 0..=11
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let tahun = if m <= 2 { y + 1 } else { y };
    (tahun, m as u32, d as u32)
}

/// Bagian sistem operasi dari registry, `RtlGetVersion`, dan arsitektur proses.
pub fn sistem_operasi() -> Os {
    let versi = versi_windows();
    let build = versi.map(|v| v.2);

    let nama = match (reg_teks("ProductName"), versi) {
        (Some(produk), Some((_, _, b))) => Value::reported(
            nama_windows(&produk, b),
            sumber("registry CurrentVersion ProductName"),
        ),
        (Some(produk), None) => {
            Value::reported(produk, sumber("registry CurrentVersion ProductName"))
        }
        (None, Some((mayor, minor, _))) => {
            Value::reported(format!("Windows {mayor}.{minor}"), sumber("RtlGetVersion"))
        }
        (None, None) => Value::absent(alasan(
            "nama sistem operasi tidak terbaca dari registry maupun RtlGetVersion",
        )),
    };

    let versi_teks = match versi {
        Some((mayor, minor, build)) => {
            Value::reported(format!("{mayor}.{minor}.{build}"), sumber("RtlGetVersion"))
        }
        None => Value::absent(alasan("RtlGetVersion gagal dibaca")),
    };

    let build_teks = match build {
        Some(build) => Value::reported(build.to_string(), sumber("RtlGetVersion dwBuildNumber")),
        None => Value::absent(alasan("RtlGetVersion tidak memberi nomor build")),
    };

    let arsitektur = Value::reported(
        std::env::consts::ARCH.to_string(),
        sumber("std::env::consts::ARCH"),
    );

    let dipasang = match reg_u32("InstallDate") {
        Some(detik) => Value::reported(
            tanggal_utc(i64::from(detik)),
            sumber("registry CurrentVersion InstallDate (detik epoch)"),
        ),
        None => Value::absent(alasan("registry CurrentVersion tidak memuat InstallDate")),
    };

    Os {
        name: nama,
        version: versi_teks,
        build: build_teks,
        architecture: arsitektur,
        installed_at: dipasang,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nama_windows_11_disearahkan_dari_product_name() {
        assert_eq!(nama_windows("Windows 10 Pro", 19_045), "Windows 10 Pro");
        assert_eq!(nama_windows("Windows 10 Pro", 22_631), "Windows 11 Pro");
        assert_eq!(nama_windows("Windows 11 Home", 22_631), "Windows 11 Home");
    }

    #[test]
    fn tanggal_utc_epoch_dan_contoh() {
        assert_eq!(tanggal_utc(0), "1970-01-01T00:00:00Z");
        assert_eq!(tanggal_utc(1_700_000_000), "2023-11-14T22:13:20Z");
        // 2026-11-06T05:07:27Z
        assert_eq!(tanggal_utc(1_793_941_647), "2026-11-06T05:07:27Z");
        // Nilai InstallDate PC uji (2026-11-05T22:07:27Z = 06 Nov 05:07 WIB).
        assert_eq!(tanggal_utc(1_793_916_447), "2026-11-05T22:07:27Z");
        // Kabisat 2024-02-29.
        assert_eq!(tanggal_utc(1_709_164_800), "2024-02-29T00:00:00Z");
    }

    #[test]
    fn smbios_dan_memori_total_terbaca_di_windows() {
        let raw = tabel_smbios().unwrap_or_else(|e| panic!("tabel SMBIOS harus terbaca: {e}"));
        assert!(raw.len() > 32, "tabel terlalu pendek: {}", raw.len());
        let total = memori_total().unwrap_or_else(|e| panic!("total RAM harus terbaca: {e}"));
        assert!(total > 512 * 1024 * 1024, "total RAM tidak wajar: {total}");
    }

    #[test]
    fn sistem_operasi_terbaca_di_windows() {
        let os = sistem_operasi();
        let nama = os.name.value().cloned().unwrap_or_default();
        assert!(nama.contains("Windows"), "nama OS: {nama}");
        let versi = os.version.value().cloned().unwrap_or_default();
        assert!(
            versi.starts_with("10.") || versi.starts_with("6."),
            "versi: {versi}"
        );
        assert_eq!(
            os.architecture.value().map(String::as_str),
            Some(std::env::consts::ARCH)
        );
    }
}

//! Sumber data Windows: tabel SMBIOS, total RAM, bagian sistem operasi, GPU
//! lewat DXGI + registry kelas Display, dan EDID monitor lewat SetupAPI.
//!
//! Semua panggilan sistem di berkas ini hanya membaca: tabel firmware
//! (`GetSystemFirmwareTable`), status memori (`GlobalMemoryStatusEx`), versi
//! (`RtlGetVersion`), nilai registry, enumerasi adaptor DXGI, dan enumerasi
//! perangkat SetupAPI. Tidak ada satu pun panggilan yang menulis ke disk, MSR,
//! SMBus, atau firmware.

use std::ffi::c_void;
use std::ptr;

use cadiag_model::{GpuAdapter, Os, Reason, Value};

use crate::baterai::{MentahBaterai, laju_dari_status};
use crate::gpu::MentahEdid;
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
    fn CreateFileW(
        nama: *const u16,
        akses: u32,
        bagi: u32,
        keamanan: *mut c_void,
        buat: u32,
        atribut: u32,
        templat: *mut c_void,
    ) -> *mut c_void;
    fn DeviceIoControl(
        h: *mut c_void,
        kode: u32,
        masuk: *mut c_void,
        ukuran_masuk: u32,
        keluar: *mut c_void,
        ukuran_keluar: u32,
        kembali: *mut u32,
        tumpang: *mut c_void,
    ) -> i32;
    fn CloseHandle(h: *mut c_void) -> i32;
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
    fn RegEnumKeyExW(
        kunci: Hkey,
        indeks: u32,
        nama: *mut u16,
        panjang_nama: *mut u32,
        dicadangkan: *mut u32,
        kelas: *mut u16,
        panjang_kelas: *mut u32,
        terakhir_ditulis: *mut c_void,
    ) -> i32;
    fn RegCloseKey(kunci: Hkey) -> i32;
}

/// Kunci kelas Display (adaptor grafis) di registry.
const KELAS_DISPLAY: &str =
    "SYSTEM\\CurrentControlSet\\Control\\Class\\{4d36e968-e325-11ce-bfc1-08002be10318}";
/// Awalan kunci `Enum` tempat ID instans perangkat berada.
const AWALAN_ENUM: &str = "SYSTEM\\CurrentControlSet\\Enum\\";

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

/// Nilai registry apa adanya (jenis dan isinya) di bawah satu subkunci HKLM.
fn reg_nilai_sub(subkunci: &str, nama: &str) -> Option<(u32, Vec<u8>)> {
    let sub = lebar(subkunci);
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

/// Nilai registry apa adanya di bawah kunci `CurrentVersion`.
fn reg_nilai(nama: &str) -> Option<(u32, Vec<u8>)> {
    reg_nilai_sub(SUBKUNCI, nama)
}

/// Nilai registry bertipe teks di bawah satu subkunci HKLM.
fn reg_teks_sub(subkunci: &str, nama: &str) -> Option<String> {
    let (jenis, isi) = reg_nilai_sub(subkunci, nama)?;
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

/// Nilai registry bertipe teks di bawah kunci `CurrentVersion`.
fn reg_teks(nama: &str) -> Option<String> {
    reg_teks_sub(SUBKUNCI, nama)
}

/// Nilai registry bertipe DWORD di bawah kunci `CurrentVersion`.
fn reg_u32(nama: &str) -> Option<u32> {
    let (jenis, isi) = reg_nilai(nama)?;
    if jenis != REG_DWORD || isi.len() < 4 {
        return None;
    }
    let mut kotak = [0u8; 4];
    kotak.copy_from_slice(isi.get(..4)?);
    Some(u32::from_le_bytes(kotak))
}

/// Nama semua subkunci di bawah satu kunci HKLM, urut seperti registry.
fn reg_subkunci(subkunci: &str) -> Vec<String> {
    let sub = lebar(subkunci);
    let mut kunci: Hkey = 0;
    // SAFETY: `sub` berakhiran nol dan hidup selama panggilan; `kunci` milik kita.
    let rc = unsafe { RegOpenKeyExW(HKLM, sub.as_ptr(), 0, KEY_READ, &mut kunci) };
    if rc != 0 || kunci == 0 {
        return Vec::new();
    }
    let mut hasil = Vec::new();
    for indeks in 0..1024u32 {
        let mut nama = [0u16; 256];
        let mut panjang: u32 = 256;
        // SAFETY: buffer 256 u16 milik kita; `panjang` menyatakan kapasitasnya
        // dan diisi jumlah karakter nama; argumen lain boleh nol.
        let rc = unsafe {
            RegEnumKeyExW(
                kunci,
                indeks,
                nama.as_mut_ptr(),
                &mut panjang,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
            )
        };
        if rc != 0 {
            break;
        }
        let ukuran = usize::try_from(panjang).unwrap_or(0).min(nama.len());
        hasil.push(String::from_utf16_lossy(nama.get(..ukuran).unwrap_or(&[])));
    }
    // SAFETY: `kunci` dibuka di atas dan belum ditutup.
    unsafe {
        RegCloseKey(kunci);
    }
    hasil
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

/// GUID 16 bita untuk argumen COM dan SetupAPI.
#[repr(C)]
#[derive(Clone, Copy)]
struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

impl Guid {
    /// GUID nol untuk diisi API.
    fn kosong() -> Guid {
        Guid {
            data1: 0,
            data2: 0,
            data3: 0,
            data4: [0; 8],
        }
    }
}

/// `IID_IDXGIFactory1`.
const IID_IDXGIFACTORY1: Guid = Guid {
    data1: 0x770a_ae78,
    data2: 0xf26f,
    data3: 0x4dba,
    data4: [0xa8, 0x29, 0x25, 0x3c, 0x83, 0xd1, 0xb3, 0x87],
};

/// `GUID_DEVCLASS_MONITOR`.
const GUID_KELAS_MONITOR: Guid = Guid {
    data1: 0x4d36_e96e,
    data2: 0xe325,
    data3: 0x11ce,
    data4: [0xbf, 0xc1, 0x08, 0x00, 0x2b, 0xe1, 0x03, 0x18],
};

/// `DXGI_ADAPTER_DESC1` (dxgi.h): nama adaptor dan memori khusus GPU.
#[repr(C)]
struct DeskripsiAdaptor1 {
    deskripsi: [u16; 128],
    vendor_id: u32,
    device_id: u32,
    sub_sys_id: u32,
    revisi: u32,
    memori_video: usize,
    memori_sistem: usize,
    memori_bagi: usize,
    luid_low: u32,
    luid_tinggi: i32,
    bendera: u32,
}

/// Deskripsi adaptor kosong untuk diisi DXGI.
fn deskripsi_kosong() -> DeskripsiAdaptor1 {
    DeskripsiAdaptor1 {
        deskripsi: [0; 128],
        vendor_id: 0,
        device_id: 0,
        sub_sys_id: 0,
        revisi: 0,
        memori_video: 0,
        memori_sistem: 0,
        memori_bagi: 0,
        luid_low: 0,
        luid_tinggi: 0,
        bendera: 0,
    }
}

/// `SP_DEVINFO_DATA` (setupapi.h).
#[repr(C)]
struct SpDevinfoData {
    cb_size: u32,
    class_guid: Guid,
    dev_inst: u32,
    reserved: usize,
}

#[link(name = "dxgi")]
unsafe extern "system" {
    fn CreateDXGIFactory1(riid: *const Guid, pp_factory: *mut *mut c_void) -> i32;
}

#[link(name = "setupapi")]
unsafe extern "system" {
    fn SetupDiGetClassDevsW(
        class_guid: *const Guid,
        enumerator: *const u16,
        hwnd_parent: *mut c_void,
        flags: u32,
    ) -> *mut c_void;
    fn SetupDiEnumDeviceInfo(
        dev_info_set: *mut c_void,
        member_index: u32,
        dev_info_data: *mut SpDevinfoData,
    ) -> i32;
    fn SetupDiGetDeviceInstanceIdW(
        dev_info_set: *mut c_void,
        dev_info_data: *mut SpDevinfoData,
        device_instance_id: *mut u16,
        device_instance_id_size: u32,
        required_size: *mut u32,
    ) -> i32;
    fn SetupDiDestroyDeviceInfoList(dev_info_set: *mut c_void) -> i32;
    fn SetupDiEnumDeviceInterfaces(
        dev_info_set: *mut c_void,
        dev_info_data: *mut c_void,
        interface_class: *const Guid,
        member_index: u32,
        device_interface_data: *mut SpDeviceInterfaceData,
    ) -> i32;
    fn SetupDiGetDeviceInterfaceDetailW(
        dev_info_set: *mut c_void,
        device_interface_data: *mut SpDeviceInterfaceData,
        detail_data: *mut c_void,
        detail_data_size: u32,
        required_size: *mut u32,
        dev_info_data: *mut c_void,
    ) -> i32;
}

/// `SP_DEVICE_INTERFACE_DATA` (setupapi.h).
#[repr(C)]
struct SpDeviceInterfaceData {
    cb_size: u32,
    interface_class_guid: Guid,
    flags: u32,
    reserved: usize,
}

/// Penunjuk fungsi ke-`indeks` dari tabel virtual objek COM.
///
/// Pemanggil wajib memastikan `objek` menunjuk objek COM yang sah untuk
/// antarmuka dengan tata letak tabel yang dipakai dan `indeks` ada di dalam
/// tabel itu.
unsafe fn slot_vtable(objek: *mut c_void, indeks: usize) -> *const c_void {
    // SAFETY: objek COM selalu diawali penunjuk ke tabel fungsi virtual.
    let tabel = unsafe { *objek.cast::<*const *const c_void>() };
    // SAFETY: `indeks` berada di dalam tabel antarmuka yang diminta pemanggil.
    unsafe { *tabel.add(indeks) }
}

/// Satu adaptor grafis menurut DXGI.
#[derive(Debug, Clone, PartialEq, Eq)]
struct AdaptorDxgi {
    nama: String,
    vendor_id: u32,
    device_id: u32,
    memori_video: u64,
}

/// Daftar adaptor grafis lewat DXGI (`EnumAdapters1` lalu `GetDesc1`).
///
/// Keduanya hanya membaca; tidak ada pembuatan device atau swap chain.
fn adaptor_dxgi() -> Result<Vec<AdaptorDxgi>, Reason> {
    let mut pabrik: *mut c_void = ptr::null_mut();
    // SAFETY: `CreateDXGIFactory1` dengan IID tetap dan penunjuk keluaran milik
    // kita; mengembalikan HRESULT dan objek COM baru bila berhasil.
    let hr = unsafe { CreateDXGIFactory1(&IID_IDXGIFACTORY1, &mut pabrik) };
    if hr < 0 || pabrik.is_null() {
        return Err(alasan(format!(
            "CreateDXGIFactory1 gagal: {:#010x}",
            u32::from_ne_bytes(hr.to_ne_bytes())
        )));
    }

    let mut hasil = Vec::new();
    for indeks in 0..64u32 {
        let mut adaptor: *mut c_void = ptr::null_mut();
        // SAFETY: `pabrik` adalah IDXGIFactory1 yang sah; slot 12 adalah
        // `EnumAdapters1(this, UINT, IDXGIAdapter1**)`.
        let hr = unsafe {
            let ambil: extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32 =
                std::mem::transmute(slot_vtable(pabrik, 12));
            ambil(pabrik, indeks, &mut adaptor)
        };
        if hr != 0 || adaptor.is_null() {
            // DXGI_ERROR_NOT_FOUND dan galat lain mengakhiri daftar.
            break;
        }
        let mut desc = deskripsi_kosong();
        // SAFETY: `adaptor` adalah IDXGIAdapter1 yang sah; slot 10 adalah
        // `GetDesc1(this, DXGI_ADAPTER_DESC1*)` dengan struct sesuai header.
        let hr = unsafe {
            let ambil: extern "system" fn(*mut c_void, *mut DeskripsiAdaptor1) -> i32 =
                std::mem::transmute(slot_vtable(adaptor, 10));
            ambil(adaptor, &mut desc)
        };
        // SAFETY: `adaptor` sah dan hanya dilepas sekali di sini.
        unsafe {
            let lepas: extern "system" fn(*mut c_void) -> u32 =
                std::mem::transmute(slot_vtable(adaptor, 2));
            lepas(adaptor);
        }
        if hr == 0 {
            // DXGI_ADAPTER_FLAG_SOFTWARE (2): renderer perangkat lunak, bukan GPU.
            if desc.bendera & 0x2 != 0 {
                continue;
            }
            let akhir = desc
                .deskripsi
                .iter()
                .position(|c| *c == 0)
                .unwrap_or(desc.deskripsi.len());
            let nama = String::from_utf16_lossy(desc.deskripsi.get(..akhir).unwrap_or(&[]));
            hasil.push(AdaptorDxgi {
                nama: nama.trim().to_string(),
                vendor_id: desc.vendor_id,
                device_id: desc.device_id,
                memori_video: desc.memori_video as u64,
            });
        }
    }
    // SAFETY: `pabrik` sah dan hanya dilepas sekali di sini.
    unsafe {
        let lepas: extern "system" fn(*mut c_void) -> u32 =
            std::mem::transmute(slot_vtable(pabrik, 2));
        lepas(pabrik);
    }
    Ok(hasil)
}

/// Data driver grafis dari registry kelas Display untuk satu ID PCI.
struct InfoDisplay {
    pembuat: Option<String>,
    versi: Option<String>,
}

/// Mencari subkunci kelas Display yang `MatchingDeviceId`-nya cocok `pola`.
fn info_display_pci(pola: &str) -> Option<InfoDisplay> {
    let pola_besar = pola.to_uppercase();
    for anak in reg_subkunci(KELAS_DISPLAY) {
        let sub = format!("{KELAS_DISPLAY}\\{anak}");
        let Some(cocok) = reg_teks_sub(&sub, "MatchingDeviceId") else {
            continue;
        };
        if !cocok.to_uppercase().starts_with(&pola_besar) {
            continue;
        }
        return Some(InfoDisplay {
            pembuat: reg_teks_sub(&sub, "ProviderName"),
            versi: reg_teks_sub(&sub, "DriverVersion"),
        });
    }
    None
}

/// Satu adaptor model dari DXGI dan registry kelas Display.
fn adaptor_dari_dxgi(a: AdaptorDxgi) -> GpuAdapter {
    let pola = format!("PCI\\VEN_{:04X}&DEV_{:04X}", a.vendor_id, a.device_id);
    let info = info_display_pci(&pola);
    let name = if a.nama.trim().is_empty() {
        Value::absent(alasan("DXGI tidak memberi nama adaptor"))
    } else {
        Value::reported(a.nama, sumber("DXGI IDXGIAdapter1::GetDesc1 (Description)"))
    };
    let vendor = match info.as_ref().and_then(|i| i.pembuat.clone()) {
        Some(p) => Value::reported(p, sumber("registry kelas Display ProviderName")),
        None => Value::absent(alasan(format!(
            "registry kelas Display tidak memuat ProviderName untuk {pola}"
        ))),
    };
    let vram_bytes = Value::reported(
        a.memori_video,
        sumber("DXGI IDXGIAdapter1::GetDesc1 (DedicatedVideoMemory)"),
    );
    let driver_version = match info.and_then(|i| i.versi) {
        Some(v) => Value::reported(v, sumber("registry kelas Display DriverVersion")),
        None => Value::absent(alasan(format!(
            "registry kelas Display tidak memuat DriverVersion untuk {pola}"
        ))),
    };
    GpuAdapter {
        name,
        vendor,
        vram_bytes,
        driver_version,
    }
}

/// Bagian GPU: adaptor grafis yang dilaporkan DXGI dan registry kelas Display.
pub fn adaptor_gpu() -> Result<Vec<GpuAdapter>, Reason> {
    let daftar = adaptor_dxgi()?;
    if daftar.is_empty() {
        return Err(alasan("DXGI tidak melaporkan adaptor grafis"));
    }
    Ok(daftar.into_iter().map(adaptor_dari_dxgi).collect())
}

/// ID instans semua perangkat kelas Monitor yang sedang hadir (SetupAPI).
fn monitor_hadir() -> Result<Vec<String>, Reason> {
    const DIGCF_PRESENT: u32 = 0x02;
    // SAFETY: argumen kelas berisi GUID tetap; enumerator dan induk jendela nol
    // sah untuk enumerasi global. Hasilnya HDEVINFO yang harus dimusnahkan.
    let set = unsafe {
        SetupDiGetClassDevsW(
            &GUID_KELAS_MONITOR,
            ptr::null(),
            ptr::null_mut(),
            DIGCF_PRESENT,
        )
    };
    if set.is_null() || set as isize == -1 {
        return Err(alasan(format!(
            "SetupDiGetClassDevsW gagal: {}",
            std::io::Error::last_os_error()
        )));
    }
    let mut hasil = Vec::new();
    for indeks in 0..256u32 {
        let mut data = SpDevinfoData {
            cb_size: u32::try_from(std::mem::size_of::<SpDevinfoData>()).unwrap_or(0),
            class_guid: Guid::kosong(),
            dev_inst: 0,
            reserved: 0,
        };
        // SAFETY: `set` sah; `data` milik kita dengan `cb_size` benar.
        let ok = unsafe { SetupDiEnumDeviceInfo(set, indeks, &mut data) };
        if ok == 0 {
            break;
        }
        let mut buf = [0u16; 512];
        let mut perlu: u32 = 0;
        // SAFETY: buffer 512 u16 dan ukurannya dikirim benar; `perlu` milik kita.
        let ok = unsafe {
            SetupDiGetDeviceInstanceIdW(set, &mut data, buf.as_mut_ptr(), 512, &mut perlu)
        };
        if ok == 0 || perlu == 0 {
            continue;
        }
        let ukuran = usize::try_from(perlu).unwrap_or(0).min(buf.len());
        let akhir = buf
            .get(..ukuran)
            .and_then(|s| s.iter().position(|c| *c == 0))
            .unwrap_or(ukuran);
        hasil.push(String::from_utf16_lossy(buf.get(..akhir).unwrap_or(&[])));
    }
    // SAFETY: `set` dibuat di sini dan belum dimusnahkan.
    unsafe {
        SetupDiDestroyDeviceInfoList(set);
    }
    Ok(hasil)
}

/// EDID semua monitor yang sedang hadir, dibaca dari registry Device Parameters.
///
/// ID instans hanya dipakai untuk mencari kuncinya dan tidak dimasukkan ke
/// alasan atau data.
pub fn monitor_edid() -> Result<Vec<MentahEdid>, Reason> {
    let mut instans = monitor_hadir()?;
    instans.sort();
    let mut hasil = Vec::new();
    for id in instans {
        let sub = format!("{AWALAN_ENUM}{id}\\Device Parameters");
        match reg_nilai_sub(&sub, "EDID") {
            Some((_, isi)) if !isi.is_empty() => hasil.push(MentahEdid::Ada(isi)),
            _ => hasil.push(MentahEdid::Gagal(
                "nilai EDID tidak ada di registry Device Parameters monitor".to_string(),
            )),
        }
    }
    Ok(hasil)
}

// ---------------------------------------------------------------------------
// Baterai: IOCTL_BATTERY_QUERY_TAG / _INFORMATION / _STATUS (baca saja)
// ---------------------------------------------------------------------------

/// `GUID_DEVCLASS_BATTERY` (BatClass.h): kelas perangkat baterai.
const GUID_KELAS_BATERAI: Guid = Guid {
    data1: 0x7263_1e54,
    data2: 0x78a4,
    data3: 0x11d0,
    data4: [0xbc, 0xf7, 0x00, 0xaa, 0x00, 0xb7, 0xb3, 0x2a],
};

/// `CTL_CODE(FILE_DEVICE_BATTERY=0x29, 0x10, METHOD_BUFFERED, FILE_READ_ACCESS)`.
const IOCTL_BATTERY_QUERY_TAG: u32 = 0x0029_4040;
/// `CTL_CODE(FILE_DEVICE_BATTERY, 0x11, METHOD_BUFFERED, FILE_READ_ACCESS)`.
const IOCTL_BATTERY_QUERY_INFORMATION: u32 = 0x0029_4044;
/// `CTL_CODE(FILE_DEVICE_BATTERY, 0x12, METHOD_BUFFERED, FILE_READ_ACCESS)`.
const IOCTL_BATTERY_QUERY_STATUS: u32 = 0x0029_4048;
/// `BatteryInformation` (informasi kapasitas dan siklus).
const TINGKAT_INFORMASI: u32 = 0;
/// `BatteryDeviceName` (nama perangkat, UTF-16).
const TINGKAT_NAMA: u32 = 4;
/// `BATTERY_CAPACITY_RELATIVE`: kapasitas dan laju dalam satuan relatif.
const KAPASITAS_RELATIF: u32 = 0x4000_0000;
/// `DIGCF_PRESENT | DIGCF_DEVICEINTERFACE`.
const DIGCF_BATERAI: u32 = 0x02 | 0x10;
/// `GENERIC_READ`: handle hanya dibuka untuk membaca.
const AKSES_BACA: u32 = 0x8000_0000;
/// `FILE_SHARE_READ | FILE_SHARE_WRITE`.
const BAGI_BACA_TULIS: u32 = 0x0000_0007;
/// `OPEN_EXISTING`.
const BUKA_YANG_ADA: u32 = 3;

/// Isi `BATTERY_INFORMATION` yang dipakai bagian baterai.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct InfoBaterai {
    capabilities: u32,
    design: u32,
    full: u32,
    cycles: u32,
}

/// Isi `BATTERY_STATUS` apa adanya.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct StatusBaterai {
    power_state: u32,
    capacity: u32,
    voltage: u32,
    rate: i32,
}

/// Angka little-endian 32 bit dari bita ke-`posisi`.
fn baca_u32_le(bit: &[u8], posisi: usize) -> Option<u32> {
    let potong = bit.get(posisi..posisi.checked_add(4)?)?;
    let mut kotak = [0u8; 4];
    kotak.copy_from_slice(potong);
    Some(u32::from_le_bytes(kotak))
}

/// Angka bertanda little-endian 32 bit dari bita ke-`posisi`.
fn baca_i32_le(bit: &[u8], posisi: usize) -> Option<i32> {
    let potong = bit.get(posisi..posisi.checked_add(4)?)?;
    let mut kotak = [0u8; 4];
    kotak.copy_from_slice(potong);
    Some(i32::from_le_bytes(kotak))
}

/// Menulis angka little-endian 32 bit pada bita ke-`posisi`.
fn tulis_u32_le(buf: &mut [u8], posisi: usize, nilai: u32) {
    if let Some(bagian) = buf.get_mut(posisi..posisi.saturating_add(4)) {
        bagian.copy_from_slice(&nilai.to_le_bytes());
    }
}

/// Menafsirkan `BATTERY_INFORMATION` (36 bita). Terpotong atau kurang: `None`.
///
/// Tata letak (Poclass.h): Capabilities 0, Technology 4, Reserved 5..8,
/// Chemistry 8, DesignedCapacity 12, FullChargedCapacity 16, DefaultAlert1 20,
/// DefaultAlert2 24, CriticalBias 28, CycleCount 32.
fn informasi_dari_bit(bit: &[u8]) -> Option<InfoBaterai> {
    if bit.len() < 36 {
        return None;
    }
    Some(InfoBaterai {
        capabilities: baca_u32_le(bit, 0)?,
        design: baca_u32_le(bit, 12)?,
        full: baca_u32_le(bit, 16)?,
        cycles: baca_u32_le(bit, 32)?,
    })
}

/// Menafsirkan `BATTERY_STATUS` (16 bita). Terpotong: `None`.
fn status_dari_bit(bit: &[u8]) -> Option<StatusBaterai> {
    if bit.len() < 16 {
        return None;
    }
    Some(StatusBaterai {
        power_state: baca_u32_le(bit, 0)?,
        capacity: baca_u32_le(bit, 4)?,
        voltage: baca_u32_le(bit, 8)?,
        rate: baca_i32_le(bit, 12)?,
    })
}

/// Teks UTF-16 berakhiran nol dari bita ke-`mulai`.
fn utf16_dari_bit(bit: &[u8], mulai: usize) -> String {
    let (pasangan, _) = bit.get(mulai..).unwrap_or(&[]).as_chunks::<2>();
    let mut kata: Vec<u16> = Vec::with_capacity(pasangan.len());
    for dua in pasangan {
        let k = u16::from_le_bytes(*dua);
        if k == 0 {
            break;
        }
        kata.push(k);
    }
    String::from_utf16_lossy(&kata)
}

/// `DevicePath` semua antarmuka baterai yang hadir (SetupAPI).
///
/// Jalur dipakai hanya untuk membuka perangkat dan tidak masuk ke data atau
/// alasan.
fn jalur_baterai() -> Result<Vec<String>, Reason> {
    // SAFETY: GUID tetap; enumerator dan induk jendela nol sah untuk enumerasi
    // global. Hasilnya HDEVINFO yang dimusnahkan di akhir fungsi.
    let set = unsafe {
        SetupDiGetClassDevsW(
            &GUID_KELAS_BATERAI,
            ptr::null(),
            ptr::null_mut(),
            DIGCF_BATERAI,
        )
    };
    if set.is_null() || set as isize == -1 {
        return Err(alasan(format!(
            "SetupDiGetClassDevsW (kelas Battery) gagal: {}",
            std::io::Error::last_os_error()
        )));
    }
    let mut hasil = Vec::new();
    for indeks in 0..64u32 {
        let mut did = SpDeviceInterfaceData {
            cb_size: u32::try_from(std::mem::size_of::<SpDeviceInterfaceData>()).unwrap_or(0),
            interface_class_guid: Guid::kosong(),
            flags: 0,
            reserved: 0,
        };
        // SAFETY: `set` sah; `did` milik kita dengan `cb_size` benar. Enumerasi
        // berhenti saat tidak ada lagi antarmuka (ERROR_NO_MORE_ITEMS).
        let ok = unsafe {
            SetupDiEnumDeviceInterfaces(set, ptr::null_mut(), &GUID_KELAS_BATERAI, indeks, &mut did)
        };
        if ok == 0 {
            break;
        }
        let mut perlu: u32 = 0;
        // SAFETY: panggilan dengan penunjuk data nol hanya menanyakan ukuran.
        unsafe {
            SetupDiGetDeviceInterfaceDetailW(
                set,
                &mut did,
                ptr::null_mut(),
                0,
                &mut perlu,
                ptr::null_mut(),
            );
        }
        if perlu == 0 || perlu > 8192 {
            continue;
        }
        let mut buf = vec![0u8; perlu as usize];
        // `SP_DEVICE_INTERFACE_DETAIL_DATA_W::cbSize` = 8 bita di 64-bit, 6 di
        // 32-bit (struct dengan padding yang sama dengan versi C).
        let kepala: u32 = if cfg!(target_pointer_width = "64") {
            8
        } else {
            6
        };
        tulis_u32_le(&mut buf, 0, kepala);
        // SAFETY: buffer sepanjang `perlu` bita; API menulis `DevicePath` UTF-16
        // tepat setelah `cbSize`.
        let ok = unsafe {
            SetupDiGetDeviceInterfaceDetailW(
                set,
                &mut did,
                buf.as_mut_ptr().cast(),
                perlu,
                &mut perlu,
                ptr::null_mut(),
            )
        };
        if ok == 0 {
            continue;
        }
        let jalur = utf16_dari_bit(&buf, 4);
        if !jalur.is_empty() {
            hasil.push(jalur);
        }
    }
    // SAFETY: `set` dibuat di atas dan belum dimusnahkan.
    unsafe {
        SetupDiDestroyDeviceInfoList(set);
    }
    Ok(hasil)
}

/// Permintaan `IOCTL_BATTERY_QUERY_INFORMATION`; jumlah bita yang dikembalikan.
///
/// `keluar` harus cukup untuk tingkat informasi yang diminta.
fn kueri_informasi(h: *mut c_void, tag: u32, tingkat: u32, keluar: &mut [u8]) -> Option<u32> {
    let mut masuk = [0u8; 12];
    tulis_u32_le(&mut masuk, 0, tag);
    tulis_u32_le(&mut masuk, 4, tingkat);
    let mut kembali: u32 = 0;
    let ukuran = u32::try_from(keluar.len()).unwrap_or(0);
    // SAFETY: `masuk` 12 bita (BATTERY_QUERY_INFORMATION: tag, tingkat, AtRate
    // nol) dan `keluar` milik kita sepanjang `ukuran`. IOCTL ini hanya membaca.
    let ok = unsafe {
        DeviceIoControl(
            h,
            IOCTL_BATTERY_QUERY_INFORMATION,
            masuk.as_mut_ptr().cast(),
            12,
            keluar.as_mut_ptr().cast(),
            ukuran,
            &mut kembali,
            ptr::null_mut(),
        )
    };
    (ok != 0 && kembali > 0).then_some(kembali)
}

/// Satu baterai dari handle yang sudah dibuka.
///
/// Semua kueri hanya membaca. Alasan yang disimpan tidak memuat jalur
/// perangkat, hanya pesan Windows.
fn baterai_dari_handle(h: *mut c_void) -> MentahBaterai {
    let mut tunggu: u32 = 0;
    let mut tag: u32 = 0;
    let mut kembali: u32 = 0;
    // SAFETY: masukan 4 bita (waktu tunggu 0 ms), keluaran 4 bita (tag); dua
    // buffer milik kita. IOCTL ini hanya membaca tag.
    let ok = unsafe {
        DeviceIoControl(
            h,
            IOCTL_BATTERY_QUERY_TAG,
            (&mut tunggu as *mut u32).cast(),
            4,
            (&mut tag as *mut u32).cast(),
            4,
            &mut kembali,
            ptr::null_mut(),
        )
    };
    if ok == 0 || kembali < 4 || tag == 0 {
        return MentahBaterai {
            alasan_info: Some(format!(
                "IOCTL_BATTERY_QUERY_TAG gagal: {}",
                std::io::Error::last_os_error()
            )),
            ..MentahBaterai::default()
        };
    }

    let mut m = MentahBaterai::default();

    // Nama perangkat baterai (BatteryDeviceName).
    let mut buf_nama = vec![0u8; 256];
    if let Some(n) = kueri_informasi(h, tag, TINGKAT_NAMA, &mut buf_nama) {
        let potong = buf_nama.get(..n as usize).unwrap_or(&buf_nama);
        let nama = utf16_dari_bit(potong, 0).trim().to_string();
        if !nama.is_empty() {
            m.nama = Some(nama);
        }
    }

    // Kapasitas desain, kapasitas penuh, dan siklus (BATTERY_INFORMATION).
    let mut buf_info = vec![0u8; 64];
    match kueri_informasi(h, tag, TINGKAT_INFORMASI, &mut buf_info) {
        Some(n) => {
            let potong = buf_info.get(..n as usize).unwrap_or(&buf_info);
            match informasi_dari_bit(potong) {
                Some(info) => {
                    m.kapasitas_relatif = info.capabilities & KAPASITAS_RELATIF != 0;
                    m.design = (info.design > 0).then_some(u64::from(info.design));
                    m.full = (info.full > 0).then_some(u64::from(info.full));
                    m.cycles = (info.cycles > 0).then_some(info.cycles);
                }
                None => {
                    m.alasan_info = Some(format!(
                        "BATTERY_INFORMATION terlalu pendek atau rusak ({n} bita)"
                    ));
                }
            }
        }
        None => {
            m.alasan_info = Some(format!(
                "IOCTL_BATTERY_QUERY_INFORMATION gagal: {}",
                std::io::Error::last_os_error()
            ));
        }
    }

    // Laju daya (BATTERY_STATUS).
    let mut masuk_status = [0u8; 20];
    tulis_u32_le(&mut masuk_status, 0, tag);
    let mut buf_status = vec![0u8; 32];
    let mut kembali_status: u32 = 0;
    // SAFETY: masukan 20 bita (BATTERY_WAIT_STATUS dengan waktu tunggu 0),
    // keluaran 32 bita. IOCTL ini hanya membaca status.
    let ok = unsafe {
        DeviceIoControl(
            h,
            IOCTL_BATTERY_QUERY_STATUS,
            masuk_status.as_mut_ptr().cast(),
            20,
            buf_status.as_mut_ptr().cast(),
            32,
            &mut kembali_status,
            ptr::null_mut(),
        )
    };
    if ok == 0 {
        m.alasan_laju = Some(format!(
            "IOCTL_BATTERY_QUERY_STATUS gagal: {}",
            std::io::Error::last_os_error()
        ));
    } else {
        let potong = buf_status
            .get(..kembali_status as usize)
            .unwrap_or(&buf_status);
        match status_dari_bit(potong) {
            Some(s) => match laju_dari_status(s.power_state, s.capacity, s.voltage, s.rate) {
                Ok(rate) => m.power_rate_mw = Some(rate),
                Err(sebab) => m.alasan_laju = Some(sebab.to_string()),
            },
            None => {
                m.alasan_laju = Some(if kembali_status == 0 {
                    "IOCTL_BATTERY_QUERY_STATUS berhasil tetapi tidak mengembalikan data status (0 bita)"
                        .to_string()
                } else {
                    format!("BATTERY_STATUS terlalu pendek ({kembali_status} bita dikembalikan)")
                });
            }
        }
    }
    m
}

/// Semua baterai yang hadir, dibaca lewat `IOCTL_BATTERY_QUERY_*`.
///
/// Handle dibuka dengan `GENERIC_READ` saja. Daftar kosong berarti PC tidak
/// punya baterai (bukan galat). Galat hanya bila kelas perangkat baterai tidak
/// bisa dienumerasi.
pub fn baterai() -> Result<Vec<MentahBaterai>, Reason> {
    let jalur = jalur_baterai()?;
    let mut hasil = Vec::new();
    for satu in jalur {
        let nama_lebar = lebar(&satu);
        // SAFETY: `nama_lebar` berakhiran nol dan hidup selama panggilan; hak
        // akses hanya `GENERIC_READ`. Handle ditutup di bawah.
        let h = unsafe {
            CreateFileW(
                nama_lebar.as_ptr(),
                AKSES_BACA,
                BAGI_BACA_TULIS,
                ptr::null_mut(),
                BUKA_YANG_ADA,
                0,
                ptr::null_mut(),
            )
        };
        if h.is_null() || h as isize == -1 {
            hasil.push(MentahBaterai {
                alasan_info: Some(format!(
                    "perangkat baterai tidak bisa dibuka untuk dibaca: {}",
                    std::io::Error::last_os_error()
                )),
                ..MentahBaterai::default()
            });
            continue;
        }
        let m = baterai_dari_handle(h);
        // SAFETY: `h` adalah handle sah dari CreateFileW dan belum ditutup.
        unsafe {
            CloseHandle(h);
        }
        hasil.push(m);
    }
    Ok(hasil)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `BATTERY_INFORMATION` PC uji (36 bita): Capabilities 0x80000000
    /// (`BATTERY_SYSTEM_BATTERY`), desain 54060 mWh, penuh 38370 mWh, siklus 719.
    const FIXTURE_INFORMASI: [u8; 36] = [
        0x00, 0x00, 0x00, 0x80, 0x01, 0x00, 0x00, 0x00, 0x4c, 0x69, 0x50, 0x00, 0x2c, 0xd3, 0x00,
        0x00, 0xe2, 0x95, 0x00, 0x00, 0xc8, 0x00, 0x00, 0x00, 0x7e, 0x07, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0xcf, 0x02, 0x00, 0x00,
    ];

    #[test]
    fn informasi_baterai_dibaca_dari_fixture() {
        let info =
            informasi_dari_bit(&FIXTURE_INFORMASI).unwrap_or_else(|| panic!("harus terurai"));
        assert_eq!(info.capabilities, 0x8000_0000);
        assert_eq!(info.design, 54_060);
        assert_eq!(info.full, 38_370);
        assert_eq!(info.cycles, 719);
        assert_eq!(info.capabilities & KAPASITAS_RELATIF, 0);
    }

    #[test]
    fn informasi_baterai_terpotong_menjadi_none() {
        assert!(informasi_dari_bit(FIXTURE_INFORMASI.get(..35).unwrap_or_default()).is_none());
        assert!(informasi_dari_bit(FIXTURE_INFORMASI.get(..12).unwrap_or_default()).is_none());
        assert!(informasi_dari_bit(&[]).is_none());
    }

    #[test]
    fn status_baterai_dibaca_dan_terpotong_menjadi_none() {
        // PowerState 1 (di AC), kapasitas 35700, tegangan 16855, laju 0.
        let bit = [
            0x01, 0x00, 0x00, 0x00, 0x74, 0x8b, 0x00, 0x00, 0xd7, 0x41, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00,
        ];
        let s = status_dari_bit(&bit).unwrap_or_else(|| panic!("harus terurai"));
        assert_eq!(s.power_state, 1);
        assert_eq!(s.capacity, 35_700);
        assert_eq!(s.voltage, 16_855);
        assert_eq!(
            laju_dari_status(s.power_state, s.capacity, s.voltage, s.rate),
            Ok(0)
        );
        // Laju negatif: bita 0x18 0xfc 0xff 0xff = -1000.
        let negatif = [
            0u8, 0, 0, 2, 0x10, 0x27, 0, 0, 0x98, 0x3a, 0, 0, 0x18, 0xfc, 0xff, 0xff,
        ];
        let s = status_dari_bit(&negatif).unwrap_or_else(|| panic!("harus terurai"));
        assert_eq!(s.rate, -1_000);
        assert_eq!(
            laju_dari_status(s.power_state, s.capacity, s.voltage, s.rate),
            Ok(-1_000)
        );
        assert!(status_dari_bit(bit.get(..15).unwrap_or_default()).is_none());
    }

    #[test]
    fn utf16_baterai_dibaca_sampai_nol() {
        let mut bit = vec![0u8; 16];
        let kata: [u16; 3] = [0x0030, 0x0031, 0x0000];
        for (i, k) in kata.iter().enumerate() {
            if let Some(bagian) = bit.get_mut(i * 2..i * 2 + 2) {
                bagian.copy_from_slice(&k.to_le_bytes());
            }
        }
        assert_eq!(utf16_dari_bit(&bit, 0), "01");
    }

    #[test]
    fn baterai_terbaca_di_windows() {
        let daftar = baterai().unwrap_or_else(|e| panic!("baterai harus terbaca: {e}"));
        let Some(b) = daftar.first() else {
            panic!("PC uji punya baterai");
        };
        assert!(
            b.nama.as_deref().is_some_and(|n| !n.is_empty()),
            "nama baterai: {:?}",
            b.nama
        );
        assert!(
            b.design.is_some_and(|d| d > 0),
            "kapasitas desain: {:?}",
            b.design
        );
        assert!(
            b.full.is_some_and(|f| f > 0),
            "kapasitas penuh: {:?}",
            b.full
        );
    }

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

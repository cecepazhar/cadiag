//! Pengambilan data mentah dari PC ini (Windows).
//!
//! Semua panggilan sistem ada di berkas ini, masing-masing di pembungkus kecil
//! dengan komentar `SAFETY`. Tidak ada satu pun panggilan yang menulis ke disk,
//! MSR, SMBus, atau firmware: hanya membaca tabel firmware, nilai registry,
//! properti perangkat penyimpanan, nama komputer, dan daftar adaptor jaringan.
//!
//! Sumber:
//! - SMBIOS: `GetSystemFirmwareTable('RSMB')`, hasilnya `RawSMBIOSData`.
//! - EDID: registry `HKLM\SYSTEM\CurrentControlSet\Enum\DISPLAY\*\*\Device Parameters\EDID`.
//! - NVMe: `IOCTL_STORAGE_QUERY_PROPERTY` dengan
//!   `STORAGE_PROTOCOL_SPECIFIC_DATA` (Identify Controller dan SMART/Health log).

use std::ffi::{CStr, c_void};
use std::os::raw::c_char;
use std::ptr;

use crate::anon::{Jenis, PengenalSet};
use crate::bundle::Berkas;
use crate::galat::FixtureError;

type Handle = *mut c_void;
type Hkey = usize;

const SIG_RSMB: u32 = 0x5253_4D42;
const IOCTL_STORAGE_QUERY_PROPERTY: u32 = 0x002D_1400;
const STORAGE_DEVICE_PROPERTY: u32 = 0;
const STORAGE_ADAPTER_PROTOCOL_SPECIFIC: u32 = 49;
const PROTOCOL_TYPE_NVME: u32 = 3;
const NVME_DATA_TYPE_IDENTIFY: u32 = 1;
const NVME_DATA_TYPE_LOG_PAGE: u32 = 2;
const NVME_IDENTIFY_CNS_CONTROLLER: u32 = 1;
const NVME_LOG_PAGE_HEALTH_INFO: u32 = 2;
const BUS_TYPE_ATA: u32 = 3;
const BUS_TYPE_SATA: u32 = 11;
const BUS_TYPE_NVME: u32 = 17;
const FILE_SHARE_READ_WRITE: u32 = 0x0000_0007;
const OPEN_EXISTING: u32 = 3;
const KEY_READ: u32 = 0x0002_0019;
const ERROR_BUFFER_OVERFLOW: u32 = 111;
const UKURAN_PROTOCOL_DATA: u32 = 40;
const UKURAN_KEPALA_KUERI: usize = 8;

#[cfg(target_pointer_width = "64")]
const HKLM: Hkey = 0xFFFF_FFFF_8000_0002;
#[cfg(not(target_pointer_width = "64"))]
const HKLM: Hkey = 0x8000_0002;

// SAFETY: deklarasi FFI ini mengikuti tanda tangan resmi kernel32 (winbase.h);
// semua panggilannya ada di pembungkus kecil berkomentar SAFETY dan diuji.
unsafe extern "system" {
    fn GetSystemFirmwareTable(sig: u32, id: u32, buf: *mut c_void, ukuran: u32) -> u32;
    fn CreateFileW(
        nama: *const u16,
        akses: u32,
        bagi: u32,
        keamanan: *mut c_void,
        buat: u32,
        atribut: u32,
        templat: Handle,
    ) -> Handle;
    fn DeviceIoControl(
        h: Handle,
        kode: u32,
        masuk: *mut c_void,
        ukuran_masuk: u32,
        keluar: *mut c_void,
        ukuran_keluar: u32,
        kembali: *mut u32,
        tumpang: *mut c_void,
    ) -> i32;
    fn CloseHandle(h: Handle) -> i32;
    fn GetComputerNameW(buf: *mut u16, ukuran: *mut u32) -> i32;
}

// SAFETY: deklarasi FFI ini mengikuti tanda tangan resmi advapi32 (winreg.h);
// panggilannya ada di pembungkus kecil berkomentar SAFETY.
#[link(name = "advapi32")]
unsafe extern "system" {
    fn RegOpenKeyExW(kunci: Hkey, sub: *const u16, opsi: u32, akses: u32, hasil: *mut Hkey) -> i32;
    fn RegEnumKeyExW(
        kunci: Hkey,
        indeks: u32,
        nama: *mut u16,
        panjang: *mut u32,
        cadang: *mut u32,
        kelas: *mut u16,
        panjang_kelas: *mut u32,
        waktu: *mut c_void,
    ) -> i32;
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

// SAFETY: deklarasi FFI ini mengikuti tanda tangan resmi iphlpapi (iphlpapi.h);
// hanya dipakai untuk membaca adaptor jaringan.
#[link(name = "iphlpapi")]
unsafe extern "system" {
    fn GetAdaptersInfo(info: *mut u8, ukuran: *mut u32) -> u32;
}

/// Satu adaptor jaringan menurut `IP_ADAPTER_INFO`.
#[repr(C)]
struct IpAddrString {
    next: *mut IpAddrString,
    ip_address: [u8; 16],
    ip_mask: [u8; 16],
    context: u32,
}

/// `IP_ADAPTER_INFO` dari iphlpapi.h.
#[repr(C)]
struct IpAdapterInfo {
    next: *mut IpAdapterInfo,
    combo_index: u32,
    adapter_name: [u8; 260],
    description: [u8; 132],
    address_length: u32,
    address: [u8; 8],
    index: u32,
    jenis: u32,
    dhcp_enabled: u32,
    current_ip_address: *mut IpAddrString,
    ip_address_list: IpAddrString,
    gateway_list: IpAddrString,
    dhcp_server: IpAddrString,
    have_wmi: i32,
}

/// Hasil satu kali pengambilan.
#[derive(Debug, Clone, Default)]
pub struct HasilTangkap {
    /// Berkas mentah yang terbaca.
    pub berkas: Vec<Berkas>,
    /// Pengenal tingkat sistem: nama PC, MAC, IP.
    pub pengenal: PengenalSet,
    /// Catatan apa yang berhasil, gagal, atau dilewati.
    pub catatan: Vec<String>,
}

fn galat_terakhir() -> u32 {
    std::io::Error::last_os_error().raw_os_error().unwrap_or(0) as u32
}

fn lebar(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn baca_u32(buf: &[u8], posisi: usize) -> Option<u32> {
    let bagian = buf.get(posisi..posisi + 4)?;
    let mut kotak = [0u8; 4];
    kotak.copy_from_slice(bagian);
    Some(u32::from_le_bytes(kotak))
}

fn tulis_u32(buf: &mut [u8], posisi: usize, nilai: u32) {
    if let Some(bagian) = buf.get_mut(posisi..posisi + 4) {
        bagian.copy_from_slice(&nilai.to_le_bytes());
    }
}

/// Tabel SMBIOS mentah (`RawSMBIOSData`).
fn tabel_firmware() -> Result<Vec<u8>, FixtureError> {
    // SAFETY: dua panggilan baca murni ke GetSystemFirmwareTable. Panggilan
    // pertama dengan penunjuk nol hanya menanyakan ukuran; panggilan kedua
    // menulis paling banyak `ukuran` bita ke buffer milik kita.
    let ukuran = unsafe { GetSystemFirmwareTable(SIG_RSMB, 0, ptr::null_mut(), 0) };
    if ukuran == 0 {
        return Err(FixtureError::Sistem(galat_terakhir()));
    }
    let mut buf = vec![0u8; ukuran as usize];
    // SAFETY: panjang buffer sama dengan ukuran yang diminta; API menulis
    // paling banyak sepanjang itu.
    let dapat = unsafe { GetSystemFirmwareTable(SIG_RSMB, 0, buf.as_mut_ptr().cast(), ukuran) };
    if dapat == 0 {
        return Err(FixtureError::Sistem(galat_terakhir()));
    }
    if dapat > ukuran {
        return Err(FixtureError::Sistem(0));
    }
    buf.truncate(dapat as usize);
    Ok(buf)
}

/// Membuka `\\.\PhysicalDriveN` tanpa hak baca tulis (akses 0).
fn buka_drive(nomor: u32) -> Option<Handle> {
    let nama = lebar(&format!("\\\\.\\PhysicalDrive{nomor}"));
    // SAFETY: nama berakhiran nol dan tetap hidup selama panggilan. Akses 0
    // berarti tidak ada izin baca tulis yang diminta.
    let h = unsafe {
        CreateFileW(
            nama.as_ptr(),
            0,
            FILE_SHARE_READ_WRITE,
            ptr::null_mut(),
            OPEN_EXISTING,
            0,
            ptr::null_mut(),
        )
    };
    if h.is_null() || h as isize == -1 {
        None
    } else {
        Some(h)
    }
}

fn tutup(h: Handle) {
    // SAFETY: `h` berasal dari CreateFileW yang berhasil dan belum ditutup.
    unsafe {
        CloseHandle(h);
    }
}

/// Jenis bus sebuah drive dari `STORAGE_DEVICE_DESCRIPTOR`.
fn jenis_bus(h: Handle) -> Option<u32> {
    let mut masuk = [0u8; 12];
    tulis_u32(&mut masuk, 0, STORAGE_DEVICE_PROPERTY);
    let mut keluar = vec![0u8; 1024];
    let mut kembali = 0u32;
    // SAFETY: buffer masuk dan keluar milik kita dan cukup panjang; IOCTL ini
    // hanya membaca properti perangkat.
    let ok = unsafe {
        DeviceIoControl(
            h,
            IOCTL_STORAGE_QUERY_PROPERTY,
            masuk.as_mut_ptr().cast(),
            masuk.len() as u32,
            keluar.as_mut_ptr().cast(),
            keluar.len() as u32,
            &mut kembali,
            ptr::null_mut(),
        )
    };
    if ok == 0 {
        return None;
    }
    // STORAGE_DEVICE_DESCRIPTOR: BusType ada di offset 28.
    baca_u32(&keluar, 28)
}

/// Kueri protokol khusus NVMe (Identify Controller atau log page).
fn kueri_nvme(
    h: Handle,
    jenis_data: u32,
    nilai: u32,
    panjang: u32,
) -> Result<Vec<u8>, FixtureError> {
    let total = UKURAN_KEPALA_KUERI + UKURAN_PROTOCOL_DATA as usize + panjang as usize;
    let mut buf = vec![0u8; total];
    tulis_u32(&mut buf, 0, STORAGE_ADAPTER_PROTOCOL_SPECIFIC);
    tulis_u32(&mut buf, 4, 0); // PropertyStandardQuery
    tulis_u32(&mut buf, 8, PROTOCOL_TYPE_NVME);
    tulis_u32(&mut buf, 12, jenis_data);
    tulis_u32(&mut buf, 16, nilai);
    tulis_u32(&mut buf, 20, 0); // ProtocolDataRequestSubValue
    tulis_u32(&mut buf, 24, UKURAN_PROTOCOL_DATA);
    tulis_u32(&mut buf, 28, panjang);
    let mut kembali = 0u32;
    // SAFETY: satu buffer dipakai masuk dan keluar seperti contoh resmi
    // Microsoft; ukurannya 8 + 40 + panjang dan IOCTL ini hanya membaca.
    let ok = unsafe {
        DeviceIoControl(
            h,
            IOCTL_STORAGE_QUERY_PROPERTY,
            buf.as_mut_ptr().cast(),
            total as u32,
            buf.as_mut_ptr().cast(),
            total as u32,
            &mut kembali,
            ptr::null_mut(),
        )
    };
    if ok == 0 {
        return Err(FixtureError::Sistem(galat_terakhir()));
    }
    let offset = baca_u32(&buf, 24).unwrap_or(UKURAN_PROTOCOL_DATA) as usize;
    let mulai = UKURAN_KEPALA_KUERI + offset;
    buf.get(mulai..mulai + panjang as usize)
        .map(|x| x.to_vec())
        .ok_or(FixtureError::Sistem(0))
}

fn buka_kunci(induk: Hkey, nama: &str) -> Option<Hkey> {
    let lebar_nama = lebar(nama);
    let mut hasil: Hkey = 0;
    // SAFETY: nama berakhiran nol; `hasil` milik kita.
    let rc = unsafe { RegOpenKeyExW(induk, lebar_nama.as_ptr(), 0, KEY_READ, &mut hasil) };
    if rc == 0 && hasil != 0 {
        Some(hasil)
    } else {
        None
    }
}

fn tutup_kunci(kunci: Hkey) {
    // SAFETY: `kunci` dibuka oleh buka_kunci dan belum ditutup.
    unsafe {
        RegCloseKey(kunci);
    }
}

fn subkunci(kunci: Hkey) -> Vec<String> {
    let mut hasil = Vec::new();
    let mut indeks = 0u32;
    loop {
        let mut nama = vec![0u16; 512];
        let mut panjang = nama.len() as u32;
        // SAFETY: buffer nama milik kita dengan kapasitas `panjang`; API
        // menulis paling banyak sepanjang itu dan memberi panjang sebenarnya.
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
        if let Ok(teks) = String::from_utf16(nama.get(..panjang as usize).unwrap_or(&[])) {
            hasil.push(teks);
        }
        indeks += 1;
        if indeks > 4096 {
            break;
        }
    }
    hasil
}

fn nilai_biner(kunci: Hkey, nama: &str) -> Option<Vec<u8>> {
    let lebar_nama = lebar(nama);
    let mut jenis: u32 = 0;
    let mut panjang: u32 = 0;
    // SAFETY: panggilan pertama dengan penunjuk data nol hanya menanyakan
    // panjang nilai.
    let rc = unsafe {
        RegQueryValueExW(
            kunci,
            lebar_nama.as_ptr(),
            ptr::null_mut(),
            &mut jenis,
            ptr::null_mut(),
            &mut panjang,
        )
    };
    if rc != 0 || panjang == 0 || panjang > 65536 {
        return None;
    }
    let mut isi = vec![0u8; panjang as usize];
    // SAFETY: buffer sepanjang `panjang`; API menulis paling banyak segitu.
    let rc = unsafe {
        RegQueryValueExW(
            kunci,
            lebar_nama.as_ptr(),
            ptr::null_mut(),
            &mut jenis,
            isi.as_mut_ptr(),
            &mut panjang,
        )
    };
    if rc != 0 {
        return None;
    }
    isi.truncate(panjang as usize);
    Some(isi)
}

/// Semua blok EDID yang tersimpan di registry, berurutan.
fn kumpulkan_edid() -> Vec<(String, Vec<u8>)> {
    let mut hasil: Vec<(String, Vec<u8>)> = Vec::new();
    let dis = match buka_kunci(HKLM, "SYSTEM\\CurrentControlSet\\Enum\\DISPLAY") {
        Some(k) => k,
        None => return hasil,
    };
    for ven in subkunci(dis) {
        let kven = match buka_kunci(dis, &ven) {
            Some(k) => k,
            None => continue,
        };
        for inst in subkunci(kven) {
            let kinst = match buka_kunci(kven, &inst) {
                Some(k) => k,
                None => continue,
            };
            if let Some(kp) = buka_kunci(kinst, "Device Parameters") {
                if let Some(isi) = nilai_biner(kp, "EDID") {
                    hasil.push((format!("{ven}/{inst}"), isi));
                }
                tutup_kunci(kp);
            }
            tutup_kunci(kinst);
        }
        tutup_kunci(kven);
    }
    tutup_kunci(dis);
    hasil
}

fn nama_pc() -> Option<String> {
    let mut buf = vec![0u16; 256];
    let mut ukuran = buf.len() as u32;
    // SAFETY: buffer milik kita; API menulis nama komputer dan panjangnya.
    let ok = unsafe { GetComputerNameW(buf.as_mut_ptr(), &mut ukuran) };
    if ok == 0 {
        return None;
    }
    String::from_utf16(buf.get(..ukuran as usize)?).ok()
}

fn mac_ke_teks(bita: &[u8]) -> String {
    bita.iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<String>>()
        .join(":")
}

/// MAC dan IPv4 semua adaptor jaringan.
fn kumpulkan_jaringan() -> (Vec<String>, Vec<String>) {
    let mut macs: Vec<String> = Vec::new();
    let mut ips: Vec<String> = Vec::new();
    let mut ukuran: u32 = 0;
    // SAFETY: panggilan pertama dengan penunjuk nol hanya menanyakan ukuran.
    let rc = unsafe { GetAdaptersInfo(ptr::null_mut(), &mut ukuran) };
    if rc != ERROR_BUFFER_OVERFLOW || ukuran == 0 || ukuran > 4 * 1024 * 1024 {
        return (macs, ips);
    }
    let mut buf = vec![0u8; ukuran as usize];
    // SAFETY: buffer seukuran yang diminta API pada panggilan pertama.
    let rc = unsafe { GetAdaptersInfo(buf.as_mut_ptr(), &mut ukuran) };
    if rc != 0 {
        return (macs, ips);
    }
    let mut sorot = buf.as_ptr() as *const IpAdapterInfo;
    let mut nomor = 0;
    while !sorot.is_null() && nomor < 64 {
        // SAFETY: `sorot` menunjuk ke dalam `buf` milik kita dan berantai
        // sampai penunjuk nol.
        let info = unsafe { &*sorot };
        if info.address_length == 6
            && let Some(m) = info.address.get(..6)
            && m.iter().any(|b| *b != 0)
        {
            macs.push(mac_ke_teks(m));
        }
        let mut sorot_ip = std::ptr::addr_of!(info.ip_address_list);
        let mut nomor_ip = 0;
        while !sorot_ip.is_null() && nomor_ip < 32 {
            // SAFETY: rantai IP_ADDR_STRING milik API, berakhir di nol.
            let entri = unsafe { &*sorot_ip };
            // SAFETY: ip_address selalu berakhir nol (char[16]).
            let teks = unsafe { CStr::from_ptr(entri.ip_address.as_ptr().cast::<c_char>()) }
                .to_string_lossy()
                .to_string();
            if !teks.is_empty() && teks != "0.0.0.0" && !teks.starts_with("127.") {
                ips.push(teks);
            }
            sorot_ip = entri.next;
            nomor_ip += 1;
        }
        sorot = info.next;
        nomor += 1;
    }
    (macs, ips)
}

/// Mengambil SMBIOS, EDID, dan data penyimpanan mentah dari PC ini.
pub fn tangkap() -> Result<HasilTangkap, FixtureError> {
    let mut hasil = HasilTangkap::default();

    match tabel_firmware() {
        Ok(isi) => {
            hasil
                .catatan
                .push(format!("SMBIOS: tabel mentah {} bita", isi.len()));
            hasil.berkas.push(Berkas {
                nama: "smbios.bin".to_string(),
                isi,
            });
        }
        Err(e) => hasil.catatan.push(format!("SMBIOS: tidak tersedia ({e})")),
    }

    let edids = kumpulkan_edid();
    if edids.is_empty() {
        hasil
            .catatan
            .push("EDID: tidak ada nilai EDID di registry".to_string());
    }
    for (i, (asal, isi)) in edids.iter().enumerate() {
        hasil.catatan.push(format!(
            "EDID-{i:02}: {} bita, blok {i} dari registry {asal}",
            isi.len()
        ));
        hasil.berkas.push(Berkas {
            nama: format!("edid-{i:02}.bin"),
            isi: isi.clone(),
        });
    }

    let mut jumlah_nvme = 0usize;
    for nomor in 0..32u32 {
        let h = match buka_drive(nomor) {
            Some(h) => h,
            None => continue,
        };
        let bus = jenis_bus(h);
        match bus {
            Some(BUS_TYPE_NVME) => {
                match kueri_nvme(h, NVME_DATA_TYPE_IDENTIFY, NVME_IDENTIFY_CNS_CONTROLLER, 4096) {
                    Ok(isi) => {
                        hasil.catatan.push(format!(
                            "NVMe {nomor}: Identify Controller {} bita",
                            isi.len()
                        ));
                        hasil.berkas.push(Berkas {
                            nama: format!("nvme{nomor}-identify.bin"),
                            isi,
                        });
                    }
                    Err(e) => hasil
                        .catatan
                        .push(format!("NVMe {nomor}: Identify gagal ({e})")),
                }
                match kueri_nvme(h, NVME_DATA_TYPE_LOG_PAGE, NVME_LOG_PAGE_HEALTH_INFO, 512) {
                    Ok(isi) => {
                        hasil
                            .catatan
                            .push(format!("NVMe {nomor}: SMART/Health log {} bita", isi.len()));
                        hasil.berkas.push(Berkas {
                            nama: format!("nvme{nomor}-health.bin"),
                            isi,
                        });
                    }
                    Err(e) => hasil
                        .catatan
                        .push(format!("NVMe {nomor}: SMART/Health log gagal ({e})")),
                }
                jumlah_nvme += 1;
            }
            Some(BUS_TYPE_ATA) | Some(BUS_TYPE_SATA) => hasil.catatan.push(format!(
                "PhysicalDrive {nomor}: disk SATA/ATA; IDENTIFY dan SMART mentah butuh hak administrator dan belum diambil"
            )),
            Some(lain) => hasil.catatan.push(format!(
                "PhysicalDrive {nomor}: BusType {lain}, bukan NVMe; dilewati"
            )),
            None => hasil
                .catatan
                .push(format!("PhysicalDrive {nomor}: jenis bus tidak terbaca")),
        }
        tutup(h);
    }
    if jumlah_nvme == 0 {
        hasil
            .catatan
            .push("NVMe: tidak ada disk NVMe yang terbaca".to_string());
    }

    if let Some(nama) = nama_pc() {
        hasil.pengenal.tambah(Jenis::NamaPc, &nama);
    }
    let (macs, ips) = kumpulkan_jaringan();
    for m in &macs {
        hasil.pengenal.tambah(Jenis::Mac, m);
    }
    for ip in &ips {
        hasil.pengenal.tambah(Jenis::Ip, ip);
    }
    hasil.catatan.push(format!(
        "sistem: 1 nama PC, {} MAC, {} IP",
        macs.len(),
        ips.len()
    ));
    Ok(hasil)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tabel_smbios_terbaca_dan_berkepala_benar() {
        let Ok(isi) = tabel_firmware() else {
            panic!("GetSystemFirmwareTable harus jalan");
        };
        assert!(isi.len() > 32, "tabel terlalu pendek: {}", isi.len());
        let versi_mayor = isi.get(1).copied().unwrap_or(0);
        assert!(
            (2..=4).contains(&versi_mayor),
            "versi SMBIOS tidak wajar: {versi_mayor}"
        );
        let panjang = baca_u32(&isi, 4).unwrap_or(0) as usize;
        assert!(
            panjang + 8 <= isi.len(),
            "panjang tabel {panjang} tidak cocok dengan buffer {}",
            isi.len()
        );
        assert!(crate::smbios::struktur(&isi).is_ok());
    }

    #[test]
    fn nama_pc_dan_jaringan_terbaca() {
        let Some(nama) = nama_pc() else {
            panic!("nama PC harus terbaca");
        };
        assert!(!nama.is_empty());
        let (macs, _ips) = kumpulkan_jaringan();
        assert!(!macs.is_empty(), "harus ada satu adaptor ber-MAC");
        for m in &macs {
            assert_eq!(m.len(), 17, "MAC harus 17 karakter: {m}");
        }
    }
}

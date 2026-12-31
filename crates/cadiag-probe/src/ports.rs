//! Bagian port dan perangkat (FR-06): adaptor jaringan, perangkat USB,
//! perangkat PCI, dan Bluetooth, beserta kecepatan tautannya.
//!
//! Nilai mentah berasal dari platform: `GetIfTable2` dan registry kelas Net,
//! enumerasi SetupAPI, dan `IOCTL_USB_GET_NODE_CONNECTION_INFORMATION_EX`
//! (Windows); sysfs `/sys/class/net`, `/sys/bus/usb/devices`,
//! `/sys/bus/pci/devices`, dan `/sys/class/bluetooth` (Linux). Semua bacaan
//! hanya membaca.
//!
//! Aturan yang dijaga modul ini:
//!
//! - Kecepatan tautan jaringan dilaporkan apa adanya: saat ini dan maksimum.
//!   Yang tidak dilaporkan platform menjadi `tidak tersedia` dengan alasan.
//! - Kecepatan USB adalah kecepatan negosiasi yang dilaporkan hub induk.
//!   USB yang lambat hanya diberi **dugaan** ([`dugaan_usb_lambat`]): kabel
//!   atau perangkat bisa menjadi sebab, jadi lambat bukan bukti kerusakan.
//! - Satu jenis perangkat yang tidak terdeteksi menjadi `tidak tersedia`
//!   dengan alasan, bukan daftar kosong tanpa keterangan.
//! - Bagian gagal (`Err`) hanya bila keempat jenis perangkat gagal terbaca.

use std::path::{Path, PathBuf};

use cadiag_model::{NetworkAdapter, PciDevice, Ports, Reason, UsbDevice, Value};

use crate::nilai::{alasan, sumber};
use crate::plat;

/// Ambang USB lambat dalam Mbps: low speed (1,5) dan full speed (12).
pub const BATAS_USB_LAMBAT_MBPS: u32 = 12;

/// Teks dugaan untuk USB yang tautannya lambat.
pub const TEKS_DUGAAN_USB_LAMBAT: &str =
    "dugaan: kabel atau perangkat hanya mendukung kecepatan ini; belum tentu kerusakan";

/// Dugaan penyebab USB lambat; `None` bila kecepatannya di atas ambang.
///
/// Ini hanya dugaan: kabel atau perangkat bisa menjadi sebab, jadi lambat
/// tidak boleh dilaporkan sebagai kerusakan.
pub fn dugaan_usb_lambat(speed_mbps: u32) -> Option<&'static str> {
    (speed_mbps <= BATAS_USB_LAMBAT_MBPS).then_some(TEKS_DUGAAN_USB_LAMBAT)
}

/// Kecepatan tautan USB (Mbps) dari kode `USB_DEVICE_SPEED` yang dilaporkan hub.
///
/// Low speed (1,5 Mbps) tidak bisa ditulis sebagai bilangan bulat Mbps, jadi
/// menjadi alasan, bukan angka yang dibulatkan.
pub fn kecepatan_usb_dari_kode(kode: u8) -> Result<u32, &'static str> {
    match kode {
        1 => Ok(12),
        2 => Ok(480),
        3 => Ok(5_000),
        0 => Err("USB low speed 1,5 Mbps bukan bilangan bulat Mbps"),
        _ => Err("kode kecepatan tautan USB tidak dikenal"),
    }
}

/// Bacaan mentah satu adaptor jaringan dari platform.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MentahJaringan {
    /// Nama adaptor seperti dilaporkan OS.
    pub nama: Option<String>,
    /// Alamat MAC, misalnya `02:00:00:00:00:01`.
    pub mac: Option<String>,
    /// Kecepatan tautan saat ini dalam Mbps; `None` bila tidak ada tautan.
    pub link_speed_mbps: Option<u64>,
    /// Kecepatan tautan maksimum yang didukung dalam Mbps.
    pub max_speed_mbps: Option<u64>,
    /// Alasan kecepatan saat ini tidak tersedia, bila ada.
    pub alasan_link: Option<String>,
    /// Alasan kecepatan maksimum tidak tersedia, bila ada.
    pub alasan_maks: Option<String>,
    /// Benar bila adaptor nirkabel.
    pub wireless: bool,
}

/// Bacaan mentah satu perangkat USB dari platform.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MentahUsb {
    /// Nama perangkat.
    pub nama: Option<String>,
    /// ID vendor USB empat digit heksadesimal, misalnya `8086`.
    pub vendor_id: Option<String>,
    /// ID produk USB empat digit heksadesimal.
    pub product_id: Option<String>,
    /// Kecepatan tautan hasil negosiasi dengan hub induk, dalam Mbps.
    pub speed_mbps: Option<u32>,
    /// Alasan kecepatan tidak tersedia, bila ada.
    pub alasan_kecepatan: Option<String>,
}

/// Bacaan mentah satu perangkat PCI dari platform.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MentahPci {
    /// Nama perangkat.
    pub nama: Option<String>,
    /// ID vendor PCI empat digit heksadesimal, misalnya `8086`.
    pub vendor_id: Option<String>,
    /// ID perangkat PCI empat digit heksadesimal.
    pub device_id: Option<String>,
    /// Kecepatan tautan PCIe seperti dilaporkan, misalnya `8 GT/s`.
    pub link_speed: Option<String>,
    /// Alasan kecepatan tautan tidak tersedia, bila ada.
    pub alasan_kecepatan: Option<String>,
}

// ---------------------------------------------------------------------------
// Pengurai murni (diuji tanpa platform)
// ---------------------------------------------------------------------------

/// Empat digit heksadesimal pertama setelah `kunci` di ID instans perangkat.
fn kode_setelah(teks: &str, kunci: &str) -> Option<String> {
    let besar = teks.to_ascii_uppercase();
    let posisi = besar.find(kunci)?;
    let sisa = besar.get(posisi.checked_add(kunci.len())?..)?;
    let kode: String = sisa
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric())
        .take(4)
        .collect();
    (kode.len() == 4).then_some(kode)
}

/// ID vendor dan device dari ID instans PCI, misalnya
/// `PCI\VEN_8086&DEV_15D7&...` menjadi (`8086`, `15D7`).
pub fn id_pci(instans: &str) -> (Option<String>, Option<String>) {
    (kode_setelah(instans, "VEN_"), kode_setelah(instans, "DEV_"))
}

/// ID vendor dan produk dari ID instans USB, misalnya
/// `USB\VID_1C4F&PID_00BB&MI_01\...` menjadi (`1C4F`, `00BB`).
pub fn id_usb(instans: &str) -> (Option<String>, Option<String>) {
    (kode_setelah(instans, "VID_"), kode_setelah(instans, "PID_"))
}

/// Kecepatan dalam Mbps dari label kecepatan driver, misalnya
/// `1.0 Gbps Full Duplex` menjadi 1000 dan `100 Mbps Full Duplex` menjadi 100.
///
/// Label tanpa satuan yang dikenal (misalnya `Auto Negotiation`): `None`.
pub fn kecepatan_dari_label(label: &str) -> Option<u64> {
    let mut bagian = label.split_whitespace();
    let angka: f64 = bagian.next()?.replace(',', ".").parse().ok()?;
    let satuan = bagian.next()?.to_ascii_lowercase();
    if !angka.is_finite() || angka <= 0.0 {
        return None;
    }
    let mbps = match satuan.as_str() {
        "mbps" => angka,
        "gbps" => angka * 1_000.0,
        "kbps" => angka / 1_000.0,
        _ => return None,
    };
    let bulat = mbps.round();
    (bulat >= 1.0).then_some(bulat as u64)
}

/// Kecepatan tertinggi dari daftar label kecepatan yang didukung driver.
pub fn kecepatan_maks_dari_label<'a>(daftar: impl IntoIterator<Item = &'a str>) -> Option<u64> {
    daftar.into_iter().filter_map(kecepatan_dari_label).max()
}

/// Label kecepatan tautan PCIe dari nilai numerik `DEVPKEY_PciDevice_*LinkSpeed`.
///
/// Nilai mengikuti `PCI_EXPRESS_LINK_SPEED`: 1 = 2,5 GT/s sampai 6 = 64 GT/s.
pub fn label_kecepatan_pcie(kode: u32) -> Option<&'static str> {
    match kode {
        1 => Some("2.5 GT/s"),
        2 => Some("5 GT/s"),
        3 => Some("8 GT/s"),
        4 => Some("16 GT/s"),
        5 => Some("32 GT/s"),
        6 => Some("64 GT/s"),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// Penyusunan bagian
// ---------------------------------------------------------------------------

fn sumber_daftar_jaringan() -> &'static str {
    if cfg!(windows) {
        "GetIfTable2 (MIB_IF_ROW2, antarmuka hardware)"
    } else if cfg!(target_os = "linux") {
        "sysfs /sys/class/net/*/device"
    } else {
        "platform belum didukung"
    }
}

fn sumber_nama_jaringan() -> &'static str {
    if cfg!(windows) {
        "GetIfTable2 Description"
    } else if cfg!(target_os = "linux") {
        "sysfs /sys/class/net nama antarmuka"
    } else {
        "platform belum didukung"
    }
}

fn sumber_mac() -> &'static str {
    if cfg!(windows) {
        "GetIfTable2 PhysicalAddress"
    } else if cfg!(target_os = "linux") {
        "sysfs /sys/class/net/*/address"
    } else {
        "platform belum didukung"
    }
}

fn sumber_kecepatan_link() -> &'static str {
    if cfg!(windows) {
        "GetIfTable2 TransmitLinkSpeed"
    } else if cfg!(target_os = "linux") {
        "sysfs /sys/class/net/*/speed"
    } else {
        "platform belum didukung"
    }
}

fn sumber_kecepatan_maks() -> &'static str {
    if cfg!(windows) {
        "registry kelas Net Ndi\\Params\\*SpeedDuplex\\Enum"
    } else {
        "platform belum didukung"
    }
}

fn sumber_wireless() -> &'static str {
    if cfg!(windows) {
        "GetIfTable2 Type (IF_TYPE_IEEE80211)"
    } else if cfg!(target_os = "linux") {
        "sysfs /sys/class/net/*/wireless"
    } else {
        "platform belum didukung"
    }
}

fn sumber_daftar_usb() -> &'static str {
    if cfg!(windows) {
        "SetupAPI enumerator USB"
    } else if cfg!(target_os = "linux") {
        "sysfs /sys/bus/usb/devices"
    } else {
        "platform belum didukung"
    }
}

fn sumber_kecepatan_usb() -> &'static str {
    if cfg!(windows) {
        "IOCTL_USB_GET_NODE_CONNECTION_INFORMATION_EX (hub induk)"
    } else if cfg!(target_os = "linux") {
        "sysfs /sys/bus/usb/devices/*/speed"
    } else {
        "platform belum didukung"
    }
}

fn sumber_daftar_pci() -> &'static str {
    if cfg!(windows) {
        "SetupAPI enumerator PCI"
    } else if cfg!(target_os = "linux") {
        "sysfs /sys/bus/pci/devices"
    } else {
        "platform belum didukung"
    }
}

fn sumber_kecepatan_pci() -> &'static str {
    if cfg!(windows) {
        "DEVPKEY_PciDevice_CurrentLinkSpeed + MaxLinkSpeed"
    } else if cfg!(target_os = "linux") {
        "sysfs /sys/bus/pci/devices/*/current_link_speed"
    } else {
        "platform belum didukung"
    }
}

fn sumber_daftar_bt() -> &'static str {
    if cfg!(windows) {
        "SetupAPI kelas Bluetooth"
    } else if cfg!(target_os = "linux") {
        "sysfs /sys/class/bluetooth"
    } else {
        "platform belum didukung"
    }
}

/// Alasan medan: alasan khusus bila ada, selain itu alasan bawaan.
fn alasan_medan(khusus: Option<&str>, bawaan: &str) -> Reason {
    match khusus {
        Some(teks) if !teks.trim().is_empty() => alasan(teks.to_string()),
        _ => alasan(bawaan),
    }
}

/// Teks tidak kosong, atau `None`.
fn teks_isi(nilai: Option<&str>) -> Option<String> {
    let teks = nilai?.trim();
    (!teks.is_empty()).then_some(teks.to_string())
}

/// Satu adaptor jaringan menurut bacaan mentah.
fn ke_jaringan(m: &MentahJaringan) -> NetworkAdapter {
    let name = match teks_isi(m.nama.as_deref()) {
        Some(n) => Value::reported(n, sumber(sumber_nama_jaringan())),
        None => Value::absent(alasan("platform tidak melaporkan nama adaptor jaringan")),
    };
    let mac = match teks_isi(m.mac.as_deref()) {
        Some(a) => Value::reported(a, sumber(sumber_mac())),
        None => Value::absent(alasan("platform tidak melaporkan alamat MAC adaptor ini")),
    };
    let link_speed_mbps = match m.link_speed_mbps {
        Some(v) => Value::reported(v, sumber(sumber_kecepatan_link())),
        None => Value::absent(alasan_medan(
            m.alasan_link.as_deref(),
            "kecepatan tautan saat ini tidak dilaporkan platform",
        )),
    };
    let max_speed_mbps = match m.max_speed_mbps {
        Some(v) => Value::reported(v, sumber(sumber_kecepatan_maks())),
        None => Value::absent(alasan_medan(
            m.alasan_maks.as_deref(),
            "kecepatan tautan maksimum tidak dilaporkan platform",
        )),
    };
    NetworkAdapter {
        name,
        mac,
        link_speed_mbps,
        max_speed_mbps,
        wireless: Value::reported(m.wireless, sumber(sumber_wireless())),
    }
}

/// Satu perangkat USB menurut bacaan mentah.
fn ke_usb(m: &MentahUsb) -> UsbDevice {
    let name = match teks_isi(m.nama.as_deref()) {
        Some(n) => Value::reported(n, sumber(sumber_daftar_usb())),
        None => Value::absent(alasan("perangkat USB tidak melaporkan nama")),
    };
    let id_medan = |nilai: Option<&str>, kunci: &str| match teks_isi(nilai) {
        Some(k) => Value::reported(k, sumber("ID instans perangkat USB")),
        None => Value::absent(alasan(format!(
            "ID instans perangkat USB tidak memuat {kunci}"
        ))),
    };
    let speed_mbps = match m.speed_mbps {
        Some(v) => Value::reported(v, sumber(sumber_kecepatan_usb())),
        None => Value::absent(alasan_medan(
            m.alasan_kecepatan.as_deref(),
            "kecepatan tautan USB tidak dilaporkan hub induk",
        )),
    };
    UsbDevice {
        name,
        vendor_id: id_medan(m.vendor_id.as_deref(), "VID_"),
        product_id: id_medan(m.product_id.as_deref(), "PID_"),
        speed_mbps,
    }
}

/// Satu perangkat PCI menurut bacaan mentah.
fn ke_pci(m: &MentahPci) -> PciDevice {
    let name = match teks_isi(m.nama.as_deref()) {
        Some(n) => Value::reported(n, sumber(sumber_daftar_pci())),
        None => Value::absent(alasan("platform tidak melaporkan nama perangkat PCI")),
    };
    let id_medan = |nilai: Option<&str>, kunci: &str| match teks_isi(nilai) {
        Some(k) => Value::reported(k, sumber("ID instans perangkat PCI")),
        None => Value::absent(alasan(format!(
            "ID instans perangkat PCI tidak memuat {kunci}"
        ))),
    };
    let link_speed = match teks_isi(m.link_speed.as_deref()) {
        Some(v) => Value::reported(v, sumber(sumber_kecepatan_pci())),
        None => Value::absent(alasan_medan(
            m.alasan_kecepatan.as_deref(),
            "kecepatan tautan PCIe tidak dilaporkan platform",
        )),
    };
    PciDevice {
        name,
        vendor_id: id_medan(m.vendor_id.as_deref(), "VEN_"),
        device_id: id_medan(m.device_id.as_deref(), "DEV_"),
        link_speed,
    }
}

/// Daftar nilai untuk satu jenis perangkat; kosong atau galat menjadi alasan.
fn daftar<T, U>(
    data: &Result<Vec<T>, Reason>,
    sumber_teks: &'static str,
    alasan_kosong: &str,
    ubah: impl Fn(&T) -> U,
) -> Value<Vec<U>> {
    match data {
        Ok(daftar) if !daftar.is_empty() => {
            Value::reported(daftar.iter().map(ubah).collect(), sumber(sumber_teks))
        }
        Ok(_) => Value::absent(alasan(alasan_kosong)),
        Err(e) => Value::absent(e.clone()),
    }
}

/// Menyusun bagian port dan perangkat dari bacaan mentah tiap platform.
pub fn dari_mentah(
    jaringan: &Result<Vec<MentahJaringan>, Reason>,
    usb: &Result<Vec<MentahUsb>, Reason>,
    pci: &Result<Vec<MentahPci>, Reason>,
    bluetooth: &Result<Vec<String>, Reason>,
) -> Ports {
    Ports {
        network_adapters: daftar(
            jaringan,
            sumber_daftar_jaringan(),
            "tidak ada adaptor jaringan yang terdeteksi",
            ke_jaringan,
        ),
        usb_devices: daftar(
            usb,
            sumber_daftar_usb(),
            "tidak ada perangkat USB yang terdeteksi",
            ke_usb,
        ),
        pci_devices: daftar(
            pci,
            sumber_daftar_pci(),
            "tidak ada perangkat PCI yang terdeteksi",
            ke_pci,
        ),
        bluetooth: match bluetooth {
            Ok(daftar_bt) if !daftar_bt.is_empty() => {
                Value::reported(daftar_bt.clone(), sumber(sumber_daftar_bt()))
            }
            Ok(_) => Value::absent(alasan("tidak ada perangkat Bluetooth yang terdeteksi")),
            Err(e) => Value::absent(e.clone()),
        },
    }
}

/// Membaca bagian port dan perangkat dari platform.
///
/// Gagal hanya bila keempat jenis perangkat gagal terbaca (platform belum
/// didukung); bila satu jenis gagal, jenis itu `Absent` dengan alasannya.
pub fn baca_ports() -> Result<Ports, Reason> {
    let jaringan = plat::jaringan();
    let usb = plat::usb();
    let pci = plat::pci();
    let bluetooth = plat::bluetooth();
    if let Err(e) = &jaringan
        && usb.is_err()
        && pci.is_err()
        && bluetooth.is_err()
    {
        return Err(e.clone());
    }
    Ok(dari_mentah(&jaringan, &usb, &pci, &bluetooth))
}

// ---------------------------------------------------------------------------
// Pohon sysfs Linux (bisa diuji dengan folder tiruan)
// ---------------------------------------------------------------------------

/// Hasil bacaan sysfs untuk bagian port dan perangkat.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SysfsPorts {
    /// Adaptor jaringan.
    pub jaringan: Vec<MentahJaringan>,
    /// Perangkat USB.
    pub usb: Vec<MentahUsb>,
    /// Perangkat PCI.
    pub pci: Vec<MentahPci>,
    /// Nama perangkat Bluetooth.
    pub bluetooth: Vec<String>,
}

/// Isi teks satu berkas sysfs tanpa spasi tepi.
fn baca_teks(path: &Path) -> Option<String> {
    let teks = std::fs::read_to_string(path).ok()?;
    let teks = teks.trim().to_string();
    (!teks.is_empty()).then_some(teks)
}

/// Subfolder satu folder sysfs, terurut.
fn subfolder(akar: &Path) -> Vec<PathBuf> {
    let Ok(entri) = std::fs::read_dir(akar) else {
        return Vec::new();
    };
    let mut hasil: Vec<PathBuf> = entri
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    hasil.sort();
    hasil
}

/// Nama folder entri sysfs.
fn nama_folder(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default()
}

/// Adaptor jaringan Linux dari `<akar>/net/<antarmuka>`.
///
/// Antarmuka tanpa folder `device` (loopback, tunnel, jembatan virtual) bukan
/// perangkat fisik sehingga dilewati.
fn jaringan_sysfs(akar: &Path) -> Vec<MentahJaringan> {
    let mut hasil = Vec::new();
    for dir in subfolder(&akar.join("net")) {
        if !dir.join("device").exists() {
            continue;
        }
        let nama = nama_folder(&dir);
        let mac = baca_teks(&dir.join("address"));
        let wireless = dir.join("wireless").exists() || dir.join("phy80211").exists();
        let (link_speed_mbps, alasan_link) =
            match baca_teks(&dir.join("speed")).and_then(|t| t.parse::<i64>().ok()) {
                Some(mbps) if mbps > 0 => (Some(mbps as u64), None),
                Some(mbps) => (
                    None,
                    Some(format!(
                        "sysfs melaporkan kecepatan {mbps} Mbps (tidak ada tautan aktif)"
                    )),
                ),
                None => (
                    None,
                    Some("berkas sysfs speed tidak terbaca atau bukan angka".to_string()),
                ),
            };
        hasil.push(MentahJaringan {
            nama: (!nama.is_empty()).then_some(nama),
            mac: mac.map(|m| m.to_ascii_uppercase()),
            link_speed_mbps,
            max_speed_mbps: None,
            alasan_link,
            alasan_maks: Some(
                "sysfs hanya melaporkan kecepatan tautan saat ini, bukan maksimum".to_string(),
            ),
            wireless,
        });
    }
    hasil
}

/// Perangkat USB Linux dari `<akar>/usb/<perangkat>`.
///
/// Hanya folder yang memuat `idVendor` (perangkat, bukan antarmuka) yang
/// diambil.
fn usb_sysfs(akar: &Path) -> Vec<MentahUsb> {
    let mut hasil = Vec::new();
    for dir in subfolder(&akar.join("usb")) {
        let Some(vendor) = baca_teks(&dir.join("idVendor")) else {
            continue;
        };
        let product = baca_teks(&dir.join("idProduct"));
        let nama = baca_teks(&dir.join("product"));
        let (speed_mbps, alasan_kecepatan) = match baca_teks(&dir.join("speed")) {
            Some(teks) => match teks.parse::<f64>() {
                Ok(mbps) if mbps > 0.0 && mbps.fract() == 0.0 => {
                    (u32::try_from(mbps as u64).ok(), None)
                }
                Ok(mbps) if mbps > 0.0 => (
                    None,
                    Some(format!(
                        "kecepatan USB {mbps} Mbps bukan bilangan bulat Mbps"
                    )),
                ),
                _ => (
                    None,
                    Some("berkas sysfs speed bukan angka kecepatan".to_string()),
                ),
            },
            None => (
                None,
                Some("berkas sysfs speed tidak ada pada perangkat ini".to_string()),
            ),
        };
        hasil.push(MentahUsb {
            nama,
            vendor_id: Some(vendor.to_ascii_uppercase()),
            product_id: product.map(|p| p.to_ascii_uppercase()),
            speed_mbps,
            alasan_kecepatan,
        });
    }
    hasil
}

/// ID PCI tanpa awalan `0x`, dalam huruf besar.
fn id_pci_sysfs(teks: &str) -> Option<String> {
    let bersih = teks.trim().trim_start_matches("0x").to_ascii_uppercase();
    (!bersih.is_empty()).then_some(bersih)
}

/// Perangkat PCI Linux dari `<akar>/pci/<perangkat>`.
fn pci_sysfs(akar: &Path) -> Vec<MentahPci> {
    let mut hasil = Vec::new();
    for dir in subfolder(&akar.join("pci")) {
        let Some(vendor) = baca_teks(&dir.join("vendor"))
            .as_deref()
            .and_then(id_pci_sysfs)
        else {
            continue;
        };
        let device = baca_teks(&dir.join("device"))
            .as_deref()
            .and_then(id_pci_sysfs);
        let link_speed = baca_teks(&dir.join("current_link_speed"));
        let (link, alasan_kecepatan) = match link_speed {
            Some(v) => (Some(v), None),
            None => (
                None,
                Some(
                    "sysfs tidak menyediakan current_link_speed (bukan PCIe atau tidak didukung driver)"
                        .to_string(),
                ),
            ),
        };
        hasil.push(MentahPci {
            nama: baca_teks(&dir.join("label")),
            vendor_id: Some(vendor),
            device_id: device,
            link_speed: link,
            alasan_kecepatan,
        });
    }
    hasil
}

/// Nama perangkat Bluetooth Linux dari `<akar>/bluetooth/<hci>/name`.
fn bluetooth_sysfs(akar: &Path) -> Vec<String> {
    let mut hasil = Vec::new();
    for dir in subfolder(&akar.join("bluetooth")) {
        if let Some(nama) = baca_teks(&dir.join("name")) {
            hasil.push(nama);
        }
    }
    hasil
}

/// Semua bagian port dan perangkat dari satu pohon sysfs.
///
/// Dipakai backend Linux dengan akar `/sys` dan uji fixture dengan folder
/// tiruan. Folder yang tidak ada menjadi daftar kosong, bukan galat.
pub fn sysfs(akar: &Path) -> SysfsPorts {
    SysfsPorts {
        jaringan: jaringan_sysfs(akar),
        usb: usb_sysfs(akar),
        pci: pci_sysfs(akar),
        bluetooth: bluetooth_sysfs(akar),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mentah_jaringan(nama: &str, link: Option<u64>, maks: Option<u64>) -> MentahJaringan {
        MentahJaringan {
            nama: Some(nama.to_string()),
            mac: Some("02:00:00:00:00:01".to_string()),
            link_speed_mbps: link,
            max_speed_mbps: maks,
            ..MentahJaringan::default()
        }
    }

    #[test]
    fn id_pci_dan_usb_dibaca_dari_id_instans() {
        let (ven, dev) = id_pci(r"PCI\VEN_8086&DEV_15D7&SUBSYS_225917AA&REV_21\3&11583659&0&FE");
        assert_eq!(ven.as_deref(), Some("8086"));
        assert_eq!(dev.as_deref(), Some("15D7"));
        let (vid, pid) = id_usb(r"USB\VID_1C4F&PID_00BB&MI_01\7&397AE068&0&0001");
        assert_eq!(vid.as_deref(), Some("1C4F"));
        assert_eq!(pid.as_deref(), Some("00BB"));
        assert_eq!(id_pci("bukan id"), (None, None));
        assert_eq!(id_usb(r"USB\ROOT_HUB30\4&27A4DBA&0&0"), (None, None));
    }

    #[test]
    fn label_kecepatan_driver_diurai_ke_mbps() {
        assert_eq!(kecepatan_dari_label("1.0 Gbps Full Duplex"), Some(1_000));
        assert_eq!(kecepatan_dari_label("100 Mbps Full Duplex"), Some(100));
        assert_eq!(kecepatan_dari_label("10 Mbps Half Duplex"), Some(10));
        assert_eq!(kecepatan_dari_label("2.5 Gbps Full Duplex"), Some(2_500));
        assert_eq!(kecepatan_dari_label("Auto Negotiation"), None);
        assert_eq!(kecepatan_dari_label(""), None);
        assert_eq!(kecepatan_dari_label("0 Mbps Full Duplex"), None);
        assert_eq!(
            kecepatan_maks_dari_label([
                "Auto Negotiation",
                "10 Mbps Half Duplex",
                "100 Mbps Full Duplex",
                "1.0 Gbps Full Duplex",
            ]),
            Some(1_000)
        );
        assert_eq!(kecepatan_maks_dari_label(["Auto Negotiation"]), None);
    }

    #[test]
    fn label_pcie_dikenal_sampai_generasi_6() {
        assert_eq!(label_kecepatan_pcie(1), Some("2.5 GT/s"));
        assert_eq!(label_kecepatan_pcie(3), Some("8 GT/s"));
        assert_eq!(label_kecepatan_pcie(4), Some("16 GT/s"));
        assert_eq!(label_kecepatan_pcie(0), None);
        assert_eq!(label_kecepatan_pcie(99), None);
    }

    #[test]
    fn kecepatan_usb_low_speed_bukan_bulat() {
        assert_eq!(kecepatan_usb_dari_kode(1), Ok(12));
        assert_eq!(kecepatan_usb_dari_kode(2), Ok(480));
        assert_eq!(kecepatan_usb_dari_kode(3), Ok(5_000));
        assert!(kecepatan_usb_dari_kode(0).is_err());
        assert!(kecepatan_usb_dari_kode(9).is_err());
    }

    #[test]
    fn usb_lambat_hanya_diberi_dugaan() {
        assert!(dugaan_usb_lambat(12).is_some());
        assert!(dugaan_usb_lambat(480).is_none());
        assert!(dugaan_usb_lambat(5_000).is_none());
        let teks = dugaan_usb_lambat(12).unwrap_or("");
        assert!(teks.contains("dugaan"), "{teks}");
        assert!(teks.contains("kabel"), "{teks}");
        assert!(teks.contains("belum tentu kerusakan"), "{teks}");
    }

    #[test]
    fn kecepatan_link_dan_maksimum_terpisah_dan_beralasan() {
        let jaringan = Ok(vec![
            mentah_jaringan("Ethernet", Some(1_000), Some(1_000)),
            MentahJaringan {
                nama: Some("WiFi".to_string()),
                mac: None,
                link_speed_mbps: None,
                max_speed_mbps: None,
                alasan_link: Some("tidak ada tautan aktif".to_string()),
                alasan_maks: Some("driver nirkabel tanpa daftar kecepatan".to_string()),
                wireless: true,
            },
        ]);
        let ports = dari_mentah(&jaringan, &Ok(Vec::new()), &Ok(Vec::new()), &Ok(Vec::new()));
        let adaptor = ports.network_adapters.value().cloned().unwrap_or_default();
        assert_eq!(adaptor.len(), 2);
        let pertama = adaptor.first().map(|a| a.link_speed_mbps.value().copied());
        assert_eq!(pertama, Some(Some(1_000)));
        let kedua = adaptor.get(1);
        assert_eq!(
            kedua.map(|a| a.link_speed_mbps.value().copied()),
            Some(None),
            "kecepatan saat ini tanpa tautan harus tidak tersedia"
        );
        let alasan_maks = match kedua.map(|a| &a.max_speed_mbps) {
            Some(Value::Absent { reason }) => reason.as_str().to_string(),
            _ => String::new(),
        };
        assert_eq!(alasan_maks, "driver nirkabel tanpa daftar kecepatan");
        assert_eq!(kedua.map(|a| a.wireless.value().copied()), Some(Some(true)));
        // Jenis perangkat yang kosong menjadi tidak tersedia dengan alasan.
        assert!(ports.usb_devices.value().is_none());
        assert!(ports.pci_devices.value().is_none());
        assert!(ports.bluetooth.value().is_none());
    }

    #[test]
    fn usb_tanpa_kecepatan_membawa_alasan() {
        let usb = Ok(vec![MentahUsb {
            nama: Some("Kamera".to_string()),
            vendor_id: Some("04F2".to_string()),
            product_id: Some("B61E".to_string()),
            speed_mbps: None,
            alasan_kecepatan: Some("hub tidak bisa dibuka".to_string()),
        }]);
        let ports = dari_mentah(&Ok(Vec::new()), &usb, &Ok(Vec::new()), &Ok(Vec::new()));
        let daftar = ports.usb_devices.value().cloned().unwrap_or_default();
        let satu = daftar.first();
        let alasan_kecepatan = match satu.map(|u| &u.speed_mbps) {
            Some(Value::Absent { reason }) => reason.as_str().to_string(),
            _ => String::new(),
        };
        assert_eq!(alasan_kecepatan, "hub tidak bisa dibuka");
        assert_eq!(
            satu.and_then(|u| u.vendor_id.value().map(String::as_str)),
            Some("04F2")
        );
    }

    #[test]
    fn keempat_jenis_gagal_menjadi_galat_bagian() {
        let gagal: Result<Vec<MentahPci>, Reason> = Err(alasan("platform belum didukung"));
        let ports = dari_mentah(
            &Err(alasan("x")),
            &Err(alasan("y")),
            &gagal,
            &Ok(Vec::new()),
        );
        assert!(ports.pci_devices.value().is_none());
        assert!(ports.network_adapters.value().is_none());
    }

    /// Pohon sysfs tiruan; dihapus di akhir uji.
    struct Fixture {
        akar: PathBuf,
    }

    impl Fixture {
        fn baru(nama: &str) -> Result<Self, std::io::Error> {
            let akar =
                std::env::temp_dir().join(format!("cadiag-ports-{}-{nama}", std::process::id()));
            let _ = std::fs::remove_dir_all(&akar);
            std::fs::create_dir_all(&akar)?;
            Ok(Fixture { akar })
        }

        fn berkas(&self, relatif: &str, isi: &str) -> Result<(), std::io::Error> {
            let path = self.akar.join(relatif);
            if let Some(induk) = path.parent() {
                std::fs::create_dir_all(induk)?;
            }
            std::fs::write(path, isi)
        }

        fn folder(&self, relatif: &str) -> Result<(), std::io::Error> {
            std::fs::create_dir_all(self.akar.join(relatif))
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.akar);
        }
    }

    #[test]
    fn sysfs_fixture_jaringan_usb_pci_bluetooth() -> Result<(), Box<dyn std::error::Error>> {
        let fx = Fixture::baru("lengkap")?;
        // Jaringan fisik: Ethernet kabel dan WiFi.
        fx.folder("net/eth0/device")?;
        fx.berkas("net/eth0/address", "02:aa:bb:cc:dd:ee\n")?;
        fx.berkas("net/eth0/speed", "1000\n")?;
        fx.folder("net/wlan0/device")?;
        fx.folder("net/wlan0/wireless")?;
        fx.berkas("net/wlan0/address", "02:aa:bb:cc:dd:ff\n")?;
        fx.berkas("net/wlan0/speed", "-1\n")?;
        // Loopback dan tunnel bukan perangkat fisik.
        fx.folder("net/lo")?;
        fx.folder("net/tailscale0")?;
        // USB: satu perangkat high speed, satu low speed, satu antarmuka tanpa idVendor.
        fx.berkas("usb/1-2/idVendor", "0bda\n")?;
        fx.berkas("usb/1-2/idProduct", "8152\n")?;
        fx.berkas("usb/1-2/product", "USB 10/100 LAN\n")?;
        fx.berkas("usb/1-2/speed", "480\n")?;
        fx.berkas("usb/1-3/idVendor", "1c4f\n")?;
        fx.berkas("usb/1-3/idProduct", "00bb\n")?;
        fx.berkas("usb/1-3/speed", "1.5\n")?;
        fx.berkas("usb/1-2-1.0/bInterfaceClass", "ff\n")?;
        // PCI: satu PCIe dengan link speed, satu tanpa.
        fx.berkas("pci/dev-nic/vendor", "0x8086\n")?;
        fx.berkas("pci/dev-nic/device", "0x15d7\n")?;
        fx.berkas("pci/dev-nic/current_link_speed", "8.0 GT/s PCIe\n")?;
        fx.berkas("pci/dev-zgpu/vendor", "0x8086\n")?;
        fx.berkas("pci/dev-zgpu/device", "0x5917\n")?;
        // Bluetooth.
        fx.berkas("bluetooth/hci0/name", "ThinkPad Bluetooth\n")?;

        let hasil = sysfs(&fx.akar);
        assert_eq!(hasil.jaringan.len(), 2, "hanya antarmuka berfolder device");
        let eth = hasil.jaringan.first();
        assert_eq!(eth.and_then(|j| j.nama.as_deref()), Some("eth0"));
        assert_eq!(
            eth.and_then(|j| j.mac.as_deref()),
            Some("02:AA:BB:CC:DD:EE")
        );
        assert_eq!(eth.and_then(|j| j.link_speed_mbps), Some(1_000));
        assert_eq!(eth.and_then(|j| j.max_speed_mbps), None);
        assert_eq!(eth.map(|j| j.wireless), Some(false));
        let wlan = hasil.jaringan.get(1);
        assert_eq!(wlan.map(|j| j.wireless), Some(true));
        assert_eq!(wlan.and_then(|j| j.link_speed_mbps), None);
        assert!(wlan.and_then(|j| j.alasan_link.as_deref()).is_some());

        assert_eq!(hasil.usb.len(), 2, "antarmuka tanpa idVendor dilewati");
        let lan = hasil.usb.first();
        assert_eq!(lan.and_then(|u| u.nama.as_deref()), Some("USB 10/100 LAN"));
        assert_eq!(lan.and_then(|u| u.speed_mbps), Some(480));
        let keyboard = hasil.usb.get(1);
        assert_eq!(keyboard.and_then(|u| u.speed_mbps), None);
        assert!(
            keyboard
                .and_then(|u| u.alasan_kecepatan.as_deref())
                .unwrap_or("")
                .contains("1.5")
        );

        assert_eq!(hasil.pci.len(), 2);
        let nic = hasil.pci.first();
        assert_eq!(nic.and_then(|p| p.vendor_id.as_deref()), Some("8086"));
        assert_eq!(nic.and_then(|p| p.device_id.as_deref()), Some("15D7"));
        assert_eq!(
            nic.and_then(|p| p.link_speed.as_deref()),
            Some("8.0 GT/s PCIe")
        );
        let igpu = hasil.pci.get(1);
        assert_eq!(igpu.and_then(|p| p.link_speed.as_deref()), None);
        assert!(igpu.and_then(|p| p.alasan_kecepatan.as_deref()).is_some());

        assert_eq!(hasil.bluetooth, vec!["ThinkPad Bluetooth".to_string()]);
        Ok(())
    }

    #[test]
    fn sysfs_folder_hilang_menjadi_daftar_kosong() -> Result<(), Box<dyn std::error::Error>> {
        let fx = Fixture::baru("kosong")?;
        let hasil = sysfs(&fx.akar);
        assert!(hasil.jaringan.is_empty());
        assert!(hasil.usb.is_empty());
        assert!(hasil.pci.is_empty());
        assert!(hasil.bluetooth.is_empty());
        Ok(())
    }
}

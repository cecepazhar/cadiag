//! Isi tiap bagian snapshot.
//!
//! Semua medan memakai [`Value`] supaya nilai yang tidak terbaca selalu membawa
//! alasan, dan nilai yang terbaca selalu membawa mutu serta sumber.
//! Kolom baru boleh ditambah; pembaca lama mengabaikannya. Mengubah arti atau
//! menghapus kolom menaikkan versi skema.

use serde::{Deserialize, Serialize};

use crate::value::Value;

/// CPU: nama, inti, frekuensi, cache, dan fitur.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-model.ts"))]
pub struct Cpu {
    /// Nama model yang dilaporkan CPUID atau sistem.
    pub model: Value<String>,
    /// Pembuat CPU.
    pub vendor: Value<String>,
    /// Jumlah inti fisik.
    pub physical_cores: Value<u32>,
    /// Jumlah thread logis.
    pub logical_cores: Value<u32>,
    /// Frekuensi dasar dalam MHz.
    pub base_mhz: Value<u64>,
    /// Frekuensi tertinggi yang dilaporkan dalam MHz.
    pub boost_mhz: Value<u64>,
    /// Cache L1 dalam byte; per inti.
    pub cache_l1_bytes: Value<u64>,
    /// Cache L2 dalam byte; per inti.
    pub cache_l2_bytes: Value<u64>,
    /// Cache L3 dalam byte; bersama seluruh inti.
    pub cache_l3_bytes: Value<u64>,
    /// Nama soket.
    pub socket: Value<String>,
    /// Daftar kumpulan instruksi yang dilaporkan, misalnya `avx2`.
    pub instruction_sets: Value<Vec<String>>,
    /// Dukungan virtualisasi hardware.
    pub virtualization: Value<bool>,
}

/// RAM: total, slot, kecepatan, dan dugaan jumlah channel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-model.ts"))]
pub struct Ram {
    /// Total RAM terpasang dalam byte.
    pub total_bytes: Value<u64>,
    /// Daftar slot memori.
    pub slots: Value<Vec<MemorySlot>>,
    /// Kecepatan terpasang dalam MT/s.
    pub installed_speed_mts: Value<u32>,
    /// Kecepatan terdaftar (XMP/EXPO/JEDEC) dalam MT/s.
    pub rated_speed_mts: Value<u32>,
    /// Dugaan jumlah channel; selalu bermutu `perkiraan`.
    pub channels_estimated: Value<u8>,
}

/// Satu slot memori.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-model.ts"))]
pub struct MemorySlot {
    /// Penanda lokasi slot, misalnya `DIMM_A1`.
    pub locator: Value<String>,
    /// Kapasitas modul dalam byte.
    pub size_bytes: Value<u64>,
    /// Kecepatan terpasang dalam MT/s.
    pub installed_speed_mts: Value<u32>,
    /// Kecepatan terdaftar dalam MT/s.
    pub rated_speed_mts: Value<u32>,
    /// Jenis memori, misalnya `DDR4` atau `DDR5`.
    pub memory_type: Value<String>,
    /// Pembuat modul.
    pub manufacturer: Value<String>,
    /// Nomor bagian modul.
    pub part_number: Value<String>,
}

/// Board dan BIOS.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-model.ts"))]
pub struct Board {
    /// Pembuat board.
    pub board_vendor: Value<String>,
    /// Nama produk board.
    pub board_name: Value<String>,
    /// Versi board.
    pub board_version: Value<String>,
    /// Pembuat BIOS.
    pub bios_vendor: Value<String>,
    /// Versi BIOS.
    pub bios_version: Value<String>,
    /// Tanggal BIOS seperti dilaporkan, biasanya `MM/DD/YYYY`.
    pub bios_date: Value<String>,
}

/// GPU dan monitor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-model.ts"))]
pub struct Gpu {
    /// Daftar adaptor grafis.
    pub adapters: Value<Vec<GpuAdapter>>,
    /// Daftar monitor.
    pub monitors: Value<Vec<Monitor>>,
}

/// Satu adaptor grafis.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-model.ts"))]
pub struct GpuAdapter {
    /// Nama adaptor.
    pub name: Value<String>,
    /// Pembuat adaptor.
    pub vendor: Value<String>,
    /// Kapasitas memori video dalam byte.
    pub vram_bytes: Value<u64>,
    /// Versi driver terpasang.
    pub driver_version: Value<String>,
}

/// Satu monitor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-model.ts"))]
pub struct Monitor {
    /// Nama monitor dari EDID.
    pub name: Value<String>,
    /// Lebar resolusi dalam piksel.
    pub resolution_x: Value<u32>,
    /// Tinggi resolusi dalam piksel.
    pub resolution_y: Value<u32>,
    /// Diagonal layar dalam milimeter.
    pub diagonal_mm: Value<u32>,
    /// Klaim gamut dari EDID; hanya klaim pabrik, bukan hasil ukur.
    pub gamut_claim: Value<String>,
}

/// Storage: daftar disk dan ringkasan SMART.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-model.ts"))]
pub struct Storage {
    /// Daftar disk.
    pub disks: Value<Vec<Disk>>,
}

/// Satu disk.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-model.ts"))]
pub struct Disk {
    /// Nama model disk.
    pub model: Value<String>,
    /// Bus: `nvme`, `sata`, atau `usb`.
    pub bus: Value<String>,
    /// Kapasitas dalam byte.
    pub capacity_bytes: Value<u64>,
    /// Versi firmware.
    pub firmware: Value<String>,
    /// NVMe `critical_warning`; 0 berarti tidak ada peringatan.
    pub critical_warning: Value<u64>,
    /// NVMe `percentage_used` dalam persen.
    pub percentage_used: Value<u8>,
    /// Jumlah kesalahan media NVMe.
    pub media_errors: Value<u64>,
    /// Suhu disk dalam derajat Celsius.
    pub temperature_c: Value<u16>,
    /// Jumlah jam menyala.
    pub power_on_hours: Value<u64>,
    /// SATA atribut reallocated sector.
    pub reallocated_sectors: Value<u64>,
    /// SATA atribut current pending sector.
    pub pending_sectors: Value<u64>,
    /// SATA atribut offline uncorrectable sector.
    pub uncorrectable_sectors: Value<u64>,
}

/// Baterai.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-model.ts"))]
pub struct Battery {
    /// Nama baterai.
    pub name: Value<String>,
    /// Kapasitas desain dalam mWh.
    pub design_mwh: Value<u64>,
    /// Kapasitas penuh sekarang dalam mWh.
    pub full_mwh: Value<u64>,
    /// Keausan dalam persen; bisa negatif bila kapasitas penuh melebihi desain.
    pub wear_percent: Value<f64>,
    /// Jumlah siklus; 0 dianggap tidak dilaporkan.
    pub cycles: Value<u32>,
    /// Laju daya dalam mW saat diukur.
    pub power_rate_mw: Value<i64>,
}

/// Port dan perangkat: jaringan, USB, PCI, Bluetooth.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-model.ts"))]
pub struct Ports {
    /// Daftar adaptor jaringan.
    pub network_adapters: Value<Vec<NetworkAdapter>>,
    /// Daftar perangkat USB.
    pub usb_devices: Value<Vec<UsbDevice>>,
    /// Daftar perangkat PCI.
    pub pci_devices: Value<Vec<PciDevice>>,
    /// Nama adaptor atau perangkat Bluetooth.
    pub bluetooth: Value<Vec<String>>,
}

/// Satu adaptor jaringan.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-model.ts"))]
pub struct NetworkAdapter {
    /// Nama adaptor.
    pub name: Value<String>,
    /// Alamat MAC seperti dilaporkan.
    pub mac: Value<String>,
    /// Kecepatan link saat ini dalam Mbps.
    pub link_speed_mbps: Value<u64>,
    /// Kecepatan link maksimum dalam Mbps.
    pub max_speed_mbps: Value<u64>,
    /// Benar bila adaptor nirkabel.
    pub wireless: Value<bool>,
}

/// Satu perangkat USB.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-model.ts"))]
pub struct UsbDevice {
    /// Nama perangkat.
    pub name: Value<String>,
    /// ID vendor USB, misalnya `8086`.
    pub vendor_id: Value<String>,
    /// ID produk USB.
    pub product_id: Value<String>,
    /// Kecepatan tautan dalam Mbps.
    pub speed_mbps: Value<u32>,
}

/// Satu perangkat PCI.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-model.ts"))]
pub struct PciDevice {
    /// Nama perangkat.
    pub name: Value<String>,
    /// ID vendor PCI, misalnya `10de`.
    pub vendor_id: Value<String>,
    /// ID perangkat PCI.
    pub device_id: Value<String>,
    /// Kecepatan link PCIe seperti dilaporkan, misalnya `8 GT/s`.
    pub link_speed: Value<String>,
}

/// Sensor suhu, kipas, tegangan, dan throttling.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-model.ts"))]
pub struct Sensors {
    /// Daftar bacaan suhu.
    pub temperatures: Value<Vec<TemperatureReading>>,
    /// Daftar bacaan kipas.
    pub fans: Value<Vec<FanReading>>,
    /// Daftar bacaan tegangan.
    pub voltages: Value<Vec<VoltageReading>>,
    /// Benar bila throttling terdeteksi saat pengukuran.
    pub throttling: Value<bool>,
}

/// Satu bacaan suhu.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-model.ts"))]
pub struct TemperatureReading {
    /// Label pembacaan, misalnya nama sensor.
    pub label: Value<String>,
    /// Suhu dalam derajat Celsius.
    pub celsius: Value<f64>,
}

/// Satu bacaan kipas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-model.ts"))]
pub struct FanReading {
    /// Label pembacaan.
    pub label: Value<String>,
    /// Putaran per menit.
    pub rpm: Value<u32>,
}

/// Satu bacaan tegangan.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-model.ts"))]
pub struct VoltageReading {
    /// Label pembacaan.
    pub label: Value<String>,
    /// Tegangan dalam volt.
    pub volts: Value<f64>,
}

/// Software terpasang, driver, dan update tertunda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-model.ts"))]
pub struct Software {
    /// Daftar aplikasi terpasang.
    pub installed: Value<Vec<SoftwareEntry>>,
    /// Daftar driver terpasang.
    pub drivers: Value<Vec<SoftwareEntry>>,
    /// Daftar update yang tertunda.
    pub pending_updates: Value<Vec<PendingUpdate>>,
}

/// Satu aplikasi atau driver terpasang.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-model.ts"))]
pub struct SoftwareEntry {
    /// Nama aplikasi atau driver.
    pub name: Value<String>,
    /// Versi terpasang.
    pub version: Value<String>,
    /// Pembuat.
    pub publisher: Value<String>,
}

/// Satu update tertunda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-model.ts"))]
pub struct PendingUpdate {
    /// Judul update.
    pub title: Value<String>,
    /// Jenis update, misalnya `driver`, `security`, atau `update`.
    pub kind: Value<String>,
}

/// Sistem operasi.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-model.ts"))]
pub struct Os {
    /// Nama sistem operasi.
    pub name: Value<String>,
    /// Versi.
    pub version: Value<String>,
    /// Nomor build.
    pub build: Value<String>,
    /// Arsitektur, misalnya `x86_64`.
    pub architecture: Value<String>,
    /// Tanggal pemasangan.
    pub installed_at: Value<String>,
}

/// Kejadian crash.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-model.ts"))]
pub struct Crash {
    /// Daftar kejadian crash.
    pub events: Value<Vec<CrashEvent>>,
}

/// Satu kejadian crash.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-model.ts"))]
pub struct CrashEvent {
    /// Waktu kejadian, seperti dicatat sumber.
    pub occurred_at: Value<String>,
    /// Kode kejadian, misalnya kode BugCheck.
    pub code: Value<String>,
    /// Sumber catatan, misalnya `BugCheck` atau `pstore`.
    pub source: Value<String>,
}

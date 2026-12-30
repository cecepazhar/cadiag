//! Sumber data untuk sistem operasi yang belum didukung.
//!
//! Semua fungsi mengembalikan alasan yang jelas; tidak ada nilai karangan.

use cadiag_model::{GpuAdapter, Os, Reason, Value};

use crate::baterai::MentahBaterai;
use crate::gpu::MentahEdid;
use crate::nilai::alasan;
use crate::ports::{MentahJaringan, MentahPci, MentahUsb};

/// Sumber total RAM (tidak ada di platform ini).
pub const SUMBER_MEMORI_TOTAL: &str = "platform belum didukung";

/// Tabel SMBIOS tidak tersedia di platform ini.
pub fn tabel_smbios() -> Result<Vec<u8>, Reason> {
    Err(alasan("tabel SMBIOS belum didukung di platform ini"))
}

/// Total RAM tidak tersedia di platform ini.
pub fn memori_total() -> Result<u64, Reason> {
    Err(alasan("total RAM belum didukung di platform ini"))
}

/// Sistem operasi tidak tersedia di platform ini.
pub fn sistem_operasi() -> Os {
    let alasan = alasan("sistem operasi belum didukung di platform ini");
    Os {
        name: Value::absent(alasan.clone()),
        version: Value::absent(alasan.clone()),
        build: Value::absent(alasan.clone()),
        architecture: Value::absent(alasan.clone()),
        installed_at: Value::absent(alasan),
    }
}

/// GPU tidak tersedia di platform ini.
pub fn adaptor_gpu() -> Result<Vec<GpuAdapter>, Reason> {
    Err(alasan("GPU belum didukung di platform ini"))
}

/// EDID monitor tidak tersedia di platform ini.
pub fn monitor_edid() -> Result<Vec<MentahEdid>, Reason> {
    Err(alasan("EDID monitor belum didukung di platform ini"))
}

/// Baterai tidak tersedia di platform ini.
pub fn baterai() -> Result<Vec<MentahBaterai>, Reason> {
    Err(alasan("baterai belum didukung di platform ini"))
}

/// Jaringan tidak tersedia di platform ini.
pub fn jaringan() -> Result<Vec<MentahJaringan>, Reason> {
    Err(alasan("port dan perangkat belum didukung di platform ini"))
}

/// USB tidak tersedia di platform ini.
pub fn usb() -> Result<Vec<MentahUsb>, Reason> {
    Err(alasan("port dan perangkat belum didukung di platform ini"))
}

/// PCI tidak tersedia di platform ini.
pub fn pci() -> Result<Vec<MentahPci>, Reason> {
    Err(alasan("port dan perangkat belum didukung di platform ini"))
}

/// Bluetooth tidak tersedia di platform ini.
pub fn bluetooth() -> Result<Vec<String>, Reason> {
    Err(alasan("port dan perangkat belum didukung di platform ini"))
}

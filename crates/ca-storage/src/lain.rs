//! Platform selain Windows dan Linux.
//!
//! Tidak ada backend pembacaan; daftar NVMe dan SATA selalu gagal dengan alasan
//! yang jelas, bukan daftar kosong yang bisa disalahartikan sebagai "tidak ada
//! perangkat".

use crate::{Galat, PengendaliAta, PengendaliNvme, PengendaliUsb};

/// Tidak tersedia di platform ini.
pub fn semua() -> Result<Vec<PengendaliNvme>, Galat> {
    Err(Galat::Sistem(
        "pembacaan NVMe hanya tersedia di Windows dan Linux".to_string(),
    ))
}

/// Tidak tersedia di platform ini.
pub fn semua_ata() -> Result<Vec<PengendaliAta>, Galat> {
    Err(Galat::Sistem(
        "pembacaan SATA/ATA hanya tersedia di Windows dan Linux".to_string(),
    ))
}

/// Tidak tersedia di platform ini.
pub fn semua_usb() -> Result<Vec<PengendaliUsb>, Galat> {
    Err(Galat::Sistem(
        "pembacaan jembatan USB hanya tersedia di Windows dan Linux".to_string(),
    ))
}

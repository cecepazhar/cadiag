//! Platform selain Windows dan Linux.
//!
//! Tidak ada backend pembacaan; daftar NVMe selalu gagal dengan alasan yang
//! jelas, bukan daftar kosong yang bisa disalahartikan sebagai "tidak ada
//! perangkat".

use crate::{Galat, PengendaliNvme};

/// Tidak tersedia di platform ini.
pub fn semua() -> Result<Vec<PengendaliNvme>, Galat> {
    Err(Galat::Sistem(
        "pembacaan NVMe hanya tersedia di Windows dan Linux".to_string(),
    ))
}

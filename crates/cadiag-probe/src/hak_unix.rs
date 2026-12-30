//! Deteksi hak administrator di Unix/Linux lewat effective UID.

use std::fs;

/// Benar bila effective UID proses ini 0.
///
/// `/proc/self/status` tidak bisa dibaca atau tidak memuat `Uid:` dianggap
/// bukan administrator.
pub fn adalah_admin() -> bool {
    match fs::read_to_string("/proc/self/status") {
        Ok(teks) => crate::hak::euid_dari_status(&teks) == Some(0),
        Err(_) => false,
    }
}

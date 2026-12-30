//! Deteksi hak administrator.
//!
//! - Windows: token proses ini, `TokenElevation` = 1 (UAC sudah disetujui).
//! - Unix/Linux: effective UID 0 dari `/proc/self/status`.
//!
//! Gagal membaca keadaan proses dianggap **bukan** administrator, supaya probe
//! yang butuh hak administrator mendapat alasan, bukan berjalan tanpa izin.
//! Deteksi ini hanya untuk memilih jalan probe; batas akses yang sebenarnya
//! tetap ditentukan sistem operasi.

/// Benar bila proses berjalan dengan hak administrator.
#[cfg(windows)]
pub fn adalah_admin() -> bool {
    crate::hak_windows::adalah_admin()
}

/// Benar bila proses berjalan dengan hak administrator (effective UID 0).
#[cfg(unix)]
pub fn adalah_admin() -> bool {
    crate::hak_unix::adalah_admin()
}

/// Benar bila proses berjalan dengan hak administrator; sistem lain: `false`.
#[cfg(not(any(windows, unix)))]
pub fn adalah_admin() -> bool {
    false
}

/// Effective UID dari isi `/proc/self/status` pada baris `Uid:`.
///
/// Baris berisi empat angka: real, effective, saved, dan filesystem UID.
/// `None` bila baris atau medannya tidak ada atau bukan angka.
// Di Windows fungsi ini tidak dipakai jalur produksi (hak_windows memakai
// token proses), hanya oleh uji parser.
#[cfg_attr(not(unix), allow(dead_code))]
pub fn euid_dari_status(teks: &str) -> Option<u32> {
    let baris = teks.lines().find(|b| b.starts_with("Uid:"))?;
    let sisa = baris.strip_prefix("Uid:")?;
    let medan: Vec<&str> = sisa.split_whitespace().collect();
    medan.get(1)?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::euid_dari_status;

    #[test]
    fn euid_dibaca_dari_baris_uid() {
        let contoh = "Name:\tbash\nUid:\t1000\t1000\t1000\t1000\nGid:\t1000\t1000\t1000\t1000\n";
        assert_eq!(euid_dari_status(contoh), Some(1000));
    }

    #[test]
    fn euid_root_dari_baris_uid() {
        let contoh = "Uid:\t0\t0\t0\t0\n";
        assert_eq!(euid_dari_status(contoh), Some(0));
    }

    #[test]
    fn euid_kosong_atau_rusak_menjadi_none() {
        assert_eq!(euid_dari_status(""), None);
        assert_eq!(euid_dari_status("Name:\tsh\n"), None);
        assert_eq!(euid_dari_status("Uid:\n"), None);
        assert_eq!(euid_dari_status("Uid:\t1000\n"), None);
        assert_eq!(euid_dari_status("Uid:\t1000\tbukan\tnol\tnol\n"), None);
        assert_eq!(euid_dari_status("XUid:\t0\t0\t0\t0\n"), None);
    }
}

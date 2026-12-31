//! Pembacaan RAM kosong dari OS tanpa hak khusus.
//!
//! Windows: `GlobalMemoryStatusEx` (`ullTotalPhys`, `ullAvailPhys`) lewat
//! `kernel32`. Linux: `/proc/meminfo` (`MemTotal`, `MemAvailable`).
//! Platform lain: tidak tersedia dengan alasan dua bahasa.

use crate::teks::TeksDua;

/// Keadaan memori fisik yang dilaporkan OS.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatusMemori {
    /// Total RAM fisik dalam bita.
    pub total_bytes: u64,
    /// RAM kosong yang bisa dipakai aplikasi dalam bita.
    pub tersedia_bytes: u64,
}

#[cfg(windows)]
#[allow(unsafe_code)]
mod plat {
    use super::StatusMemori;
    use crate::teks::TeksDua;

    /// Struktur `MEMORYSTATUSEX` dari `winbase.h`.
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

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GlobalMemoryStatusEx(status: *mut MemoryStatusEx) -> i32;
    }

    pub(super) fn status() -> Result<StatusMemori, TeksDua> {
        let panjang = u32::try_from(std::mem::size_of::<MemoryStatusEx>()).unwrap_or(0);
        let mut status = MemoryStatusEx {
            panjang,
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
        // GlobalMemoryStatusEx hanya menulis isi struct itu dan tidak menyimpan
        // penunjuknya setelah kembali.
        let ok = unsafe { GlobalMemoryStatusEx(&mut status) };
        if ok == 0 {
            let galat = std::io::Error::last_os_error();
            return Err(TeksDua::baru(
                format!("GlobalMemoryStatusEx gagal: {galat}"),
                format!("GlobalMemoryStatusEx failed: {galat}"),
            ));
        }
        if status.fisik_tersedia > status.total_fisik {
            return Err(TeksDua::baru(
                format!(
                    "GlobalMemoryStatusEx memberi RAM kosong {} melebihi total {}",
                    status.fisik_tersedia, status.total_fisik
                ),
                format!(
                    "GlobalMemoryStatusEx reported free RAM {} above total {}",
                    status.fisik_tersedia, status.total_fisik
                ),
            ));
        }
        Ok(super::StatusMemori {
            total_bytes: status.total_fisik,
            tersedia_bytes: status.fisik_tersedia,
        })
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn global_memory_status_ex_membaca_ram_positif() {
            let hasil = status();
            assert!(hasil.is_ok(), "status memori harus terbaca di Windows");
            if let Ok(status) = hasil {
                assert!(status.total_bytes > 0);
                assert!(status.tersedia_bytes > 0);
                assert!(status.tersedia_bytes <= status.total_bytes);
            }
        }
    }
}

#[cfg(target_os = "linux")]
mod plat {
    use crate::teks::TeksDua;

    const BERKAS_MEMINFO: &str = "/proc/meminfo";

    pub(super) fn status() -> Result<super::StatusMemori, TeksDua> {
        let teks = std::fs::read_to_string(BERKAS_MEMINFO).map_err(|galat| {
            TeksDua::baru(
                format!("{BERKAS_MEMINFO} tidak terbaca: {galat}"),
                format!("{BERKAS_MEMINFO} unreadable: {galat}"),
            )
        })?;
        let mut total_kib: Option<u64> = None;
        let mut tersedia_kib: Option<u64> = None;
        for baris in teks.lines() {
            let Some((kunci, sisa)) = baris.split_once(':') else {
                continue;
            };
            let Some(nilai) = sisa
                .split_whitespace()
                .next()
                .and_then(|angka| angka.parse::<u64>().ok())
            else {
                continue;
            };
            match kunci.trim() {
                "MemTotal" => total_kib = Some(nilai),
                "MemAvailable" => tersedia_kib = Some(nilai),
                _ => {}
            }
        }
        let total = total_kib
            .map(|kib| kib.saturating_mul(1024))
            .ok_or_else(|| {
                TeksDua::baru(
                    format!("{BERKAS_MEMINFO} tanpa MemTotal"),
                    format!("{BERKAS_MEMINFO} has no MemTotal"),
                )
            })?;
        let tersedia = tersedia_kib
            .map(|kib| kib.saturating_mul(1024))
            .ok_or_else(|| {
                TeksDua::baru(
                    format!("{BERKAS_MEMINFO} tanpa MemAvailable"),
                    format!("{BERKAS_MEMINFO} has no MemAvailable"),
                )
            })?;
        if tersedia > total {
            return Err(TeksDua::baru(
                format!("MemAvailable {tersedia} melebihi MemTotal {total}"),
                format!("MemAvailable {tersedia} above MemTotal {total}"),
            ));
        }
        Ok(super::StatusMemori {
            total_bytes: total,
            tersedia_bytes: tersedia,
        })
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn meminfo_membaca_ram_positif() {
            let hasil = status();
            assert!(hasil.is_ok(), "status memori harus terbaca di Linux");
            if let Ok(status) = hasil {
                assert!(status.total_bytes > 0);
                assert!(status.tersedia_bytes > 0);
                assert!(status.tersedia_bytes <= status.total_bytes);
            }
        }
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
mod plat {
    use super::StatusMemori;
    use crate::teks::TeksDua;

    pub(super) fn status() -> Result<StatusMemori, TeksDua> {
        Err(TeksDua::baru(
            "tidak tersedia: pembacaan RAM kosong hanya didukung di Windows dan Linux",
            "unavailable: free RAM query is only supported on Windows and Linux",
        ))
    }
}

/// Membaca RAM kosong yang bisa dipakai aplikasi.
pub fn status_memori() -> Result<StatusMemori, TeksDua> {
    plat::status()
}

//! Sumber data Linux: tabel SMBIOS dari sysfs, total RAM dari `/proc/meminfo`,
//! dan bagian sistem operasi dari `/etc/os-release` serta `/proc/sys`.
//!
//! Membaca tabel DMI di `/sys/firmware/dmi/tables/DMI` membutuhkan hak
//! administrator; probe yang membutuhkannya menandai `butuh_admin()` sehingga
//! pemeriksaan hak dilakukan sekali di penjalan probe (`Probe::butuh_admin`).

use cadiag_model::{Os, Reason, Value};

use crate::nilai::{alasan, sumber};

/// Berkas tabel struktur SMBIOS di sysfs (tanpa kepala).
pub const BERKAS_DMI: &str = "/sys/firmware/dmi/tables/DMI";
/// Berkas entry point SMBIOS di sysfs (memuat versi).
pub const BERKAS_ENTRY: &str = "/sys/firmware/dmi/tables/smbios_entry_point";
/// Berkas total memori.
pub const BERKAS_MEMINFO: &str = "/proc/meminfo";
/// Sumber total RAM.
pub const SUMBER_MEMORI_TOTAL: &str = "/proc/meminfo MemTotal";

/// Tabel `RawSMBIOSData` yang disusun dari sysfs: kepala 8 bita buatan lalu
/// tabel DMI apa adanya. Kepala diperlukan agar bentuknya sama dengan Windows.
pub fn tabel_smbios() -> Result<Vec<u8>, Reason> {
    let tabel = std::fs::read(BERKAS_DMI).map_err(|e| {
        alasan(format!(
            "{BERKAS_DMI} tidak terbaca: {e} (butuh hak administrator)"
        ))
    })?;
    if tabel.is_empty() {
        return Err(alasan(format!("{BERKAS_DMI} kosong")));
    }
    let versi = std::fs::read(BERKAS_ENTRY)
        .ok()
        .and_then(|entry| versi_dari_entry(&entry))
        .unwrap_or((3, 0));
    let panjang = u32::try_from(tabel.len())
        .map_err(|_| alasan("tabel DMI terlalu panjang untuk kepala SMBIOS"))?;
    let mut raw = vec![0u8, versi.0, versi.1, 0];
    raw.extend_from_slice(&panjang.to_le_bytes());
    raw.extend_from_slice(&tabel);
    Ok(raw)
}

/// (mayor, minor) SMBIOS dari isi berkas entry point.
///
/// Entry point SMBIOS 2.x dibuka dengan `_SM_`, SMBIOS 3.x dengan `_SM3_`;
/// bita 6 dan 7 berisi versi untuk keduanya.
pub fn versi_dari_entry(entry: &[u8]) -> Option<(u8, u8)> {
    let tanda = entry.get(..4)?;
    if tanda != b"_SM_".as_slice() && tanda != b"_SM3_".as_slice() {
        return None;
    }
    Some((*entry.get(6)?, *entry.get(7)?))
}

/// Total RAM fisik dalam byte dari `/proc/meminfo`.
pub fn memori_total() -> Result<u64, Reason> {
    let teks = std::fs::read_to_string(BERKAS_MEMINFO)
        .map_err(|e| alasan(format!("{BERKAS_MEMINFO} tidak terbaca: {e}")))?;
    baris_memtotal(&teks).ok_or_else(|| alasan(format!("{BERKAS_MEMINFO} tidak memuat MemTotal")))
}

/// Nilai `MemTotal` dalam byte dari isi `/proc/meminfo`.
pub fn baris_memtotal(teks: &str) -> Option<u64> {
    let baris = teks.lines().find(|b| b.starts_with("MemTotal:"))?;
    let sisa = baris.strip_prefix("MemTotal:")?;
    let angka = sisa.split_whitespace().next()?;
    let kb: u64 = angka.parse().ok()?;
    Some(kb.saturating_mul(1024))
}

/// Nilai satu kunci `KEY=value` dari isi `/etc/os-release`, tanpa kutip.
pub fn kunci_os_release(teks: &str, nama: &str) -> Option<String> {
    for baris in teks.lines() {
        let baris = baris.trim();
        if let Some(sisa) = baris.strip_prefix(nama)
            && let Some(nilai) = sisa.strip_prefix('=')
        {
            let nilai = nilai.trim().trim_matches('"').trim();
            if !nilai.is_empty() {
                return Some(nilai.to_string());
            }
        }
    }
    None
}

/// Bagian sistem operasi Linux.
pub fn sistem_operasi() -> Os {
    let os_release = std::fs::read_to_string("/etc/os-release").unwrap_or_default();
    let nama = kunci_os_release(&os_release, "PRETTY_NAME")
        .or_else(|| kunci_os_release(&os_release, "NAME"));
    let versi = kunci_os_release(&os_release, "VERSION_ID");
    let build = std::fs::read_to_string("/proc/sys/kernel/osrelease")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let name = match nama {
        Some(n) => Value::reported(n, sumber("/etc/os-release")),
        None => Value::absent(alasan("/etc/os-release tidak terbaca atau tanpa NAME")),
    };
    let version = match versi {
        Some(v) => Value::reported(v, sumber("/etc/os-release VERSION_ID")),
        None => Value::absent(alasan("/etc/os-release tidak memuat VERSION_ID")),
    };
    let build = match build {
        Some(b) => Value::reported(b, sumber("/proc/sys/kernel/osrelease")),
        None => Value::absent(alasan("/proc/sys/kernel/osrelease tidak terbaca")),
    };
    Os {
        name,
        version,
        build,
        architecture: Value::reported(
            std::env::consts::ARCH.to_string(),
            sumber("std::env::consts::ARCH"),
        ),
        installed_at: Value::absent(alasan(
            "Linux tidak melaporkan tanggal pemasangan secara baku",
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entry_point_smbios_mengenali_versi() {
        let mut sm3 = vec![0u8; 24];
        if let Some(t) = sm3.get_mut(..4) {
            t.copy_from_slice(b"_SM3_");
        }
        if let Some(v) = sm3.get_mut(6..8) {
            v.copy_from_slice(&[3, 2]);
        }
        assert_eq!(versi_dari_entry(&sm3), Some((3, 2)));

        let mut sm2 = vec![0u8; 16];
        if let Some(t) = sm2.get_mut(..4) {
            t.copy_from_slice(b"_SM_");
        }
        if let Some(v) = sm2.get_mut(6..8) {
            v.copy_from_slice(&[2, 8]);
        }
        assert_eq!(versi_dari_entry(&sm2), Some((2, 8)));

        assert_eq!(versi_dari_entry(b"xxxx\0\0\x03\x00"), None);
        assert_eq!(versi_dari_entry(b"_SM"), None);
    }

    #[test]
    fn memtotal_dibaca_dalam_byte() {
        let contoh = "MemTotal:       16303008 kB\nMemFree:         123456 kB\n";
        assert_eq!(baris_memtotal(contoh), Some(16_303_008 * 1024));
        assert_eq!(baris_memtotal("MemFree: 1 kB\n"), None);
        assert_eq!(baris_memtotal("MemTotal: bukan angka kB\n"), None);
    }

    #[test]
    fn os_release_mengenali_kunci() {
        let contoh = "NAME=\"Fedora Linux\"\nVERSION_ID=41\nPRETTY_NAME=\"Fedora Linux 41 (Workstation Edition)\"\n";
        assert_eq!(
            kunci_os_release(contoh, "PRETTY_NAME").as_deref(),
            Some("Fedora Linux 41 (Workstation Edition)")
        );
        assert_eq!(
            kunci_os_release(contoh, "VERSION_ID").as_deref(),
            Some("41")
        );
        assert_eq!(kunci_os_release(contoh, "ID"), None);
        // "NAME" tidak boleh cocok dengan "PRETTY_NAME".
        assert_eq!(
            kunci_os_release(contoh, "NAME").as_deref(),
            Some("Fedora Linux")
        );
    }
}

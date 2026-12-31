//! Sumber data Linux: tabel SMBIOS dari sysfs, total RAM dari `/proc/meminfo`,
//! bagian sistem operasi dari `/etc/os-release` serta `/proc/sys`, dan GPU
//! serta EDID monitor dari sysfs DRM (`/sys/class/drm`).
//!
//! Membaca tabel DMI di `/sys/firmware/dmi/tables/DMI` membutuhkan hak
//! administrator; probe yang membutuhkannya menandai `butuh_admin()` sehingga
//! pemeriksaan hak dilakukan sekali di penjalan probe (`Probe::butuh_admin`).

use std::path::{Path, PathBuf};

use cadiag_model::{GpuAdapter, Os, PendingUpdate, Reason, Value};

use crate::baterai::{MentahBaterai, sysfs};
use crate::gpu::MentahEdid;
use crate::nilai::{alasan, sumber};
use crate::ports::{MentahJaringan, MentahPci, MentahUsb};
use crate::software::{MentahAplikasi, MentahEntri};

/// Berkas tabel struktur SMBIOS di sysfs (tanpa kepala).
pub const BERKAS_DMI: &str = "/sys/firmware/dmi/tables/DMI";
/// Berkas entry point SMBIOS di sysfs (memuat versi).
pub const BERKAS_ENTRY: &str = "/sys/firmware/dmi/tables/smbios_entry_point";
/// Berkas total memori.
pub const BERKAS_MEMINFO: &str = "/proc/meminfo";
/// Sumber total RAM.
pub const SUMBER_MEMORI_TOTAL: &str = "/proc/meminfo MemTotal";
/// Folder sysfs DRM.
pub const FOLDER_DRM: &str = "/sys/class/drm";
/// Folder sysfs power supply (baterai dan adaptor listrik).
pub const FOLDER_POWER_SUPPLY: &str = "/sys/class/power_supply";
/// Akar sysfs untuk port dan perangkat.
pub const AKAR_SYSFS: &str = "/sys";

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

/// Isi berkas sysfs sebagai teks tanpa spasi tepi.
fn baca_teks(path: &Path) -> Option<String> {
    let teks = std::fs::read_to_string(path).ok()?;
    let teks = teks.trim().to_string();
    (!teks.is_empty()).then_some(teks)
}

/// Semua entri `/sys/class/drm` yang namanya berawalan `card`, terurut.
///
/// Nama tanpa tanda hubung adalah kartu (`card0`); nama bertanda hubung
/// adalah konektor (`card0-eDP-1`).
fn daftar_drm() -> Result<Vec<(String, PathBuf)>, Reason> {
    let entri = std::fs::read_dir(FOLDER_DRM)
        .map_err(|e| alasan(format!("{FOLDER_DRM} tidak terbaca: {e}")))?;
    let mut hasil: Vec<(String, PathBuf)> = entri
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let nama = e.file_name().to_string_lossy().to_string();
            nama.starts_with("card").then_some((nama, e.path()))
        })
        .collect();
    hasil.sort();
    Ok(hasil)
}

/// Nama pembuat GPU menurut ID vendor PCI yang lazim.
fn nama_vendor_pci(id: &str) -> Option<&'static str> {
    match id.trim().to_ascii_lowercase().as_str() {
        "0x8086" => Some("Intel"),
        "0x10de" => Some("NVIDIA"),
        "0x1002" => Some("AMD"),
        "0x102b" => Some("Matrox"),
        "0x1a03" => Some("ASPEED"),
        "0x5143" => Some("Qualcomm"),
        "0x15ad" => Some("VMware"),
        "0x1234" => Some("QEMU"),
        _ => None,
    }
}

/// Nama driver dari baris `DRIVER=` di berkas `uevent`.
fn driver_dari_uevent(teks: &str) -> Option<String> {
    teks.lines()
        .find_map(|b| b.strip_prefix("DRIVER="))
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

/// Bagian GPU Linux: satu adaptor per kartu DRM di `/sys/class/drm`.
///
/// sysfs tidak memuat nama pemasaran adaptor; nama hanya terisi bila driver
/// menyediakan berkas `product_name`. Tidak ada panggilan ke program luar.
pub fn adaptor_gpu() -> Result<Vec<GpuAdapter>, Reason> {
    let semua = daftar_drm()?;
    let kartu: Vec<&(String, PathBuf)> = semua.iter().filter(|(n, _)| !n.contains('-')).collect();
    if kartu.is_empty() {
        return Err(alasan(format!("tidak ada kartu DRM di {FOLDER_DRM}")));
    }
    let mut hasil = Vec::new();
    for (nama, path) in kartu {
        let perangkat = path.join("device");
        let vendor = baca_teks(&perangkat.join("vendor"));
        let device = baca_teks(&perangkat.join("device"));
        let pci_id = match (&vendor, &device) {
            (Some(v), Some(d)) => format!("{v}:{d}"),
            _ => "tidak diketahui".to_string(),
        };
        let name = match baca_teks(&perangkat.join("product_name")) {
            Some(n) => Value::reported(n, sumber("sysfs DRM device/product_name")),
            None => Value::absent(alasan(format!(
                "sysfs DRM tidak menyediakan nama adaptor untuk {nama} (PCI {pci_id})"
            ))),
        };
        let vendor_val = match &vendor {
            Some(id) => match nama_vendor_pci(id) {
                Some(v) => Value::reported(
                    v.to_string(),
                    sumber("sysfs DRM vendor + tabel ID vendor PCI bawaan"),
                ),
                None => Value::absent(alasan(format!(
                    "ID vendor PCI {id} tidak ada di tabel vendor bawaan"
                ))),
            },
            None => Value::absent(alasan("berkas vendor PCI tidak terbaca di sysfs DRM")),
        };
        let vram_bytes = match baca_teks(&perangkat.join("mem_info_vram_total"))
            .and_then(|t| t.parse::<u64>().ok())
        {
            Some(b) => Value::reported(b, sumber("sysfs DRM mem_info_vram_total")),
            None => Value::absent(alasan(
                "sysfs DRM tidak menyediakan mem_info_vram_total untuk driver ini",
            )),
        };
        let versi_driver = match baca_teks(&perangkat.join("uevent"))
            .as_deref()
            .and_then(driver_dari_uevent)
        {
            Some(driver) => match baca_teks(Path::new(&format!("/sys/module/{driver}/version"))) {
                Some(v) => {
                    Value::reported(v, sumber(format!("sysfs /sys/module/{driver}/version")))
                }
                None => Value::absent(alasan(format!(
                    "modul driver {driver} tidak melaporkan berkas version"
                ))),
            },
            None => Value::absent(alasan("driver GPU tidak disebut di sysfs uevent")),
        };
        hasil.push(GpuAdapter {
            name,
            vendor: vendor_val,
            vram_bytes,
            driver_version: versi_driver,
        });
    }
    Ok(hasil)
}

/// EDID monitor Linux: semua konektor DRM berstatus `connected`.
pub fn monitor_edid() -> Result<Vec<MentahEdid>, Reason> {
    let semua = daftar_drm()?;
    let konektor: Vec<&(String, PathBuf)> = semua.iter().filter(|(n, _)| n.contains('-')).collect();
    if konektor.is_empty() {
        return Err(alasan(format!("tidak ada konektor DRM di {FOLDER_DRM}")));
    }
    let mut hasil = Vec::new();
    for (nama, path) in konektor {
        let status = baca_teks(&path.join("status")).unwrap_or_default();
        if status != "connected" {
            continue;
        }
        let label = nama
            .split_once('-')
            .map(|(_, sisa)| sisa.to_string())
            .unwrap_or_else(|| nama.clone());
        match std::fs::read(path.join("edid")) {
            Ok(isi) if !isi.is_empty() => hasil.push(MentahEdid::Ada(isi)),
            _ => hasil.push(MentahEdid::Gagal(format!(
                "berkas edid konektor {label} tidak terbaca atau kosong"
            ))),
        }
    }
    Ok(hasil)
}

/// Semua baterai dari `/sys/class/power_supply` (`type` = `Battery`).
///
/// Folder yang tidak terbaca menjadi galat; folder tanpa entri baterai menjadi
/// daftar kosong (PC tanpa baterai), bukan galat.
pub fn baterai() -> Result<Vec<MentahBaterai>, Reason> {
    sysfs(Path::new(FOLDER_POWER_SUPPLY))
}

/// Adaptor jaringan Linux dari `/sys/class/net`.
pub fn jaringan() -> Result<Vec<MentahJaringan>, Reason> {
    Ok(crate::ports::sysfs(Path::new(AKAR_SYSFS)).jaringan)
}

/// Perangkat USB Linux dari `/sys/bus/usb/devices`.
pub fn usb() -> Result<Vec<MentahUsb>, Reason> {
    Ok(crate::ports::sysfs(Path::new(AKAR_SYSFS)).usb)
}

/// Perangkat PCI Linux dari `/sys/bus/pci/devices`.
pub fn pci() -> Result<Vec<MentahPci>, Reason> {
    Ok(crate::ports::sysfs(Path::new(AKAR_SYSFS)).pci)
}

/// Nama perangkat Bluetooth Linux dari `/sys/class/bluetooth`.
pub fn bluetooth() -> Result<Vec<String>, Reason> {
    Ok(crate::ports::sysfs(Path::new(AKAR_SYSFS)).bluetooth)
}

// ---------------------------------------------------------------------------
// Bagian software (CD-014): dpkg, RPM, modul kernel, update tertunda
// ---------------------------------------------------------------------------

/// Berkas status paket dpkg.
pub const BERKAS_DPKG: &str = "/var/lib/dpkg/status";
/// Kandidat berkas rpmdb berformat SQLite: Fedora 36+ lalu lokasi lama.
pub const KANDIDAT_RPMDB: [&str; 2] = [
    "/usr/lib/sysimage/rpm/rpmdb.sqlite",
    "/var/lib/rpm/rpmdb.sqlite",
];

/// Aplikasi terpasang dari dpkg dan RPM; gagal hanya bila keduanya gagal.
pub fn aplikasi_terpasang() -> Result<Vec<MentahAplikasi>, Reason> {
    let dpkg = match std::fs::read_to_string(BERKAS_DPKG) {
        Ok(teks) => Ok(crate::software::urai_dpkg(&teks)),
        Err(e) => Err(alasan(format!("{BERKAS_DPKG} tidak terbaca: {e}"))),
    };
    let rpm = rpm_terpasang();
    crate::software::gabung_dua(dpkg, rpm)
}

/// Paket dari berkas `rpmdb.sqlite` pertama yang terbaca.
fn rpm_terpasang() -> Result<Vec<MentahAplikasi>, Reason> {
    let mut galat: Option<Reason> = None;
    for jalur in KANDIDAT_RPMDB {
        let isi = match std::fs::read(jalur) {
            Ok(isi) => isi,
            Err(e) => {
                if galat.is_none() {
                    galat = Some(alasan(format!("{jalur} tidak terbaca: {e}")));
                }
                continue;
            }
        };
        match crate::rpmdb::paket_dari_rpmdb(&isi) {
            Ok(paket) => {
                return Ok(paket
                    .into_iter()
                    .filter_map(crate::software::aplikasi_dari_entri)
                    .collect());
            }
            Err(e) => {
                if galat.is_none() {
                    galat = Some(e);
                }
            }
        }
    }
    Err(galat.unwrap_or_else(|| alasan("berkas rpmdb.sqlite tidak ditemukan")))
}

/// Driver Linux berupa modul kernel yang sedang dimuat.
pub fn driver_terpasang() -> Result<Vec<MentahEntri>, Reason> {
    let teks = std::fs::read_to_string("/proc/modules")
        .map_err(|e| alasan(format!("/proc/modules tidak terbaca: {e}")))?;
    let mut hasil = Vec::new();
    for baris in teks.lines() {
        let Some(nama) = baris.split_whitespace().next() else {
            continue;
        };
        let versi = std::fs::read_to_string(format!("/sys/module/{nama}/version"))
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());
        hasil.push(MentahEntri {
            nama: Some(nama.to_string()),
            versi,
            pembuat: None,
        });
    }
    if hasil.is_empty() {
        return Err(alasan("/proc/modules tidak memuat modul kernel"));
    }
    Ok(hasil)
}

/// Linux tidak menyimpan daftar update tertunda yang bisa dibaca luring.
pub fn update_tertunda() -> Result<Vec<PendingUpdate>, Reason> {
    Err(alasan(
        "Linux tidak menyimpan daftar pembaruan tertunda yang bisa dibaca luring; v1 tidak menjalankan program luar",
    ))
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

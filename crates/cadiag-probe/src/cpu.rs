//! Bagian CPU (FR-02): topologi, cache, instruksi, frekuensi, virtualisasi.
//!
//! Sumber utama CPUID (tanpa OS, tanpa hak khusus); soket dan cadangan jumlah
//! inti dari SMBIOS tipe 4. Semua nilai CPUID bermutu `dilaporkan` karena pada
//! mesin virtual hypervisor bisa mengubahnya; jumlah prosesor logis dari
//! `available_parallelism` bermutu `terukur`.

use cadiag_model::{Cpu, Reason, Value};

use crate::cpuid;
use crate::nilai::{alasan, sumber};
use crate::smbios;
use crate::tabel;

/// Sumber untuk ukuran cache.
const SUMBER_CACHE: &str = "CPUID daun 4 (parameter cache deterministik)";

/// Membaca bagian CPU.
pub fn baca_cpu() -> Result<Cpu, Reason> {
    let cp = cpuid::baca().ok_or_else(|| alasan("CPUID tidak tersedia pada arsitektur ini"))?;

    let tabel_smbios = tabel::smbios();
    let ada_tabel = tabel_smbios.is_ok();
    let prosesor = tabel_smbios.ok().and_then(|t| smbios::prosesor(&t));
    let soket = nilai_soket(prosesor.as_ref().and_then(|p| p.soket.clone()), ada_tabel);
    let inti_smbios = prosesor
        .as_ref()
        .and_then(|p| p.inti)
        .map(u32::from)
        .filter(|n| *n > 0);

    let logis = std::thread::available_parallelism()
        .ok()
        .map(|n| u32::try_from(n.get()).unwrap_or(u32::MAX));

    // Inti fisik: topologi CPUID lebih dulu, lalu jumlah inti SMBIOS.
    let fisik = match (cp.logical_per_package, cp.threads_per_core) {
        (Some(logis_paket), Some(per_inti)) if per_inti >= 1 && logis_paket >= per_inti => {
            Some((logis_paket / per_inti, true))
        }
        _ => inti_smbios.map(|n| (n, false)),
    };

    let model = if cp.brand.trim().is_empty() {
        Value::absent(alasan(
            "CPUID tidak melaporkan nama model (daun 0x80000002-0x80000004)",
        ))
    } else {
        Value::reported(cp.brand.clone(), sumber("CPUID daun 0x80000002-0x80000004"))
    };

    let physical_cores = match fisik {
        Some((n, true)) => Value::reported(
            n,
            sumber("CPUID daun 0xB (prosesor logis per paket / thread per inti)"),
        ),
        Some((n, false)) => Value::reported(n, sumber("SMBIOS tipe 4 (jumlah inti)")),
        None => Value::absent(alasan(
            "jumlah inti fisik tidak dilaporkan CPUID daun 0xB maupun SMBIOS tipe 4",
        )),
    };

    let logical_cores = match logis {
        Some(n) => Value::measured(n, sumber("std::thread::available_parallelism")),
        None => Value::absent(alasan("jumlah prosesor logis tidak terbaca")),
    };

    let base_mhz = match cp.base_mhz {
        Some(mhz) => Value::reported(u64::from(mhz), sumber("CPUID daun 0x16 EAX")),
        None => Value::absent(alasan("CPUID daun 0x16 tidak melaporkan frekuensi dasar")),
    };

    let boost_mhz = match cp.max_mhz {
        Some(mhz) => Value::reported(u64::from(mhz), sumber("CPUID daun 0x16 EBX")),
        None => Value::absent(alasan(
            "CPUID daun 0x16 tidak melaporkan frekuensi tertinggi",
        )),
    };

    let cache = |nilai: Option<u32>, nama: &'static str| match nilai {
        Some(byte) => Value::measured(u64::from(byte), sumber(SUMBER_CACHE)),
        None => Value::absent(alasan(format!(
            "CPUID daun 4 tidak melaporkan cache {nama}"
        ))),
    };

    Ok(Cpu {
        model,
        vendor: nilai_vendor(&cp.vendor),
        physical_cores,
        logical_cores,
        base_mhz,
        boost_mhz,
        cache_l1_bytes: cache(cp.l1_data_bytes, "L1 data"),
        cache_l2_bytes: cache(cp.l2_bytes, "L2"),
        cache_l3_bytes: cache(cp.l3_bytes, "L3"),
        socket: soket,
        instruction_sets: Value::measured(
            cpuid::daftar_fitur(cp.fitur_ecx, cp.fitur_edx, cp.fitur7_ebx),
            sumber("CPUID daun 1 ECX/EDX dan daun 7 EBX"),
        ),
        virtualization: Value::measured(
            cp.virtualisasi,
            sumber("CPUID daun 1 ECX bit 5 (VMX) atau bit 2 (SVM)"),
        ),
    })
}

/// Nilai vendor dari CPUID daun 0; teks kosong menjadi tidak tersedia.
fn nilai_vendor(teks: &str) -> Value<String> {
    if teks.trim().is_empty() {
        Value::absent(alasan("CPUID daun 0 tidak melaporkan vendor string"))
    } else {
        Value::reported(teks.to_string(), sumber("CPUID daun 0 (vendor string)"))
    }
}

/// Nilai soket dari SMBIOS tipe 4.
fn nilai_soket(soket: Option<String>, ada_tabel: bool) -> Value<String> {
    match (soket, ada_tabel) {
        (Some(teks), _) => Value::reported(teks, sumber("SMBIOS tipe 4 (socket designation)")),
        (None, true) => Value::absent(alasan("SMBIOS tidak memuat socket designation (tipe 4)")),
        (None, false) => Value::absent(alasan("tabel SMBIOS tidak terbaca")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vendor_kosong_menjadi_alasan() {
        let kosong = nilai_vendor("  ");
        assert!(kosong.value().is_none());
        assert!(
            kosong
                .reason()
                .is_some_and(|r| r.as_str().contains("vendor string")),
            "alasan harus menyebut vendor string"
        );
        let ada = nilai_vendor("GenuineIntel");
        assert_eq!(ada.value().map(String::as_str), Some("GenuineIntel"));
        assert_eq!(ada.quality(), Some(cadiag_model::Quality::Reported));
    }

    #[test]
    fn cpu_terbaca_dan_nilai_wajar() {
        let cpu = baca_cpu().unwrap_or_else(|e| panic!("CPU harus terbaca: {e}"));
        assert!(!cpu.vendor.value().cloned().unwrap_or_default().is_empty());
        assert!(!cpu.model.value().cloned().unwrap_or_default().is_empty());
        let fisik = cpu.physical_cores.value().copied().unwrap_or(0);
        let logis = cpu.logical_cores.value().copied().unwrap_or(0);
        assert!(fisik >= 1, "inti fisik: {fisik}");
        assert!(logis >= fisik, "logis {logis} harus >= fisik {fisik}");
        assert!(cpu.cache_l1_bytes.value().copied().unwrap_or(0) >= 16 * 1024);
        assert!(cpu.cache_l2_bytes.value().copied().unwrap_or(0) >= 128 * 1024);
        assert!(cpu.base_mhz.value().copied().unwrap_or(0) >= 100);
        let fitur = cpu.instruction_sets.value().cloned().unwrap_or_default();
        assert!(fitur.contains(&"sse2".to_string()));
    }
}

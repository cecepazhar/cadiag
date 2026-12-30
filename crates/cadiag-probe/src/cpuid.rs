//! Pembaca CPUID sendiri untuk x86_64: tanpa crate luar dan tanpa `unsafe`.
//!
//! Semua medan berasal dari instruksi `CPUID` prosesor yang sedang berjalan.
//! Pada mesin virtual, sebagian nilai (vendor, nama model, jumlah inti) bisa
//! diatur hypervisor; karena itu semuanya bermutu `dilaporkan`, bukan `terukur`.
//!
//! Rujukan daun CPUID yang dipakai:
//!
//! - `0x00`: daun tertinggi dan string vendor (EBX, EDX, ECX).
//! - `0x01`: keluarga/model/stepping, fitur ECX/EDX, dukungan VMX (ECX bit 5)
//!   dan SVM (ECX bit 2).
//! - `0x04`: parameter cache deterministik (jenis, level, ukuran).
//! - `0x07`: fitur lanjutan (EBX), misalnya AVX2 dan AVX-512.
//! - `0x0B`: topologi x2APIC (thread per inti, prosesor logis per paket).
//! - `0x16`: frekuensi dasar dan maksimum (MHz).
//! - `0x80000000`: daun perluasan tertinggi.
//! - `0x80000002`..=`0x80000004`: string nama model (48 bita).

use std::fmt;

/// Hasil pembacaan CPUID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cpuid {
    /// String vendor 12 bita, misalnya `GenuineIntel` atau `AuthenticAMD`.
    pub vendor: String,
    /// String nama model yang dipangkas, misalnya `Intel(R) Core(TM) ...`.
    pub brand: String,
    /// Keluarga (base + extended).
    pub family: u32,
    /// Model (extended model digabung).
    pub model: u32,
    /// Stepping.
    pub stepping: u32,
    /// Frekuensi dasar dari daun 0x16 EAX, MHz.
    pub base_mhz: Option<u32>,
    /// Frekuensi maksimum dari daun 0x16 EBX, MHz.
    pub max_mhz: Option<u32>,
    /// Prosesor logis per paket dari daun 0x0B.
    pub logical_per_package: Option<u32>,
    /// Thread per inti dari daun 0x0B.
    pub threads_per_core: Option<u32>,
    /// Ukuran cache L1 data per inti, byte.
    pub l1_data_bytes: Option<u32>,
    /// Ukuran cache L2 per inti, byte.
    pub l2_bytes: Option<u32>,
    /// Ukuran cache L3 bersama, byte.
    pub l3_bytes: Option<u32>,
    /// Fitur daun 1 ECX.
    pub fitur_ecx: u32,
    /// Fitur daun 1 EDX.
    pub fitur_edx: u32,
    /// Fitur daun 7 EBX.
    pub fitur7_ebx: u32,
    /// Benar bila prosesor melaporkan dukungan VMX atau SVM.
    pub virtualisasi: bool,
}

/// Nama fitur yang dikenali, urut tetap.
///
/// Daftar ini disengaja pendek: hanya kumpulan instruksi yang lazim ditanyakan
/// pada laporan diagnostik. Bit yang tidak diketahuinya diabaikan.
const FITUR: [(u32, u32, &str); 30] = [
    // (daun, nomor bit, nama); daun 11 = daun 1 ECX, 12 = daun 1 EDX,
    // 7 = daun 7 EBX.
    (12, 0, "fpu"),
    (12, 23, "mmx"),
    (12, 25, "sse"),
    (12, 26, "sse2"),
    (12, 28, "htt"),
    (11, 0, "sse3"),
    (11, 1, "pclmulqdq"),
    (11, 9, "ssse3"),
    (11, 12, "fma"),
    (11, 13, "cx16"),
    (11, 19, "sse4_1"),
    (11, 20, "sse4_2"),
    (11, 22, "movbe"),
    (11, 23, "popcnt"),
    (11, 25, "aes"),
    (11, 28, "avx"),
    (11, 29, "f16c"),
    (11, 30, "rdrand"),
    (7, 3, "bmi1"),
    (7, 5, "avx2"),
    (7, 7, "smep"),
    (7, 8, "bmi2"),
    (7, 9, "erms"),
    (7, 16, "avx512f"),
    (7, 17, "avx512dq"),
    (7, 18, "rdseed"),
    (7, 19, "adx"),
    (7, 29, "sha"),
    (7, 30, "avx512bw"),
    (7, 31, "avx512vl"),
];

/// Daftar nama fitur yang bitnya menyala.
///
/// `daun`: 11 = daun 1 ECX, 12 = daun 1 EDX, 7 = daun 7 EBX.
pub fn daftar_fitur(ecx1: u32, edx1: u32, ebx7: u32) -> Vec<String> {
    let mut hasil = Vec::new();
    for (daun, bit, nama) in FITUR {
        let sumber = match daun {
            11 => ecx1,
            12 => edx1,
            7 => ebx7,
            _ => 0,
        };
        if sumber & (1u32 << bit) != 0 {
            hasil.push(nama.to_string());
        }
    }
    hasil
}

impl fmt::Display for Cpuid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} {} (family {} model {} stepping {})",
            self.vendor, self.brand, self.family, self.model, self.stepping
        )
    }
}

#[cfg(target_arch = "x86_64")]
mod x86 {
    use std::arch::x86_64::{__cpuid, __cpuid_count};

    use super::Cpuid;

    /// String vendor 12 bita dari daun 0.
    fn vendor_dari(ebx: u32, edx: u32, ecx: u32) -> String {
        let mut bita = [0u8; 12];
        for (i, bagian) in [ebx, edx, ecx].into_iter().enumerate() {
            let dasar = i * 4;
            let b = bagian.to_le_bytes();
            for (j, nilai) in b.into_iter().enumerate() {
                if let Some(slot) = bita.get_mut(dasar + j) {
                    *slot = nilai;
                }
            }
        }
        String::from_utf8_lossy(&bita)
            .trim_matches(|c: char| c == '\0' || c.is_whitespace())
            .to_string()
    }

    /// String nama model 48 bita dari daun 0x80000002..=0x80000004.
    fn brand_dari(maks_daun: u32) -> String {
        if maks_daun < 0x8000_0004 {
            return String::new();
        }
        let mut bita = Vec::with_capacity(48);
        for daun in 0x8000_0002u32..=0x8000_0004u32 {
            let r = __cpuid(daun);
            for bagian in [r.eax, r.ebx, r.ecx, r.edx] {
                bita.extend_from_slice(&bagian.to_le_bytes());
            }
        }
        // CPUID mengisi sisanya dengan NUL atau spasi; keduanya dipangkas.
        String::from_utf8_lossy(&bita)
            .trim_matches(|c: char| c == '\0' || c.is_whitespace())
            .to_string()
    }

    /// Keluarga dan model sesuai aturan Intel/AMD untuk bit extended.
    fn keluarga_model(eax: u32) -> (u32, u32, u32) {
        let stepping = eax & 0xF;
        let dasar_keluarga = (eax >> 8) & 0xF;
        let dasar_model = (eax >> 4) & 0xF;
        let ext_keluarga = (eax >> 20) & 0xFF;
        let ext_model = (eax >> 16) & 0xF;
        let keluarga = if dasar_keluarga == 0xF {
            dasar_keluarga + ext_keluarga
        } else {
            dasar_keluarga
        };
        let model = if keluarga == 6 || keluarga == 15 {
            (ext_model << 4) | dasar_model
        } else {
            dasar_model
        };
        (keluarga, model, stepping)
    }

    /// Ukuran cache per jenis/level dari daun 4. Mengembalikan
    /// (L1 data, L2, L3) dalam byte.
    fn cache(maks_daun: u32) -> (Option<u32>, Option<u32>, Option<u32>) {
        if maks_daun < 4 {
            return (None, None, None);
        }
        let mut l1: Option<u32> = None;
        let mut l2: Option<u32> = None;
        let mut l3: Option<u32> = None;
        for subdaun in 0..32u32 {
            let r = __cpuid_count(4, subdaun);
            let jenis = r.eax & 0x1F;
            if jenis == 0 {
                break;
            }
            let level = (r.eax >> 5) & 0x7;
            let ways = u64::from((r.ebx >> 22) & 0x3FF) + 1;
            let partisi = u64::from((r.ebx >> 12) & 0x3FF) + 1;
            let baris = u64::from(r.ebx & 0xFFF) + 1;
            let set = u64::from(r.ecx) + 1;
            let ukuran = ways
                .saturating_mul(partisi)
                .saturating_mul(baris)
                .saturating_mul(set);
            let Ok(ukuran) = u32::try_from(ukuran) else {
                continue;
            };
            match level {
                // jenis 1 = data, 2 = instruksi, 3 = gabungan.
                1 if jenis == 1 || jenis == 3 => l1 = l1.max(Some(ukuran)),
                2 => l2 = l2.max(Some(ukuran)),
                3 => l3 = l3.max(Some(ukuran)),
                _ => {}
            }
        }
        (l1, l2, l3)
    }

    /// Topologi x2APIC: (logical per paket, thread per inti).
    fn topologi(maks_daun: u32) -> (Option<u32>, Option<u32>) {
        if maks_daun < 0x0B {
            return (None, None);
        }
        let mut logis: Option<u32> = None;
        let mut thread: Option<u32> = None;
        for subdaun in 0..4u32 {
            let r = __cpuid_count(0x0B, subdaun);
            let tingkat = (r.ecx >> 8) & 0xFF;
            let jumlah = r.ebx & 0xFFFF;
            if tingkat == 0 {
                break;
            }
            if tingkat == 1 && jumlah > 0 {
                thread = Some(jumlah);
            }
            if tingkat == 2 && jumlah > 0 {
                logis = Some(jumlah);
            }
        }
        (logis, thread)
    }

    /// Membaca CPUID prosesor yang sedang berjalan.
    pub fn baca() -> Option<Cpuid> {
        let daun0 = __cpuid(0);
        let maks_daun = daun0.eax;
        let vendor = vendor_dari(daun0.ebx, daun0.edx, daun0.ecx);
        if maks_daun == 0 {
            return None;
        }

        let daun1 = __cpuid(1);
        let (family, model, stepping) = keluarga_model(daun1.eax);
        let fitur_ecx = daun1.ecx;
        let fitur_edx = daun1.edx;
        let virtualisasi = fitur_ecx & (1 << 5) != 0 || fitur_ecx & (1 << 2) != 0;

        let fitur7_ebx = if maks_daun >= 7 {
            __cpuid_count(7, 0).ebx
        } else {
            0
        };

        let (base_mhz, max_mhz) = if maks_daun >= 0x16 {
            let r = __cpuid(0x16);
            let dasar = u16::try_from(r.eax & 0xFFFF).unwrap_or(0);
            let maks = u16::try_from(r.ebx & 0xFFFF).unwrap_or(0);
            (
                (dasar > 0).then_some(u32::from(dasar)),
                (maks > 0).then_some(u32::from(maks)),
            )
        } else {
            (None, None)
        };

        let (l1_data_bytes, l2_bytes, l3_bytes) = cache(maks_daun);
        let (logical_per_package, threads_per_core) = topologi(maks_daun);

        let maks_lanjut = __cpuid(0x8000_0000).eax;
        let brand = brand_dari(maks_lanjut);

        Some(Cpuid {
            vendor,
            brand,
            family,
            model,
            stepping,
            base_mhz,
            max_mhz,
            logical_per_package,
            threads_per_core,
            l1_data_bytes,
            l2_bytes,
            l3_bytes,
            fitur_ecx,
            fitur_edx,
            fitur7_ebx,
            virtualisasi,
        })
    }
}

/// Membaca CPUID prosesor yang sedang berjalan; `None` di luar x86_64.
pub fn baca() -> Option<Cpuid> {
    #[cfg(target_arch = "x86_64")]
    {
        x86::baca()
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bit_fitur_dipetakan_ke_nama() {
        // Hanya SSE (EDX bit 25), SSE2 (EDX bit 26), AVX (ECX bit 28),
        // AVX2 (EBX daun 7 bit 5), dan AES (ECX bit 25).
        let ecx = (1 << 28) | (1 << 25);
        let edx = (1 << 25) | (1 << 26);
        let ebx = 1 << 5;
        let fitur = daftar_fitur(ecx, edx, ebx);
        assert!(fitur.contains(&"avx".to_string()));
        assert!(fitur.contains(&"aes".to_string()));
        assert!(fitur.contains(&"sse".to_string()));
        assert!(fitur.contains(&"sse2".to_string()));
        assert!(fitur.contains(&"avx2".to_string()));
        assert!(!fitur.contains(&"sse4_1".to_string()));
        assert!(!fitur.contains(&"avx512f".to_string()));
    }

    #[test]
    fn tanpa_bit_tidak_ada_fitur() {
        assert!(daftar_fitur(0, 0, 0).is_empty());
    }

    #[test]
    fn urutan_fitur_tetap() {
        let semua = daftar_fitur(u32::MAX, u32::MAX, u32::MAX);
        let pertama = semua.first().map(String::as_str);
        assert_eq!(pertama, Some("fpu"));
        assert_eq!(semua.len(), 30);
    }

    #[cfg(target_arch = "x86_64")]
    #[test]
    fn cpu_pc_ini_terbaca_wajar() {
        let Some(cp) = baca() else {
            panic!("CPUID harus tersedia di x86_64");
        };
        assert!(
            [
                "GenuineIntel",
                "AuthenticAMD",
                "HygonGenuine",
                "CentaurHauls"
            ]
            .contains(&cp.vendor.as_str()),
            "vendor tidak dikenal: {}",
            cp.vendor
        );
        assert!(!cp.brand.trim().is_empty(), "nama model harus terbaca");
        assert!(cp.l1_data_bytes.unwrap_or(0) >= 16 * 1024);
        assert!(cp.l2_bytes.unwrap_or(0) >= 128 * 1024);
        if let (Some(logis), Some(thread)) = (cp.logical_per_package, cp.threads_per_core) {
            assert!(thread >= 1);
            assert!(logis >= thread);
            assert_eq!(logis % thread, 0, "logis harus kelipatan thread per inti");
        }
        // Fitur dasar x86_64 harus ada di semua CPU x86_64.
        let fitur = daftar_fitur(cp.fitur_ecx, cp.fitur_edx, cp.fitur7_ebx);
        for wajib in ["sse", "sse2", "fpu"] {
            assert!(fitur.contains(&wajib.to_string()), "{wajib} harus ada");
        }
    }
}

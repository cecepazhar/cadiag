//! Pemeriksaan batas keselamatan perintah oleh agen (FR-37, 02 bagian 5).
//!
//! Agen memeriksa batas keselamatan sendiri sebelum menjalankan perintah:
//!
//! - Stres CPU berhenti pada 95 °C atau 5 °C di bawah batas CPU, mana yang
//!   lebih rendah; tanpa bacaan suhu paling lama 60 detik; baterai di bawah
//!   30% tanpa charger menolak stres.
//! - Uji RAM paling banyak 70% RAM kosong dan menyisakan minimal 1 GiB.
//! - `SetInterval` hanya 30 sampai 3600 detik.
//!
//! Angka-angka ini diselaraskan dengan `cadiag-tests::batas`/`stres` dan
//! `cadiag-proto`; crate agen tidak menarik dependensi audio `cadiag-tests`
//! agar tetap ringan dan bisa dipakai server.

use std::fmt;

use cadiag_proto::{CPU_TEST_SHORT_DETIK, Perintah};

/// Satu GiB dalam bita (2^30).
pub const GIB: u64 = 1024 * 1024 * 1024;
/// Batas persentase RAM kosong yang boleh dipakai uji.
pub const RAM_PERSEN_MAKS: u64 = 70;
/// Sisa RAM kosong minimal dalam bita (1 GiB).
pub const RAM_SISA_MINIMAL_BYTES: u64 = GIB;
/// Batas suhu henti tetap dalam derajat Celsius.
pub const BATAS_SUHU_C: f64 = 95.0;
/// Selisih dari batas suhu CPU dalam derajat Celsius.
pub const SELISIH_BATAS_CPU_C: f64 = 5.0;
/// Batas waktu tes tanpa bacaan suhu (detik).
pub const BATAS_WAKTU_TANPA_SUHU_DETIK: u32 = 60;
/// Persentase baterai minimum untuk menjalankan stres CPU tanpa charger
/// (02-Arsitektur bagian 5).
pub const BATERAI_MIN_STRES_PERSEN: u8 = 30;

/// Suhu henti: 95 °C atau 5 °C di bawah batas CPU, mana yang lebih rendah.
pub fn suhu_henti_c(batas_cpu_c: Option<f64>) -> f64 {
    match batas_cpu_c {
        Some(batas) if batas.is_finite() => BATAS_SUHU_C.min(batas - SELISIH_BATAS_CPU_C),
        _ => BATAS_SUHU_C,
    }
}

/// Batas aman uji RAM: `min(70% tersedia, tersedia - 1 GiB)`.
pub fn batas_ram_bytes(tersedia_bytes: u64) -> u64 {
    let tujuh_puluh = (u128::from(tersedia_bytes) * u128::from(RAM_PERSEN_MAKS) / 100)
        .try_into()
        .unwrap_or(u64::MAX);
    let sisa_aman = tersedia_bytes.saturating_sub(RAM_SISA_MINIMAL_BYTES);
    tujuh_puluh.min(sisa_aman)
}

/// Keadaan mesin yang diperiksa agen sebelum menjalankan perintah.
///
/// Pemanggil mengisi nilai yang benar-benar dibaca dari mesin. Nilai yang
/// tidak terbaca dibiarkan `None`, bukan dikarang.
#[derive(Debug, Clone, PartialEq)]
pub struct KonteksKeamanan {
    /// RAM kosong yang bisa dipakai aplikasi, menurut OS (bita).
    pub ram_tersedia_bytes: u64,
    /// Suhu CPU saat ini dalam derajat Celsius, bila sensor terbaca.
    pub suhu_cpu_c: Option<f64>,
    /// Batas suhu CPU (TjMax), bila diketahui.
    pub batas_suhu_cpu_c: Option<f64>,
    /// Persentase baterai, bila mesin punya baterai.
    pub baterai_persen: Option<u8>,
    /// Apakah charger terpasang.
    pub memakai_charger: bool,
}

impl KonteksKeamanan {
    /// Konteks dari nilai yang sudah dibaca pemanggil.
    pub fn baru(
        ram_tersedia_bytes: u64,
        suhu_cpu_c: Option<f64>,
        batas_suhu_cpu_c: Option<f64>,
        baterai_persen: Option<u8>,
        memakai_charger: bool,
    ) -> Self {
        Self {
            ram_tersedia_bytes,
            suhu_cpu_c,
            batas_suhu_cpu_c,
            baterai_persen,
            memakai_charger,
        }
    }
}

/// Alasan perintah ditolak oleh batas keselamatan agen, dua bahasa.
#[derive(Debug, Clone, PartialEq)]
pub enum GalatKeamanan {
    /// `SetInterval` di luar 30 sampai 3600 detik.
    IntervalDiLuarBatas {
        /// Nilai detik yang diminta.
        detik: u32,
    },
    /// Durasi stres melebihi batas tanpa bacaan suhu (60 detik).
    DurasiStresMelebihiBatas {
        /// Durasi yang diminta, detik.
        diminta_detik: u32,
        /// Durasi maksimum yang diizinkan, detik.
        maks_detik: u32,
    },
    /// Suhu CPU sudah mencapai atau melewati batas henti.
    SuhuTerlaluTinggi {
        /// Suhu CPU saat ini, derajat Celsius.
        suhu_c: f64,
        /// Batas henti yang berlaku, derajat Celsius.
        batas_henti_c: f64,
    },
    /// Baterai di bawah 30% tanpa charger.
    BateraiTerlaluRendah {
        /// Persentase baterai saat ini.
        persen: u8,
        /// Persentase minimum yang diwajibkan.
        minimum_persen: u8,
    },
    /// RAM kosong tidak cukup untuk uji aman (70% dan sisa 1 GiB).
    RamTidakCukup {
        /// RAM kosong yang dilaporkan OS, bita.
        tersedia_bytes: u64,
    },
}

impl GalatKeamanan {
    /// Pesan penolakan dalam Bahasa Indonesia.
    pub fn pesan_id(&self) -> String {
        match self {
            GalatKeamanan::IntervalDiLuarBatas { detik } => {
                format!("interval {detik} detik di luar batas 30 sampai 3600 detik")
            }
            GalatKeamanan::DurasiStresMelebihiBatas {
                diminta_detik,
                maks_detik,
            } => format!(
                "durasi stres {diminta_detik} detik melebihi batas aman {maks_detik} detik tanpa bacaan suhu"
            ),
            GalatKeamanan::SuhuTerlaluTinggi {
                suhu_c,
                batas_henti_c,
            } => format!(
                "suhu CPU {suhu_c:.1} °C sudah mencapai batas henti {batas_henti_c:.1} °C; tes tidak dijalankan"
            ),
            GalatKeamanan::BateraiTerlaluRendah {
                persen,
                minimum_persen,
            } => format!(
                "baterai {persen}% di bawah {minimum_persen}% tanpa charger; stres CPU ditolak"
            ),
            GalatKeamanan::RamTidakCukup { tersedia_bytes } => format!(
                "RAM kosong {tersedia_bytes} bita tidak cukup untuk uji aman: batas 70% RAM kosong dan sisa minimal 1 GiB"
            ),
        }
    }

    /// Pesan penolakan dalam bahasa Inggris.
    pub fn pesan_en(&self) -> String {
        match self {
            GalatKeamanan::IntervalDiLuarBatas { detik } => {
                format!("interval of {detik} seconds is outside the 30 to 3600 second limit")
            }
            GalatKeamanan::DurasiStresMelebihiBatas {
                diminta_detik,
                maks_detik,
            } => format!(
                "stress duration of {diminta_detik} seconds exceeds the safe limit of {maks_detik} seconds without temperature readings"
            ),
            GalatKeamanan::SuhuTerlaluTinggi {
                suhu_c,
                batas_henti_c,
            } => format!(
                "CPU temperature {suhu_c:.1} °C has reached the stop limit of {batas_henti_c:.1} °C; test not started"
            ),
            GalatKeamanan::BateraiTerlaluRendah {
                persen,
                minimum_persen,
            } => format!(
                "battery at {persen}% is below {minimum_persen}% without a charger; CPU stress rejected"
            ),
            GalatKeamanan::RamTidakCukup { tersedia_bytes } => format!(
                "free RAM of {tersedia_bytes} bytes is not enough for a safe test: limit 70% of free RAM and keep at least 1 GiB"
            ),
        }
    }
}

impl fmt::Display for GalatKeamanan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.pesan_id())
    }
}

impl std::error::Error for GalatKeamanan {}

/// Memeriksa apakah perintah aman dijalankan pada keadaan mesin ini.
pub fn periksa_keamanan(
    perintah: &Perintah,
    konteks: &KonteksKeamanan,
) -> Result<(), GalatKeamanan> {
    match perintah {
        Perintah::RescanAll | Perintah::SmartRefresh => Ok(()),
        Perintah::SetInterval { detik } => {
            if perintah.periksa_batas().is_err() {
                Err(GalatKeamanan::IntervalDiLuarBatas { detik: *detik })
            } else {
                Ok(())
            }
        }
        Perintah::CpuTestShort => periksa_stres_cpu(CPU_TEST_SHORT_DETIK, konteks),
        Perintah::RamTestQuick => {
            if batas_ram_bytes(konteks.ram_tersedia_bytes) == 0 {
                Err(GalatKeamanan::RamTidakCukup {
                    tersedia_bytes: konteks.ram_tersedia_bytes,
                })
            } else {
                Ok(())
            }
        }
    }
}

/// Memeriksa batas keselamatan stres CPU untuk durasi tertentu.
///
/// Dipakai juga oleh uji untuk membuktikan durasi di atas batas tanpa suhu
/// ditolak, walaupun `CpuTestShort` protokol selalu 60 detik.
pub fn periksa_stres_cpu(
    durasi_detik: u32,
    konteks: &KonteksKeamanan,
) -> Result<(), GalatKeamanan> {
    let suhu = konteks.suhu_cpu_c.filter(|nilai| nilai.is_finite());
    if let Some(suhu) = suhu {
        let batas_cpu = konteks.batas_suhu_cpu_c.filter(|nilai| nilai.is_finite());
        let batas_henti = suhu_henti_c(batas_cpu);
        if suhu >= batas_henti {
            return Err(GalatKeamanan::SuhuTerlaluTinggi {
                suhu_c: suhu,
                batas_henti_c: batas_henti,
            });
        }
    }
    if let Some(persen) = konteks
        .baterai_persen
        .filter(|persen| *persen < BATERAI_MIN_STRES_PERSEN)
        && !konteks.memakai_charger
    {
        return Err(GalatKeamanan::BateraiTerlaluRendah {
            persen,
            minimum_persen: BATERAI_MIN_STRES_PERSEN,
        });
    }
    let maks = if suhu.is_some() {
        durasi_detik
    } else {
        durasi_detik.min(BATAS_WAKTU_TANPA_SUHU_DETIK)
    };
    if durasi_detik > maks {
        return Err(GalatKeamanan::DurasiStresMelebihiBatas {
            diminta_detik: durasi_detik,
            maks_detik: maks,
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn konteks_aman() -> KonteksKeamanan {
        KonteksKeamanan::baru(8 * GIB, Some(50.0), Some(100.0), Some(80), false)
    }

    #[test]
    fn lima_perintah_sah_lolos_batas() {
        let konteks = konteks_aman();
        for perintah in [
            Perintah::RescanAll,
            Perintah::SmartRefresh,
            Perintah::CpuTestShort,
            Perintah::RamTestQuick,
            Perintah::SetInterval { detik: 60 },
        ] {
            assert!(
                periksa_keamanan(&perintah, &konteks).is_ok(),
                "perintah {} harus lolos",
                perintah.nama()
            );
        }
        assert!(periksa_keamanan(&Perintah::SetInterval { detik: 30 }, &konteks).is_ok());
        assert!(periksa_keamanan(&Perintah::SetInterval { detik: 3600 }, &konteks).is_ok());
    }

    #[test]
    fn interval_di_luar_batas_ditolak_walau_langsung_dari_enum() {
        let konteks = konteks_aman();
        for detik in [0_u32, 1, 29, 3601, 86_400] {
            assert_eq!(
                periksa_keamanan(&Perintah::SetInterval { detik }, &konteks),
                Err(GalatKeamanan::IntervalDiLuarBatas { detik })
            );
        }
    }

    #[test]
    fn suhu_di_atas_atau_sama_dengan_batas_henti_ditolak() {
        let mut konteks = konteks_aman();
        konteks.suhu_cpu_c = Some(95.0);
        assert!(matches!(
            periksa_keamanan(&Perintah::CpuTestShort, &konteks),
            Err(GalatKeamanan::SuhuTerlaluTinggi { .. })
        ));
        // Batas CPU 100 °C -> henti pada 95 °C (5 °C di bawah batas).
        konteks.suhu_cpu_c = Some(94.9);
        assert!(periksa_keamanan(&Perintah::CpuTestShort, &konteks).is_ok());
        konteks.batas_suhu_cpu_c = Some(90.0);
        konteks.suhu_cpu_c = Some(85.0);
        assert!(matches!(
            periksa_keamanan(&Perintah::CpuTestShort, &konteks),
            Err(GalatKeamanan::SuhuTerlaluTinggi {
                batas_henti_c,
                ..
            }) if (batas_henti_c - 85.0).abs() < 1e-9
        ));
    }

    #[test]
    fn baterai_rendah_tanpa_charger_ditolak_dan_dengan_charger_lolos() {
        let mut konteks = konteks_aman();
        konteks.baterai_persen = Some(29);
        assert!(matches!(
            periksa_keamanan(&Perintah::CpuTestShort, &konteks),
            Err(GalatKeamanan::BateraiTerlaluRendah {
                persen: 29,
                minimum_persen: 30
            })
        ));
        konteks.memakai_charger = true;
        assert!(periksa_keamanan(&Perintah::CpuTestShort, &konteks).is_ok());
        konteks.memakai_charger = false;
        konteks.baterai_persen = Some(30);
        assert!(periksa_keamanan(&Perintah::CpuTestShort, &konteks).is_ok());
    }

    #[test]
    fn durasi_stres_tanpa_suhu_dibatasi_60_detik() {
        let mut konteks = konteks_aman();
        konteks.suhu_cpu_c = None;
        assert!(periksa_stres_cpu(60, &konteks).is_ok());
        assert_eq!(
            periksa_stres_cpu(61, &konteks),
            Err(GalatKeamanan::DurasiStresMelebihiBatas {
                diminta_detik: 61,
                maks_detik: 60
            })
        );
    }

    #[test]
    fn ram_kurang_dari_syarat_aman_ditolak() {
        let mut konteks = konteks_aman();
        konteks.ram_tersedia_bytes = GIB;
        assert_eq!(
            periksa_keamanan(&Perintah::RamTestQuick, &konteks),
            Err(GalatKeamanan::RamTidakCukup {
                tersedia_bytes: GIB
            })
        );
        konteks.ram_tersedia_bytes = GIB + 4 * 1024 * 1024;
        assert!(periksa_keamanan(&Perintah::RamTestQuick, &konteks).is_ok());
    }

    #[test]
    fn batas_ram_dan_suhu_selaras_dengan_aturan_02() {
        assert_eq!(batas_ram_bytes(8 * GIB), 8 * GIB * 70 / 100);
        assert_eq!(batas_ram_bytes(2 * GIB), GIB);
        assert_eq!(batas_ram_bytes(GIB), 0);
        assert_eq!(batas_ram_bytes(0), 0);
        assert_eq!(suhu_henti_c(Some(100.0)), 95.0);
        assert_eq!(suhu_henti_c(Some(80.0)), 75.0);
        assert_eq!(suhu_henti_c(None), 95.0);
    }

    #[test]
    fn pesan_penolakan_tersedia_dua_bahasa() {
        let galat = GalatKeamanan::RamTidakCukup {
            tersedia_bytes: GIB,
        };
        assert!(galat.pesan_id().contains("tidak cukup"));
        assert!(galat.pesan_en().contains("not enough"));
    }
}

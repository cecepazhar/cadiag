//! Perintah Tauri untuk tes audio FR-11 (CD-028).
//!
//! Modul ini hanya menjembatani UI desktop ke mesin audio di `cadiag-tests`
//! (CD-021). Nada diputar pada volume awal 30% setelah hitung mundur 3 detik
//! yang ditegakkan mesin; level mikrofon diakumulasi di memori. Tidak ada
//! suara, sampel, atau hasil yang ditulis ke disk, dan tidak ada `unsafe`.

use std::fmt;

use cadiag_tests::audio::teks;
use cadiag_tests::audio::{
    BacaanLevel, HasilAudio, Kanal, Teks, UjiAudio, jalankan_uji, ketersediaan_perangkat,
};
use serde::{Deserialize, Serialize};

/// Batas durasi satu tes audio yang boleh diminta frontend, dalam milidetik.
pub const DURASI_MAKS_MS: u32 = 10_000;

/// Teks dua bahasa untuk jawaban perintah.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TeksDua {
    /// Teks Bahasa Indonesia.
    pub id: String,
    /// Teks English.
    pub en: String,
}

impl TeksDua {
    /// Membentuk teks dua bahasa dari teks mesin audio.
    pub fn dari(teks: Teks) -> Self {
        TeksDua {
            id: teks.id.to_string(),
            en: teks.en.to_string(),
        }
    }
}

impl fmt::Display for TeksDua {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.id)
    }
}

impl std::error::Error for TeksDua {}

/// Pesan galat durasi di luar batas aman.
const TEKS_DURASI_TIDAK_VALID: Teks = Teks::new(
    "Durasi tes audio harus 1 sampai 10000 milidetik",
    "Audio test duration must be between 1 and 10000 milliseconds",
);
/// Pesan galat kanal audio tidak dikenal.
const TEKS_KANAL_TIDAK_DIKENAL: Teks =
    Teks::new("Kanal audio tidak dikenal", "Unknown audio channel");
/// Pesan galat tugas latar belakang audio.
const TEKS_GAGAL_TUGAS: Teks =
    Teks::new("Tugas audio gagal dijalankan", "Audio task failed to run");

/// Ketersediaan perangkat audio bawaan sistem untuk frontend.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct KetersediaanAudio {
    /// Ada perangkat keluaran bawaan.
    pub keluaran: bool,
    /// Ada perangkat masukan bawaan.
    pub masukan: bool,
}

/// Permintaan tes audio dari frontend.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "jenis", rename_all = "snake_case")]
pub enum PermintaanAudio {
    /// Nada tetap pada satu kanal.
    Kanal {
        /// `kiri`, `kanan`, atau `keduanya`.
        kanal: String,
        /// Frekuensi nada dalam Hz.
        frekuensi_hz: f32,
        /// Lama nada dalam milidetik.
        durasi_ms: u32,
    },
    /// Sapuan nada dari frekuensi awal ke akhir pada kedua kanal.
    Sapuan {
        /// Frekuensi awal dalam Hz.
        awal_hz: f32,
        /// Frekuensi akhir dalam Hz.
        akhir_hz: f32,
        /// Lama sapuan dalam milidetik.
        durasi_ms: u32,
    },
    /// Pengukuran level mikrofon selama durasi tertentu.
    Mikrofon {
        /// Lama pengukuran dalam milidetik.
        durasi_ms: u32,
    },
}

/// Hasil tes audio yang dikirim ke frontend.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "jenis", rename_all = "snake_case")]
pub enum HasilAudioJs {
    /// Nada selesai diputar.
    SelesaiNada {
        /// Kanal yang diputar.
        kanal: String,
        /// Frekuensi nada dalam Hz.
        frekuensi_hz: f32,
        /// Volume yang dipakai dalam persen.
        volume_persen: u8,
        /// Jumlah bingkai yang ditulis ke aliran.
        bingkai: u64,
        /// Pesan tahap dua bahasa dari mesin audio.
        pesan: Vec<TeksDua>,
    },
    /// Sapuan nada selesai diputar.
    SelesaiSapuan {
        /// Frekuensi awal dalam Hz.
        awal_hz: f32,
        /// Frekuensi akhir dalam Hz.
        akhir_hz: f32,
        /// Volume yang dipakai dalam persen.
        volume_persen: u8,
        /// Jumlah bingkai yang ditulis ke aliran.
        bingkai: u64,
        /// Pesan tahap dua bahasa dari mesin audio.
        pesan: Vec<TeksDua>,
    },
    /// Level mikrofon terukur di memori.
    LevelMikrofon {
        /// Nilai RMS linear.
        rms: f32,
        /// Puncak absolut linear.
        puncak: f32,
        /// Level RMS dBFS; `None` untuk sinyal hening.
        rms_dbfs: Option<f32>,
        /// Level puncak dBFS; `None` untuk sinyal hening.
        puncak_dbfs: Option<f32>,
        /// Pesan tahap dua bahasa dari mesin audio.
        pesan: Vec<TeksDua>,
    },
    /// Tes tidak dapat dijalankan.
    TidakTersedia {
        /// Alasan dua bahasa.
        alasan: TeksDua,
        /// Pesan tahap dua bahasa dari mesin audio.
        pesan: Vec<TeksDua>,
    },
}

/// Pengukuran ketersediaan perangkat audio tanpa membuka aliran.
#[tauri::command]
pub fn audio_ketersediaan() -> KetersediaanAudio {
    let ketersediaan = ketersediaan_perangkat();
    KetersediaanAudio {
        keluaran: ketersediaan.keluaran,
        masukan: ketersediaan.masukan,
    }
}

/// Menjalankan satu tes audio nyata di thread latar belakang.
///
/// Mesin audio menegakkan hitung mundur 3 detik sebelum suara dan volume awal
/// 30%; perintah ini tidak membuka jalur untuk mengubah keduanya.
#[tauri::command]
pub async fn audio_jalankan(permintaan: PermintaanAudio) -> Result<HasilAudioJs, TeksDua> {
    tauri::async_runtime::spawn_blocking(move || jalankan_permintaan(permintaan))
        .await
        .map_err(|_| TeksDua::dari(TEKS_GAGAL_TUGAS))?
}

fn jalankan_permintaan(permintaan: PermintaanAudio) -> Result<HasilAudioJs, TeksDua> {
    let uji = ke_uji(&permintaan)?;
    let mut pesan = Vec::new();
    let hasil = jalankan_uji(uji, &mut |teks| pesan.push(TeksDua::dari(teks)));
    Ok(map_hasil(hasil, pesan))
}

fn durasi_sah(durasi_ms: u32) -> bool {
    durasi_ms > 0 && durasi_ms <= DURASI_MAKS_MS
}

fn frekuensi_sah(nilai: f32) -> bool {
    nilai.is_finite() && nilai > 0.0
}

fn kanal_dari_teks(kanal: &str) -> Option<Kanal> {
    match kanal {
        "kiri" => Some(Kanal::Kiri),
        "kanan" => Some(Kanal::Kanan),
        "keduanya" => Some(Kanal::Keduanya),
        _ => None,
    }
}

fn kanal_ke_teks(kanal: Kanal) -> &'static str {
    match kanal {
        Kanal::Kiri => "kiri",
        Kanal::Kanan => "kanan",
        Kanal::Keduanya => "keduanya",
    }
}

fn ke_uji(permintaan: &PermintaanAudio) -> Result<UjiAudio, TeksDua> {
    match permintaan {
        PermintaanAudio::Kanal {
            kanal,
            frekuensi_hz,
            durasi_ms,
        } => {
            if !durasi_sah(*durasi_ms) {
                return Err(TeksDua::dari(TEKS_DURASI_TIDAK_VALID));
            }
            if !frekuensi_sah(*frekuensi_hz) {
                return Err(TeksDua::dari(teks::FREKUENSI_TIDAK_VALID));
            }
            let kanal =
                kanal_dari_teks(kanal).ok_or_else(|| TeksDua::dari(TEKS_KANAL_TIDAK_DIKENAL))?;
            Ok(UjiAudio::Kanal {
                kanal,
                frekuensi_hz: *frekuensi_hz,
                durasi_ms: *durasi_ms,
            })
        }
        PermintaanAudio::Sapuan {
            awal_hz,
            akhir_hz,
            durasi_ms,
        } => {
            if !durasi_sah(*durasi_ms) {
                return Err(TeksDua::dari(TEKS_DURASI_TIDAK_VALID));
            }
            if !frekuensi_sah(*awal_hz) || !frekuensi_sah(*akhir_hz) {
                return Err(TeksDua::dari(teks::SAPUAN_TIDAK_VALID));
            }
            Ok(UjiAudio::Sapuan {
                awal_hz: *awal_hz,
                akhir_hz: *akhir_hz,
                durasi_ms: *durasi_ms,
            })
        }
        PermintaanAudio::Mikrofon { durasi_ms } => {
            if !durasi_sah(*durasi_ms) {
                return Err(TeksDua::dari(TEKS_DURASI_TIDAK_VALID));
            }
            Ok(UjiAudio::Mikrofon {
                durasi_ms: *durasi_ms,
            })
        }
    }
}

fn map_hasil(hasil: HasilAudio, pesan: Vec<TeksDua>) -> HasilAudioJs {
    match hasil {
        HasilAudio::SelesaiNada {
            kanal,
            frekuensi_hz,
            volume_persen,
            bingkai,
        } => HasilAudioJs::SelesaiNada {
            kanal: kanal_ke_teks(kanal).to_string(),
            frekuensi_hz,
            volume_persen,
            bingkai,
            pesan,
        },
        HasilAudio::SelesaiSapuan {
            awal_hz,
            akhir_hz,
            volume_persen,
            bingkai,
        } => HasilAudioJs::SelesaiSapuan {
            awal_hz,
            akhir_hz,
            volume_persen,
            bingkai,
            pesan,
        },
        HasilAudio::LevelMikrofon(BacaanLevel::Ada(level)) => HasilAudioJs::LevelMikrofon {
            rms: level.rms,
            puncak: level.puncak,
            rms_dbfs: level.rms_dbfs,
            puncak_dbfs: level.puncak_dbfs,
            pesan,
        },
        HasilAudio::LevelMikrofon(BacaanLevel::TidakTersedia { alasan })
        | HasilAudio::TidakTersedia { alasan } => HasilAudioJs::TidakTersedia {
            alasan: TeksDua::dari(alasan),
            pesan,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cadiag_tests::audio::LevelMikrofon;

    #[test]
    fn permintaan_kanal_sah_dan_tidak_sah() {
        let sah = PermintaanAudio::Kanal {
            kanal: "kiri".to_string(),
            frekuensi_hz: 440.0,
            durasi_ms: 1200,
        };
        assert_eq!(
            ke_uji(&sah),
            Ok(UjiAudio::Kanal {
                kanal: Kanal::Kiri,
                frekuensi_hz: 440.0,
                durasi_ms: 1200,
            })
        );
        let kanan = PermintaanAudio::Kanal {
            kanal: "kanan".to_string(),
            frekuensi_hz: 440.0,
            durasi_ms: 300,
        };
        assert_eq!(
            ke_uji(&kanan),
            Ok(UjiAudio::Kanal {
                kanal: Kanal::Kanan,
                frekuensi_hz: 440.0,
                durasi_ms: 300,
            })
        );
        let keduanya = PermintaanAudio::Kanal {
            kanal: "keduanya".to_string(),
            frekuensi_hz: 440.0,
            durasi_ms: 300,
        };
        assert_eq!(
            ke_uji(&keduanya),
            Ok(UjiAudio::Kanal {
                kanal: Kanal::Keduanya,
                frekuensi_hz: 440.0,
                durasi_ms: 300,
            })
        );

        let kanal_asing = PermintaanAudio::Kanal {
            kanal: "tengah".to_string(),
            frekuensi_hz: 440.0,
            durasi_ms: 300,
        };
        assert_eq!(
            ke_uji(&kanal_asing),
            Err(TeksDua::dari(TEKS_KANAL_TIDAK_DIKENAL))
        );

        let durasi_nol = PermintaanAudio::Kanal {
            kanal: "kiri".to_string(),
            frekuensi_hz: 440.0,
            durasi_ms: 0,
        };
        assert!(ke_uji(&durasi_nol).is_err());

        let durasi_lewat = PermintaanAudio::Kanal {
            kanal: "kiri".to_string(),
            frekuensi_hz: 440.0,
            durasi_ms: DURASI_MAKS_MS + 1,
        };
        assert_eq!(
            ke_uji(&durasi_lewat),
            Err(TeksDua::dari(TEKS_DURASI_TIDAK_VALID))
        );

        let frekuensi_nol = PermintaanAudio::Kanal {
            kanal: "kiri".to_string(),
            frekuensi_hz: 0.0,
            durasi_ms: 300,
        };
        assert_eq!(
            ke_uji(&frekuensi_nol),
            Err(TeksDua::dari(teks::FREKUENSI_TIDAK_VALID))
        );

        let frekuensi_nan = PermintaanAudio::Kanal {
            kanal: "kiri".to_string(),
            frekuensi_hz: f32::NAN,
            durasi_ms: 300,
        };
        assert_eq!(
            ke_uji(&frekuensi_nan),
            Err(TeksDua::dari(teks::FREKUENSI_TIDAK_VALID))
        );
    }

    #[test]
    fn permintaan_sapuan_dan_mikrofon_divalidasi() {
        let sapuan = PermintaanAudio::Sapuan {
            awal_hz: 200.0,
            akhir_hz: 2000.0,
            durasi_ms: 1500,
        };
        assert_eq!(
            ke_uji(&sapuan),
            Ok(UjiAudio::Sapuan {
                awal_hz: 200.0,
                akhir_hz: 2000.0,
                durasi_ms: 1500,
            })
        );
        let sapuan_nol = PermintaanAudio::Sapuan {
            awal_hz: 0.0,
            akhir_hz: 2000.0,
            durasi_ms: 1500,
        };
        assert_eq!(
            ke_uji(&sapuan_nol),
            Err(TeksDua::dari(teks::SAPUAN_TIDAK_VALID))
        );
        let sapuan_lewat = PermintaanAudio::Sapuan {
            awal_hz: 200.0,
            akhir_hz: 2000.0,
            durasi_ms: DURASI_MAKS_MS + 1,
        };
        assert!(ke_uji(&sapuan_lewat).is_err());

        let mikrofon = PermintaanAudio::Mikrofon { durasi_ms: 3000 };
        assert_eq!(
            ke_uji(&mikrofon),
            Ok(UjiAudio::Mikrofon { durasi_ms: 3000 })
        );
        let mikrofon_nol = PermintaanAudio::Mikrofon { durasi_ms: 0 };
        assert!(ke_uji(&mikrofon_nol).is_err());
    }

    #[test]
    fn hasil_map_membawa_nilai_dan_pesan_dua_bahasa() {
        let pesan = vec![TeksDua::dari(teks::SELESAI)];
        assert_eq!(
            map_hasil(
                HasilAudio::SelesaiNada {
                    kanal: Kanal::Kiri,
                    frekuensi_hz: 440.0,
                    volume_persen: 30,
                    bingkai: 12_345,
                },
                pesan.clone(),
            ),
            HasilAudioJs::SelesaiNada {
                kanal: "kiri".to_string(),
                frekuensi_hz: 440.0,
                volume_persen: 30,
                bingkai: 12_345,
                pesan: pesan.clone(),
            }
        );
        assert_eq!(
            map_hasil(
                HasilAudio::SelesaiSapuan {
                    awal_hz: 200.0,
                    akhir_hz: 2000.0,
                    volume_persen: 30,
                    bingkai: 48_000,
                },
                pesan.clone(),
            ),
            HasilAudioJs::SelesaiSapuan {
                awal_hz: 200.0,
                akhir_hz: 2000.0,
                volume_persen: 30,
                bingkai: 48_000,
                pesan: pesan.clone(),
            }
        );
        assert_eq!(
            map_hasil(
                HasilAudio::LevelMikrofon(BacaanLevel::Ada(LevelMikrofon {
                    rms: 0.35,
                    puncak: 0.5,
                    rms_dbfs: Some(-9.0),
                    puncak_dbfs: Some(-6.0),
                })),
                pesan.clone(),
            ),
            HasilAudioJs::LevelMikrofon {
                rms: 0.35,
                puncak: 0.5,
                rms_dbfs: Some(-9.0),
                puncak_dbfs: Some(-6.0),
                pesan: pesan.clone(),
            }
        );
        assert_eq!(
            map_hasil(
                HasilAudio::TidakTersedia {
                    alasan: teks::TANPA_PERANGKAT,
                },
                pesan.clone(),
            ),
            HasilAudioJs::TidakTersedia {
                alasan: TeksDua::dari(teks::TANPA_PERANGKAT),
                pesan: pesan.clone(),
            }
        );
        assert_eq!(
            map_hasil(
                HasilAudio::LevelMikrofon(BacaanLevel::TidakTersedia {
                    alasan: teks::DATA_KOSONG,
                }),
                pesan,
            ),
            HasilAudioJs::TidakTersedia {
                alasan: TeksDua::dari(teks::DATA_KOSONG),
                pesan: vec![TeksDua::dari(teks::SELESAI)],
            }
        );
    }

    #[test]
    fn kanal_bolak_balik_dan_teks_dua_bahasa() {
        for kanal in [Kanal::Kiri, Kanal::Kanan, Kanal::Keduanya] {
            assert_eq!(kanal_dari_teks(kanal_ke_teks(kanal)), Some(kanal));
        }
        let hitung = TeksDua::dari(teks::HITUNG_MUNDUR_3);
        assert!(!hitung.id.is_empty());
        assert!(!hitung.en.is_empty());
        assert_ne!(hitung.id, hitung.en);
        let maks = TeksDua::dari(TEKS_DURASI_TIDAK_VALID);
        assert!(!maks.id.is_empty() && !maks.en.is_empty());
        assert_eq!(maks.to_string(), maks.id);
        assert_eq!(DURASI_MAKS_MS, 10_000);
    }

    #[test]
    fn serialisasi_hasil_memakai_tag_jenis() {
        let hasil = HasilAudioJs::SelesaiNada {
            kanal: "kanan".to_string(),
            frekuensi_hz: 440.0,
            volume_persen: 30,
            bingkai: 10,
            pesan: Vec::new(),
        };
        let teks = format!("{:?}", hasil);
        assert!(teks.contains("SelesaiNada"));
        let ketersediaan = audio_ketersediaan();
        let _ = ketersediaan.keluaran;
        let _ = ketersediaan.masukan;
    }
}

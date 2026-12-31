//! Perintah `test cpu` dan `test audio` (FR-11, FR-13, 02-Arsitektur bagian 5).
//!
//! - `test cpu` memakai mesin stres aman `cadiag_tests::jalankan_stres` dengan
//!   batas 60 detik untuk paket Free dan SumberSistem. Pengguna dapat
//!   membatalkan dengan menekan Enter (terminal) atau Ctrl+C.
//! - `test audio` tidak pernah membunyikan suara tanpa argumen `--play`.
//!   Tanpa `--play` ia hanya melaporkan rencana dan ketersediaan perangkat.
//!   Bila diminta, mesin audio CD-021 menjalankan hitung mundur 3 detik dan
//!   volume awal 30%; Enter (terminal) atau Ctrl+C membatalkan.

use std::io::{IsTerminal, Write};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use cadiag_model::Value as NilaiModel;
use cadiag_rules::{Bahasa, Teks};
use cadiag_tests::audio::{self, BacaanLevel, HasilAudio, Kanal, Teks as TeksAudio, UjiAudio};
use cadiag_tests::{
    BATAS_WAKTU_TANPA_SUHU, HasilStres, OpsiStres, Pembatalan, SebabBerhenti, SumberSistem,
    jalankan_stres,
};
use serde::Serialize;

use crate::kode::KodeKeluar;
use crate::perintah::VERSI;
use crate::tampilan;

/// Skema JSON `test cpu`.
pub const SKEMA_TES_CPU: &str = "cadiag.test.cpu/1";
/// Skema JSON `test audio`.
pub const SKEMA_TES_AUDIO: &str = "cadiag.test.audio/1";

/// Satu mesin bahasa CLI ke bahasa mesin audio CD-021.
fn bahasa_audio(bahasa: Bahasa) -> audio::teks::Bahasa {
    match bahasa {
        Bahasa::Indonesia => audio::teks::Bahasa::Indonesia,
        Bahasa::Inggris => audio::teks::Bahasa::Inggris,
    }
}

fn teks_audio(teks: TeksAudio, bahasa: Bahasa) -> &'static str {
    teks.pilih(bahasa_audio(bahasa))
}

fn l(bahasa: Bahasa, id: &'static str, en: &'static str) -> &'static str {
    Teks::new(id, en).pilih(bahasa)
}

/// Memasang pembaca Enter di terminal untuk membatalkan tes.
///
/// Hanya aktif bila stdin adalah terminal; uji dan pipa tidak membatalkan.
fn pasang_pembatal_enter(batal: Pembatalan) {
    if !std::io::stdin().is_terminal() {
        return;
    }
    let _ = std::thread::spawn(move || {
        let mut baris = String::new();
        if std::io::stdin().read_line(&mut baris).is_ok() {
            batal.batalkan();
        }
    });
}

/// Memasang pembaca Enter di terminal untuk tanda batal atomik.
fn pasang_pembatal_enter_atomik(batal: Arc<AtomicBool>) {
    if !std::io::stdin().is_terminal() {
        return;
    }
    let _ = std::thread::spawn(move || {
        let mut baris = String::new();
        if std::io::stdin().read_line(&mut baris).is_ok() {
            batal.store(true, Ordering::SeqCst);
        }
    });
}

#[derive(Serialize)]
struct TesCpuJson<'a> {
    schema: &'a str,
    tool_version: &'a str,
    language: &'a str,
    exit_code: u8,
    stopped_by: &'static str,
    duration_ms: u64,
    stop_temperature_c: f64,
    max_temperature_c: &'a NilaiModel<f64>,
    max_frequency_mhz: &'a NilaiModel<f64>,
    average_frequency_mhz: &'a NilaiModel<f64>,
    throttling: &'a NilaiModel<bool>,
    threads: usize,
    samples: usize,
}

fn kode_stres(hasil: &HasilStres) -> KodeKeluar {
    let kena_suhu = matches!(
        hasil.sebab_berhenti,
        SebabBerhenti::SuhuBatas | SebabBerhenti::SensorSuhuHilang
    );
    let throttling = matches!(hasil.throttling, NilaiModel::Present { value: true, .. });
    if kena_suhu || throttling {
        KodeKeluar::Peringatan
    } else {
        KodeKeluar::Sehat
    }
}

/// Menjalankan `cadiag test cpu --seconds N`.
pub fn jalankan_tes_cpu(
    bahasa: Bahasa,
    json: bool,
    detik: u64,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> KodeKeluar {
    let pembatalan = Pembatalan::baru();
    pasang_pembatal_enter(pembatalan.clone());

    if !json {
        let _ = writeln!(
            out,
            "{}",
            match bahasa {
                Bahasa::Indonesia => format!(
                    "Stres CPU {detik} detik dengan henti otomatis pada 95 °C atau 5 °C di bawah batas CPU. Tekan Enter atau Ctrl+C untuk membatalkan."
                ),
                Bahasa::Inggris => format!(
                    "CPU stress for {detik} seconds with automatic stop at 95 °C or 5 °C below the CPU limit. Press Enter or Ctrl+C to cancel."
                ),
            }
        );
        let _ = out.flush();
    }

    let opsi = OpsiStres::baru()
        .dengan_durasi(Duration::from_secs(detik))
        .dengan_pembatalan(pembatalan);
    let hasil = jalankan_stres(SumberSistem::baru(), opsi);
    let kode = kode_stres(&hasil);

    if !json {
        let teks = tampilan::stres_manusia(&hasil, VERSI, bahasa);
        if out.write_all(teks.as_bytes()).is_err() {
            return KodeKeluar::GalatProgram;
        }
        return kode;
    }

    let isi = TesCpuJson {
        schema: SKEMA_TES_CPU,
        tool_version: VERSI,
        language: bahasa.kode(),
        exit_code: kode.kode(),
        stopped_by: hasil.sebab_berhenti.as_str(),
        duration_ms: hasil.durasi_ms,
        stop_temperature_c: hasil.suhu_henti_c,
        max_temperature_c: &hasil.suhu_tertinggi_c,
        max_frequency_mhz: &hasil.frekuensi_tertinggi_mhz,
        average_frequency_mhz: &hasil.frekuensi_rata_mhz,
        throttling: &hasil.throttling,
        threads: hasil.jumlah_thread,
        samples: hasil.sampel.len(),
    };
    match serde_json::to_string_pretty(&isi) {
        Ok(mut teks) => {
            teks.push('\n');
            if out.write_all(teks.as_bytes()).is_err() {
                return KodeKeluar::GalatProgram;
            }
            kode
        }
        Err(e) => {
            let _ = writeln!(err, "cadiag: {e}");
            KodeKeluar::GalatProgram
        }
    }
}

/// Mode `test audio`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModeAudio {
    Kiri,
    Kanan,
    Keduanya,
    Sapuan,
    Mikrofon,
}

impl ModeAudio {
    /// Nama mode yang stabil di JSON dan CLI.
    pub fn as_str(self) -> &'static str {
        match self {
            ModeAudio::Kiri => "left",
            ModeAudio::Kanan => "right",
            ModeAudio::Keduanya => "both",
            ModeAudio::Sapuan => "sweep",
            ModeAudio::Mikrofon => "mic",
        }
    }
}

/// Pilihan `test audio`.
#[derive(Debug, Clone, Copy)]
pub struct OpsiTesAudio {
    /// Benar bila pengguna secara eksplisit meminta suara (`--play`).
    pub play: bool,
    /// Mode tes.
    pub mode: ModeAudio,
    /// Frekuensi nada dalam Hz.
    pub frekuensi_hz: f32,
    /// Lama tes dalam milidetik.
    pub durasi_ms: u32,
}

fn uji_dari_opsi(opsi: OpsiTesAudio) -> UjiAudio {
    match opsi.mode {
        ModeAudio::Kiri => UjiAudio::Kanal {
            kanal: Kanal::Kiri,
            frekuensi_hz: opsi.frekuensi_hz,
            durasi_ms: opsi.durasi_ms,
        },
        ModeAudio::Kanan => UjiAudio::Kanal {
            kanal: Kanal::Kanan,
            frekuensi_hz: opsi.frekuensi_hz,
            durasi_ms: opsi.durasi_ms,
        },
        ModeAudio::Keduanya => UjiAudio::Kanal {
            kanal: Kanal::Keduanya,
            frekuensi_hz: opsi.frekuensi_hz,
            durasi_ms: opsi.durasi_ms,
        },
        ModeAudio::Sapuan => UjiAudio::Sapuan {
            awal_hz: 200.0,
            akhir_hz: 2_000.0,
            durasi_ms: opsi.durasi_ms,
        },
        ModeAudio::Mikrofon => UjiAudio::Mikrofon {
            durasi_ms: opsi.durasi_ms,
        },
    }
}

fn hasil_audio_ke_teks(hasil: &HasilAudio, bahasa: Bahasa) -> String {
    match hasil {
        HasilAudio::SelesaiNada {
            kanal,
            frekuensi_hz,
            volume_persen,
            bingkai,
        } => {
            let kanal_teks = match kanal {
                Kanal::Kiri => l(bahasa, "kiri", "left"),
                Kanal::Kanan => l(bahasa, "kanan", "right"),
                Kanal::Keduanya => l(bahasa, "kedua kanal", "both channels"),
            };
            match bahasa {
                Bahasa::Indonesia => format!(
                    "Nada selesai: kanal {kanal_teks}, {frekuensi_hz:.1} Hz, volume {volume_persen}%, {bingkai} bingkai"
                ),
                Bahasa::Inggris => format!(
                    "Tone complete: {kanal_teks} channel, {frekuensi_hz:.1} Hz, volume {volume_persen}%, {bingkai} frames"
                ),
            }
        }
        HasilAudio::SelesaiSapuan {
            awal_hz,
            akhir_hz,
            volume_persen,
            bingkai,
        } => match bahasa {
            Bahasa::Indonesia => format!(
                "Sapuan nada selesai: {awal_hz:.1} Hz ke {akhir_hz:.1} Hz, volume {volume_persen}%, {bingkai} bingkai"
            ),
            Bahasa::Inggris => format!(
                "Tone sweep complete: {awal_hz:.1} Hz to {akhir_hz:.1} Hz, volume {volume_persen}%, {bingkai} frames"
            ),
        },
        HasilAudio::LevelMikrofon(bacaan) => match bacaan {
            BacaanLevel::Ada(level) => {
                let dbfs = match level.rms_dbfs {
                    Some(v) => format!("{v:.1} dBFS"),
                    None => l(
                        bahasa,
                        "hening (dBFS tidak terdefinisi)",
                        "silent (dBFS undefined)",
                    )
                    .to_string(),
                };
                match bahasa {
                    Bahasa::Indonesia => format!(
                        "Level mikrofon: RMS {:.4}, puncak {:.4}, {dbfs}",
                        level.rms, level.puncak
                    ),
                    Bahasa::Inggris => format!(
                        "Microphone level: RMS {:.4}, peak {:.4}, {dbfs}",
                        level.rms, level.puncak
                    ),
                }
            }
            BacaanLevel::TidakTersedia { alasan } => teks_audio(*alasan, bahasa).to_string(),
        },
        HasilAudio::TidakTersedia { alasan } => teks_audio(*alasan, bahasa).to_string(),
    }
}

/// Menjalankan `cadiag test audio`.
pub fn jalankan_tes_audio(
    bahasa: Bahasa,
    json: bool,
    opsi: OpsiTesAudio,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> KodeKeluar {
    let perangkat = audio::ketersediaan_perangkat();

    if !opsi.play {
        let pesan = match bahasa {
            Bahasa::Indonesia => {
                "Suara tidak diputar: tambahkan --play untuk membunyikan tes audio"
            }
            Bahasa::Inggris => "No sound played: add --play to actually run the audio test",
        };
        if json {
            let isi = serde_json::json!({
                "schema": SKEMA_TES_AUDIO,
                "tool_version": VERSI,
                "language": bahasa.kode(),
                "exit_code": 0,
                "played": false,
                "status": "dry_run",
                "mode": opsi.mode.as_str(),
                "frequency_hz": opsi.frekuensi_hz,
                "duration_ms": opsi.durasi_ms,
                "output_available": perangkat.keluaran,
                "input_available": perangkat.masukan,
                "message": pesan,
            });
            return tulis_json(&isi, out, err);
        }
        let mut t = String::new();
        t.push_str(&format!("CADiag {VERSI} - test audio\n"));
        t.push_str(&format!("{pesan}\n"));
        t.push_str(&format!(
            "{}: {} | {}: {:.1} Hz | {}: {} ms\n",
            l(bahasa, "Mode", "Mode"),
            opsi.mode.as_str(),
            l(bahasa, "Frekuensi", "Frequency"),
            opsi.frekuensi_hz,
            l(bahasa, "Durasi", "Duration"),
            opsi.durasi_ms
        ));
        for (nama, ada) in [
            (
                l(bahasa, "Perangkat keluaran", "Output device"),
                perangkat.keluaran,
            ),
            (
                l(bahasa, "Perangkat masukan", "Input device"),
                perangkat.masukan,
            ),
        ] {
            t.push_str(&format!(
                "{nama}: {}\n",
                if ada {
                    l(bahasa, "tersedia", "available")
                } else {
                    l(bahasa, "tidak tersedia", "unavailable")
                }
            ));
        }
        if out.write_all(t.as_bytes()).is_err() {
            return KodeKeluar::GalatProgram;
        }
        return KodeKeluar::Sehat;
    }

    let batal = Arc::new(AtomicBool::new(false));
    pasang_pembatal_enter_atomik(Arc::clone(&batal));
    let uji = uji_dari_opsi(opsi);
    let mut lapor = |teks: TeksAudio| {
        let baris = format!("{}\n", teks_audio(teks, bahasa));
        if json {
            let _ = err.write_all(baris.as_bytes());
        } else {
            let _ = out.write_all(baris.as_bytes());
            let _ = out.flush();
        }
    };
    let tanda = Arc::clone(&batal);
    let hasil =
        audio::jalankan_uji_dengan_batal(uji, &mut lapor, &move || tanda.load(Ordering::SeqCst));

    let kode = match hasil {
        HasilAudio::TidakTersedia { alasan } => {
            if alasan == audio::teks::DIBATALKAN {
                KodeKeluar::Sehat
            } else {
                KodeKeluar::Peringatan
            }
        }
        _ => {
            if matches!(
                hasil,
                HasilAudio::LevelMikrofon(BacaanLevel::TidakTersedia { .. })
            ) {
                KodeKeluar::Peringatan
            } else {
                KodeKeluar::Sehat
            }
        }
    };

    let status = match hasil {
        HasilAudio::TidakTersedia { .. } => {
            if kode == KodeKeluar::Sehat {
                "cancelled"
            } else {
                "unavailable"
            }
        }
        HasilAudio::LevelMikrofon(BacaanLevel::TidakTersedia { .. }) => "unavailable",
        _ => "ok",
    };
    let ringkas = hasil_audio_ke_teks(&hasil, bahasa);

    if !json {
        let t = format!("CADiag {VERSI} - test audio\n{ringkas}\n");
        if out.write_all(t.as_bytes()).is_err() {
            return KodeKeluar::GalatProgram;
        }
        return kode;
    }

    let isi = serde_json::json!({
        "schema": SKEMA_TES_AUDIO,
        "tool_version": VERSI,
        "language": bahasa.kode(),
        "exit_code": kode.kode(),
        "played": true,
        "status": status,
        "mode": opsi.mode.as_str(),
        "frequency_hz": opsi.frekuensi_hz,
        "duration_ms": opsi.durasi_ms,
        "output_available": perangkat.keluaran,
        "input_available": perangkat.masukan,
        "message": ringkas,
    });
    let hasil_tulis = tulis_json(&isi, out, err);
    if hasil_tulis == KodeKeluar::GalatProgram {
        KodeKeluar::GalatProgram
    } else {
        kode
    }
}

fn tulis_json(isi: &serde_json::Value, out: &mut dyn Write, err: &mut dyn Write) -> KodeKeluar {
    match serde_json::to_string_pretty(isi) {
        Ok(mut teks) => {
            teks.push('\n');
            if out.write_all(teks.as_bytes()).is_err() {
                return KodeKeluar::GalatProgram;
            }
            KodeKeluar::Sehat
        }
        Err(e) => {
            let _ = writeln!(err, "cadiag: {e}");
            KodeKeluar::GalatProgram
        }
    }
}

/// Batas waktu tanpa suhu dari mesin stres (untuk dokumentasi uji).
pub const BATAS_TANPA_SUHU_DETIK: u64 = BATAS_WAKTU_TANPA_SUHU.as_secs();

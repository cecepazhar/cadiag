//! Kerangka desktop CADiag: Tauri v2 menyajikan UI Svelte dan satu perintah
//! `snapshot` yang menjalankan engine CADiag pada PC ini.
//!
//! Tidak ada plugin Tauri yang dipasang, tidak ada jalur tulis ke disk selain
//! berkas ID mesin cadangan di folder data pengguna (bila SMBIOS tidak berguna),
//! dan tidak ada perintah bebas: hanya `snapshot` yang hanya membaca.

mod machine;
mod waktu;

use cadiag_engine::{Engine, Sampul};
use cadiag_rules::Penilaian;
use serde::Serialize;

/// Jawaban perintah `snapshot`: snapshot nyata dan penilaian kesehatan.
#[derive(Debug, Serialize)]
pub struct HasilDesktop {
    /// Snapshot yang dirakit dari probe nyata.
    pub snapshot: cadiag_model::Snapshot,
    /// Penilaian aturan tetap atas snapshot itu.
    pub penilaian: Penilaian,
}

/// Jalankan seluruh probe tahap 2 lalu nilai kesehatannya.
fn kumpulkan() -> Result<HasilDesktop, String> {
    let machine_id = machine::id_mesin()?;
    let taken_at = waktu::sekarang()?;
    let sampul = Sampul {
        machine_id,
        taken_at,
        tool_version: env!("CARGO_PKG_VERSION").to_string(),
    };
    let mut engine = Engine::baru();
    for probe in cadiag_probe::probe_tahap2() {
        engine = engine.dengan_probe_bersama(probe);
    }
    let hasil = engine.jalankan(&sampul).map_err(|e| e.to_string())?;
    Ok(HasilDesktop {
        snapshot: hasil.snapshot,
        penilaian: hasil.penilaian,
    })
}

/// Satu-satunya perintah yang dibuka ke frontend: baca snapshot nyata.
#[tauri::command]
async fn snapshot() -> Result<HasilDesktop, String> {
    tauri::async_runtime::spawn_blocking(kumpulkan)
        .await
        .map_err(|e| format!("gagal menjalankan pemeriksaan: {e}"))?
}

/// Titik masuk aplikasi desktop.
pub fn run() {
    let hasil = tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![snapshot])
        .run(tauri::generate_context!());
    if let Err(e) = hasil {
        eprintln!("cadiag: gagal menjalankan jendela: {e}");
    }
}

//! Kerangka desktop CADiag: Tauri v2 menyajikan UI Svelte dan perintah baca
//! nyata (`snapshot`) serta tes audio (`audio_ketersediaan`, `audio_jalankan`).
//!
//! Tidak ada plugin Tauri yang dipasang, tidak ada jalur tulis ke disk selain
//! berkas ID mesin cadangan di folder data pengguna (bila SMBIOS tidak berguna),
//! tidak ada suara atau gambar yang disimpan, dan tidak ada perintah bebas.
//!
//! Izin webview dibatasi: hanya kamera yang boleh diminta halaman (untuk
//! pratinjau di memori setelah pengguna menyetujui penjelasan di UI); izin lain
//! ditolak. Izin mikrofon tetap diatur OS dan dibaca lewat backend `cpal`
//! native di perintah audio, bukan lewat `getUserMedia`.

mod audio;
mod machine;
mod waktu;

use cadiag_engine::{Engine, Sampul};
use cadiag_rules::Penilaian;
use serde::Serialize;
use tauri::webview::{PermissionKind, PermissionResponse};

/// Jawaban perintah `snapshot`: snapshot nyata dan penilaian kesehatan.
#[derive(Debug, Serialize)]
pub struct HasilDesktop {
    /// Snapshot yang dirakit dari probe nyata.
    pub snapshot: cadiag_model::Snapshot,
    /// Penilaian aturan tetap atas snapshot itu.
    pub penilaian: Penilaian,
}

/// Kebijakan izin webview tertutup: hanya kamera yang diizinkan.
///
/// Semua izin lain (mikrofon webview, lokasi, notifikasi, papan klip, tangkap
/// layar, MIDI, sensor, dan sisanya) selalu ditolak. Izin OS (Windows Camera
/// privacy) tetap menjadi gerbang sebenarnya untuk kamera.
pub fn izin_webview(kind: PermissionKind) -> PermissionResponse {
    match kind {
        PermissionKind::Camera => PermissionResponse::Allow,
        _ => PermissionResponse::Deny,
    }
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

/// Perintah baca snapshot nyata.
#[tauri::command]
async fn snapshot() -> Result<HasilDesktop, String> {
    tauri::async_runtime::spawn_blocking(kumpulkan)
        .await
        .map_err(|e| format!("gagal menjalankan pemeriksaan: {e}"))?
}

/// Titik masuk aplikasi desktop.
pub fn run() {
    let hasil = tauri::Builder::default()
        .on_permission_request(|_webview, kind| izin_webview(kind))
        .invoke_handler(tauri::generate_handler![
            snapshot,
            audio::audio_ketersediaan,
            audio::audio_jalankan
        ])
        .run(tauri::generate_context!());
    if let Err(e) = hasil {
        eprintln!("cadiag: gagal menjalankan jendela: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hanya_kamera_yang_diizinkan_webview() {
        assert_eq!(
            izin_webview(PermissionKind::Camera),
            PermissionResponse::Allow
        );
        for kind in [
            PermissionKind::Microphone,
            PermissionKind::Geolocation,
            PermissionKind::Notifications,
            PermissionKind::ClipboardRead,
            PermissionKind::DisplayCapture,
            PermissionKind::Midi,
            PermissionKind::Sensors,
            PermissionKind::LocalFonts,
        ] {
            assert_eq!(
                izin_webview(kind),
                PermissionResponse::Deny,
                "izin {kind:?} harus ditolak"
            );
        }
    }
}

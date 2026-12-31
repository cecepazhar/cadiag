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
mod layar;
mod machine;
mod stres;
mod waktu;

use cadiag_engine::{Engine, Sampul};
use cadiag_model::{Reason, Section, Sensors};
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

/// Jawaban perintah `sensor_langsung`: bacaan sensor saat ini dan waktunya.
#[derive(Debug, Serialize)]
pub struct HasilSensor {
    /// Waktu pembacaan selesai, RFC 3339 UTC.
    pub taken_at: String,
    /// Bagian sensor nyata atau alasan tidak tersedia.
    pub sensors: Section<Sensors>,
}

/// Susun hasil sensor langsung dari bacaan probe; terpisah agar bisa diuji.
fn susun_hasil_sensor(taken_at: String, hasil: Result<Sensors, Reason>) -> HasilSensor {
    let sensors = match hasil {
        Ok(data) => Section::ready(data),
        Err(reason) => Section::unavailable(reason),
    };
    HasilSensor { taken_at, sensors }
}

/// Baca sensor langsung tanpa snapshot lengkap.
fn baca_sensor_langsung() -> Result<HasilSensor, String> {
    let taken_at = waktu::sekarang()?.as_str().to_string();
    Ok(susun_hasil_sensor(taken_at, cadiag_sensors::baca()))
}

/// Perintah baca sensor langsung (hanya baca; tanpa driver bawaan).
#[tauri::command]
async fn sensor_langsung() -> Result<HasilSensor, String> {
    tauri::async_runtime::spawn_blocking(baca_sensor_langsung)
        .await
        .map_err(|e| format!("gagal membaca sensor: {e}"))?
}

/// Argumen WebView2 tetap: matikan komponen UI bawaan Edge dan paksa profil
/// warna sRGB agar pola tes layar tidak dikonversi oleh profil ICC monitor.
/// Tanpa paksaan sRGB, monitor dengan profil lebar mengubah `#FF0000` menjadi
/// nilai lain di tangkapan layar (terukur rgb(214,21,0) pada monitor sekunder).
const ARGUMEN_WEBVIEW: &str =
    "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --force-color-profile=srgb";

/// Argumen WebView2 tambahan untuk verifikasi CDP lokal; hanya dipakai dengan
/// fitur Cargo `cdp-test` dan env `CADIAG_CDP_PORT`. Port harus angka 1–65535.
#[cfg(any(feature = "cdp-test", test))]
fn argumen_cdp(port: &str) -> Option<String> {
    let port = port.trim();
    if port.is_empty() || port.len() > 5 || !port.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let nomor: u32 = port.parse().ok()?;
    if nomor == 0 || nomor > 65_535 {
        return None;
    }
    Some(format!("{ARGUMEN_WEBVIEW} --remote-debugging-port={nomor}"))
}

/// Titik masuk aplikasi desktop.
pub fn run() {
    let hasil = tauri::Builder::default()
        .setup(|app| {
            let conf = app.config().app.windows.first().cloned().ok_or_else(|| {
                std::io::Error::new(
                    std::io::ErrorKind::NotFound,
                    "konfigurasi jendela utama tidak ada",
                )
            })?;
            let builder = tauri::WebviewWindowBuilder::from_config(app.handle(), &conf)?
                .additional_browser_args(ARGUMEN_WEBVIEW);
            #[cfg(feature = "cdp-test")]
            let builder = match std::env::var("CADIAG_CDP_PORT")
                .ok()
                .and_then(|port| argumen_cdp(&port).map(|args| (port, args)))
            {
                Some((port, args)) => builder.additional_browser_args(&args).data_directory(
                    std::env::temp_dir().join(format!("cadiag-cdp-{}", port.trim())),
                ),
                None => builder,
            };
            builder.build()?;
            Ok(())
        })
        .on_permission_request(|_webview, kind| izin_webview(kind))
        .manage(stres::StresAktif::baru())
        .invoke_handler(tauri::generate_handler![
            snapshot,
            sensor_langsung,
            layar::screen_monitors,
            layar::screen_fullscreen,
            layar::screen_windowed,
            layar::screen_status,
            audio::audio_ketersediaan,
            audio::audio_jalankan,
            stres::stres_cpu,
            stres::stres_batal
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
    fn argumen_cdp_hanya_menerima_port_sah() {
        let sah = argumen_cdp("9333");
        assert!(sah.is_some());
        if let Some(a) = sah {
            assert!(a.contains("--remote-debugging-port=9333"), "argumen: {a}");
            assert!(a.contains("--disable-features=msWebOOUI"), "argumen: {a}");
            assert!(a.contains("--force-color-profile=srgb"), "argumen: {a}");
        }
        assert!(argumen_cdp(" 9333 ").is_some());
        assert!(argumen_cdp("0").is_none());
        assert!(argumen_cdp("65536").is_none());
        assert!(argumen_cdp("").is_none());
        assert!(argumen_cdp("92a").is_none());
        assert!(argumen_cdp("--headless").is_none());
        assert!(argumen_cdp("123456").is_none());
    }

    #[test]
    fn argumen_webview_memaksa_srgb_dan_tanpa_port_debug() {
        assert!(super::ARGUMEN_WEBVIEW.contains("--force-color-profile=srgb"));
        assert!(!super::ARGUMEN_WEBVIEW.contains("--remote-debugging-port"));
    }

    #[test]
    fn hasil_sensor_membawa_alasan_saat_tidak_terbaca_dan_data_saat_terbaca() {
        let gagal = susun_hasil_sensor(
            "2026-12-31T00:00:00Z".to_string(),
            Err(Reason::dari_teks("tidak ada sensor di platform ini")),
        );
        assert!(!gagal.sensors.is_ready());
        assert_eq!(
            gagal.sensors.reason().map(|r| r.as_str()),
            Some("tidak ada sensor di platform ini")
        );
        assert_eq!(gagal.taken_at, "2026-12-31T00:00:00Z");

        let kosong = Sensors {
            temperatures: cadiag_model::Value::absent(Reason::dari_teks("belum ada bacaan")),
            fans: cadiag_model::Value::absent(Reason::dari_teks("belum ada bacaan")),
            voltages: cadiag_model::Value::absent(Reason::dari_teks("belum ada bacaan")),
            throttling: cadiag_model::Value::absent(Reason::dari_teks("belum ada bacaan")),
        };
        let berhasil = susun_hasil_sensor("2026-12-31T00:00:01Z".to_string(), Ok(kosong));
        assert!(berhasil.sensors.is_ready());
        assert!(berhasil.sensors.reason().is_none());
    }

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

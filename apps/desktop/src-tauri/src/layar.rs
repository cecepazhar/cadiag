//! Tes layar penuh (FR-10): daftar monitor, pindah ke monitor pilihan dalam
//! layar penuh native, kembali ke jendela biasa, dan status jendela.
//!
//! Modul ini hanya membaca daftar monitor dari OS lewat jendela Tauri; tidak
//! ada jalur tulis ke disk, register, pengaturan tampilan, atau driver. Jendela
//! yang dipakai tetap jendela utama `main` dengan izin frontend yang sudah ada.

use serde::Serialize;
use tauri::{AppHandle, Manager, PhysicalPosition};

/// Monitor mentah dari OS; terpisah dari tipe Tauri agar logika bisa diuji.
#[derive(Debug, Clone, PartialEq)]
pub struct MentahMonitor {
    pub name: Option<String>,
    pub width: u32,
    pub height: u32,
    pub x: i32,
    pub y: i32,
    pub scale_factor: f64,
    pub utama: bool,
}

/// Monitor yang dikirim ke frontend untuk pemilihan.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct InfoMonitor {
    pub index: usize,
    pub name: Option<String>,
    pub width: u32,
    pub height: u32,
    pub x: i32,
    pub y: i32,
    pub scale_factor: f64,
    pub primary: bool,
}

/// Status jendela untuk verifikasi layar penuh dan ukuran fisiknya.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StatusLayar {
    pub fullscreen: bool,
    pub width: u32,
    pub height: u32,
    pub scale_factor: f64,
}

/// Susun daftar monitor berindeks dari monitor mentah OS.
pub fn susun_daftar(mentah: &[MentahMonitor]) -> Vec<InfoMonitor> {
    mentah
        .iter()
        .enumerate()
        .map(|(index, m)| InfoMonitor {
            index,
            name: m.name.clone(),
            width: m.width,
            height: m.height,
            x: m.x,
            y: m.y,
            scale_factor: m.scale_factor,
            primary: m.utama,
        })
        .collect()
}

/// Pilih indeks monitor dari permintaan frontend; `None` berarti monitor
/// bawaan. Indeks di luar daftar ditolak dengan alasan, bukan dipotong diam-diam.
pub fn pilih_indeks(jumlah: usize, pilihan: Option<u32>) -> Result<Option<usize>, String> {
    match pilihan {
        None => Ok(None),
        Some(pilih) => {
            let indeks =
                usize::try_from(pilih).map_err(|_| format!("indeks monitor tidak sah: {pilih}"))?;
            if indeks < jumlah {
                Ok(Some(indeks))
            } else {
                Err(format!(
                    "indeks monitor {indeks} di luar daftar ({jumlah} monitor)"
                ))
            }
        }
    }
}

fn jendela_utama(app: &AppHandle) -> Result<tauri::WebviewWindow, String> {
    app.get_webview_window("main")
        .ok_or_else(|| "jendela utama tidak ditemukan".to_string())
}

fn kumpulkan_monitor(window: &tauri::WebviewWindow) -> Result<Vec<MentahMonitor>, String> {
    let daftar = window
        .available_monitors()
        .map_err(|e| format!("daftar monitor gagal dibaca: {e}"))?;
    let utama_pos = window
        .primary_monitor()
        .ok()
        .flatten()
        .map(|m| (m.position().x, m.position().y));
    Ok(daftar
        .iter()
        .map(|m| {
            let pos = m.position();
            let size = m.size();
            MentahMonitor {
                name: m.name().cloned(),
                width: size.width,
                height: size.height,
                x: pos.x,
                y: pos.y,
                scale_factor: m.scale_factor(),
                utama: utama_pos == Some((pos.x, pos.y)),
            }
        })
        .collect())
}

/// Daftar monitor OS untuk pemilihan monitor tes layar.
#[tauri::command]
pub async fn screen_monitors(app: AppHandle) -> Result<Vec<InfoMonitor>, String> {
    let window = jendela_utama(&app)?;
    let mentah = kumpulkan_monitor(&window)?;
    Ok(susun_daftar(&mentah))
}

/// Masuk layar penuh native pada monitor pilihan (atau monitor bawaan bila
/// `monitor` kosong). Pusat monitor dipakai sebagai titik untuk API Tauri.
#[tauri::command]
pub async fn screen_fullscreen(app: AppHandle, monitor: Option<u32>) -> Result<(), String> {
    let window = jendela_utama(&app)?;
    let mentah = kumpulkan_monitor(&window)?;
    match pilih_indeks(mentah.len(), monitor)? {
        Some(indeks) => {
            let m = mentah
                .get(indeks)
                .ok_or_else(|| format!("monitor {indeks} tidak ditemukan"))?;
            let tengah_x = f64::from(m.x) + f64::from(m.width) / 2.0;
            let tengah_y = f64::from(m.y) + f64::from(m.height) / 2.0;
            window
                .set_fullscreen_on_monitor(PhysicalPosition::new(tengah_x, tengah_y))
                .map_err(|e| format!("gagal masuk layar penuh: {e}"))?;
        }
        None => {
            window
                .set_fullscreen(true)
                .map_err(|e| format!("gagal masuk layar penuh: {e}"))?;
        }
    }
    window
        .set_focus()
        .map_err(|e| format!("gagal memfokuskan jendela: {e}"))?;
    Ok(())
}

/// Kembali ke jendela biasa (keluar dari layar penuh).
#[tauri::command]
pub async fn screen_windowed(app: AppHandle) -> Result<(), String> {
    let window = jendela_utama(&app)?;
    window
        .set_fullscreen(false)
        .map_err(|e| format!("gagal keluar layar penuh: {e}"))?;
    Ok(())
}

/// Status layar penuh dan ukuran fisik jendela saat ini.
#[tauri::command]
pub async fn screen_status(app: AppHandle) -> Result<StatusLayar, String> {
    let window = jendela_utama(&app)?;
    let fullscreen = window
        .is_fullscreen()
        .map_err(|e| format!("status layar penuh gagal dibaca: {e}"))?;
    let size = window
        .inner_size()
        .map_err(|e| format!("ukuran jendela gagal dibaca: {e}"))?;
    let scale_factor = window
        .scale_factor()
        .map_err(|e| format!("skala jendela gagal dibaca: {e}"))?;
    Ok(StatusLayar {
        fullscreen,
        width: size.width,
        height: size.height,
        scale_factor,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn contoh() -> Vec<MentahMonitor> {
        vec![
            MentahMonitor {
                name: Some("\\\\.\\DISPLAY1".to_string()),
                width: 1920,
                height: 1080,
                x: 0,
                y: 0,
                scale_factor: 1.0,
                utama: true,
            },
            MentahMonitor {
                name: None,
                width: 2560,
                height: 1440,
                x: 1920,
                y: 0,
                scale_factor: 1.0,
                utama: false,
            },
        ]
    }

    #[test]
    fn susun_daftar_memberi_indeks_berurutan_dan_menjaga_utama() {
        let daftar = susun_daftar(&contoh());
        assert_eq!(daftar.len(), 2);
        let pertama = daftar.first();
        assert_eq!(pertama.map(|m| m.index), Some(0));
        assert_eq!(pertama.map(|m| m.primary), Some(true));
        let kedua = daftar.get(1);
        assert_eq!(kedua.map(|m| m.index), Some(1));
        assert_eq!(kedua.map(|m| m.width), Some(2560));
        assert_eq!(kedua.map(|m| m.primary), Some(false));
    }

    #[test]
    fn susun_daftar_kosong_tetap_kosong() {
        assert!(susun_daftar(&[]).is_empty());
    }

    #[test]
    fn pilih_indeks_menerima_dua_monitor_dan_menolak_di_luar_daftar() {
        assert_eq!(pilih_indeks(2, None), Ok(None));
        assert_eq!(pilih_indeks(2, Some(0)), Ok(Some(0)));
        assert_eq!(pilih_indeks(2, Some(1)), Ok(Some(1)));
        assert!(pilih_indeks(2, Some(2)).is_err());
        assert!(pilih_indeks(2, Some(u32::MAX)).is_err());
        assert!(pilih_indeks(0, Some(0)).is_err());
    }

    #[test]
    fn pesan_galat_indeks_menyebut_indeks_dan_jumlah() {
        let pesan = match pilih_indeks(2, Some(7)) {
            Ok(_) => panic!("indeks 7 harus ditolak untuk dua monitor"),
            Err(e) => e,
        };
        assert!(pesan.contains("7"), "pesan: {pesan}");
        assert!(pesan.contains("2 monitor"), "pesan: {pesan}");
    }

    #[test]
    fn status_layar_membawa_ukuran_fisik_dan_layar_penuh() {
        let status = StatusLayar {
            fullscreen: true,
            width: 1920,
            height: 1080,
            scale_factor: 1.25,
        };
        assert!(status.fullscreen);
        assert_eq!(status.width, 1920);
        assert_eq!(status.height, 1080);
        assert!((status.scale_factor - 1.25).abs() < f64::EPSILON);
    }
}

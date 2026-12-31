//! Penjaga CD-028: perintah audio desktop tidak pernah menulis suara ke disk
//! dan tidak memakai `unsafe`, serta daftar perintah Tauri hanya berisi
//! perintah baca/uji yang dikenal.

const AUDIO: &str = include_str!("../src/audio.rs");
const LIB: &str = include_str!("../src/lib.rs");

#[test]
fn audio_desktop_tanpa_tulis_disk_dan_tanpa_unsafe() {
    let terlarang = [
        "std::fs",
        "fs::",
        "File::",
        "OpenOptions",
        "BufWriter",
        "write_all",
        "File::create",
        ".wav",
        "hound",
        "unsafe ",
        "unsafe{",
    ];
    for token in terlarang {
        assert!(
            !AUDIO.contains(token),
            "audio.rs memuat {token:?}; suara tidak boleh ditulis ke disk dan tidak boleh ada unsafe"
        );
    }
    assert!(AUDIO.contains("jalankan_uji"));
    assert!(AUDIO.contains("DURASI_MAKS_MS"));
}

#[test]
fn perintah_terdaftar_terbatas_dan_izin_webview_tertutup() {
    assert!(LIB.contains("fn snapshot()"));
    assert!(LIB.contains("audio::audio_ketersediaan"));
    assert!(LIB.contains("audio::audio_jalankan"));
    assert!(LIB.contains("PermissionKind::Camera => PermissionResponse::Allow"));
    assert!(LIB.contains("_ => PermissionResponse::Deny"));
}

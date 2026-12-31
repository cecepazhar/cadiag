//! Penjaga: luas sumber `cadiag-tests` tidak memuat penulisan MSR/register
//! atau API tulis.
//!
//! Uji ini membaca sumber crate sendiri. `unsafe` hanya boleh ada di
//! pembungkus kecil `frekuensi_windows.rs` yang punya komentar SAFETY.

const SUMBER: [(&str, &str); 6] = [
    ("src/lib.rs", include_str!("../src/lib.rs")),
    ("src/stres.rs", include_str!("../src/stres.rs")),
    ("src/sumber.rs", include_str!("../src/sumber.rs")),
    (
        "src/frekuensi_windows.rs",
        include_str!("../src/frekuensi_windows.rs"),
    ),
    (
        "src/frekuensi_linux.rs",
        include_str!("../src/frekuensi_linux.rs"),
    ),
    ("Cargo.toml", include_str!("../Cargo.toml")),
];

/// API tulis yang tidak boleh ada di crate tes.
const TERLARANG: [&str; 14] = [
    "wrmsr",
    "write_msr",
    "WriteMsr",
    "ioctl_write",
    "MSR_WRITE",
    "outb",
    "outw",
    "outl",
    "WriteFile",
    "DeviceIoControl",
    "std::fs::write",
    "File::create",
    "OpenOptions",
    "write_all",
];

#[test]
fn tidak_ada_penulisan_msr_register_atau_berkas() {
    let mut semua = String::new();
    for (nama, isi) in SUMBER {
        for larangan in TERLARANG {
            assert!(
                !isi.contains(larangan),
                "{nama} memuat {larangan:?} yang dilarang"
            );
        }
        semua.push_str(isi);
    }
    assert!(
        !semua.contains("unsafe fn") && !semua.contains("asm!"),
        "tidak boleh ada fungsi unsafe atau assembly baru"
    );
}

#[test]
fn unsafe_hanya_di_pembungkus_frekuensi_windows() {
    let frekuensi = include_str!("../src/frekuensi_windows.rs");
    let lain = [
        include_str!("../src/lib.rs"),
        include_str!("../src/stres.rs"),
        include_str!("../src/sumber.rs"),
        include_str!("../src/frekuensi_linux.rs"),
    ];
    for isi in lain {
        for pola in ["unsafe {", "unsafe fn", "unsafe extern"] {
            assert!(
                !isi.contains(pola),
                "unsafe hanya boleh di frekuensi_windows.rs (ditemukan {pola:?})"
            );
        }
    }
    assert!(frekuensi.contains("SAFETY:"));
    assert!(frekuensi.contains("CallNtPowerInformation"));
}

#[test]
fn jumlah_thread_terbatas_dan_batas_suhu_tidak_bisa_diubah() {
    let stres = include_str!("../src/stres.rs");
    assert!(stres.contains("pub const BATAS_SUHU_C: f64 = 95.0"));
    assert!(stres.contains("pub const SELISIH_BATAS_CPU_C: f64 = 5.0"));
    assert!(stres.contains("pub const BATAS_WAKTU_TANPA_SUHU: Duration = Duration::from_secs(60)"));
    assert!(stres.contains("THREAD_MAKS: usize = 256"));
    assert!(
        !stres.contains("pub batas_suhu"),
        "batas suhu tidak boleh bisa diatur pemanggil"
    );
}

// ---------------------------------------------------------------------------
// Penjaga keamanan uji RAM: hanya memori proses sendiri.
//
// Memindai sumber crate untuk API yang bisa membaca/menulis memori proses
// lain atau menyuntikkan kode; tidak satu pun boleh dipakai. `unsafe` hanya
// boleh ada di pembungkus kecil `GlobalMemoryStatusEx` pada `memori.rs` dan
// pembungkus frekuensi Windows di `frekuensi_windows.rs`.

use std::path::{Path, PathBuf};

type Galat = Box<dyn std::error::Error>;

const TERLARANG_MEMORI: [&str; 9] = [
    "WriteProcessMemory",
    "ReadProcessMemory",
    "OpenProcess",
    "VirtualAllocEx",
    "VirtualProtectEx",
    "VirtualFreeEx",
    "CreateRemoteThread",
    "NtWriteVirtualMemory",
    "SetThreadContext",
];

fn kumpulkan_sumber(akar: &Path, keluar: &mut Vec<PathBuf>) -> Result<(), Galat> {
    for entri in std::fs::read_dir(akar)? {
        let entri = entri?;
        let jalur = entri.path();
        if jalur.is_dir() {
            kumpulkan_sumber(&jalur, keluar)?;
        } else if jalur.extension().and_then(|e| e.to_str()) == Some("rs") {
            keluar.push(jalur);
        }
    }
    Ok(())
}

fn sumber_crate() -> Result<Vec<PathBuf>, Galat> {
    let akar = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut berkas = Vec::new();
    kumpulkan_sumber(&akar, &mut berkas)?;
    berkas.sort();
    Ok(berkas)
}

#[test]
fn tidak_ada_api_memori_proses_lain() -> Result<(), Galat> {
    let berkas = sumber_crate()?;
    assert!(!berkas.is_empty());
    for jalur in berkas {
        let isi = std::fs::read_to_string(&jalur)?;
        for terlarang in TERLARANG_MEMORI {
            assert!(
                !isi.contains(terlarang),
                "{} memuat API terlarang {terlarang}",
                jalur.display()
            );
        }
    }
    Ok(())
}

#[test]
fn unsafe_hanya_di_memori_platform() -> Result<(), Galat> {
    for jalur in sumber_crate()? {
        let isi = std::fs::read_to_string(&jalur)?;
        let nama = jalur.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if nama == "memori.rs" || nama == "lib.rs" || nama == "frekuensi_windows.rs" {
            continue;
        }
        assert!(
            !isi.contains("unsafe "),
            "{} memuat unsafe di luar pembungkus status memori",
            jalur.display()
        );
    }
    let memori =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/memori.rs"))?;
    let jumlah_unsafe = memori.matches("unsafe ").count();
    assert!(
        jumlah_unsafe <= 4,
        "unsafe di memori.rs terlalu banyak: {jumlah_unsafe}"
    );
    assert!(
        memori.contains("SAFETY:"),
        "blok unsafe tanpa komentar SAFETY"
    );
    Ok(())
}

#[test]
fn tulis_berkas_hanya_di_modul_kecepatan_berkas() -> Result<(), Galat> {
    const TOKEN_TULIS: [&str; 5] = [
        "std::fs::write",
        "File::create",
        "OpenOptions",
        "write_all",
        "std::fs::File",
    ];
    let akar = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let berkas_izin = akar.join("kecepatan").join("berkas.rs");
    let mut baca_izin = false;
    for jalur in sumber_crate()? {
        if jalur == berkas_izin {
            baca_izin = true;
            continue;
        }
        let isi = std::fs::read_to_string(&jalur)?;
        for token in TOKEN_TULIS {
            assert!(
                !isi.contains(token),
                "{} memuat API tulis berkas {token:?} di luar modul berkas sementara",
                jalur.display()
            );
        }
    }
    assert!(baca_izin, "src/kecepatan/berkas.rs harus ada");

    let berkas = std::fs::read_to_string(&berkas_izin)?;
    let produksi = berkas.split("#[cfg(test)]").next().unwrap_or("");
    for wajib in [
        "impl Drop",
        "remove_file",
        "create_new",
        "std::env::temp_dir",
        "cadiag-speed-",
    ] {
        assert!(
            produksi.contains(wajib),
            "src/kecepatan/berkas.rs wajib memuat {wajib:?} di kode produksi"
        );
    }
    for larangan in [
        "wrmsr",
        "WriteFile",
        "DeviceIoControl",
        "remove_dir_all",
        "remove_dir",
        "set_permissions",
        "set_len",
    ] {
        assert!(
            !produksi.contains(larangan),
            "src/kecepatan/berkas.rs memuat {larangan:?} di kode produksi yang dilarang"
        );
    }
    // Pembersih folder uji hanya boleh ada di bagian uji.
    let uji = berkas
        .split_once("#[cfg(test)]")
        .map(|(_, sesudah)| sesudah)
        .unwrap_or("");
    assert!(
        uji.contains("remove_dir_all"),
        "bagian uji berkas.rs harus membersihkan folder sementara uji"
    );

    let modul = std::fs::read_to_string(akar.join("kecepatan").join("mod.rs"))?;
    assert!(
        !modul.contains("std::fs"),
        "pengukuran kecepatan hanya boleh menyentuh berkas lewat src/kecepatan/berkas.rs"
    );
    Ok(())
}

#[test]
fn dependensi_pihak_ketiga_punya_baris_lisensi() -> Result<(), Galat> {
    let manifest =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"))?;
    let lisensi = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../LICENSES-THIRD-PARTY.md"),
    )?;
    let bagian_dep = manifest.split("[dependencies]").nth(1).unwrap_or("");
    for baris in bagian_dep.lines() {
        let baris = baris.trim();
        if baris.starts_with('[') {
            break;
        }
        if baris.is_empty() || baris.starts_with('#') || baris.contains("path =") {
            continue;
        }
        let nama = baris.split([' ', '=']).next().unwrap_or("").trim();
        assert!(
            !nama.is_empty() && lisensi.contains(&format!("| {nama} |")),
            "dependensi {nama} belum punya baris di LICENSES-THIRD-PARTY.md"
        );
    }
    Ok(())
}

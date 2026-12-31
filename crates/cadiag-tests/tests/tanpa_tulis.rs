//! Penjaga keamanan uji RAM: hanya memori proses sendiri.
//!
//! Memindai sumber crate untuk API yang bisa membaca/menulis memori proses
//! lain atau menyuntikkan kode; tidak satu pun boleh dipakai. `unsafe` hanya
//! boleh ada di pembungkus kecil `GlobalMemoryStatusEx` pada `memori.rs`.

use std::path::{Path, PathBuf};

type Galat = Box<dyn std::error::Error>;

const TERLARANG: [&str; 9] = [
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

fn sumber_crate() -> Result<Vec<PathBuf>, Galat> {
    let akar = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut berkas = Vec::new();
    for entri in std::fs::read_dir(akar)? {
        let entri = entri?;
        let jalur = entri.path();
        if jalur.extension().and_then(|e| e.to_str()) == Some("rs") {
            berkas.push(jalur);
        }
    }
    berkas.sort();
    Ok(berkas)
}

#[test]
fn tidak_ada_api_memori_proses_lain() -> Result<(), Galat> {
    let berkas = sumber_crate()?;
    assert!(!berkas.is_empty());
    for jalur in berkas {
        let isi = std::fs::read_to_string(&jalur)?;
        for terlarang in TERLARANG {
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
        if nama == "memori.rs" || nama == "lib.rs" {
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
fn dependensi_crate_hanya_std() -> Result<(), Galat> {
    let manifest =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"))?;
    let bagian_dep = manifest.split("[dependencies]").nth(1).unwrap_or("");
    for baris in bagian_dep.lines() {
        let baris = baris.trim();
        if baris.starts_with('[') {
            break;
        }
        assert!(
            baris.is_empty() || baris.starts_with('#'),
            "dependensi baru tidak diizinkan tanpa catatan lisensi: {baris}"
        );
    }
    Ok(())
}

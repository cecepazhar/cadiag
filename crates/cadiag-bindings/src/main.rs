//! Alat pengembang: menulis ikatan tipe TypeScript dari tipe Rust CADiag.
//!
//! Pemakaian:
//!
//! ```sh
//! cargo run -p cadiag-bindings -- packages/ui/src/lib/bindings
//! cargo run -p cadiag-bindings -- --check packages/ui/src/lib/bindings
//! ```
//!
//! Tipe sumber ada di `cadiag-model` (snapshot dan bagian) dan `cadiag-rules`
//! (penilaian kesehatan). Berkas hasil: `cadiag-model.ts` dan `cadiag-rules.ts`.
//! `--check` gagal bila berkas yang ada di folder tujuan berbeda dari hasil
//! turunan saat ini.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use cadiag_model::Snapshot;
use cadiag_rules::Penilaian;
use ts_rs::{Config, TS};

/// Nama berkas hasil turunan.
const BERKAS: [&str; 2] = ["cadiag-model.ts", "cadiag-rules.ts"];

fn buat(dir: &Path) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(dir)?;
    let cfg = Config::new()
        .with_large_int("number")
        .with_out_dir(dir.to_path_buf());
    <Snapshot as TS>::export_all(&cfg)?;
    <Penilaian as TS>::export_all(&cfg)?;
    Ok(())
}

fn periksa(dir: &Path) -> Result<bool, Box<dyn Error>> {
    let sementara = std::env::temp_dir().join(format!("cadiag-bindings-{}", std::process::id()));
    if sementara.exists() {
        fs::remove_dir_all(&sementara)?;
    }
    buat(&sementara)?;
    let mut sama = true;
    for nama in BERKAS {
        let baru = fs::read_to_string(sementara.join(nama))?;
        let lama = fs::read_to_string(dir.join(nama)).unwrap_or_default();
        if baru != lama {
            println!("berbeda: {nama}");
            sama = false;
        }
    }
    fs::remove_dir_all(&sementara)?;
    Ok(sama)
}

fn jalankan() -> Result<ExitCode, Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (periksa_saja, dir) = match args.as_slice() {
        [satu] if satu == "--check" => {
            return Err("pemakaian: cadiag-bindings [--check] <folder-tujuan>".into());
        }
        [satu] => (false, PathBuf::from(satu)),
        [flag, satu] if flag == "--check" => (true, PathBuf::from(satu)),
        _ => return Err("pemakaian: cadiag-bindings [--check] <folder-tujuan>".into()),
    };
    if periksa_saja {
        if periksa(&dir)? {
            println!("ikatan tipe: sama dengan model Rust");
            return Ok(ExitCode::SUCCESS);
        }
        println!("ikatan tipe: berbeda dari model Rust; jalankan ulang tanpa --check");
        return Ok(ExitCode::FAILURE);
    }
    buat(&dir)?;
    println!("ikatan tipe: ditulis ke {}", dir.display());
    Ok(ExitCode::SUCCESS)
}

fn main() -> ExitCode {
    match jalankan() {
        Ok(kode) => kode,
        Err(e) => {
            eprintln!("cadiag-bindings: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menulis_dua_berkas_dan_memeriksa_ulang() -> Result<(), Box<dyn Error>> {
        let dir = std::env::temp_dir().join(format!("cadiag-bindings-uji-{}", std::process::id()));
        if dir.exists() {
            fs::remove_dir_all(&dir)?;
        }
        buat(&dir)?;
        for nama in BERKAS {
            let isi = fs::read_to_string(dir.join(nama))?;
            assert!(
                isi.contains("export type "),
                "{nama} harus berisi deklarasi"
            );
        }
        let model = fs::read_to_string(dir.join("cadiag-model.ts"))?;
        assert!(model.contains("export type Snapshot ="));
        assert!(model.contains("export type Value<T> ="));
        assert!(model.contains("export type Section<T> ="));
        assert!(
            model.contains("export type Quality = \"terukur\" | \"dilaporkan\" | \"perkiraan\";")
        );
        let aturan = fs::read_to_string(dir.join("cadiag-rules.ts"))?;
        assert!(aturan.contains("export type Penilaian ="));
        assert!(aturan.contains("export type Nilai = \"A\" | \"B\" | \"C\" | \"D\" | \"?\";"));
        assert!(periksa(&dir)?);
        fs::remove_dir_all(&dir)?;
        Ok(())
    }
}

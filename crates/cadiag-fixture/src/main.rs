//! Binary pengembang `cadiag-fixture`.
//!
//! ```text
//! cadiag-fixture capture <folder>                      ambil data mentah PC ini
//! cadiag-fixture scrub <folder-mentah> <folder-berkas>  samarkan jadi fixture
//! cadiag-fixture check <folder-berkas>                 periksa hasil penyamaran
//! ```

use std::fs;
use std::path::Path;
use std::process::ExitCode;

#[cfg(windows)]
use cadiag_fixture::NAMA_CATATAN;
use cadiag_fixture::NAMA_PENGENAL;
use cadiag_fixture::anon::PengenalSet;
use cadiag_fixture::bundle;
use cadiag_fixture::galat::FixtureError;

fn main() -> ExitCode {
    match jalan() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("GAGAL: {e}");
            ExitCode::from(1)
        }
    }
}

fn jalan() -> Result<(), FixtureError> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let perintah = args.first().map(String::as_str).unwrap_or("");
    match perintah {
        "capture" => {
            let dir = args
                .get(1)
                .ok_or_else(|| FixtureError::Args("capture <folder>".to_string()))?;
            tangkap(Path::new(dir))
        }
        "scrub" => {
            let masuk = args
                .get(1)
                .ok_or_else(|| FixtureError::Args("scrub <folder-mentah> <folder-berkas>".to_string()))?;
            let keluar = args
                .get(2)
                .ok_or_else(|| FixtureError::Args("scrub <folder-mentah> <folder-berkas>".to_string()))?;
            samar(Path::new(masuk), Path::new(keluar))
        }
        "check" => {
            let dir = args
                .get(1)
                .ok_or_else(|| FixtureError::Args("check <folder-berkas>".to_string()))?;
            periksa(Path::new(dir))
        }
        _ => Err(FixtureError::Args(
            "perintah: capture <folder> | scrub <folder-mentah> <folder-berkas> | check <folder-berkas>"
                .to_string(),
        )),
    }
}

#[cfg(windows)]
fn tangkap(dir: &Path) -> Result<(), FixtureError> {
    let hasil = cadiag_fixture::capture::tangkap()?;
    bundle::tulis_kumpulan(dir, &hasil.berkas)?;
    let peta = |e: std::io::Error| FixtureError::Berkas(e.to_string());
    fs::write(dir.join(NAMA_PENGENAL), hasil.pengenal.ke_teks()).map_err(peta)?;
    fs::write(
        dir.join(NAMA_CATATAN),
        format!("{}\n", hasil.catatan.join("\n")),
    )
    .map_err(peta)?;
    for b in &hasil.berkas {
        println!("{:<22} {:>6} bita", b.nama, b.isi.len());
    }
    for c in &hasil.catatan {
        println!("catatan: {c}");
    }
    println!(
        "pengenal sistem: {} (serial {}, uuid {}, mac {}, ip {}, nama-pc {})",
        hasil.pengenal.jumlah(),
        hasil.pengenal.hitung(cadiag_fixture::anon::Jenis::Serial),
        hasil.pengenal.hitung(cadiag_fixture::anon::Jenis::Uuid),
        hasil.pengenal.hitung(cadiag_fixture::anon::Jenis::Mac),
        hasil.pengenal.hitung(cadiag_fixture::anon::Jenis::Ip),
        hasil.pengenal.hitung(cadiag_fixture::anon::Jenis::NamaPc),
    );
    Ok(())
}

#[cfg(not(windows))]
fn tangkap(_dir: &Path) -> Result<(), FixtureError> {
    Err(FixtureError::TidakDidukung(
        "capture hanya berjalan di Windows".to_string(),
    ))
}

fn samar(masuk: &Path, keluar: &Path) -> Result<(), FixtureError> {
    let peta = |e: std::io::Error| FixtureError::Berkas(e.to_string());
    let mut ids = match fs::read_to_string(masuk.join(NAMA_PENGENAL)) {
        Ok(teks) => PengenalSet::dari_teks(&teks),
        Err(_) => PengenalSet::new(),
    };
    let mut berkas = bundle::baca_kumpulan(masuk)?;
    let sebelum: Vec<usize> = berkas.iter().map(|b| b.isi.len()).collect();
    let hasil = bundle::samarkan_kumpulan(&mut berkas, &mut ids)?;
    for (l, awal) in hasil.berkas.iter().zip(sebelum.iter()) {
        if l.sesudah != *awal {
            return Err(FixtureError::Berkas(format!(
                "{} berubah panjang: {} jadi {}",
                l.nama, awal, l.sesudah
            )));
        }
    }
    bundle::tulis_kumpulan(keluar, &berkas)?;
    fs::write(masuk.join(NAMA_PENGENAL), ids.ke_teks()).map_err(peta)?;
    for l in &hasil.berkas {
        println!(
            "{:<22} {:>6} -> {:>6} bita  {}",
            l.nama, l.sebelum, l.sesudah, l.ket
        );
    }
    println!(
        "pengenal: {} (serial {}, uuid {}, mac {}, ip {}, nama-pc {})",
        hasil.pengenal,
        ids.hitung(cadiag_fixture::anon::Jenis::Serial),
        ids.hitung(cadiag_fixture::anon::Jenis::Uuid),
        ids.hitung(cadiag_fixture::anon::Jenis::Mac),
        ids.hitung(cadiag_fixture::anon::Jenis::Ip),
        ids.hitung(cadiag_fixture::anon::Jenis::NamaPc),
    );
    println!("penggantian berbasis nilai: {}", hasil.kejadian);
    println!("residu di keluaran: {}", hasil.residu);
    Ok(())
}

fn periksa(dir: &Path) -> Result<(), FixtureError> {
    let berkas = bundle::baca_kumpulan(dir)?;
    let hasil = bundle::periksa_kumpulan(&berkas)?;
    println!(
        "OK: {} berkas, {} serial bertanda sintetis, {} blok EDID berchecksum sah",
        hasil.berkas, hasil.serial, hasil.blok_edid
    );
    Ok(())
}

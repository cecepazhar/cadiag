//! Alat bukti uji RAM (bukan bagian produk): menjalankan uji RAM nyata pada
//! mesin ini dengan batas aman, melaporkan GB yang diuji, lalu membuktikan
//! kesalahan buatan terdeteksi pada penyangga milik proses ini.
//!
//! ```sh
//! cargo run -p cadiag-tests --example ram -- 256
//! ```
//!
//! Argumen pertama adalah permintaan ukuran dalam MiB (bawaan 64). Ukuran
//! sebenarnya tetap dibatasi `min(permintaan, min(70% RAM kosong, sisa 1 GiB))`.

use std::error::Error;

use cadiag_tests::{
    Bahasa, GIB, batas_uji_ram, isi_pola, periksa_pola, pola_baku, status_memori,
    suntik_kesalahan_bita, uji_ram,
};

fn main() -> Result<(), Box<dyn Error>> {
    let mib = arg_mib()?;
    let diminta = mib.saturating_mul(1024 * 1024);

    match status_memori() {
        Ok(status) => {
            let batas = batas_uji_ram(status.tersedia_bytes);
            println!(
                "RAM: total {:.2} GiB, kosong {:.2} GiB, batas aman {:.2} GiB ({} bita)",
                status.total_bytes as f64 / GIB as f64,
                status.tersedia_bytes as f64 / GIB as f64,
                batas.batas_bytes as f64 / GIB as f64,
                batas.batas_bytes
            );
        }
        Err(galat) => println!(
            "status memori tidak tersedia: {}",
            galat.pilih(Bahasa::Indonesia)
        ),
    }
    println!("Diminta: {} MB ({} bita)", mib, diminta);

    let laporan = uji_ram(diminta)?;
    println!("{}", laporan.teks_ringkas(Bahasa::Indonesia));
    println!("{}", laporan.teks_ringkas(Bahasa::Inggris));
    for hasil in &laporan.hasil {
        println!(
            "  pola {:<8} {} bita, {} kesalahan",
            hasil.pola.label(Bahasa::Indonesia),
            hasil.bytes_diuji,
            hasil.jumlah_kesalahan
        );
    }

    println!("\nKesalahan buatan / injected error:");
    let ukuran = 1024 * 1024 + 3;
    let mut penyangga = vec![0u8; ukuran];
    let offset_suntik: u64 = 1024 * 512 + 1;
    for pola in pola_baku() {
        isi_pola(&mut penyangga, pola);
        let bersih = periksa_pola(&penyangga, pola);
        if !suntik_kesalahan_bita(&mut penyangga, offset_suntik) {
            return Err("suntik kesalahan gagal".into());
        }
        let kotor = periksa_pola(&penyangga, pola);
        let offset_pertama = kotor
            .kesalahan
            .first()
            .map(|k| k.offset)
            .unwrap_or(u64::MAX);
        println!(
            "  pola {:<8} bersih_lulus={} sesudah_suntik_terdeteksi={} jumlah={} offset_pertama={}",
            pola.label(Bahasa::Indonesia),
            bersih.lulus(),
            !kotor.lulus(),
            kotor.jumlah_kesalahan,
            offset_pertama
        );
    }

    Ok(())
}

fn arg_mib() -> Result<u64, Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    match args.next() {
        None => Ok(64),
        Some(teks) => {
            let nilai = teks.parse::<u64>()?;
            if nilai == 0 {
                return Err("ukuran MiB harus lebih dari 0".into());
            }
            Ok(nilai)
        }
    }
}

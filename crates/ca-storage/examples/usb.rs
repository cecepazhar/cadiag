//! Alat bukti: mencetak pembacaan pengendali di balik jembatan USB PC ini apa
//! adanya (INQUIRY, jembatan, metode, IDENTIFY, SMART, ambang).
//!
//! Bukan bagian produk; dipakai untuk membandingkan hasil dengan alat OS dan
//! menyimpan keluaran sebagai bukti. Nilai pada keluaran adalah nilai asli
//! perangkat, jadi samarkan serial dulu sebelum disimpan ke repo.

use ca_storage::usb::Metode;
use ca_storage::{Bacaan, PengendaliUsb, semua_usb};

fn cetak_metode(p: &PengendaliUsb) {
    match p.metode {
        Some(Metode::Sat) => println!("    metode        : SAT (ATA PASS-THROUGH(16) lewat SCSI)"),
        Some(Metode::Chip(c)) => println!("    metode        : chip {c:?}"),
        None => println!("    metode        : tidak ada yang berhasil"),
    }
}

fn cetak(p: &PengendaliUsb) {
    println!("Pengendali {}", p.perangkat);
    match &p.inquiry {
        Bacaan::Ada(i) => println!(
            "    inquiry       : {} {} {}",
            i.vendor.as_deref().unwrap_or("-"),
            i.produk.as_deref().unwrap_or("-"),
            i.revisi.as_deref().unwrap_or("-")
        ),
        Bacaan::Tiada(a) => println!("    inquiry       : tidak tersedia: {a}"),
    }
    match &p.jembatan {
        Bacaan::Ada(j) => println!(
            "    jembatan      : {} (VID 0x{:04X}:PID 0x{:04X})",
            j.nama, j.id.vid, j.id.pid
        ),
        Bacaan::Tiada(a) => println!("    jembatan      : tidak tersedia: {a}"),
    }
    cetak_metode(p);
    match &p.identitas {
        Bacaan::Ada(i) => println!(
            "    identitas     : model={} serial={} kapasitas={} bita",
            i.model.as_deref().unwrap_or("-"),
            i.serial.as_deref().unwrap_or("-"),
            i.kapasitas_bita()
        ),
        Bacaan::Tiada(a) => println!("    identitas     : tidak tersedia: {a}"),
    }
    match &p.kesehatan {
        Bacaan::Ada(k) => println!(
            "    kesehatan     : {} atribut, suhu {:?} C, checksum {}",
            k.atribut.len(),
            k.suhu_c(),
            if k.checksum_sah { "sah" } else { "tidak sah" }
        ),
        Bacaan::Tiada(a) => println!("    kesehatan     : tidak tersedia: {a}"),
    }
    match &p.ambang {
        Bacaan::Ada(a) => println!("    ambang        : {} atribut", a.daftar.len()),
        Bacaan::Tiada(a) => println!("    ambang        : tidak tersedia: {a}"),
    }
    println!("    sehat         : {}", p.sehat());
}

fn main() {
    match semua_usb() {
        Ok(daftar) => {
            println!("Jembatan USB: {} pengendali", daftar.len());
            if daftar.is_empty() {
                println!("(tidak ada perangkat penyimpanan USB di PC ini)");
            }
            for p in &daftar {
                cetak(p);
            }
        }
        Err(g) => {
            eprintln!("gagal: {g}");
            std::process::exit(1);
        }
    }
}

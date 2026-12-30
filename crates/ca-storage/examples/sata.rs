//! Alat bukti: mencetak pembacaan SATA/ATA PC ini apa adanya.
//!
//! Bukan bagian produk; dipakai untuk membandingkan hasil dengan alat OS dan
//! menyimpan keluaran sebagai bukti. Serial pada keluaran adalah nilai asli
//! perangkat, jadi samarkan dulu sebelum disimpan ke repo.

use ca_storage::atribut::{self, Bahasa};
use ca_storage::{Bacaan, PengendaliAta, semua_ata};

fn cetak_identitas(p: &PengendaliAta) {
    match &p.identitas {
        Bacaan::Ada(i) => {
            println!("    model         : {}", i.model.as_deref().unwrap_or("-"));
            println!("    serial        : {}", i.serial.as_deref().unwrap_or("-"));
            println!(
                "    firmware      : {}",
                i.firmware.as_deref().unwrap_or("-")
            );
            println!(
                "    media         : {}",
                match i.media {
                    ca_storage::ata::Media::Padat => "padat (SSD)".to_string(),
                    ca_storage::ata::Media::Putar(rpm) => format!("putar {rpm} rpm"),
                    ca_storage::ata::Media::TidakDiketahui => {
                        "tidak diketahui (kata 217 tidak dilaporkan)".to_string()
                    }
                }
            );
            println!(
                "    kapasitas     : {} sektor x {} bita = {} bita",
                i.jumlah_sektor,
                i.ukuran_sektor,
                i.kapasitas_bita()
            );
            println!("    versi ATA     : 0x{:04X}", i.versi_utama);
            println!("    transport     : 0x{:04X}", i.transport);
            println!(
                "    SMART         : didukung={} aktif={}",
                i.smart_didukung, i.smart_aktif
            );
            println!("    LBA 48 bit    : {}", i.lba48);
            match i.bentuk {
                Some(b) => println!("    bentuk        : kode {b}"),
                None => println!("    bentuk        : tidak dilaporkan"),
            }
        }
        Bacaan::Tiada(alasan) => println!("    tidak tersedia: {alasan}"),
    }
}

fn cetak_kesehatan(p: &PengendaliAta) {
    match &p.kesehatan {
        Bacaan::Ada(k) => {
            println!(
                "    checksum      : {}",
                if k.checksum_sah { "sah" } else { "tidak sah" }
            );
            println!("    atribut terisi: {}", k.atribut.len());
            match k.suhu_c() {
                Some(s) => println!("    suhu          : {s} C (atribut 0xC2)"),
                None => println!("    suhu          : tidak tersedia (atribut 0xC2)"),
            }
            let ambang = p.ambang.nilai();
            for a in &k.atribut {
                let batas = ambang.and_then(|t| t.batas(a.id));
                println!("    {}", atribut::baris(a, batas, Bahasa::Indonesia));
            }
            if let Some(t) = ambang {
                let gagal = t.gagal(k);
                if gagal.is_empty() {
                    println!("    atribut gagal : tidak ada");
                } else {
                    let daftar: Vec<String> = gagal.iter().map(|id| format!("{id:02X}")).collect();
                    println!("    atribut gagal : {}", daftar.join(", "));
                }
            }
        }
        Bacaan::Tiada(alasan) => println!("    tidak tersedia: {alasan}"),
    }
}

fn cetak_ambang(p: &PengendaliAta) {
    match &p.ambang {
        Bacaan::Ada(a) => {
            println!(
                "    ambang        : {} atribut, checksum {}",
                a.daftar.len(),
                if a.checksum_sah { "sah" } else { "tidak sah" }
            );
            let daftar: Vec<String> = a
                .daftar
                .iter()
                .map(|b| format!("{:02X}={}", b.id, b.ambang))
                .collect();
            println!("    {}", daftar.join(" "));
        }
        Bacaan::Tiada(alasan) => println!("    tidak tersedia: {alasan}"),
    }
}

fn main() {
    match semua_ata() {
        Ok(daftar) => {
            println!("SATA/ATA: {} pengendali", daftar.len());
            if daftar.is_empty() {
                println!("(tidak ada disk ATA/SATA di PC ini)");
            }
            for p in &daftar {
                println!("Pengendali {}", p.perangkat);
                println!("  Identitas (IDENTIFY DEVICE):");
                cetak_identitas(p);
                println!("  Kesehatan (SMART READ DATA):");
                cetak_kesehatan(p);
                println!("  Ambang (SMART READ THRESHOLDS):");
                cetak_ambang(p);
            }
        }
        Err(g) => {
            eprintln!("gagal: {g}");
            std::process::exit(1);
        }
    }
}

//! Alat bukti: mencetak pembacaan NVMe PC ini apa adanya.
//!
//! Bukan bagian produk; dipakai untuk membandingkan hasil dengan alat OS dan
//! menyimpan keluaran sebagai bukti. Serial pada keluaran adalah nilai asli
//! perangkat, jadi samarkan dulu sebelum disimpan ke repo.

use ca_storage::{Bacaan, PengendaliNvme, semua_nvme};

fn lokasi(p: &PengendaliNvme) -> String {
    if cfg!(windows) {
        format!("PhysicalDrive{}", p.nomor)
    } else {
        format!("/dev/nvme{}", p.nomor)
    }
}

fn cetak_identitas(p: &PengendaliNvme) {
    match &p.identitas {
        Bacaan::Ada(i) => {
            println!("    vendor_id     : {:04X}", i.vendor_id);
            println!("    sub_vendor_id : {:04X}", i.sub_vendor_id);
            println!("    model         : {}", i.model.as_deref().unwrap_or("-"));
            println!("    serial        : {}", i.serial.as_deref().unwrap_or("-"));
            println!(
                "    firmware      : {}",
                i.firmware.as_deref().unwrap_or("-")
            );
            println!(
                "    versi NVMe    : {}.{}.{}",
                i.versi.0, i.versi.1, i.versi.2
            );
            match (i.suhu_peringatan_k, i.suhu_peringatan_c()) {
                (Some(k), Some(c)) => println!("    WCTEMP        : {c} C ({k} K)"),
                _ => println!("    WCTEMP        : tidak tersedia (tidak dilaporkan)"),
            }
            match (i.suhu_kritis_k, i.suhu_kritis_c()) {
                (Some(k), Some(c)) => println!("    CCTEMP        : {c} C ({k} K)"),
                _ => println!("    CCTEMP        : tidak tersedia (tidak dilaporkan)"),
            }
        }
        Bacaan::Tiada(alasan) => println!("    tidak tersedia: {alasan}"),
    }
}

fn cetak_kesehatan(p: &PengendaliNvme) {
    match &p.kesehatan {
        Bacaan::Ada(k) => {
            println!("    peringatan kritis    : 0x{:02X}", k.peringatan_kritis);
            match (k.suhu_k, k.suhu_c()) {
                (Some(t), Some(c)) => println!("    suhu komposit        : {c} C ({t} K)"),
                _ => println!("    suhu komposit        : tidak tersedia (tidak dilaporkan)"),
            }
            println!(
                "    cadangan tersedia    : {}% (ambang {}%)",
                k.cadangan_tersedia, k.ambang_cadangan
            );
            println!("    persentase terpakai  : {}%", k.persentase_terpakai);
            println!(
                "    data units read      : {} unit = {} bita",
                k.unit_baca,
                k.bita_terbaca()
            );
            println!(
                "    data units written   : {} unit = {} bita",
                k.unit_tulis,
                k.bita_tertulis()
            );
            println!("    host read commands   : {}", k.perintah_baca);
            println!("    host write commands  : {}", k.perintah_tulis);
            println!("    controller busy time : {} menit", k.menit_sibuk);
            println!("    power cycles         : {}", k.siklus_daya);
            println!("    power on hours       : {}", k.jam_nyala);
            println!("    unsafe shutdowns     : {}", k.mati_tak_aman);
            println!("    media errors         : {}", k.galat_media);
            println!("    error log entries    : {}", k.entri_galat);
            println!(
                "    warning temp time    : {} menit",
                k.menit_suhu_peringatan
            );
            println!("    critical temp time   : {} menit", k.menit_suhu_kritis);
            if k.sensor_k.is_empty() {
                println!("    sensor suhu          : tidak ada sensor tambahan");
            } else {
                let daftar: Vec<String> = k
                    .sensor_k
                    .iter()
                    .map(|t| format!("{} C", i32::from(*t) - 273))
                    .collect();
                println!("    sensor suhu          : {}", daftar.join(", "));
            }
        }
        Bacaan::Tiada(alasan) => println!("    tidak tersedia: {alasan}"),
    }
}

fn main() {
    match semua_nvme() {
        Ok(daftar) => {
            println!("NVMe: {} pengendali", daftar.len());
            for p in &daftar {
                println!("Pengendali {} ({})", p.nomor, lokasi(p));
                println!("  Identify Controller:");
                cetak_identitas(p);
                println!("  SMART/Health log (LID 0x02):");
                cetak_kesehatan(p);
            }
        }
        Err(g) => {
            eprintln!("gagal: {g}");
            std::process::exit(1);
        }
    }
}

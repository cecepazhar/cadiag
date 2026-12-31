//! Bagian penyimpanan: daftar disk dan ringkasan SMART.
//!
//! Pembacaan memakai crate `ca-storage` (CD-011, CD-012, CD-013): NVMe,
//! SATA/ATA, dan perangkat di balik jembatan USB. Semua jalur hanya membaca;
//! `ca-storage` membuka perangkat tanpa perintah tulis. Nilai yang tidak
//! terbaca menjadi `tidak tersedia` dengan alasan, bukan nol.

use cadiag_model::{Disk, Reason, Source, Storage, Value};

/// Sumber nilai identitas NVMe.
const SUMBER_NVME_ID: &str = "NVMe Identify Controller";
/// Sumber nilai kesehatan NVMe.
const SUMBER_NVME_KESEHATAN: &str = "NVMe SMART/Health log (LID 0x02)";
/// Sumber nilai identitas ATA/SATA.
const SUMBER_ATA_ID: &str = "ATA IDENTIFY DEVICE";
/// Sumber nilai kesehatan ATA/SATA.
const SUMBER_ATA_SMART: &str = "ATA SMART READ DATA";

/// ID atribut SMART ATA yang dipetakan ke medan ringkas.
const ATRIBUT_REALLOCATED: u8 = 0x05;
const ATRIBUT_POWER_ON_HOURS: u8 = 0x09;
const ATRIBUT_PENDING: u8 = 0xC5;
const ATRIBUT_UNCORRECTABLE: u8 = 0xC6;

fn sumber(teks: &str) -> Source {
    Source::dari_teks(teks)
}

fn teks_atau(nilai: Option<String>, dari: &str, medan: &str) -> Value<String> {
    match nilai {
        Some(teks) if !teks.trim().is_empty() => Value::reported(teks, sumber(dari)),
        _ => Value::absent(Reason::dari_teks(format!(
            "{dari} tidak melaporkan {medan}"
        ))),
    }
}

fn alasan(teks: impl Into<String>) -> Reason {
    Reason::dari_teks(teks)
}

/// Mendaftar semua disk dari NVMe, ATA/SATA, dan jembatan USB.
///
/// Galat dikembalikan hanya bila tidak satu pun disk terbaca dan sedikitnya
/// satu sumber gagal; kegagalan sebagian tidak menghapus disk lain.
pub fn baca_storage() -> Result<Storage, Reason> {
    let mut disks: Vec<Disk> = Vec::new();
    let mut galat: Vec<String> = Vec::new();

    match ca_storage::semua_nvme() {
        Ok(daftar) => {
            for p in daftar {
                disks.push(disk_nvme(&p));
            }
        }
        Err(e) => galat.push(format!("NVMe: {e}")),
    }
    match ca_storage::semua_ata() {
        Ok(daftar) => {
            for p in daftar {
                disks.push(disk_ata(
                    bacaan_ref(&p.identitas),
                    bacaan_ref(&p.kesehatan),
                    "sata",
                ));
            }
        }
        Err(e) => galat.push(format!("SATA: {e}")),
    }
    match ca_storage::semua_usb() {
        Ok(daftar) => {
            for p in daftar {
                disks.push(disk_ata(
                    bacaan_ref(&p.identitas),
                    bacaan_ref(&p.kesehatan),
                    "usb",
                ));
            }
        }
        Err(e) => galat.push(format!("USB: {e}")),
    }

    if disks.is_empty() && !galat.is_empty() {
        return Err(alasan(format!(
            "pembacaan penyimpanan gagal: {}",
            galat.join("; ")
        )));
    }
    Ok(Storage {
        disks: Value::reported(disks, sumber("ca-storage (NVMe/ATA/USB)")),
    })
}

/// Referensi isi bacaan, atau alasan bila tidak tersedia.
fn bacaan_ref<T>(b: &ca_storage::Bacaan<T>) -> Result<&T, String> {
    match b {
        ca_storage::Bacaan::Ada(v) => Ok(v),
        ca_storage::Bacaan::Tiada(alasan) => Err(alasan.clone()),
    }
}

/// Satu disk NVMe dari `ca-storage`.
fn disk_nvme(p: &ca_storage::PengendaliNvme) -> Disk {
    let id = bacaan_ref(&p.identitas);
    let sehat = bacaan_ref(&p.kesehatan);

    let (model, firmware) = match id {
        Ok(i) => (
            teks_atau(i.model.clone(), SUMBER_NVME_ID, "model"),
            teks_atau(i.firmware.clone(), SUMBER_NVME_ID, "firmware"),
        ),
        Err(e) => (
            Value::absent(alasan(format!("IDENTIFY NVMe tidak terbaca: {e}"))),
            Value::absent(alasan("IDENTIFY NVMe tidak terbaca")),
        ),
    };

    let (critical, used, media, temp, jam) = match sehat {
        Ok(k) => {
            let critical = Value::reported(
                u64::from(k.peringatan_kritis),
                sumber(SUMBER_NVME_KESEHATAN),
            );
            let used = Value::reported(k.persentase_terpakai, sumber(SUMBER_NVME_KESEHATAN));
            let media = match u64::try_from(k.galat_media) {
                Ok(v) => Value::reported(v, sumber(SUMBER_NVME_KESEHATAN)),
                Err(_) => Value::absent(alasan("jumlah kesalahan media melebihi batas 64 bit")),
            };
            let temp = match k.suhu_c().and_then(|c| u16::try_from(c).ok()) {
                Some(c) => Value::reported(c, sumber(SUMBER_NVME_KESEHATAN)),
                None => Value::absent(alasan(
                    "sensor suhu NVMe tidak dilaporkan (nilai 0 berarti tidak ada)",
                )),
            };
            let jam = match u64::try_from(k.jam_nyala) {
                Ok(v) => Value::reported(v, sumber(SUMBER_NVME_KESEHATAN)),
                Err(_) => Value::absent(alasan("jumlah jam nyala melebihi batas 64 bit")),
            };
            (critical, used, media, temp, jam)
        }
        Err(e) => {
            let alasan_health = alasan(format!("SMART/Health NVMe tidak terbaca: {e}"));
            (
                Value::absent(alasan_health.clone()),
                Value::absent(alasan_health.clone()),
                Value::absent(alasan_health.clone()),
                Value::absent(alasan_health.clone()),
                Value::absent(alasan_health),
            )
        }
    };

    Disk {
        model,
        bus: Value::reported("nvme".to_string(), sumber(SUMBER_NVME_ID)),
        capacity_bytes: Value::absent(alasan("kapasitas namespace NVMe belum dibaca ca-storage")),
        firmware,
        critical_warning: critical,
        percentage_used: used,
        media_errors: media,
        temperature_c: temp,
        power_on_hours: jam,
        reallocated_sectors: Value::absent(alasan("bukan disk SATA")),
        pending_sectors: Value::absent(alasan("bukan disk SATA")),
        uncorrectable_sectors: Value::absent(alasan("bukan disk SATA")),
    }
}

/// Satu disk ATA/SATA atau di balik jembatan USB.
fn disk_ata(
    identitas: Result<&ca_storage::ata::Identitas, String>,
    kesehatan: Result<&ca_storage::ata::Kesehatan, String>,
    bus: &str,
) -> Disk {
    let (model, firmware, capacity) = match identitas {
        Ok(i) => {
            let capacity = match u64::try_from(i.kapasitas_bita()) {
                Ok(v) => Value::reported(v, sumber(SUMBER_ATA_ID)),
                Err(_) => Value::absent(alasan("kapasitas disk melebihi batas 64 bit")),
            };
            (
                teks_atau(i.model.clone(), SUMBER_ATA_ID, "model"),
                teks_atau(i.firmware.clone(), SUMBER_ATA_ID, "firmware"),
                capacity,
            )
        }
        Err(e) => (
            Value::absent(alasan(format!("IDENTIFY DEVICE tidak terbaca: {e}"))),
            Value::absent(alasan("IDENTIFY DEVICE tidak terbaca")),
            Value::absent(alasan("IDENTIFY DEVICE tidak terbaca")),
        ),
    };

    let (temp, jam, reallocated, pending, uncorrectable) = match kesehatan {
        Ok(k) => {
            let temp = match k.suhu_c().and_then(|c| u16::try_from(c).ok()) {
                Some(c) => Value::reported(c, sumber(SUMBER_ATA_SMART)),
                None => Value::absent(alasan("atribut suhu SMART 0xC2 tidak dilaporkan")),
            };
            let attr = |id: u8, nama: &str| match k.nilai_mentah(id) {
                Some(v) => Value::reported(v, sumber(SUMBER_ATA_SMART)),
                None => Value::absent(alasan(format!("atribut SMART {nama} tidak dilaporkan"))),
            };
            (
                temp,
                attr(ATRIBUT_POWER_ON_HOURS, "09 (power-on hours)"),
                attr(ATRIBUT_REALLOCATED, "05 (reallocated sectors)"),
                attr(ATRIBUT_PENDING, "C5 (current pending sectors)"),
                attr(ATRIBUT_UNCORRECTABLE, "C6 (offline uncorrectable)"),
            )
        }
        Err(e) => {
            let a = alasan(format!("SMART READ DATA tidak terbaca: {e}"));
            (
                Value::absent(a.clone()),
                Value::absent(a.clone()),
                Value::absent(a.clone()),
                Value::absent(a.clone()),
                Value::absent(a),
            )
        }
    };

    Disk {
        model,
        bus: Value::reported(bus.to_string(), sumber(SUMBER_ATA_ID)),
        capacity_bytes: capacity,
        firmware,
        critical_warning: Value::absent(alasan("bukan disk NVMe")),
        percentage_used: Value::absent(alasan("bukan disk NVMe")),
        media_errors: Value::absent(alasan("bukan disk NVMe")),
        temperature_c: temp,
        power_on_hours: jam,
        reallocated_sectors: reallocated,
        pending_sectors: pending,
        uncorrectable_sectors: uncorrectable,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ca_storage::ata::{Identitas as IdAta, Kesehatan as SehatAta};
    use ca_storage::nvme::{Identitas as IdNvme, Kesehatan as SehatNvme};

    fn id_nvme() -> IdNvme {
        IdNvme {
            vendor_id: 1,
            sub_vendor_id: 2,
            serial: Some("SERIAL-RAHASIA".to_string()),
            model: Some("NVMe Uji".to_string()),
            firmware: Some("FW1".to_string()),
            versi: (1, 4, 0),
            suhu_peringatan_k: None,
            suhu_kritis_k: None,
        }
    }

    fn health_nvme() -> SehatNvme {
        SehatNvme {
            peringatan_kritis: 2,
            suhu_k: Some(300),
            cadangan_tersedia: 100,
            ambang_cadangan: 10,
            persentase_terpakai: 12,
            unit_baca: 0,
            unit_tulis: 0,
            perintah_baca: 0,
            perintah_tulis: 0,
            menit_sibuk: 0,
            siklus_daya: 0,
            jam_nyala: 1234,
            mati_tak_aman: 0,
            galat_media: 5,
            entri_galat: 0,
            menit_suhu_peringatan: 0,
            menit_suhu_kritis: 0,
            sensor_k: Vec::new(),
        }
    }

    #[test]
    fn nvme_dipetakan_dengan_sumber_dan_alasan() {
        let p = ca_storage::PengendaliNvme {
            nomor: 0,
            identitas: ca_storage::Bacaan::Ada(id_nvme()),
            kesehatan: ca_storage::Bacaan::Ada(health_nvme()),
        };
        let disk = disk_nvme(&p);
        assert_eq!(disk.model.value().map(String::as_str), Some("NVMe Uji"));
        assert_eq!(disk.bus.value().map(String::as_str), Some("nvme"));
        assert_eq!(disk.critical_warning.value().copied(), Some(2));
        assert_eq!(disk.percentage_used.value().copied(), Some(12));
        assert_eq!(disk.temperature_c.value().copied(), Some(27));
        assert_eq!(disk.power_on_hours.value().copied(), Some(1234));
        assert_eq!(disk.media_errors.value().copied(), Some(5));
        assert!(disk.capacity_bytes.reason().is_some());
        assert!(disk.pending_sectors.reason().is_some());
    }

    #[test]
    fn ata_memetakan_atribut_smart_dan_kapasitas() {
        let id = IdAta {
            serial: None,
            firmware: Some("FW9".to_string()),
            model: Some("SSD Uji".to_string()),
            jumlah_sektor: 1000,
            ukuran_sektor: 512,
            versi_utama: 0,
            versi_minor: 0,
            rotasi: 1,
            media: ca_storage::ata::Media::Padat,
            transport: 0,
            smart_didukung: true,
            smart_aktif: true,
            lba48: false,
            bentuk: None,
        };
        let sehat = SehatAta {
            revisi: 1,
            atribut: vec![
                ca_storage::ata::Atribut {
                    id: 0x05,
                    bendera: 0,
                    nilai: 100,
                    terburuk: 100,
                    mentah: 2,
                },
                ca_storage::ata::Atribut {
                    id: 0xC5,
                    bendera: 0,
                    nilai: 100,
                    terburuk: 100,
                    mentah: 3,
                },
            ],
            status_koleksi_offline: 0,
            status_self_test: 0,
            kapabilitas_offline: 0,
            kapabilitas_smart: 0,
            log_galat: false,
            checksum_sah: true,
        };
        let disk = disk_ata(Ok(&id), Ok(&sehat), "sata");
        assert_eq!(disk.model.value().map(String::as_str), Some("SSD Uji"));
        assert_eq!(disk.bus.value().map(String::as_str), Some("sata"));
        assert_eq!(disk.capacity_bytes.value().copied(), Some(512_000));
        assert_eq!(disk.reallocated_sectors.value().copied(), Some(2));
        assert_eq!(disk.pending_sectors.value().copied(), Some(3));
        assert!(disk.uncorrectable_sectors.reason().is_some());
        assert!(disk.temperature_c.reason().is_some());
        assert!(disk.percentage_used.reason().is_some());
    }
}

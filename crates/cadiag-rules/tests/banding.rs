//! Uji perbandingan snapshot: nilai bergerak diabaikan, penggantian RAM dan
//! disk terdeteksi tepat, dan keausan dibedakan dari perubahan komponen.

use std::error::Error;

use cadiag_model::{Reason, Section, Snapshot, Timestamp};
use cadiag_rules::{Bahasa, JenisPerubahan, bandingkan_snapshot, jenis_jalur};

type Galat = Box<dyn Error>;
type Hasil = Result<(), Galat>;

const SEBELUM: &str = include_str!("../../../fixtures/riwayat/sebelum.json");
const SESUDAH: &str = include_str!("../../../fixtures/riwayat/sesudah.json");
const BERGERAK: &str = include_str!("../../../fixtures/riwayat/bergerak.json");

fn muat(teks: &str) -> Result<Snapshot, Galat> {
    Ok(serde_json::from_str(teks)?)
}

#[test]
fn nilai_bergerak_dianggap_sama() -> Hasil {
    let sebelum = muat(SEBELUM)?;
    let bergerak = muat(BERGERAK)?;
    assert_ne!(sebelum.taken_at, bergerak.taken_at, "waktu harus berbeda");

    let perbandingan = bandingkan_snapshot(&sebelum, &bergerak)?;
    assert!(
        perbandingan.sama(),
        "nilai bergerak tidak boleh menjadi perubahan: {:?}",
        perbandingan.perubahan
    );
    assert_eq!(perbandingan.perubahan.len(), 0);
    assert_eq!(perbandingan.komponen().count(), 0);
    assert_eq!(perbandingan.keausan().count(), 0);
    assert_eq!(perbandingan.ringkas(Bahasa::Indonesia), "0 perubahan");
    assert_eq!(perbandingan.ringkas(Bahasa::Inggris), "0 changes");
    Ok(())
}

#[test]
fn penggantian_ram_dan_disk_terdeteksi_tepat() -> Hasil {
    let sebelum = muat(SEBELUM)?;
    let sesudah = muat(SESUDAH)?;
    let perbandingan = bandingkan_snapshot(&sebelum, &sesudah)?;

    let komponen: Vec<&str> = perbandingan.komponen().map(|p| p.jalur.as_str()).collect();
    assert_eq!(
        komponen,
        vec![
            "ram.slots[1].manufacturer",
            "ram.slots[1].part_number",
            "ram.slots[1].size_bytes",
            "ram.total_bytes",
            "storage.disks[0].capacity_bytes",
            "storage.disks[0].firmware",
            "storage.disks[0].model",
        ]
    );

    let keausan: Vec<&str> = perbandingan.keausan().map(|p| p.jalur.as_str()).collect();
    assert_eq!(
        keausan,
        vec![
            "battery.cycles",
            "battery.full_mwh",
            "battery.wear_percent",
            "storage.disks[0].percentage_used",
        ]
    );
    assert_eq!(perbandingan.perubahan.len(), 11);
    assert_eq!(perbandingan.ringkas(Bahasa::Indonesia), "11 perubahan");
    assert_eq!(perbandingan.ringkas(Bahasa::Inggris), "11 changes");

    for perubahan in &perbandingan.perubahan {
        let jalur = perubahan.jalur.as_str();
        assert!(
            !jalur.contains("temperature")
                && !jalur.contains("power_on_hours")
                && !jalur.contains("power_rate")
                && !jalur.contains("link_speed")
                && !jalur.contains("speed_mbps")
                && !jalur.starts_with("sensors."),
            "jalur bergerak ikut tercatat: {jalur}"
        );
    }

    let total = perbandingan
        .perubahan
        .iter()
        .find(|p| p.jalur == "ram.total_bytes")
        .ok_or("perubahan ram.total_bytes tidak ada")?;
    assert_eq!(total.bagian, "ram");
    assert_eq!(total.jenis, JenisPerubahan::Komponen);
    assert_eq!(total.sebelum.as_deref(), Some("17179869184"));
    assert_eq!(total.sesudah.as_deref(), Some("25769803776"));

    let slot = perbandingan
        .perubahan
        .iter()
        .find(|p| p.jalur == "ram.slots[1].size_bytes")
        .ok_or("perubahan ukuran slot RAM tidak ada")?;
    assert_eq!(slot.sebelum.as_deref(), Some("8589934592"));
    assert_eq!(slot.sesudah.as_deref(), Some("17179869184"));

    let model = perbandingan
        .perubahan
        .iter()
        .find(|p| p.jalur == "storage.disks[0].model")
        .ok_or("perubahan model disk tidak ada")?;
    assert_eq!(model.sebelum.as_deref(), Some("\"Contoh NVMe 512GB\""));
    assert_eq!(model.sesudah.as_deref(), Some("\"Contoh NVMe 1TB\""));

    let aus = perbandingan
        .perubahan
        .iter()
        .find(|p| p.jalur == "battery.wear_percent")
        .ok_or("perubahan keausan baterai tidak ada")?;
    assert_eq!(aus.jenis, JenisPerubahan::Keausan);
    assert_eq!(aus.sebelum.as_deref(), Some("10.0"));
    assert_eq!(aus.sesudah.as_deref(), Some("14.5"));
    Ok(())
}

#[test]
fn bagian_tidak_terbaca_tidak_dianggap_dicabut() -> Hasil {
    let sebelum = muat(SEBELUM)?;
    let mut rusak = sebelum.clone();
    rusak.taken_at = Timestamp::new("2026-12-30T09:00:00Z")?;
    rusak.sections.ram = Some(Section::unavailable(Reason::dari_teks(
        "gagal baca sementara",
    )));
    rusak.sections.storage = Some(Section::unavailable(Reason::dari_teks(
        "gagal baca sementara",
    )));

    let perbandingan = bandingkan_snapshot(&sebelum, &rusak)?;
    assert!(
        perbandingan.sama(),
        "bagian unavailable tidak boleh menjadi perubahan atau pencabutan: {:?}",
        perbandingan.perubahan
    );
    assert_eq!(perbandingan.perubahan.len(), 0);

    let mut pulih = sebelum.clone();
    pulih.taken_at = Timestamp::new("2026-12-30T10:00:00Z")?;
    let setelah_pulih = bandingkan_snapshot(&rusak, &pulih)?;
    assert!(
        setelah_pulih.sama(),
        "pemulihan bagian unavailable tidak boleh menjadi perubahan palsu: {:?}",
        setelah_pulih.perubahan
    );
    Ok(())
}

#[test]
fn label_dua_bahasa_dan_jenis_jalur() -> Hasil {
    assert_eq!(
        JenisPerubahan::Komponen.label().pilih(Bahasa::Indonesia),
        "Komponen"
    );
    assert_eq!(
        JenisPerubahan::Komponen.label().pilih(Bahasa::Inggris),
        "Component"
    );
    assert_eq!(
        JenisPerubahan::Keausan.label().pilih(Bahasa::Indonesia),
        "Keausan"
    );
    assert_eq!(
        JenisPerubahan::Keausan.label().pilih(Bahasa::Inggris),
        "Wear"
    );
    assert_eq!(
        jenis_jalur("storage.disks[0].percentage_used"),
        JenisPerubahan::Keausan
    );
    assert_eq!(
        jenis_jalur("storage.disks[12].model"),
        JenisPerubahan::Komponen
    );
    Ok(())
}

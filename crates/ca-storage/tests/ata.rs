//! Uji parser ATA dengan fixture tiruan HDD dan SSD (`fixtures/ata-tiruan`)
//! serta data rusak.
//!
//! Fixture itu disusun sendiri dari tata letak ATA8-ACS (lihat README di
//! foldernya), bukan tangkapan perangkat: PC uji hanya punya NVMe.

use std::path::PathBuf;

use ca_storage::Galat;
use ca_storage::ata::{
    Media, PANJANG_AMBANG, PANJANG_IDENTIFY, PANJANG_SMART, urai_ambang, urai_identitas,
    urai_kesehatan,
};
use ca_storage::atribut::{self, Bahasa};

fn folder_fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("fixtures")
        .join("ata-tiruan")
}

fn baca_fixture(nama: &str) -> Vec<u8> {
    let path = folder_fixture().join(nama);
    match std::fs::read(&path) {
        Ok(isi) => isi,
        Err(e) => panic!("fixture {} harus terbaca: {e}", path.display()),
    }
}

/// Offset entri atribut dengan ID `id` di halaman SMART (slot 12 bita mulai 2).
fn slot_atribut(data: &[u8], id: u8) -> Option<usize> {
    (0..30usize)
        .map(|i| 2 + i * 12)
        .find(|mulai| data.get(*mulai).copied() == Some(id))
}

#[test]
fn identify_hdd_fixture_terurai() {
    let data = baca_fixture("hdd-identify.bin");
    assert_eq!(data.len(), PANJANG_IDENTIFY);
    let i = urai_identitas(&data).unwrap_or_else(|e| panic!("fixture harus terurai: {e}"));
    let serial = i.serial.as_deref().unwrap_or_default();
    assert_eq!(serial, "CADXHDD00001");
    assert!(serial.starts_with("CADX"), "serial harus sudah disamarkan");
    assert_eq!(i.firmware.as_deref(), Some("CAHD1.0"));
    assert_eq!(i.model.as_deref(), Some("CA-UJI HDD 500GB"));
    assert_eq!(i.jumlah_sektor, 976_773_168);
    assert_eq!(i.ukuran_sektor, 512);
    assert_eq!(i.kapasitas_bita(), 976_773_168u128 * 512);
    assert_eq!(i.versi_utama, 0x07F0);
    assert_eq!(i.rotasi, 0x1C20);
    assert_eq!(i.media, Media::Putar(7200));
    assert_eq!(i.transport, 0x1020);
    assert!(i.transport_serial());
    assert!(i.smart_didukung);
    assert!(i.smart_aktif);
    assert!(i.lba48);
    assert_eq!(i.bentuk, Some(2));
}

#[test]
fn identify_ssd_fixture_terurai() {
    let data = baca_fixture("ssd-identify.bin");
    assert_eq!(data.len(), PANJANG_IDENTIFY);
    let i = urai_identitas(&data).unwrap_or_else(|e| panic!("fixture harus terurai: {e}"));
    assert_eq!(i.serial.as_deref(), Some("CADXSSD00001"));
    assert_eq!(i.firmware.as_deref(), Some("CASS1.0"));
    assert_eq!(i.model.as_deref(), Some("CA-UJI SSD 256GB"));
    assert_eq!(i.jumlah_sektor, 500_118_192);
    assert_eq!(i.ukuran_sektor, 512);
    assert_eq!(i.kapasitas_bita(), 500_118_192u128 * 512);
    assert_eq!(i.rotasi, 0x0001);
    assert_eq!(i.media, Media::Padat);
    assert!(i.transport_serial());
    assert!(i.lba48);
    assert_eq!(i.bentuk, Some(3));
}

#[test]
fn smart_hdd_fixture_terurai() {
    let data = baca_fixture("hdd-smart.bin");
    assert_eq!(data.len(), PANJANG_SMART);
    let k = urai_kesehatan(&data).unwrap_or_else(|e| panic!("fixture harus terurai: {e}"));
    assert!(k.checksum_sah, "checksum fixture HDD harus benar");
    assert_eq!(k.revisi, 0x0010);
    assert_eq!(k.atribut.len(), 21);
    assert_eq!(k.status_koleksi_offline, 0x00);
    assert_eq!(k.status_self_test, 0);
    assert_eq!(k.kapabilitas_offline, 0x7B);
    assert_eq!(k.kapabilitas_smart, 0x0003);
    assert!(k.log_galat);
    assert_eq!(k.nilai_mentah(0x01), Some(0x0A1B));
    assert_eq!(k.nilai_mentah(0x05), Some(0));
    assert_eq!(k.nilai_mentah(0x09), Some(12_345));
    assert_eq!(k.nilai_mentah(0x0C), Some(42));
    assert_eq!(k.nilai_mentah(0xC1), Some(200));
    assert_eq!(k.nilai_mentah(0xC7), Some(0));
    assert_eq!(k.suhu_c(), Some(34));

    let realloc = k.atribut(0x05).unwrap_or_else(|| panic!("0x05 harus ada"));
    assert_eq!(realloc.nilai, 100);
    assert_eq!(realloc.terburuk, 100);
    assert_eq!(realloc.bendera, 0x0033);
    assert!(realloc.pra_gagal());
    assert!(realloc.daring());

    // Atribut pabrikan 0xF2: nilai mentah 48 bit penuh, tidak dikenal database.
    let mentah = k.atribut(0xF2).unwrap_or_else(|| panic!("0xF2 harus ada"));
    assert_eq!(mentah.mentah, 0x0000_0123_4567_89AB);
    assert!(atribut::cari(0xF2).is_none());
}

#[test]
fn smart_ssd_fixture_terurai() {
    let data = baca_fixture("ssd-smart.bin");
    assert_eq!(data.len(), PANJANG_SMART);
    let k = urai_kesehatan(&data).unwrap_or_else(|e| panic!("fixture harus terurai: {e}"));
    assert!(k.checksum_sah, "checksum fixture SSD harus benar");
    assert_eq!(k.atribut.len(), 13);
    assert_eq!(k.status_koleksi_offline, 0x82);
    assert_eq!(k.kapabilitas_smart, 0x0003);
    assert_eq!(k.nilai_mentah(0x09), Some(1000));
    assert_eq!(k.nilai_mentah(0x0C), Some(12));
    assert_eq!(k.suhu_c(), Some(36));
    // Tiga atribut yang tidak dikenal database: 0xAB (arbitrer), 0xE9 dan 0xF1
    // (khusus pabrikan).
    assert_eq!(k.nilai_mentah(0xAB), Some(0x0010));
    assert_eq!(k.nilai_mentah(0xE9), Some(0x64));
    assert_eq!(k.nilai_mentah(0xF1), Some(0x1234_5678));
    for id in [0xABu8, 0xE9, 0xF1] {
        assert!(atribut::cari(id).is_none(), "0x{id:02X} harus mentah");
    }
}

#[test]
fn ambang_hdd_dan_ssd_fixture_terurai() {
    let hdd = urai_ambang(&baca_fixture("hdd-ambang.bin"))
        .unwrap_or_else(|e| panic!("ambang HDD harus terurai: {e}"));
    assert!(hdd.checksum_sah);
    assert_eq!(hdd.revisi, 0x0010);
    assert_eq!(hdd.daftar.len(), 21);
    assert_eq!(hdd.batas(0x01), Some(6));
    assert_eq!(hdd.batas(0x05), Some(36));
    assert_eq!(hdd.batas(0x0A), Some(51));
    assert_eq!(hdd.batas(0xC5), Some(0));
    assert_eq!(hdd.batas(0x55), None);

    let k_hdd = urai_kesehatan(&baca_fixture("hdd-smart.bin"))
        .unwrap_or_else(|e| panic!("SMART HDD harus terurai: {e}"));
    assert!(
        hdd.gagal(&k_hdd).is_empty(),
        "fixture HDD sehat: {:02X?}",
        hdd.gagal(&k_hdd)
    );

    let ssd = urai_ambang(&baca_fixture("ssd-ambang.bin"))
        .unwrap_or_else(|e| panic!("ambang SSD harus terurai: {e}"));
    assert!(ssd.checksum_sah);
    assert_eq!(ssd.daftar.len(), 13);
    assert_eq!(ssd.batas(0x05), Some(10));
    assert_eq!(ssd.batas(0xAB), Some(0));
    let k_ssd = urai_kesehatan(&baca_fixture("ssd-smart.bin"))
        .unwrap_or_else(|e| panic!("SMART SSD harus terurai: {e}"));
    assert!(ssd.gagal(&k_ssd).is_empty());
}

#[test]
fn atribut_tak_dikenal_tampil_mentah_dari_fixture() {
    let k = urai_kesehatan(&baca_fixture("ssd-smart.bin"))
        .unwrap_or_else(|e| panic!("SMART SSD harus terurai: {e}"));
    let a = k
        .atribut(0xE9)
        .unwrap_or_else(|| panic!("0xE9 harus ada di fixture"));
    let baris = atribut::baris(a, Some(0), Bahasa::Indonesia);
    println!("{baris}");
    assert!(baris.contains("E9 (tidak dikenal)"), "{baris}");
    assert!(baris.contains("nilai 100"), "{baris}");
    assert!(baris.contains("terburuk 100"), "{baris}");
    assert!(baris.contains("mentah 100"), "{baris}");
    let en = atribut::baris(a, Some(0), Bahasa::Inggris);
    println!("{en}");
    assert!(en.contains("E9 (unknown)"), "{en}");
    assert!(en.contains("raw 100"), "{en}");

    let f1 = k
        .atribut(0xF1)
        .unwrap_or_else(|| panic!("0xF1 harus ada di fixture"));
    let baris = atribut::baris(f1, Some(0), Bahasa::Indonesia);
    println!("{baris}");
    assert!(baris.contains("F1 (tidak dikenal)"), "{baris}");
    assert!(baris.contains("mentah 305419896"), "{baris}");

    // Atribut yang dikenal tetap memakai nama dari database.
    let t = k
        .atribut(0x05)
        .unwrap_or_else(|| panic!("0x05 harus ada di fixture"));
    let baris = atribut::baris(t, Some(10), Bahasa::Indonesia);
    println!("{baris}");
    assert!(
        baris.starts_with("05 Jumlah Sektor Dialokasikan Ulang: "),
        "{baris}"
    );

    let k_hdd = urai_kesehatan(&baca_fixture("hdd-smart.bin"))
        .unwrap_or_else(|e| panic!("SMART HDD harus terurai: {e}"));
    let f2 = k_hdd
        .atribut(0xF2)
        .unwrap_or_else(|| panic!("0xF2 harus ada di fixture"));
    let baris = atribut::baris(f2, Some(0), Bahasa::Indonesia);
    println!("{baris}");
    assert!(baris.contains("F2 (tidak dikenal)"), "{baris}");
    assert!(baris.contains("mentah 1250999896491"), "{baris}");
}

#[test]
fn fixture_terpotong_ditolak_dengan_alasan_panjang() {
    for (nama, nama_galat, panjang) in [
        ("hdd-identify.bin", "IDENTIFY DEVICE", PANJANG_IDENTIFY),
        ("ssd-identify.bin", "IDENTIFY DEVICE", PANJANG_IDENTIFY),
        ("hdd-smart.bin", "SMART READ DATA", PANJANG_SMART),
        ("ssd-smart.bin", "SMART READ DATA", PANJANG_SMART),
        ("hdd-ambang.bin", "SMART READ THRESHOLDS", PANJANG_AMBANG),
        ("ssd-ambang.bin", "SMART READ THRESHOLDS", PANJANG_AMBANG),
    ] {
        let data = baca_fixture(nama);
        for potong in [0usize, 1, 2, 255, 511] {
            let bagian = data.get(..potong).unwrap_or_default();
            let hasil_identitas = urai_identitas(bagian);
            let hasil_smart = urai_kesehatan(bagian);
            let hasil_ambang = urai_ambang(bagian);
            let hasil = if nama_galat == "IDENTIFY DEVICE" {
                hasil_identitas.map(|_| ())
            } else if nama_galat == "SMART READ DATA" {
                hasil_smart.map(|_| ())
            } else {
                hasil_ambang.map(|_| ())
            };
            match hasil {
                Err(Galat::Panjang {
                    nama: n,
                    dapat,
                    harus,
                }) => {
                    assert_eq!(n, nama_galat, "{nama} potong {potong}");
                    assert_eq!(dapat, potong);
                    assert_eq!(harus, panjang);
                }
                lain => panic!("{nama} {potong} bita harus galat panjang, dapat {lain:?}"),
            }
        }
    }
}

#[test]
fn fixture_rusak_satu_bita_tidak_panic_dan_checksum_mendeteksi() {
    for nama in [
        "hdd-identify.bin",
        "hdd-smart.bin",
        "hdd-ambang.bin",
        "ssd-identify.bin",
        "ssd-smart.bin",
        "ssd-ambang.bin",
    ] {
        let asli = baca_fixture(nama);
        let mut rusak = asli.clone();
        for posisi in (0..rusak.len()).step_by(37) {
            if let Some(b) = rusak.get_mut(posisi) {
                *b = !*b;
            }
        }
        // Tidak boleh panic untuk data apa pun; checksum halaman menandai rusak.
        if nama.ends_with("-smart.bin") {
            let k = urai_kesehatan(&rusak).unwrap_or_else(|e| panic!("{nama}: {e}"));
            assert!(!k.checksum_sah, "{nama} rusak harus gagal checksum");
            let _ = k.suhu_c();
        } else if nama.ends_with("-ambang.bin") {
            let a = urai_ambang(&rusak).unwrap_or_else(|e| panic!("{nama}: {e}"));
            assert!(!a.checksum_sah);
        } else {
            let i = urai_identitas(&rusak).unwrap_or_else(|e| panic!("{nama}: {e}"));
            let _ = (i.kapasitas_bita(), i.media, i.transport_serial());
        }
    }
    // Buffer nol dan 0xFF dengan panjang benar: terurai, tanpa nilai karangan.
    let nol = vec![0u8; PANJANG_IDENTIFY];
    let i = urai_identitas(&nol).unwrap_or_else(|e| panic!("nol harus terurai: {e}"));
    assert_eq!(i.serial, None);
    assert_eq!(i.model, None);
    assert_eq!(i.firmware, None);
    assert_eq!(i.media, Media::TidakDiketahui);
    let semua = vec![0xFFu8; PANJANG_SMART];
    let k = urai_kesehatan(&semua).unwrap_or_else(|e| panic!("0xFF harus terurai: {e}"));
    assert_eq!(k.atribut.len(), 30);
}

#[test]
fn ambang_mendeteksi_atribut_di_bawah_batas_dari_fixture_hdd() {
    let mut data = baca_fixture("hdd-smart.bin");
    let mulai = slot_atribut(&data, 0x05).unwrap_or_else(|| panic!("slot 0x05 harus ada"));
    if let Some(b) = data.get_mut(mulai + 3) {
        *b = 20; // nilai normalisasi turun di bawah ambang 36
    }
    if let Some(b) = data.get_mut(mulai + 5) {
        *b = 8; // nilai mentah = 8 sektor dialokasikan ulang
    }
    let k = urai_kesehatan(&data).unwrap_or_else(|e| panic!("harus terurai: {e}"));
    assert!(!k.checksum_sah, "satu bita diubah: checksum tidak sah");
    assert_eq!(k.nilai_mentah(0x05), Some(8));
    let t = urai_ambang(&baca_fixture("hdd-ambang.bin"))
        .unwrap_or_else(|e| panic!("ambang harus terurai: {e}"));
    assert_eq!(t.gagal(&k), vec![0x05]);
}

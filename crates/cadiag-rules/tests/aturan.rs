//! Uji aturan kesehatan tahap 1: setiap aturan di bawah, tepat di, dan di atas
//! ambang; data utama yang kosong menghasilkan `?`.

use std::error::Error;

use cadiag_model::{
    Battery, Disk, MachineId, Quality, Reason, Section, Snapshot, Source, Storage, Timestamp, Value,
};
use cadiag_rules::{
    Ambang, Bahasa, HasilUji, Nilai, Penilaian, cari, nilai_kesehatan, nilai_snapshot, semua_aturan,
};

type Galat = Box<dyn Error>;
type Hasil = Result<(), Galat>;

fn sumber(teks: &str) -> Result<Source, Galat> {
    Ok(Source::new(teks)?)
}

fn snapshot_dasar() -> Result<Snapshot, Galat> {
    Ok(Snapshot::new(
        MachineId::new("0000000000000000000000000000000000000000000000000000000000000001")?,
        Timestamp::new("2026-12-30T08:00:00Z")?,
        "0.1.0",
        false,
    )?)
}

fn baterai_mentah(wear: Value<f64>) -> Result<Battery, Galat> {
    let sumber_baterai = sumber("IOCTL_BATTERY_QUERY_INFORMATION")?;
    Ok(Battery {
        name: Value::reported("Baterai Uji".to_string(), sumber_baterai.clone()),
        design_mwh: Value::reported(50_000, sumber_baterai.clone()),
        full_mwh: Value::reported(45_000, sumber_baterai),
        wear_percent: wear,
        cycles: Value::absent(Reason::new("tidak dilaporkan firmware")?),
        power_rate_mw: Value::measured(-8_000, sumber("IOCTL_BATTERY_QUERY_STATUS")?),
    })
}

fn baterai(wear: f64) -> Result<Section<Battery>, Galat> {
    Ok(Section::ready(baterai_mentah(Value::estimated(
        wear,
        sumber("turunan design dan full")?,
    ))?))
}

fn disk_nvme(kritis: u64, terpakai: u8) -> Result<Disk, Galat> {
    let sifat = sumber("IOCTL_STORAGE_QUERY_PROPERTY")?;
    let smart = sumber("NVMe SMART")?;
    let bukan_sata = Reason::new("bukan disk SATA")?;
    Ok(Disk {
        model: Value::reported("NVMe Uji".to_string(), sumber("NVMe Identify")?),
        bus: Value::reported("nvme".to_string(), sifat.clone()),
        capacity_bytes: Value::reported(512_110_190_592, sifat),
        firmware: Value::reported("R1.0".to_string(), sumber("NVMe Identify")?),
        critical_warning: Value::measured(kritis, smart.clone()),
        percentage_used: Value::reported(terpakai, smart.clone()),
        media_errors: Value::measured(0, smart.clone()),
        temperature_c: Value::reported(38, smart.clone()),
        power_on_hours: Value::reported(1_200, smart),
        reallocated_sectors: Value::absent(bukan_sata.clone()),
        pending_sectors: Value::absent(bukan_sata.clone()),
        uncorrectable_sectors: Value::absent(bukan_sata),
    })
}

fn disk_sata(dialokasikan: u64, menunggu: u64, tak_terkoreksi: u64) -> Result<Disk, Galat> {
    let sifat = sumber("IOCTL_STORAGE_QUERY_PROPERTY")?;
    let smart = sumber("SMART READ DATA")?;
    let bukan_nvme = Reason::new("bukan disk NVMe")?;
    Ok(Disk {
        model: Value::reported("SATA Uji".to_string(), sumber("IDENTIFY DEVICE")?),
        bus: Value::reported("sata".to_string(), sifat.clone()),
        capacity_bytes: Value::reported(500_107_862_016, sifat),
        firmware: Value::reported("S1.0".to_string(), sumber("IDENTIFY DEVICE")?),
        critical_warning: Value::absent(bukan_nvme.clone()),
        percentage_used: Value::absent(bukan_nvme.clone()),
        media_errors: Value::absent(bukan_nvme),
        temperature_c: Value::reported(35, smart.clone()),
        power_on_hours: Value::reported(2_400, smart.clone()),
        reallocated_sectors: Value::measured(dialokasikan, smart.clone()),
        pending_sectors: Value::measured(menunggu, smart.clone()),
        uncorrectable_sectors: Value::measured(tak_terkoreksi, smart),
    })
}

/// Snapshot dengan baterai sehat dan daftar disk yang diberikan.
fn snapshot_uji(disks: Vec<Disk>) -> Result<Snapshot, Galat> {
    let mut snap = snapshot_dasar()?;
    snap.sections.battery = Some(baterai(5.0)?);
    snap.sections.storage = Some(Section::ready(Storage {
        disks: Value::measured(disks, sumber("IOCTL_STORAGE_QUERY_PROPERTY")?),
    }));
    Ok(snap)
}

fn ada(p: &Penilaian, id: &str) -> bool {
    p.temuan_aturan(id).is_some()
}

#[test]
fn katalog_aturan_unik_dan_dua_bahasa() -> Hasil {
    let aturan = semua_aturan();
    assert_eq!(aturan.len(), 10, "jumlah aturan tahap 1");
    let mut ids: Vec<&str> = aturan.iter().map(|a| a.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), aturan.len(), "ID aturan harus unik");
    for a in aturan {
        assert!(!a.id.trim().is_empty());
        assert_eq!(cari(a.id).map(|x| x.id), Some(a.id), "cari {}", a.id);
        assert!(cari("TIDAK-ADA").is_none());
        assert!(
            matches!(a.nilai, Nilai::B | Nilai::C | Nilai::D),
            "nilai temuan {} harus B, C, atau D",
            a.id
        );
        for bahasa in [Bahasa::Indonesia, Bahasa::Inggris] {
            assert!(
                !a.judul.pilih(bahasa).trim().is_empty(),
                "judul {} kosong",
                a.id
            );
            assert!(
                !a.saran.pilih(bahasa).trim().is_empty(),
                "saran {} kosong",
                a.id
            );
        }
        assert_ne!(
            a.saran.pilih(Bahasa::Indonesia),
            a.saran.pilih(Bahasa::Inggris),
            "saran {} harus dua bahasa",
            a.id
        );
    }
    Ok(())
}

#[test]
fn ambang_membandingkan_dengan_benar() {
    assert!(!Ambang::Minimal(20.0).terpicu(19.9));
    assert!(Ambang::Minimal(20.0).terpicu(20.0));
    assert!(Ambang::Minimal(20.0).terpicu(20.1));
    assert!(!Ambang::LebihDari(0.0).terpicu(0.0));
    assert!(Ambang::LebihDari(0.0).terpicu(1.0));
    assert!(!Ambang::SelainNol.terpicu(0.0));
    assert!(Ambang::SelainNol.terpicu(1.0));
    assert!(!Ambang::Ya.terpicu(0.0));
    assert!(Ambang::Ya.terpicu(1.0));
}

#[test]
fn baterai_ambang_20_di_bawah_tepat_di_atas() -> Hasil {
    for (wear, harap) in [(19.9, Nilai::A), (20.0, Nilai::B), (20.1, Nilai::B)] {
        let mut snap = snapshot_uji(vec![disk_nvme(0, 10)?])?;
        snap.sections.battery = Some(baterai(wear)?);
        let p = nilai_snapshot(&snap);
        assert_eq!(p.nilai, harap, "keausan {wear}");
        assert_eq!(ada(&p, "BAT-WEAR-20"), wear >= 20.0, "keausan {wear}");
        assert!(!ada(&p, "BAT-WEAR-40"), "keausan {wear}");
    }
    Ok(())
}

#[test]
fn baterai_ambang_40_di_bawah_tepat_di_atas() -> Hasil {
    for (wear, harap, kena_40) in [
        (39.9, Nilai::B, false),
        (40.0, Nilai::C, true),
        (40.1, Nilai::C, true),
    ] {
        let mut snap = snapshot_uji(vec![disk_nvme(0, 10)?])?;
        snap.sections.battery = Some(baterai(wear)?);
        let p = nilai_snapshot(&snap);
        assert_eq!(p.nilai, harap, "keausan {wear}");
        assert!(ada(&p, "BAT-WEAR-20"), "keausan {wear}");
        assert_eq!(ada(&p, "BAT-WEAR-40"), kena_40, "keausan {wear}");
    }
    Ok(())
}

#[test]
fn baterai_keausan_negatif_tidak_memicu() -> Hasil {
    let mut snap = snapshot_uji(vec![disk_nvme(0, 10)?])?;
    snap.sections.battery = Some(baterai(-5.0)?);
    let p = nilai_snapshot(&snap);
    assert_eq!(p.nilai, Nilai::A);
    assert!(p.temuan.is_empty());
    Ok(())
}

#[test]
fn nvme_critical_warning_nol_dan_bukan_nol() -> Hasil {
    for (kritis, harap) in [(0_u64, Nilai::A), (1, Nilai::D), (2, Nilai::D)] {
        let snap = snapshot_uji(vec![disk_nvme(kritis, 10)?])?;
        let p = nilai_snapshot(&snap);
        assert_eq!(p.nilai, harap, "critical_warning {kritis}");
        assert_eq!(ada(&p, "NVME-CRIT-WARN"), kritis != 0, "nilai {kritis}");
    }
    Ok(())
}

#[test]
fn nvme_percentage_used_di_bawah_tepat_di_atas() -> Hasil {
    for (terpakai, harap, kena_80, kena_100) in [
        (79_u8, Nilai::A, false, false),
        (80, Nilai::B, true, false),
        (81, Nilai::B, true, false),
        (99, Nilai::B, true, false),
        (100, Nilai::C, true, true),
        (101, Nilai::C, true, true),
    ] {
        let snap = snapshot_uji(vec![disk_nvme(0, terpakai)?])?;
        let p = nilai_snapshot(&snap);
        assert_eq!(p.nilai, harap, "percentage_used {terpakai}");
        assert_eq!(ada(&p, "NVME-USED-80"), kena_80, "nilai {terpakai}");
        assert_eq!(ada(&p, "NVME-USED-100"), kena_100, "nilai {terpakai}");
        assert!(!ada(&p, "NVME-CRIT-WARN"), "nilai {terpakai}");
    }
    Ok(())
}

#[test]
fn sata_reallocated_di_bawah_tepat_di_atas() -> Hasil {
    for (nilai, harap) in [(0_u64, Nilai::A), (1, Nilai::B), (2, Nilai::B)] {
        let snap = snapshot_uji(vec![disk_sata(nilai, 0, 0)?])?;
        let p = nilai_snapshot(&snap);
        assert_eq!(p.nilai, harap, "reallocated {nilai}");
        assert_eq!(ada(&p, "SATA-REALLOC"), nilai > 0, "nilai {nilai}");
        assert!(!ada(&p, "SATA-PENDING"), "nilai {nilai}");
        assert!(!ada(&p, "SATA-UNCORR"), "nilai {nilai}");
    }
    Ok(())
}

#[test]
fn sata_pending_di_bawah_tepat_di_atas() -> Hasil {
    for (nilai, harap) in [(0_u64, Nilai::A), (1, Nilai::D), (2, Nilai::D)] {
        let snap = snapshot_uji(vec![disk_sata(0, nilai, 0)?])?;
        let p = nilai_snapshot(&snap);
        assert_eq!(p.nilai, harap, "pending {nilai}");
        assert_eq!(ada(&p, "SATA-PENDING"), nilai > 0, "nilai {nilai}");
        assert!(!ada(&p, "SATA-REALLOC"), "nilai {nilai}");
        assert!(!ada(&p, "SATA-UNCORR"), "nilai {nilai}");
    }
    Ok(())
}

#[test]
fn sata_uncorrectable_di_bawah_tepat_di_atas() -> Hasil {
    for (nilai, harap) in [(0_u64, Nilai::A), (1, Nilai::D), (2, Nilai::D)] {
        let snap = snapshot_uji(vec![disk_sata(0, 0, nilai)?])?;
        let p = nilai_snapshot(&snap);
        assert_eq!(p.nilai, harap, "uncorrectable {nilai}");
        assert_eq!(ada(&p, "SATA-UNCORR"), nilai > 0, "nilai {nilai}");
        assert!(!ada(&p, "SATA-REALLOC"), "nilai {nilai}");
        assert!(!ada(&p, "SATA-PENDING"), "nilai {nilai}");
    }
    Ok(())
}

#[test]
fn uji_ram_salah_menghasilkan_d() -> Hasil {
    let snap = snapshot_uji(vec![disk_nvme(0, 10)?])?;
    let asal = sumber("uji RAM")?;

    let p = nilai_kesehatan(&snap, &HasilUji::default());
    assert_eq!(p.nilai, Nilai::A);
    assert!(!ada(&p, "RAM-TEST-ERR"));

    let lulus = HasilUji {
        ram_salah: Some(Value::measured(false, asal.clone())),
        throttling_stres: None,
    };
    let p = nilai_kesehatan(&snap, &lulus);
    assert_eq!(p.nilai, Nilai::A);
    assert!(!ada(&p, "RAM-TEST-ERR"));

    let salah = HasilUji {
        ram_salah: Some(Value::measured(true, asal)),
        throttling_stres: None,
    };
    let p = nilai_kesehatan(&snap, &salah);
    assert_eq!(p.nilai, Nilai::D);
    let temuan = p.temuan_aturan("RAM-TEST-ERR").ok_or("temuan RAM hilang")?;
    assert_eq!(temuan.nilai, Nilai::D);
    assert_eq!(temuan.nilai_sumber.jalur, "tests.ram_error");
    assert_eq!(temuan.nilai_sumber.tampil, "ya");
    assert_eq!(temuan.nilai_sumber.mutu, Quality::Measured);
    Ok(())
}

#[test]
fn uji_ram_tidak_terbaca_dicatat_tanpa_memaksa_tidak_cukup() -> Hasil {
    let snap = snapshot_uji(vec![disk_nvme(0, 10)?])?;
    let gagal = HasilUji {
        ram_salah: Some(Value::absent(Reason::new("uji terputus")?)),
        throttling_stres: None,
    };
    let p = nilai_kesehatan(&snap, &gagal);
    assert_eq!(p.nilai, Nilai::A);
    assert!(
        p.kekosongan
            .iter()
            .any(|k| k.jalur == "tests.ram_error" && !k.utama && k.alasan == "uji terputus")
    );
    Ok(())
}

#[test]
fn throttling_termal_saat_stres_menghasilkan_b() -> Hasil {
    let snap = snapshot_uji(vec![disk_nvme(0, 10)?])?;
    let asal = sumber("uji stres CPU")?;

    let p = nilai_snapshot(&snap);
    assert_eq!(p.nilai, Nilai::A);
    assert!(!ada(&p, "THERM-THROTTLE"));

    let tanpa = HasilUji {
        ram_salah: None,
        throttling_stres: Some(Value::measured(false, asal.clone())),
    };
    let p = nilai_kesehatan(&snap, &tanpa);
    assert_eq!(p.nilai, Nilai::A);
    assert!(!ada(&p, "THERM-THROTTLE"));

    let kena = HasilUji {
        ram_salah: None,
        throttling_stres: Some(Value::measured(true, asal)),
    };
    let p = nilai_kesehatan(&snap, &kena);
    assert_eq!(p.nilai, Nilai::B);
    let temuan = p
        .temuan_aturan("THERM-THROTTLE")
        .ok_or("temuan throttling hilang")?;
    assert_eq!(temuan.nilai_sumber.jalur, "tests.thermal_throttling_stress");
    assert_eq!(temuan.nilai_sumber.tampil, "ya");
    Ok(())
}

#[test]
fn snapshot_kosong_menghasilkan_tidak_cukup() -> Hasil {
    let snap = snapshot_dasar()?;
    let p = nilai_snapshot(&snap);
    assert_eq!(p.nilai, Nilai::TidakCukup);
    assert_eq!(p.nilai.as_str(), "?");
    assert_eq!(p.nilai.to_string(), "?");
    assert!(p.temuan.is_empty());
    assert_eq!(p.versi_aturan, 1);
    assert!(p.data_utama_kurang());
    assert!(p.kekosongan.iter().any(|k| k.jalur == "battery" && k.utama));
    assert!(p.kekosongan.iter().any(|k| k.jalur == "storage" && k.utama));
    Ok(())
}

#[test]
fn bagian_tidak_ada_atau_tidak_tersedia_menjadi_tidak_cukup() -> Hasil {
    let mut snap = snapshot_uji(vec![disk_nvme(0, 10)?])?;
    snap.sections.battery = Some(Section::unavailable(Reason::new("tidak ada baterai")?));
    assert_eq!(nilai_snapshot(&snap).nilai, Nilai::TidakCukup);

    let mut snap = snapshot_uji(vec![disk_nvme(0, 10)?])?;
    snap.sections.battery = None;
    assert_eq!(nilai_snapshot(&snap).nilai, Nilai::TidakCukup);

    let mut snap = snapshot_uji(vec![disk_nvme(0, 10)?])?;
    snap.sections.storage = Some(Section::unavailable(Reason::new("IOCTL ditolak")?));
    assert_eq!(nilai_snapshot(&snap).nilai, Nilai::TidakCukup);

    let mut snap = snapshot_uji(vec![disk_nvme(0, 10)?])?;
    snap.sections.storage = None;
    assert_eq!(nilai_snapshot(&snap).nilai, Nilai::TidakCukup);
    Ok(())
}

#[test]
fn medan_baterai_kosong_menjadi_tidak_cukup() -> Hasil {
    let mut snap = snapshot_uji(vec![disk_nvme(0, 10)?])?;
    snap.sections.battery = Some(Section::ready(baterai_mentah(Value::absent(Reason::new(
        "tidak dilaporkan firmware",
    )?))?));
    let p = nilai_snapshot(&snap);
    assert_eq!(p.nilai, Nilai::TidakCukup);
    assert!(
        p.kekosongan
            .iter()
            .any(|k| k.jalur == "battery.wear_percent"
                && k.utama
                && k.alasan == "tidak dilaporkan firmware")
    );
    Ok(())
}

#[test]
fn medan_storage_kosong_menjadi_tidak_cukup() -> Hasil {
    // daftar disk tidak terbaca
    let mut snap = snapshot_uji(vec![disk_nvme(0, 10)?])?;
    snap.sections.storage = Some(Section::ready(Storage {
        disks: Value::absent(Reason::new("daftar disk tidak terbaca")?),
    }));
    assert_eq!(nilai_snapshot(&snap).nilai, Nilai::TidakCukup);

    // daftar disk kosong
    let snap = snapshot_uji(vec![])?;
    let p = nilai_snapshot(&snap);
    assert_eq!(p.nilai, Nilai::TidakCukup);
    assert!(p.kekosongan.iter().any(|k| k.jalur == "storage.disks"));

    // bus disk tidak dikenal
    let mut disk = disk_nvme(0, 10)?;
    disk.bus = Value::reported("usb".to_string(), sumber("SetupAPI")?);
    let snap = snapshot_uji(vec![disk])?;
    let p = nilai_snapshot(&snap);
    assert_eq!(p.nilai, Nilai::TidakCukup);
    assert!(
        p.kekosongan
            .iter()
            .any(|k| k.jalur == "storage.disks[0].bus")
    );

    // bus disk tidak tersedia
    let mut disk = disk_nvme(0, 10)?;
    disk.bus = Value::absent(Reason::new("bus tidak terbaca")?);
    let snap = snapshot_uji(vec![disk])?;
    assert_eq!(nilai_snapshot(&snap).nilai, Nilai::TidakCukup);
    Ok(())
}

#[test]
fn medan_disk_kosong_menjadi_tidak_cukup() -> Hasil {
    // NVMe: critical_warning kosong
    let mut disk = disk_nvme(0, 10)?;
    disk.critical_warning = Value::absent(Reason::new("SMART tidak terbaca")?);
    let snap = snapshot_uji(vec![disk])?;
    let p = nilai_snapshot(&snap);
    assert_eq!(p.nilai, Nilai::TidakCukup);
    assert!(
        p.kekosongan
            .iter()
            .any(|k| k.jalur == "storage.disks[0].critical_warning" && k.utama)
    );

    // NVMe: percentage_used kosong
    let mut disk = disk_nvme(0, 10)?;
    disk.percentage_used = Value::absent(Reason::new("SMART tidak terbaca")?);
    let snap = snapshot_uji(vec![disk])?;
    assert_eq!(nilai_snapshot(&snap).nilai, Nilai::TidakCukup);

    // SATA: pending_sectors kosong
    let mut disk = disk_sata(0, 0, 0)?;
    disk.pending_sectors = Value::absent(Reason::new("atribut tidak dilaporkan")?);
    let snap = snapshot_uji(vec![disk])?;
    let p = nilai_snapshot(&snap);
    assert_eq!(p.nilai, Nilai::TidakCukup);
    assert!(
        p.kekosongan
            .iter()
            .any(|k| k.jalur == "storage.disks[0].pending_sectors")
    );
    Ok(())
}

#[test]
fn temuan_tetap_menang_atas_data_kurang() -> Hasil {
    let mut snap = snapshot_uji(vec![disk_nvme(0, 100)?])?;
    snap.sections.battery = None;
    let p = nilai_snapshot(&snap);
    assert_eq!(p.nilai, Nilai::C);
    assert!(p.data_utama_kurang());
    assert!(ada(&p, "NVME-USED-100"));
    Ok(())
}

#[test]
fn dua_disk_temuan_terberat_menang() -> Hasil {
    let snap = snapshot_uji(vec![disk_sata(3, 0, 0)?, disk_nvme(1, 10)?])?;
    let p = nilai_snapshot(&snap);
    assert_eq!(p.nilai, Nilai::D);
    assert!(ada(&p, "SATA-REALLOC"));
    assert!(ada(&p, "NVME-CRIT-WARN"));
    assert_eq!(p.temuan.first().map(|t| t.nilai), Some(Nilai::D));

    let sata = p
        .temuan_aturan("SATA-REALLOC")
        .ok_or("SATA-REALLOC hilang")?;
    assert_eq!(sata.subjek.as_deref(), Some("disk 0: SATA Uji"));
    assert_eq!(sata.nilai, Nilai::B);
    let nvme = p
        .temuan_aturan("NVME-CRIT-WARN")
        .ok_or("NVME-CRIT-WARN hilang")?;
    assert_eq!(nvme.subjek.as_deref(), Some("disk 1: NVMe Uji"));
    Ok(())
}

#[test]
fn temuan_membawa_id_nilai_sumber_dan_saran() -> Hasil {
    let mut snap = snapshot_uji(vec![disk_nvme(0, 10)?])?;
    snap.sections.battery = Some(baterai(40.5)?);
    let p = nilai_snapshot(&snap);
    assert_eq!(p.nilai, Nilai::C);

    let t = p.temuan_aturan("BAT-WEAR-40").ok_or("BAT-WEAR-40 hilang")?;
    assert_eq!(t.nilai, Nilai::C);
    assert_eq!(t.nilai_sumber.jalur, "battery.wear_percent");
    assert_eq!(t.nilai_sumber.nilai, 40.5);
    assert_eq!(t.nilai_sumber.tampil, "40.5%");
    assert_eq!(t.nilai_sumber.mutu, Quality::Estimated);
    assert_eq!(t.nilai_sumber.sumber.as_str(), "turunan design dan full");
    assert!(!t.judul.pilih(Bahasa::Indonesia).trim().is_empty());
    assert!(!t.saran.pilih(Bahasa::Inggris).trim().is_empty());
    assert_ne!(
        t.saran.pilih(Bahasa::Indonesia),
        t.saran.pilih(Bahasa::Inggris)
    );
    Ok(())
}

#[test]
fn penilaian_bisa_diserialisasi() -> Hasil {
    let kosong = nilai_snapshot(&snapshot_dasar()?);
    let json = serde_json::to_value(&kosong)?;
    assert_eq!(json.get("nilai").and_then(|v| v.as_str()), Some("?"));
    assert_eq!(json.get("versi_aturan").and_then(|v| v.as_u64()), Some(1));
    assert_eq!(
        json.get("temuan").and_then(|v| v.as_array()).map(Vec::len),
        Some(0)
    );

    let mut snap = snapshot_uji(vec![disk_nvme(1, 10)?])?;
    snap.sections.battery = Some(baterai(40.0)?);
    let json = serde_json::to_value(nilai_snapshot(&snap))?;
    assert_eq!(json.get("nilai").and_then(|v| v.as_str()), Some("D"));
    let temuan = json
        .get("temuan")
        .and_then(|v| v.as_array())
        .ok_or("temuan bukan array")?;
    let pertama = temuan.first().ok_or("temuan kosong")?;
    assert_eq!(
        pertama.get("aturan").and_then(|v| v.as_str()),
        Some("NVME-CRIT-WARN")
    );
    assert_eq!(pertama.get("nilai").and_then(|v| v.as_str()), Some("D"));
    assert!(pertama.get("saran").and_then(|s| s.get("id")).is_some());
    assert!(pertama.get("saran").and_then(|s| s.get("en")).is_some());
    assert!(
        pertama
            .get("nilai_sumber")
            .and_then(|s| s.get("sumber"))
            .and_then(|s| s.as_str())
            .is_some()
    );
    Ok(())
}

#[test]
fn nilai_snapshot_sama_dengan_hasil_uji_kosong() -> Hasil {
    let snap = snapshot_uji(vec![disk_nvme(1, 100)?])?;
    assert_eq!(
        nilai_snapshot(&snap),
        nilai_kesehatan(&snap, &HasilUji::default())
    );
    Ok(())
}

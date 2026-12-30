use cadiag_model::{
    MachineId, Quality, Reason, SCHEMA, Section, Snapshot, Source, Timestamp, Value,
};
use std::error::Error;

type Hasil = Result<(), Box<dyn Error>>;

const ACUAN: &str = include_str!("fixtures/snapshot.json");

fn indeks() -> Result<Snapshot, Box<dyn Error>> {
    Ok(serde_json::from_str(ACUAN)?)
}

#[test]
fn berkas_acuan_bolak_balik_stabil() -> Hasil {
    let snap = indeks()?;
    let teks = serde_json::to_string_pretty(&snap)?;
    assert_eq!(
        teks,
        ACUAN.trim_end(),
        "keluaran cantik harus sama persis dengan berkas acuan"
    );

    let lagi: Snapshot = serde_json::from_str(&teks)?;
    assert_eq!(
        lagi, snap,
        "parse ulang harus menghasilkan snapshot yang sama"
    );

    let ringkas = serde_json::to_string(&snap)?;
    let dari_ringkas: Snapshot = serde_json::from_str(&ringkas)?;
    assert_eq!(dari_ringkas, snap, "bolak-balik JSON ringkas harus sama");

    assert_eq!(snap.schema(), SCHEMA);
    assert_eq!(
        snap.sections.cpu.as_ref().map(Section::is_ready),
        Some(true)
    );
    assert!(snap.sections.ram.is_some());
    assert!(snap.sections.board.is_some());
    assert!(snap.sections.gpu.is_some());
    assert!(snap.sections.storage.is_some());
    assert!(snap.sections.battery.is_some());
    assert!(snap.sections.ports.is_some());
    assert!(
        snap.sections
            .sensors
            .as_ref()
            .map(|s| s.reason().is_some())
            .unwrap_or(false)
    );
    assert!(snap.sections.software.is_some());
    assert!(snap.sections.os.is_some());
    assert!(snap.sections.crash.is_some());

    let nilai: serde_json::Value = serde_json::from_str(ACUAN)?;
    let bagian = nilai
        .get("sections")
        .and_then(|s| s.as_object())
        .ok_or("sections bukan objek")?;
    for nama in [
        "cpu", "ram", "board", "gpu", "storage", "battery", "ports", "sensors", "software", "os",
        "crash",
    ] {
        assert!(
            bagian.contains_key(nama),
            "bagian {nama} hilang dari berkas acuan"
        );
    }
    Ok(())
}

#[test]
fn nilai_kosong_tanpa_alasan_ditolak() -> Hasil {
    assert!(Reason::new("").is_err());
    assert!(Reason::new("   ").is_err());
    assert!(Reason::new("tidak dilaporkan firmware").is_ok());

    let kasus = [
        r#"{"value":null}"#,
        r#"{"value":null,"reason":""}"#,
        r#"{"value":null,"reason":"  "}"#,
        r#"{"value":null,"quality":"terukur","source":"CPUID"}"#,
        r#"{"value":null,"quality":"terukur"}"#,
    ];
    for teks in kasus {
        assert!(
            serde_json::from_str::<Value<u64>>(teks).is_err(),
            "seharusnya ditolak: {teks}"
        );
    }

    // reason tanpa value tetap membawa alasan, jadi boleh dibaca sebagai tidak tersedia.
    let tanpa_value: Value<u64> = serde_json::from_str(r#"{"reason":"tidak dilaporkan"}"#)?;
    assert!(!tanpa_value.is_available());
    assert_eq!(
        tanpa_value.reason().map(Reason::as_str),
        Some("tidak dilaporkan")
    );
    Ok(())
}

#[test]
fn nilai_terbaca_wajib_mutu_dan_sumber() {
    let kasus = [
        r#"{"value":5}"#,
        r#"{"value":5,"quality":"terukur"}"#,
        r#"{"value":5,"source":"CPUID"}"#,
        r#"{"value":5,"quality":"tebakan","source":"CPUID"}"#,
        r#"{"value":5,"quality":"terukur","source":""}"#,
        r#"{"value":5,"quality":"terukur","source":"   "}"#,
        r#"{"value":5,"quality":"terukur","source":"CPUID","reason":"catatan"}"#,
    ];
    for teks in kasus {
        assert!(
            serde_json::from_str::<Value<u64>>(teks).is_err(),
            "seharusnya ditolak: {teks}"
        );
    }

    let sah: Value<u64> =
        match serde_json::from_str(r#"{"value":5,"quality":"terukur","source":"CPUID"}"#) {
            Ok(v) => v,
            Err(e) => panic!("nilai sah ditolak: {e}"),
        };
    assert_eq!(sah.value(), Some(&5));
    assert_eq!(sah.quality(), Some(Quality::Measured));
    assert_eq!(sah.source().map(Source::as_str), Some("CPUID"));
}

#[test]
fn nilai_json_sesuai_bentuk_dokumen() -> Hasil {
    let sumber = Source::new("IOCTL_BATTERY_QUERY_INFORMATION")?;
    let terbaca = Value::reported(50_000_u64, sumber);
    let isi = serde_json::to_value(&terbaca)?;
    assert_eq!(isi.get("value").and_then(|x| x.as_u64()), Some(50_000));
    assert_eq!(
        isi.get("quality").and_then(|x| x.as_str()),
        Some("dilaporkan")
    );
    assert_eq!(
        isi.get("source").and_then(|x| x.as_str()),
        Some("IOCTL_BATTERY_QUERY_INFORMATION")
    );
    assert!(isi.get("reason").is_none());

    let kosong = Value::<u64>::absent(Reason::new("tidak dilaporkan firmware")?);
    let isi = serde_json::to_value(&kosong)?;
    assert!(isi.get("value").map(|x| x.is_null()).unwrap_or(false));
    assert_eq!(
        isi.get("reason").and_then(|x| x.as_str()),
        Some("tidak dilaporkan firmware")
    );
    assert!(isi.get("quality").is_none());
    assert!(isi.get("source").is_none());
    Ok(())
}

#[test]
fn mutu_tiga_nama() -> Hasil {
    assert_eq!(serde_json::to_string(&Quality::Measured)?, "\"terukur\"");
    assert_eq!(serde_json::to_string(&Quality::Reported)?, "\"dilaporkan\"");
    assert_eq!(serde_json::to_string(&Quality::Estimated)?, "\"perkiraan\"");
    assert_eq!("terukur".parse::<Quality>()?, Quality::Measured);
    assert_eq!("dilaporkan".parse::<Quality>()?, Quality::Reported);
    assert_eq!("perkiraan".parse::<Quality>()?, Quality::Estimated);
    assert!("tebakan".parse::<Quality>().is_err());
    assert_eq!(Quality::Measured.to_string(), "terukur");

    let v = Value::estimated(2_u8, Source::new("turunan")?);
    assert_eq!(v.quality(), Some(Quality::Estimated));
    Ok(())
}

#[test]
fn akses_nilai_dan_alasan() -> Hasil {
    let v = Value::measured(21_u32, Source::new("uji")?);
    assert!(v.is_available());
    assert_eq!(v.quality(), Some(Quality::Measured));
    assert_eq!(v.source().map(Source::as_str), Some("uji"));
    assert!(v.reason().is_none());
    let dua = v.map(|x| x * 2);
    assert_eq!(dua.value(), Some(&42));
    assert_eq!(dua.quality(), Some(Quality::Measured));
    assert_eq!(dua.source().map(Source::as_str), Some("uji"));

    let a = Value::<u32>::absent(Reason::new("tidak ada")?);
    assert!(!a.is_available());
    assert_eq!(a.reason().map(Reason::as_str), Some("tidak ada"));
    assert!(a.value().is_none());
    assert!(a.quality().is_none());
    assert!(a.source().is_none());

    assert!(Source::new("  ").is_err());
    Ok(())
}

#[test]
fn bagian_tidak_terbaca_wajib_alasan() -> Hasil {
    let kasus_salah = [
        r#"{"status":"unavailable"}"#,
        r#"{"status":"unavailable","reason":""}"#,
        r#"{"status":"unavailable","reason":"  "}"#,
        r#"{"status":"ok"}"#,
        r#"{"status":"ok","reason":"x"}"#,
        r#"{"status":"ok","data":7,"reason":"x"}"#,
        r#"{"status":"unavailable","data":7,"reason":"x"}"#,
        r#"{"status":"rusak","reason":"x"}"#,
        r#"{"status":"rusak","data":7}"#,
    ];
    for teks in kasus_salah {
        assert!(
            serde_json::from_str::<Section<u64>>(teks).is_err(),
            "seharusnya ditolak: {teks}"
        );
    }

    let tersedia: Section<u64> = match serde_json::from_str(r#"{"status":"ok","data":7}"#) {
        Ok(s) => s,
        Err(e) => panic!("bagian sah ditolak: {e}"),
    };
    assert!(tersedia.is_ready());
    assert_eq!(tersedia.data(), Some(&7));
    assert!(tersedia.reason().is_none());

    let gagal: Section<u64> =
        match serde_json::from_str(r#"{"status":"unavailable","reason":"tidak ada"}"#) {
            Ok(s) => s,
            Err(e) => panic!("bagian gagal sah ditolak: {e}"),
        };
    assert!(!gagal.is_ready());
    assert!(gagal.data().is_none());
    assert_eq!(gagal.reason().map(Reason::as_str), Some("tidak ada"));
    Ok(())
}

#[test]
fn snapshot_menolak_skema_atau_versi_salah() -> Hasil {
    let skema_lain = ACUAN.replacen("\"cadiag.snapshot/1\"", "\"cadiag.snapshot/2\"", 1);
    assert_ne!(skema_lain, ACUAN);
    assert!(serde_json::from_str::<Snapshot>(&skema_lain).is_err());

    let versi_kosong = ACUAN.replacen("\"tool_version\": \"0.1.0\"", "\"tool_version\": \"  \"", 1);
    assert_ne!(versi_kosong, ACUAN);
    assert!(serde_json::from_str::<Snapshot>(&versi_kosong).is_err());

    let mesin = MachineId::new("a".repeat(64))?;
    let waktu = Timestamp::new("2026-12-30T08:00:00Z")?;
    assert!(Snapshot::new(mesin, waktu, "  ", false).is_err());
    Ok(())
}

#[test]
fn id_mesin_dan_waktu_divalidasi() {
    assert!(MachineId::new("a".repeat(64)).is_ok());
    assert!(
        MachineId::new("b9c0D1E2F3A4B5C6D7E8F9A0B1C2D3E4F5A6B7C8D9E0F1A2B3C4D5E6F7A8B9C0").is_ok()
    );
    assert!(MachineId::new("123e4567-e89b-12d3-a456-426614174000").is_ok());
    assert!(MachineId::new("pendek").is_err());
    assert!(MachineId::new("g".repeat(64)).is_err());
    assert!(MachineId::new("123e4567e89b12d3a456426614174000").is_err());
    assert!(MachineId::new("123e4567-e89b-12d3-a456-42661417400z").is_err());
    assert!(MachineId::new("").is_err());

    for teks in [
        "2026-12-30T08:00:00Z",
        "2026-12-30T08:00:00z",
        "2026-12-30T08:00:00.123Z",
        "2026-12-30T08:00:00+07:00",
        "2026-12-30T08:00:00-05:30",
        "2026-12-30T08:00:00.5+00:00",
    ] {
        assert!(Timestamp::new(teks).is_ok(), "seharusnya sah: {teks}");
    }
    for teks in [
        "2026-12-30 08:00:00Z",
        "2026-13-30T08:00:00Z",
        "2026-12-00T08:00:00Z",
        "2026-12-32T08:00:00Z",
        "2026-12-30T24:00:00Z",
        "2026-12-30T08:60:00Z",
        "2026-12-30T08:00:00",
        "2026-12-30T08:00:00+0700",
        "2026-12-30T08:00:00+24:00",
        "2026-12-30T08:00:00.Z",
        "2026-12-30T08:00:00.12",
        "kemarin",
        "",
        "2026-12-30X08:00:00Z",
    ] {
        assert!(Timestamp::new(teks).is_err(), "seharusnya ditolak: {teks}");
    }
}

#[test]
fn kolom_baru_diabaikan() -> Hasil {
    let v: Value<u64> = serde_json::from_str(
        r#"{"value":5,"quality":"terukur","source":"CPUID","catatan":"baru"}"#,
    )?;
    assert_eq!(v.value(), Some(&5));

    let bagian: Section<u64> = serde_json::from_str(r#"{"status":"ok","data":7,"ekstra":true}"#)?;
    assert_eq!(bagian.data(), Some(&7));

    let teks = ACUAN.replacen(
        "\"sections\": {",
        "\"sections\": {\n    \"bagian_baru\": {\"status\": \"unavailable\", \"reason\": \"uji\"},",
        1,
    );
    let snap: Snapshot = serde_json::from_str(&teks)?;
    assert!(snap.sections.cpu.is_some());
    Ok(())
}

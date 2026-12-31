//! Uji sensor Windows nyata tanpa driver (CD-016).
//!
//! Membaca bagian `sensors` dari mesin ini. Yang diperiksa hanya sifat yang
//! harus benar di PC Windows mana pun: setiap medan kosong membawa alasan,
//! setiap nilai membawa mutu dan sumber, suhu ACPI berlabel ACPI, dan nilai
//! yang tidak ada tidak pernah menjadi nol. Angka suhu ACPI dibandingkan
//! dengan alat OS ada di bukti tugas, bukan di uji ini (bisa berbeda antar PC).

#![cfg(target_os = "windows")]

use cadiag_model::{Quality, Value};
use cadiag_sensors::baca;

type Galat = Box<dyn std::error::Error>;

/// Alasan nilai tidak tersedia; kosong bila nilainya ada.
fn alasan_kosong<T>(v: &Value<T>) -> String {
    match v {
        Value::Absent { reason } => reason.as_str().to_string(),
        Value::Present { .. } => String::new(),
    }
}

#[test]
fn sensor_windows_nyata_setiap_kosong_beralasan() -> Result<(), Galat> {
    let sensors = match baca() {
        Ok(sensors) => sensors,
        Err(galat) => {
            // Mesin tanpa zona termal ACPI dan tanpa GPU NVIDIA wajar gagal;
            // alasannya harus menyebut apa yang tidak terbaca.
            let teks = galat.as_str();
            assert!(
                teks.contains("ACPI") || teks.contains("suhu") || teks.contains("sensor"),
                "alasan galat: {teks}"
            );
            return Ok(());
        }
    };

    // Kipas, tegangan, dan throttling tanpa driver tidak punya API resmi:
    // harus `tidak tersedia` dengan alasan, bukan nol dan bukan sehat.
    for (nama, alasan) in [
        ("kipas", alasan_kosong(&sensors.fans)),
        ("tegangan", alasan_kosong(&sensors.voltages)),
        ("throttling", alasan_kosong(&sensors.throttling)),
    ] {
        assert!(!alasan.is_empty(), "{nama} kosong tanpa alasan");
        assert!(
            alasan.contains("PawnIO") || alasan.contains("driver"),
            "{nama}: {alasan}"
        );
    }

    let daftar = match &sensors.temperatures {
        Value::Present { value, quality, .. } => {
            assert_eq!(*quality, Quality::Reported, "mutu daftar suhu");
            value
        }
        Value::Absent { reason } => {
            return Err(format!("suhu tidak tersedia padahal bagian terbaca: {reason}").into());
        }
    };
    assert!(
        !daftar.is_empty(),
        "daftar suhu kosong padahal bagian terbaca"
    );
    assert!(
        daftar
            .iter()
            .any(|r| r.label.value().is_some_and(|l| l.contains("ACPI"))),
        "harus ada bacaan berlabel ACPI"
    );
    assert!(
        daftar
            .iter()
            .any(|r| r.label.value().is_some_and(|l| l.contains("PawnIO"))),
        "harus ada bacaan berlabel PawnIO (beralasan bila PawnIO tidak terpasang)"
    );
    if let Some(pawnio) = daftar
        .iter()
        .find(|r| r.label.value().is_some_and(|l| l.contains("PawnIO")))
        && let Value::Absent { reason } = &pawnio.celsius
        && reason.as_str().contains("tidak terpasang")
    {
        assert!(
            reason.as_str().contains("https://pawnio.eu"),
            "alasan tanpa PawnIO harus memuat situs resmi: {}",
            reason.as_str()
        );
    }

    let mut terbaca = 0usize;
    for r in daftar {
        let label = r.label.value().cloned().unwrap_or_default();
        assert!(!label.is_empty(), "label suhu kosong");
        if let Some(celsius) = r.celsius.value() {
            terbaca += 1;
            assert!(
                (-40.0..=150.0).contains(celsius),
                "suhu di luar rentang wajar ({label}): {celsius}"
            );
            assert_eq!(r.celsius.quality(), Some(Quality::Reported), "{label}");
            assert!(r.celsius.source().is_some(), "sumber kosong: {label}");
        } else {
            let alasan = alasan_kosong(&r.celsius);
            assert!(!alasan.is_empty(), "nilai kosong tanpa alasan: {label}");
        }
    }
    assert!(terbaca > 0, "bagian terbaca tanpa satu pun nilai suhu");

    // Suhu ACPI, bila ada, wajib berlabel bahwa itu ACPI dan bukan suhu CPU.
    if let Some(acpi) = daftar
        .iter()
        .find(|r| r.label.value().is_some_and(|l| l.contains("ACPI")))
        && acpi.celsius.is_available()
    {
        let label = acpi.label.value().cloned().unwrap_or_default();
        assert!(label.contains("bukan pengganti suhu CPU"), "label: {label}");
        let sumber = acpi.celsius.source().map(|s| s.as_str().to_string());
        assert!(
            sumber
                .as_deref()
                .is_some_and(|s| s.contains("Thermal Zone Information")),
            "sumber ACPI: {sumber:?}"
        );
    }
    Ok(())
}

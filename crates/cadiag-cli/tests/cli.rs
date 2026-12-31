//! Uji CLI lewat binary `cadiag` sungguhan: keluaran JSON, bahasa, dan kode
//! keluar.

use std::error::Error;
use std::process::Command;

type Galat = Box<dyn Error>;

struct Hasil {
    kode: Option<i32>,
    out: String,
    err: String,
}

fn jalankan(args: &[&str]) -> Result<Hasil, Galat> {
    jalankan_dengan_env(args, &[])
}

/// Menjalankan binary dengan lingkungan bahasa yang bersih; `env` menambah
/// variabel bila perlu.
fn jalankan_dengan_env(args: &[&str], env: &[(&str, &str)]) -> Result<Hasil, Galat> {
    let mut perintah = Command::new(env!("CARGO_BIN_EXE_cadiag"));
    perintah
        .args(args)
        .env_remove("CADIAG_LANG")
        .env_remove("LANG")
        .env_remove("LC_ALL");
    for (nama, nilai) in env {
        perintah.env(nama, nilai);
    }
    let keluaran = perintah.output()?;
    Ok(Hasil {
        kode: keluaran.status.code(),
        out: String::from_utf8_lossy(&keluaran.stdout).into_owned(),
        err: String::from_utf8_lossy(&keluaran.stderr).into_owned(),
    })
}

fn nilai_json(hasil: &Hasil) -> Result<serde_json::Value, Galat> {
    Ok(serde_json::from_str(&hasil.out)?)
}

const BAGIAN: [&str; 11] = [
    "cpu", "ram", "board", "gpu", "storage", "battery", "ports", "sensors", "software", "os",
    "crash",
];

const AGEN_BELUM_TERDAFTAR: [&[&str]; 2] = [&["agent", "status"], &["agent", "run"]];

fn folder_sementara(nama: &str) -> Result<String, Galat> {
    let folder = std::env::temp_dir().join(format!(
        "cadiag-cli-uji-{nama}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::create_dir_all(&folder)?;
    Ok(folder.to_string_lossy().into_owned())
}

fn hapus_folder(folder: &str) {
    let _ = std::fs::remove_dir_all(folder);
}

const PERINTAH_PRO: [&[&str]; 7] = [
    &["report"],
    &["history"],
    &["crash"],
    &["verify-hw"],
    &["ai"],
    &["test", "ram"],
    &["test", "speed"],
];

#[test]
fn bantuan_dan_versi_keluar_0() -> Result<(), Galat> {
    let bantuan = jalankan(&["--help"])?;
    assert_eq!(bantuan.kode, Some(0));
    assert!(bantuan.out.contains("Usage"));
    for perintah in [
        "summary",
        "test",
        "inspect",
        "report",
        "verify-hw",
        "agent",
        "tui",
        "doctor",
    ] {
        assert!(
            bantuan.out.contains(perintah),
            "bantuan tidak menyebut {perintah}"
        );
    }

    let versi = jalankan(&["--version"])?;
    assert_eq!(versi.kode, Some(0));
    assert!(versi.out.contains(env!("CARGO_PKG_VERSION")));
    Ok(())
}

#[test]
fn bantuan_ikut_bahasa_pilihan() -> Result<(), Galat> {
    let id = jalankan(&["--lang", "id", "--help"])?;
    assert_eq!(id.kode, Some(0));
    assert!(id.out.contains("Diagnosa hardware"));
    assert!(id.out.contains("Keluaran JSON"));

    let en = jalankan(&["--lang", "en", "--help"])?;
    assert_eq!(en.kode, Some(0));
    assert!(en.out.contains("Hardware diagnostics"));
    assert!(en.out.contains("Machine-readable JSON"));
    assert!(!en.out.contains("Keluaran JSON"));
    Ok(())
}

/// Doctor boleh keluar 0 (bagian yang punya pembaca terbaca) atau 3 (ada
/// bagian yang butuh hak administrator, misalnya tabel DMI di Linux tanpa root).
fn kode_doctor(kode: Option<i32>) -> bool {
    matches!(kode, Some(0) | Some(3))
}

#[test]
fn doctor_manusia_menyebut_sebelas_bagian_dan_status() -> Result<(), Galat> {
    let hasil = jalankan(&["--lang", "id", "doctor"])?;
    assert!(kode_doctor(hasil.kode), "kode doctor {:?}", hasil.kode);
    assert!(hasil.err.is_empty());
    assert!(hasil.out.contains("Hak administrator:"));
    assert!(hasil.out.contains("Bahasa: Indonesia (id)"));
    assert!(hasil.out.contains("dari 11 bagian"));
    for bagian in BAGIAN {
        assert!(hasil.out.contains(bagian), "doctor tidak menyebut {bagian}");
    }
    // Sejak CD-007, CPU dan OS terbaca di Windows dan Linux.
    assert!(
        hasil
            .out
            .lines()
            .any(|b| b.starts_with("cpu") && b.contains("terbaca")),
        "cpu harus terbaca:\n{}",
        hasil.out
    );
    assert!(
        hasil
            .out
            .lines()
            .any(|b| b.starts_with("os") && b.contains("terbaca")),
        "os harus terbaca:\n{}",
        hasil.out
    );
    Ok(())
}

#[test]
fn doctor_json_terurai_dan_lengkap() -> Result<(), Galat> {
    let hasil = jalankan(&["--lang", "id", "doctor", "--json"])?;
    assert!(kode_doctor(hasil.kode), "kode doctor {:?}", hasil.kode);
    assert!(hasil.err.is_empty());
    let nilai = nilai_json(&hasil)?;
    assert_eq!(
        nilai.get("schema").and_then(|v| v.as_str()),
        Some("cadiag.doctor/1")
    );
    assert_eq!(
        nilai.get("tool_version").and_then(|v| v.as_str()),
        Some(env!("CARGO_PKG_VERSION"))
    );
    assert_eq!(nilai.get("language").and_then(|v| v.as_str()), Some("id"));
    assert!(nilai.get("elevated").and_then(|v| v.as_bool()).is_some());

    let ringkasan = nilai.get("summary");
    let terbaca = ringkasan
        .and_then(|v| v.get("readable"))
        .and_then(|v| v.as_u64())
        .unwrap_or(0);
    let tidak = ringkasan
        .and_then(|v| v.get("unavailable"))
        .and_then(|v| v.as_u64())
        .unwrap_or(0);
    assert_eq!(terbaca + tidak, BAGIAN.len() as u64);
    assert!(terbaca >= 2, "cpu dan os minimal terbaca, dapat {terbaca}");

    let bagian = nilai
        .get("sections")
        .and_then(|v| v.as_array())
        .ok_or("sections bukan array")?;
    assert_eq!(bagian.len(), BAGIAN.len());
    for (entri, nama) in bagian.iter().zip(BAGIAN) {
        assert_eq!(entri.get("name").and_then(|v| v.as_str()), Some(nama));
        let status = entri.get("status").and_then(|v| v.as_str()).unwrap_or("");
        assert!(
            status == "ok" || status == "unavailable",
            "status {nama}: {status}"
        );
    }
    let cari = |nama: &str| -> Option<&serde_json::Value> {
        bagian
            .iter()
            .find(|e| e.get("name").and_then(|v| v.as_str()) == Some(nama))
    };
    assert_eq!(
        cari("cpu")
            .and_then(|e| e.get("status"))
            .and_then(|v| v.as_str()),
        Some("ok")
    );
    assert_eq!(
        cari("os")
            .and_then(|e| e.get("status"))
            .and_then(|v| v.as_str()),
        Some("ok")
    );
    assert_eq!(
        cari("gpu")
            .and_then(|e| e.get("status"))
            .and_then(|v| v.as_str()),
        Some("ok"),
        "gpu harus terbaca sejak CD-008"
    );
    assert_eq!(
        cari("battery")
            .and_then(|e| e.get("status"))
            .and_then(|v| v.as_str()),
        Some("ok"),
        "battery harus terbaca sejak CD-009"
    );
    assert_eq!(
        cari("ports")
            .and_then(|e| e.get("status"))
            .and_then(|v| v.as_str()),
        Some("ok"),
        "ports harus terbaca sejak CD-010"
    );
    assert_eq!(
        cari("software")
            .and_then(|e| e.get("status"))
            .and_then(|v| v.as_str()),
        Some("ok"),
        "software harus terbaca sejak CD-014"
    );
    // Sejak CD-023 storage punya pembaca (ca-storage): terbaca, atau
    // unavailable dengan alasan nyata (bukan lagi "belum ada pembaca").
    let storage = cari("storage").ok_or("bagian storage harus ada")?;
    let storage_status = storage
        .get("status")
        .and_then(|v| v.as_str())
        .unwrap_or_default();
    assert!(
        storage_status == "ok" || storage_status == "unavailable",
        "status storage: {storage_status}"
    );
    if storage_status == "unavailable" {
        let alasan = storage
            .get("reason")
            .and_then(|v| v.as_str())
            .unwrap_or_default();
        assert!(!alasan.is_empty());
        assert_ne!(alasan, "belum ada pembaca untuk bagian ini");
    }
    assert_eq!(
        cari("crash")
            .and_then(|e| e.get("status"))
            .and_then(|v| v.as_str()),
        Some("unavailable")
    );
    assert_eq!(
        cari("crash")
            .and_then(|e| e.get("reason"))
            .and_then(|v| v.as_str()),
        Some("belum ada pembaca untuk bagian ini")
    );
    Ok(())
}

#[test]
fn doctor_json_bahasa_inggris() -> Result<(), Galat> {
    let hasil = jalankan(&["doctor", "--json", "--lang=EN"])?;
    assert!(kode_doctor(hasil.kode));
    let nilai = nilai_json(&hasil)?;
    assert_eq!(nilai.get("language").and_then(|v| v.as_str()), Some("en"));
    let crash = nilai
        .get("sections")
        .and_then(|v| v.as_array())
        .and_then(|a| {
            a.iter()
                .find(|e| e.get("name").and_then(|v| v.as_str()) == Some("crash"))
        });
    assert_eq!(
        crash.and_then(|v| v.get("reason")).and_then(|v| v.as_str()),
        Some("no reader for this section yet")
    );
    Ok(())
}

#[test]
fn perintah_pro_keluar_4_dan_menyebut_lisensi() -> Result<(), Galat> {
    for perintah in PERINTAH_PRO {
        let mut args = perintah.to_vec();
        args.push("--json");
        let hasil = jalankan(&args)?;
        assert_eq!(hasil.kode, Some(4), "{perintah:?} harus keluar 4");
        let nilai = nilai_json(&hasil)?;
        assert_eq!(nilai.get("ok").and_then(|v| v.as_bool()), Some(false));
        assert_eq!(nilai.get("exit_code").and_then(|v| v.as_u64()), Some(4));
        let nama = perintah.join(" ");
        assert_eq!(
            nilai.get("command").and_then(|v| v.as_str()),
            Some(nama.as_str())
        );
        assert_eq!(
            nilai
                .get("error")
                .and_then(|v| v.get("code"))
                .and_then(|v| v.as_str()),
            Some("butuh_lisensi")
        );

        let mut manusia_args = perintah.to_vec();
        manusia_args.extend(["--lang", "id"]);
        let manusia = jalankan(&manusia_args)?;
        assert_eq!(manusia.kode, Some(4));
        assert!(manusia.out.is_empty());
        assert!(manusia.err.contains("paket Pro"));
    }
    Ok(())
}

#[test]
fn perintah_agen_belum_terdaftar_keluar_10_dan_json() -> Result<(), Galat> {
    let folder = folder_sementara("belum")?;
    for perintah in AGEN_BELUM_TERDAFTAR {
        let (nama, sub) = match perintah {
            [a, b] => (*a, *b),
            _ => return Err("entri perintah agen uji harus dua kata".into()),
        };
        let mut args = perintah.to_vec();
        args.extend(["--data-dir", folder.as_str(), "--json"]);
        let hasil = jalankan(&args)?;
        assert_eq!(hasil.kode, Some(10), "{perintah:?} harus keluar 10");
        let nilai = nilai_json(&hasil)?;
        assert_eq!(nilai.get("exit_code").and_then(|v| v.as_u64()), Some(10));
        assert_eq!(
            nilai
                .get("error")
                .and_then(|v| v.get("code"))
                .and_then(|v| v.as_str()),
            Some("belum_terdaftar")
        );

        let manusia = jalankan(&[nama, sub, "--data-dir", folder.as_str(), "--lang", "id"])?;
        assert_eq!(manusia.kode, Some(10));
        assert!(manusia.out.is_empty());
        assert!(
            manusia.err.contains("belum terdaftar"),
            "{perintah:?}: {}",
            manusia.err
        );
    }

    // Token pendaftaran rusak ditolak jujur sebelum menyentuh jaringan.
    let enroll = jalankan(&[
        "--json",
        "agent",
        "enroll",
        "bukan-token",
        "--data-dir",
        folder.as_str(),
    ])?;
    assert_eq!(enroll.kode, Some(10));
    let nilai = nilai_json(&enroll)?;
    assert_eq!(
        nilai
            .get("error")
            .and_then(|v| v.get("code"))
            .and_then(|v| v.as_str()),
        Some("token_tidak_sah")
    );
    hapus_folder(&folder);
    Ok(())
}

#[test]
fn perintah_asing_dan_bendera_salah_keluar_10() -> Result<(), Galat> {
    let asing = jalankan(&["tidak-ada"])?;
    assert_eq!(asing.kode, Some(10));
    assert!(asing.out.is_empty());
    assert!(!asing.err.is_empty());

    let bendera = jalankan(&["doctor", "--tidak-ada"])?;
    assert_eq!(bendera.kode, Some(10));
    assert!(!bendera.err.is_empty());

    let bahasa_salah = jalankan(&["--lang", "fr", "doctor"])?;
    assert_eq!(bahasa_salah.kode, Some(10));
    assert!(!bahasa_salah.err.is_empty());

    let tanpa_sub = jalankan(&["test"])?;
    assert_eq!(tanpa_sub.kode, Some(10));

    let agen_kosong = jalankan(&["agent"])?;
    assert_eq!(agen_kosong.kode, Some(10));
    Ok(())
}

#[test]
fn perintah_asing_dengan_json_tetap_satu_dokumen_json() -> Result<(), Galat> {
    let hasil = jalankan(&["--json", "tidak-ada"])?;
    assert_eq!(hasil.kode, Some(10));
    let nilai = nilai_json(&hasil)?;
    assert_eq!(
        nilai.get("schema").and_then(|v| v.as_str()),
        Some("cadiag.cli.error/1")
    );
    assert_eq!(
        nilai
            .get("error")
            .and_then(|v| v.get("code"))
            .and_then(|v| v.as_str()),
        Some("argumen_tidak_valid")
    );
    assert!(!hasil.err.is_empty());
    Ok(())
}

#[test]
fn tanpa_argumen_keluar_10_dan_bantuan_di_stdout() -> Result<(), Galat> {
    let hasil = jalankan(&[])?;
    assert_eq!(hasil.kode, Some(10));
    assert!(hasil.out.contains("Usage"));
    assert!(hasil.err.contains("no command given"));
    Ok(())
}

#[test]
fn bahasa_lingkungan_dipakai_tanpa_bendera() -> Result<(), Galat> {
    let hasil = jalankan_dengan_env(&[], &[("CADIAG_LANG", "id")])?;
    assert_eq!(hasil.kode, Some(10));
    assert!(hasil.err.contains("perintah belum disebut"));

    let doctor = jalankan_dengan_env(&["doctor"], &[("LANG", "id_ID.UTF-8")])?;
    assert!(kode_doctor(doctor.kode), "kode doctor {:?}", doctor.kode);
    assert!(doctor.out.contains("Hak administrator:"));
    Ok(())
}

#[test]
fn cpu_json_terurai_dan_berisi_data_nyata() -> Result<(), Galat> {
    let hasil = jalankan(&["cpu", "--json"])?;
    assert_eq!(hasil.kode, Some(0), "cpu harus terbaca: {:?}", hasil.err);
    assert!(hasil.err.is_empty());
    let nilai = nilai_json(&hasil)?;
    assert_eq!(
        nilai.get("schema").and_then(|v| v.as_str()),
        Some("cadiag.section/1")
    );
    assert_eq!(nilai.get("section").and_then(|v| v.as_str()), Some("cpu"));
    assert_eq!(nilai.get("status").and_then(|v| v.as_str()), Some("ok"));
    let data = nilai.get("data").ok_or("data cpu tidak ada")?;
    let vendor = data
        .get("vendor")
        .and_then(|v| v.get("value"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    assert!(!vendor.is_empty(), "vendor harus terisi");
    assert_eq!(
        data.get("vendor")
            .and_then(|v| v.get("quality"))
            .and_then(|v| v.as_str()),
        Some("dilaporkan")
    );
    assert_eq!(
        data.get("logical_cores")
            .and_then(|v| v.get("quality"))
            .and_then(|v| v.as_str()),
        Some("terukur")
    );
    let inti = data
        .get("physical_cores")
        .and_then(|v| v.get("value"))
        .and_then(|v| v.as_u64())
        .unwrap_or(0);
    assert!(inti >= 1);
    let fitur = data
        .get("instruction_sets")
        .and_then(|v| v.get("value"))
        .and_then(|v| v.as_array())
        .ok_or("instruction_sets bukan array")?;
    assert!(fitur.iter().any(|f| f.as_str() == Some("sse2")));
    Ok(())
}

#[test]
fn ram_json_dugaan_channel_selalu_perkiraan() -> Result<(), Galat> {
    let hasil = jalankan(&["ram", "--json"])?;
    assert!(
        matches!(hasil.kode, Some(0) | Some(3)),
        "kode ram {:?}: {}",
        hasil.kode,
        hasil.err
    );
    let nilai = nilai_json(&hasil)?;
    assert_eq!(nilai.get("section").and_then(|v| v.as_str()), Some("ram"));
    if hasil.kode == Some(0) {
        let data = nilai.get("data").ok_or("data ram tidak ada")?;
        let channel = data.get("channels_estimated").ok_or("channels tidak ada")?;
        if channel.get("value").and_then(|v| v.as_u64()).is_some() {
            assert_eq!(
                channel.get("quality").and_then(|v| v.as_str()),
                Some("perkiraan"),
                "jumlah channel harus selalu perkiraan"
            );
        }
    }
    Ok(())
}

#[test]
fn summary_json_memuat_lima_bagian() -> Result<(), Galat> {
    let hasil = jalankan(&["summary", "--json", "--lang", "en"])?;
    assert!(
        matches!(hasil.kode, Some(0) | Some(1) | Some(3)),
        "kode summary {:?}",
        hasil.kode
    );
    let nilai = nilai_json(&hasil)?;
    assert_eq!(
        nilai.get("schema").and_then(|v| v.as_str()),
        Some("cadiag.summary/1")
    );
    assert_eq!(nilai.get("language").and_then(|v| v.as_str()), Some("en"));
    let bagian = nilai
        .get("sections")
        .and_then(|v| v.as_object())
        .ok_or("sections bukan objek")?;
    for nama in ["cpu", "ram", "board", "gpu", "os"] {
        let isi = bagian.get(nama).ok_or("bagian tidak ada")?;
        let status = isi.get("status").and_then(|v| v.as_str()).unwrap_or("");
        assert!(
            status == "ok" || status == "unavailable",
            "{nama}: {status}"
        );
    }
    assert_eq!(
        bagian
            .get("cpu")
            .and_then(|v| v.get("status"))
            .and_then(|v| v.as_str()),
        Some("ok")
    );
    assert_eq!(
        bagian
            .get("os")
            .and_then(|v| v.get("status"))
            .and_then(|v| v.as_str()),
        Some("ok")
    );
    assert_eq!(
        bagian
            .get("gpu")
            .and_then(|v| v.get("status"))
            .and_then(|v| v.as_str()),
        Some("ok"),
        "gpu harus terbaca sejak CD-008"
    );
    Ok(())
}

#[test]
fn gpu_json_terurai_dan_berisi_data_nyata() -> Result<(), Galat> {
    let hasil = jalankan(&["gpu", "--json"])?;
    assert_eq!(hasil.kode, Some(0), "gpu harus terbaca: {:?}", hasil.err);
    assert!(hasil.err.is_empty());
    let nilai = nilai_json(&hasil)?;
    assert_eq!(
        nilai.get("schema").and_then(|v| v.as_str()),
        Some("cadiag.section/1")
    );
    assert_eq!(nilai.get("section").and_then(|v| v.as_str()), Some("gpu"));
    assert_eq!(nilai.get("status").and_then(|v| v.as_str()), Some("ok"));
    let data = nilai.get("data").ok_or("data gpu tidak ada")?;
    let adaptor = data
        .get("adapters")
        .and_then(|v| v.get("value"))
        .and_then(|v| v.as_array())
        .ok_or("adapters bukan array")?;
    assert!(!adaptor.is_empty(), "adaptor grafis harus ada");
    let nama = adaptor
        .first()
        .and_then(|a| a.get("name"))
        .and_then(|v| v.get("value"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    assert!(!nama.is_empty(), "nama adaptor harus terisi");
    let monitor = data
        .get("monitors")
        .and_then(|v| v.get("value"))
        .and_then(|v| v.as_array())
        .ok_or("monitors bukan array")?;
    assert!(!monitor.is_empty(), "monitor harus terdeteksi");
    let resolusi = monitor
        .iter()
        .filter_map(|m| {
            let x = m.get("resolution_x")?.get("value")?.as_u64()?;
            let y = m.get("resolution_y")?.get("value")?.as_u64()?;
            Some((x, y))
        })
        .next();
    let (x, y) = resolusi.ok_or("minimal satu monitor harus punya resolusi")?;
    assert!(x >= 640 && y >= 480, "resolusi tidak wajar: {x}x{y}");
    let gamut = monitor
        .iter()
        .filter_map(|m| m.get("gamut_claim")?.get("value")?.as_str())
        .next()
        .unwrap_or("");
    assert!(!gamut.is_empty(), "klaim gamut harus terisi");
    assert_eq!(
        monitor
            .first()
            .and_then(|m| m.get("gamut_claim"))
            .and_then(|v| v.get("quality"))
            .and_then(|v| v.as_str()),
        Some("dilaporkan"),
        "klaim gamut harus bermutu dilaporkan"
    );
    Ok(())
}

#[test]
fn battery_json_terurai_dan_berisi_data_nyata() -> Result<(), Galat> {
    let hasil = jalankan(&["battery", "--json", "--lang", "en"])?;
    assert_eq!(
        hasil.kode,
        Some(0),
        "battery harus terbaca: {:?}",
        hasil.err
    );
    assert!(hasil.err.is_empty());
    let nilai = nilai_json(&hasil)?;
    assert_eq!(
        nilai.get("schema").and_then(|v| v.as_str()),
        Some("cadiag.section/1")
    );
    assert_eq!(
        nilai.get("section").and_then(|v| v.as_str()),
        Some("battery")
    );
    assert_eq!(nilai.get("status").and_then(|v| v.as_str()), Some("ok"));
    let data = nilai.get("data").ok_or("data battery tidak ada")?;
    for medan in [
        "name",
        "design_mwh",
        "full_mwh",
        "wear_percent",
        "cycles",
        "power_rate_mw",
    ] {
        assert!(data.get(medan).is_some(), "{medan} harus ada");
    }
    // PC uji punya baterai: nama, kapasitas, dan keausan terbaca.
    let nama = data
        .pointer("/name/value")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    assert!(!nama.is_empty(), "nama baterai harus terisi: {}", hasil.out);
    let desain = data
        .pointer("/design_mwh/value")
        .and_then(|v| v.as_u64())
        .ok_or("kapasitas desain harus terisi")?;
    let penuh = data
        .pointer("/full_mwh/value")
        .and_then(|v| v.as_u64())
        .ok_or("kapasitas penuh harus terisi")?;
    assert!(desain > 0 && penuh > 0, "desain {desain}, penuh {penuh}");
    let aus = data
        .pointer("/wear_percent/value")
        .and_then(|v| v.as_f64())
        .ok_or("keausan harus terisi")?;
    let harapan = (1.0 - penuh as f64 / desain as f64) * 100.0;
    assert!(
        (aus - harapan).abs() < 0.05,
        "keausan {aus} harus sama dengan rumus {harapan}"
    );
    assert_eq!(
        data.pointer("/wear_percent/quality")
            .and_then(|v| v.as_str()),
        Some("perkiraan"),
        "keausan adalah nilai perkiraan"
    );
    Ok(())
}

#[test]
fn battery_manusia_mengikuti_bahasa() -> Result<(), Galat> {
    let id = jalankan(&["--lang", "id", "battery"])?;
    assert_eq!(id.kode, Some(0), "battery id: {:?}", id.err);
    assert!(id.out.contains("Kapasitas desain:"));
    assert!(id.out.contains("Keausan:"));
    assert!(id.out.contains("Siklus:"));
    assert!(id.out.contains("Laju daya:"));
    let en = jalankan(&["--lang", "en", "battery"])?;
    assert_eq!(en.kode, Some(0), "battery en: {:?}", en.err);
    assert!(en.out.contains("Design capacity:"));
    assert!(en.out.contains("Wear:"));
    assert!(en.out.contains("Cycle count:"));
    assert!(en.out.contains("Power rate:"));
    Ok(())
}

#[test]
fn ports_json_terurai_dan_berisi_data_nyata() -> Result<(), Galat> {
    let hasil = jalankan(&["ports", "--json", "--lang", "en"])?;
    assert_eq!(hasil.kode, Some(0), "ports harus terbaca: {:?}", hasil.err);
    assert!(hasil.err.is_empty());
    let nilai = nilai_json(&hasil)?;
    assert_eq!(
        nilai.get("schema").and_then(|v| v.as_str()),
        Some("cadiag.section/1")
    );
    assert_eq!(nilai.get("section").and_then(|v| v.as_str()), Some("ports"));
    assert_eq!(nilai.get("status").and_then(|v| v.as_str()), Some("ok"));
    let data = nilai.get("data").ok_or("data ports tidak ada")?;
    for medan in [
        "network_adapters",
        "usb_devices",
        "pci_devices",
        "bluetooth",
    ] {
        assert!(data.get(medan).is_some(), "{medan} harus ada");
    }

    let adaptor = data
        .pointer("/network_adapters/value")
        .and_then(|v| v.as_array())
        .ok_or("network_adapters harus berupa daftar")?;
    assert!(!adaptor.is_empty(), "harus ada adaptor jaringan");
    for satu in adaptor {
        for medan in ["link_speed_mbps", "max_speed_mbps"] {
            let v = satu.get(medan).ok_or("medan kecepatan tidak ada")?;
            assert!(
                v.get("value").is_some() || v.get("reason").is_some(),
                "{medan} harus berisi nilai atau alasan"
            );
        }
    }
    assert!(
        adaptor.iter().any(|a| a
            .pointer("/max_speed_mbps/value")
            .and_then(|v| v.as_u64())
            .is_some_and(|m| m >= 100)),
        "satu adaptor kabel harus punya kecepatan maksimum dari driver"
    );
    assert!(
        adaptor
            .iter()
            .any(|a| a.pointer("/wireless/value").and_then(|v| v.as_bool()) == Some(true)),
        "satu adaptor harus ditandai nirkabel"
    );

    let usb = data
        .pointer("/usb_devices/value")
        .and_then(|v| v.as_array())
        .ok_or("usb_devices harus berupa daftar")?;
    assert!(!usb.is_empty(), "harus ada perangkat USB");
    assert!(
        usb.iter().any(|u| u
            .pointer("/speed_mbps/value")
            .and_then(|v| v.as_u64())
            .is_some()),
        "satu perangkat USB harus punya kecepatan dari hub"
    );
    assert!(
        usb.iter().any(|u| u.pointer("/vendor_id/value").is_some()),
        "satu perangkat USB harus punya VID"
    );

    let pci = data
        .pointer("/pci_devices/value")
        .and_then(|v| v.as_array())
        .ok_or("pci_devices harus berupa daftar")?;
    assert!(!pci.is_empty(), "harus ada perangkat PCI");
    assert!(
        pci.iter()
            .any(|p| p.pointer("/device_id/value").is_some() && p.pointer("/name/value").is_some()),
        "satu perangkat PCI harus punya nama dan DID"
    );
    Ok(())
}

#[test]
fn ports_manusia_mengikuti_bahasa() -> Result<(), Galat> {
    let id = jalankan(&["--lang", "id", "ports"])?;
    assert_eq!(id.kode, Some(0), "ports id: {:?}", id.err);
    assert!(id.out.contains("Jaringan ("));
    assert!(id.out.contains("Kecepatan saat ini:"));
    assert!(id.out.contains("Kecepatan maksimum:"));
    assert!(id.out.contains("USB ("));
    assert!(id.out.contains("PCI ("));
    let en = jalankan(&["--lang", "en", "ports"])?;
    assert_eq!(en.kode, Some(0), "ports en: {:?}", en.err);
    assert!(en.out.contains("Network ("));
    assert!(en.out.contains("Current link speed:"));
    assert!(en.out.contains("Maximum link speed:"));
    assert!(en.out.contains("Bluetooth"));
    Ok(())
}

#[test]
fn software_json_terurai_dan_berisi_data_nyata() -> Result<(), Galat> {
    let hasil = jalankan(&["software", "--json", "--lang", "en"])?;
    assert_eq!(
        hasil.kode,
        Some(0),
        "software harus terbaca: {:?}",
        hasil.err
    );
    assert!(hasil.err.is_empty());
    let nilai = nilai_json(&hasil)?;
    assert_eq!(
        nilai.get("schema").and_then(|v| v.as_str()),
        Some("cadiag.section/1")
    );
    assert_eq!(
        nilai.get("section").and_then(|v| v.as_str()),
        Some("software")
    );
    assert_eq!(nilai.get("status").and_then(|v| v.as_str()), Some("ok"));
    let data = nilai.get("data").ok_or("data software tidak ada")?;
    for medan in ["installed", "drivers", "pending_updates"] {
        assert!(data.get(medan).is_some(), "{medan} harus ada");
    }

    let aplikasi = data
        .pointer("/installed/value")
        .and_then(|v| v.as_array())
        .ok_or("installed harus berupa daftar")?;
    assert!(
        aplikasi.len() > 1,
        "aplikasi terpasang harus terbaca, dapat {}",
        aplikasi.len()
    );
    for satu in aplikasi {
        assert!(
            satu.pointer("/name/value")
                .and_then(|v| v.as_str())
                .is_some(),
            "setiap aplikasi harus punya nama"
        );
        let versi = satu.get("version");
        let pembuat = satu.get("publisher");
        for medan in [versi, pembuat] {
            let v = medan.ok_or("medan aplikasi tidak ada")?;
            assert!(
                v.get("value").is_some() || v.get("reason").is_some(),
                "versi/pembuat harus berisi nilai atau alasan"
            );
        }
    }

    let driver = data
        .pointer("/drivers/value")
        .and_then(|v| v.as_array())
        .ok_or("drivers harus berupa daftar")?;
    assert!(!driver.is_empty(), "driver harus terbaca");
    assert!(
        driver.iter().any(|d| d
            .pointer("/version/value")
            .and_then(|v| v.as_str())
            .is_some()),
        "satu driver harus punya versi"
    );

    // Kunci produk tidak boleh pernah muncul di keluaran.
    for terlarang in [
        "ProductKey",
        "DigitalProductId",
        "product key",
        "Win32_Product",
    ] {
        assert!(
            !hasil.out.contains(terlarang),
            "keluaran memuat {terlarang}"
        );
    }
    Ok(())
}

#[test]
fn software_manusia_mengikuti_bahasa() -> Result<(), Galat> {
    let id = jalankan(&["--lang", "id", "software"])?;
    assert_eq!(id.kode, Some(0), "software id: {:?}", id.err);
    assert!(id.out.contains("Aplikasi terpasang ("));
    assert!(id.out.contains("Driver ("));
    assert!(id.out.contains("Update tertunda"));
    assert!(id.out.contains("| versi: "));
    let en = jalankan(&["--lang", "en", "software"])?;
    assert_eq!(en.kode, Some(0), "software en: {:?}", en.err);
    assert!(en.out.contains("Installed applications ("));
    assert!(en.out.contains("Drivers ("));
    assert!(en.out.contains("Pending updates"));
    assert!(en.out.contains("| version: "));
    Ok(())
}

#[test]
fn sensors_json_terurai_dan_platform_benar() -> Result<(), Galat> {
    let hasil = jalankan(&["sensors", "--json", "--lang", "en"])?;
    assert!(hasil.err.is_empty(), "sensors stderr: {}", hasil.err);
    let nilai = nilai_json(&hasil)?;
    assert_eq!(
        nilai.get("schema").and_then(|v| v.as_str()),
        Some("cadiag.section/1")
    );
    assert_eq!(
        nilai.get("section").and_then(|v| v.as_str()),
        Some("sensors")
    );
    if cfg!(target_os = "linux") {
        assert_eq!(
            nilai.get("status").and_then(|v| v.as_str()),
            Some("ok"),
            "di Linux hwmon harus terbaca"
        );
        assert_eq!(hasil.kode, Some(0));
    } else if cfg!(target_os = "windows") {
        // Di Windows tanpa driver: ACPI (PDH) dan NVML; atau `unavailable`
        // dengan alasan bila mesin tidak punya zona termal ACPI.
        let status = nilai
            .get("status")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
        assert!(
            status == "ok" || status == "unavailable",
            "status: {status}"
        );
        if status == "ok" {
            assert_eq!(hasil.kode, Some(0));
            let data = nilai.get("data").ok_or("data harus ada")?;
            let suhu = data.get("temperatures").ok_or("temperatures harus ada")?;
            let daftar = suhu
                .get("value")
                .and_then(|v| v.as_array())
                .ok_or("daftar suhu harus ada")?;
            assert!(
                daftar.iter().any(|r| r
                    .get("label")
                    .and_then(|l| l.get("value"))
                    .and_then(|v| v.as_str())
                    .is_some_and(|l| l.contains("ACPI"))),
                "harus ada bacaan berlabel ACPI"
            );
            assert!(
                daftar.iter().any(|r| r
                    .get("label")
                    .and_then(|l| l.get("value"))
                    .and_then(|v| v.as_str())
                    .is_some_and(|l| l.contains("PawnIO"))),
                "harus ada bacaan berlabel PawnIO"
            );
            let alasan_kipas = data
                .get("fans")
                .and_then(|f| f.get("reason"))
                .and_then(|r| r.as_str())
                .unwrap_or_default();
            assert!(
                alasan_kipas.contains("PawnIO"),
                "kipas tanpa driver harus beralasan: {alasan_kipas}"
            );
        } else {
            let alasan = nilai
                .get("reason")
                .and_then(|v| v.as_str())
                .unwrap_or_default();
            assert!(!alasan.is_empty(), "alasan tidak boleh kosong");
            assert_eq!(hasil.kode, Some(1));
        }
    } else {
        assert_eq!(
            nilai.get("status").and_then(|v| v.as_str()),
            Some("unavailable"),
            "platform tanpa pembaca sensor harus unavailable"
        );
        let alasan = nilai
            .get("reason")
            .and_then(|v| v.as_str())
            .unwrap_or_default();
        assert!(alasan.contains("sensor"), "alasan: {alasan}");
        assert_eq!(hasil.kode, Some(1));
    }
    Ok(())
}

#[test]
fn sensors_manusia_mengikuti_bahasa() -> Result<(), Galat> {
    let id = jalankan(&["--lang", "id", "sensors"])?;
    assert!(id.out.contains("CADiag"), "id: {}", id.out);
    let en = jalankan(&["--lang", "en", "sensors"])?;
    assert!(en.out.contains("CADiag"), "en: {}", en.out);
    if cfg!(target_os = "linux") {
        assert_eq!(id.kode, Some(0), "sensors id: {:?}", id.err);
        assert_eq!(en.kode, Some(0), "sensors en: {:?}", en.err);
        assert!(id.out.contains("Suhu") || id.out.contains("Kipas") || id.out.contains("Tegangan"));
        assert!(
            en.out.contains("Temperatures")
                || en.out.contains("Fans")
                || en.out.contains("Voltages")
        );
    } else if cfg!(target_os = "windows") {
        assert!(
            id.kode == Some(0) || id.kode == Some(1),
            "sensors id: {:?} {}",
            id.kode,
            id.err
        );
        assert!(
            en.kode == Some(0) || en.kode == Some(1),
            "sensors en: {:?} {}",
            en.kode,
            en.err
        );
        if id.kode == Some(0) {
            assert!(
                id.out.contains("Suhu") && id.out.contains("ACPI"),
                "id: {}",
                id.out
            );
            assert!(
                en.out.contains("Temperatures") && en.out.contains("ACPI"),
                "en: {}",
                en.out
            );
        } else {
            assert!(id.out.contains("tidak tersedia"), "id: {}", id.out);
            assert!(en.out.contains("unavailable"), "en: {}", en.out);
        }
    } else {
        assert_eq!(id.kode, Some(1));
        assert!(id.out.contains("tidak tersedia"));
        assert!(en.out.contains("unavailable"));
    }
    Ok(())
}

#[test]
fn cpu_manusia_mengikuti_bahasa() -> Result<(), Galat> {
    let id = jalankan(&["--lang", "id", "cpu"])?;
    assert_eq!(id.kode, Some(0));
    assert!(id.out.contains("Pembuat:"));
    assert!(id.out.contains("(dilaporkan)"));
    let en = jalankan(&["--lang", "en", "cpu"])?;
    assert_eq!(en.kode, Some(0));
    assert!(en.out.contains("Vendor:"));
    assert!(en.out.contains("(reported)"));
    Ok(())
}

#[test]
fn json_diterima_sebelum_dan_sesudah_perintah() -> Result<(), Galat> {
    let depan = jalankan(&["--json", "doctor"])?;
    let belakang = jalankan(&["doctor", "--json"])?;
    assert_eq!(depan.kode, Some(0));
    assert_eq!(belakang.kode, Some(0));
    let a = nilai_json(&depan)?;
    let b = nilai_json(&belakang)?;
    assert_eq!(a, b);
    Ok(())
}

#[test]
fn storage_json_terurai_dan_berisi_data_nyata() -> Result<(), Galat> {
    let hasil = jalankan(&["storage", "--json", "--lang", "en"])?;
    assert!(
        matches!(hasil.kode, Some(0) | Some(1) | Some(3)),
        "kode storage {:?}: {}",
        hasil.kode,
        hasil.err
    );
    assert!(hasil.err.is_empty(), "storage stderr: {}", hasil.err);
    let nilai = nilai_json(&hasil)?;
    assert_eq!(
        nilai.get("schema").and_then(|v| v.as_str()),
        Some("cadiag.section/1")
    );
    assert_eq!(
        nilai.get("section").and_then(|v| v.as_str()),
        Some("storage")
    );
    let data = nilai.get("data").ok_or("data storage tidak ada")?;
    let disks = data
        .pointer("/disks/value")
        .and_then(|v| v.as_array())
        .ok_or("disks bukan array")?;
    assert!(!disks.is_empty(), "PC ini punya disk yang harus terbaca");
    let mut ada_model = false;
    for disk in disks {
        let bus = disk
            .pointer("/bus/value")
            .and_then(|v| v.as_str())
            .unwrap_or_default();
        assert!(
            matches!(bus, "nvme" | "sata" | "usb"),
            "bus tidak dikenal: {bus}"
        );
        let model = disk.pointer("/model");
        let ada = model
            .and_then(|v| v.get("value"))
            .and_then(|v| v.as_str())
            .is_some();
        let alasan = model
            .and_then(|v| v.get("reason"))
            .and_then(|v| v.as_str())
            .unwrap_or_default();
        assert!(
            ada || !alasan.is_empty(),
            "model disk harus berisi nilai atau alasan"
        );
        ada_model |= ada;
    }
    assert!(ada_model, "minimal satu disk harus punya model terbaca");
    Ok(())
}

#[test]
fn storage_manusia_mengikuti_bahasa() -> Result<(), Galat> {
    let id = jalankan(&["--lang", "id", "storage"])?;
    assert!(matches!(id.kode, Some(0) | Some(1) | Some(3)));
    assert!(id.out.contains("CADiag"), "id: {}", id.out);
    let en = jalankan(&["--lang", "en", "storage"])?;
    assert!(matches!(en.kode, Some(0) | Some(1) | Some(3)));
    assert!(en.out.contains("Disks"), "en: {}", en.out);
    Ok(())
}

#[test]
fn license_free_jujur_dua_bahasa() -> Result<(), Galat> {
    let hasil = jalankan(&["license", "--json", "--lang", "en"])?;
    assert_eq!(hasil.kode, Some(0));
    let nilai = nilai_json(&hasil)?;
    assert_eq!(
        nilai.get("schema").and_then(|v| v.as_str()),
        Some("cadiag.license/1")
    );
    assert_eq!(nilai.get("tier").and_then(|v| v.as_str()), Some("free"));
    assert_eq!(nilai.get("licensed").and_then(|v| v.as_bool()), Some(false));
    assert!(
        nilai
            .get("message")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .contains("no Pro licence")
    );

    let id = jalankan(&["--lang", "id", "license"])?;
    assert_eq!(id.kode, Some(0));
    assert!(id.out.contains("belum ada lisensi Pro"));
    let en = jalankan(&["--lang", "en", "license"])?;
    assert_eq!(en.kode, Some(0));
    assert!(en.out.contains("no Pro licence"));

    // Perintah Pro tetap keluar 4: license bukan jalan pintas.
    assert_eq!(jalankan(&["report"])?.kode, Some(4));
    Ok(())
}

#[test]
fn test_audio_tanpa_play_aman_dan_dua_bahasa() -> Result<(), Galat> {
    let hasil = jalankan(&["test", "audio", "--json", "--lang", "en"])?;
    assert_eq!(hasil.kode, Some(0), "{}", hasil.err);
    assert!(hasil.err.is_empty());
    let nilai = nilai_json(&hasil)?;
    assert_eq!(
        nilai.get("schema").and_then(|v| v.as_str()),
        Some("cadiag.test.audio/1")
    );
    assert_eq!(nilai.get("played").and_then(|v| v.as_bool()), Some(false));
    assert_eq!(
        nilai.get("status").and_then(|v| v.as_str()),
        Some("dry_run")
    );

    let id = jalankan(&["--lang", "id", "test", "audio"])?;
    assert_eq!(id.kode, Some(0));
    assert!(id.out.contains("Suara tidak diputar"));
    let en = jalankan(&["--lang", "en", "test", "audio", "--mode", "mic"])?;
    assert_eq!(en.kode, Some(0));
    assert!(en.out.contains("No sound played"));
    Ok(())
}

#[test]
fn inspect_json_memuat_snapshot_dan_penilaian() -> Result<(), Galat> {
    let hasil = jalankan(&["inspect", "--json", "--lang", "en"])?;
    assert!(
        matches!(hasil.kode, Some(0) | Some(1) | Some(2) | Some(3)),
        "kode inspect {:?}: {}",
        hasil.kode,
        hasil.err
    );
    assert!(hasil.err.is_empty(), "inspect stderr: {}", hasil.err);
    let nilai = nilai_json(&hasil)?;
    assert_eq!(
        nilai.get("schema").and_then(|v| v.as_str()),
        Some("cadiag.inspect/1")
    );
    let rating = nilai
        .get("rating")
        .and_then(|v| v.as_str())
        .unwrap_or_default();
    assert!(matches!(rating, "A" | "B" | "C" | "D" | "?"));
    let snapshot = nilai.get("snapshot").ok_or("snapshot tidak ada")?;
    assert_eq!(
        snapshot.get("schema").and_then(|v| v.as_str()),
        Some("cadiag.snapshot/1")
    );
    let id_mesin = snapshot
        .get("machine_id")
        .and_then(|v| v.as_str())
        .unwrap_or_default();
    assert_eq!(id_mesin.len(), 64);
    assert!(nilai.get("assessment").is_some());
    Ok(())
}

#[test]
fn inspect_manusia_menyebut_nilai_dan_bagian() -> Result<(), Galat> {
    let id = jalankan(&["--lang", "id", "inspect"])?;
    assert!(matches!(id.kode, Some(0) | Some(1) | Some(2) | Some(3)));
    assert!(id.out.contains("Nilai:"), "{}", id.out);
    assert!(id.out.contains("Temuan"), "{}", id.out);
    let en = jalankan(&["--lang", "en", "inspect"])?;
    assert!(matches!(en.kode, Some(0) | Some(1) | Some(2) | Some(3)));
    assert!(en.out.contains("Rating:"), "{}", en.out);
    assert!(en.out.contains("Findings"), "{}", en.out);
    Ok(())
}

#[test]
fn test_cpu_satu_detik_json_dan_manusia() -> Result<(), Galat> {
    let hasil = jalankan(&["test", "cpu", "--seconds", "1", "--json"])?;
    assert!(
        matches!(hasil.kode, Some(0) | Some(1)),
        "kode test cpu {:?}: {}",
        hasil.kode,
        hasil.err
    );
    assert!(hasil.err.is_empty(), "test cpu stderr: {}", hasil.err);
    let nilai = nilai_json(&hasil)?;
    assert_eq!(
        nilai.get("schema").and_then(|v| v.as_str()),
        Some("cadiag.test.cpu/1")
    );
    let sebab = nilai
        .get("stopped_by")
        .and_then(|v| v.as_str())
        .unwrap_or_default();
    assert!(
        matches!(
            sebab,
            "waktu_habis" | "suhu_batas" | "dibatalkan" | "sensor_suhu_hilang"
        ),
        "sebab: {sebab}"
    );
    let durasi = nilai
        .get("duration_ms")
        .and_then(|v| v.as_u64())
        .unwrap_or(0);
    assert!((500..=5_000).contains(&durasi), "durasi {durasi} ms");
    let threads = nilai.get("threads").and_then(|v| v.as_u64()).unwrap_or(0);
    assert!(threads >= 1);

    let id = jalankan(&["--lang", "id", "test", "cpu", "--seconds", "1"])?;
    assert!(matches!(id.kode, Some(0) | Some(1)));
    assert!(id.out.contains("Berhenti karena:"), "{}", id.out);
    let en = jalankan(&["--lang", "en", "test", "cpu", "--seconds", "1"])?;
    assert!(matches!(en.kode, Some(0) | Some(1)));
    assert!(en.out.contains("Stopped by:"), "{}", en.out);
    Ok(())
}

#[test]
fn bantuan_subperintah_baru_dua_bahasa() -> Result<(), Galat> {
    let id = jalankan(&["--lang", "id", "test", "cpu", "--help"])?;
    assert_eq!(id.kode, Some(0));
    assert!(id.out.contains("--seconds"), "{}", id.out);
    assert!(id.out.contains("Lama stres"), "{}", id.out);
    let en = jalankan(&["--lang", "en", "test", "audio", "--help"])?;
    assert_eq!(en.kode, Some(0));
    assert!(en.out.contains("--play"), "{}", en.out);
    assert!(en.out.contains("Actually play sound"), "{}", en.out);
    Ok(())
}

#[test]
fn agent_jujur_belum_terdaftar_dan_tui_json_offscreen() -> Result<(), Galat> {
    let folder = folder_sementara("run")?;
    let agen = jalankan(&[
        "agent",
        "run",
        "--once",
        "--json",
        "--data-dir",
        folder.as_str(),
    ])?;
    assert_eq!(agen.kode, Some(10));
    let nilai_agen = nilai_json(&agen)?;
    assert_eq!(
        nilai_agen
            .get("error")
            .and_then(|v| v.get("code"))
            .and_then(|v| v.as_str()),
        Some("belum_terdaftar")
    );
    hapus_folder(&folder);

    let tui = jalankan(&[
        "tui", "--json", "--width", "80", "--height", "24", "--lang", "id",
    ])?;
    assert!(
        matches!(tui.kode, Some(0) | Some(1) | Some(2) | Some(3)),
        "kode tui {:?}",
        tui.kode
    );
    assert!(tui.err.is_empty(), "{}", tui.err);
    let nilai = nilai_json(&tui)?;
    assert_eq!(
        nilai.get("schema").and_then(|v| v.as_str()),
        Some(cadiag_cli::tui::SKEMA_TUI)
    );
    assert_eq!(nilai.get("width").and_then(|v| v.as_u64()), Some(80));
    assert_eq!(nilai.get("height").and_then(|v| v.as_u64()), Some(24));
    let layar = nilai
        .get("screens")
        .and_then(|v| v.as_object())
        .ok_or("screens bukan objek")?;
    for nama in ["ringkasan", "sensor", "disk", "temuan"] {
        let baris = layar
            .get(nama)
            .and_then(|v| v.as_array())
            .ok_or("layar tidak ada")?;
        assert_eq!(baris.len(), 24, "layar {nama} harus 24 baris");
        let teks: Vec<&str> = baris.iter().filter_map(|b| b.as_str()).collect();
        assert!(
            teks.iter().any(|b| b.contains("CADiag")),
            "layar {nama} tanpa header: {teks:?}"
        );
    }
    let ringkasan = layar
        .get("ringkasan")
        .and_then(|v| v.as_array())
        .ok_or("ringkasan hilang")?;
    let teks: Vec<&str> = ringkasan.iter().filter_map(|b| b.as_str()).collect();
    assert!(teks.iter().any(|b| b.contains("Ringkasan")), "{teks:?}");
    Ok(())
}

#[test]
fn tui_tanpa_json_di_uji_tidak_menunggu_input() -> Result<(), Galat> {
    // Stdout proses uji adalah pipa (bukan terminal): TUI harus berhenti
    // jujur dengan kode 10, bukan menunggu tombol.
    let tui = jalankan(&["--lang", "id", "tui"])?;
    assert_eq!(tui.kode, Some(10));
    assert!(tui.out.is_empty());
    assert!(tui.err.contains("terminal"), "{}", tui.err);
    assert!(tui.err.contains("--json"), "{}", tui.err);
    Ok(())
}

//! Uji protokol agen dan server: penolakan pesan salah, lama, terlalu besar,
//! dan bom kompresi.

use std::error::Error;
use std::io::Write;

use cadiag_model::{MachineId, Snapshot, Timestamp};
use cadiag_proto::{
    Arah, Autentikasi, BATAS_PESAN_BITA, CPU_TEST_SHORT_DETIK, Galat, INTERVAL_DETIK_MAKS,
    INTERVAL_DETIK_MIN, IdAgen, IdPesan, IsiPesan, Konfirmasi, KunciPublik, Nonce, PANJANG_KEPALA,
    Pendaftaran, Perintah, Pesan, StatusKonfirmasi, TandaTangan, Tantangan, TokenPendaftaran,
    VERSI_PROTOKOL, versi_didukung, versi_minimum_didukung,
};
use flate2::Compression;
use flate2::write::ZlibEncoder;

type Hasil = Result<(), Box<dyn Error>>;

const ACUAN: &str = include_str!("../../cadiag-model/tests/fixtures/snapshot.json");

const JSON_RESCAN: &str =
    r#"{"protocol":1,"id":"pesan-001","message":{"type":"command","command":"RescanAll"}}"#;

fn bingkai_bait(isi: &[u8], versi: u8, metode: u8, deklarasi: u32) -> Vec<u8> {
    let mut pemampat = ZlibEncoder::new(Vec::new(), Compression::new(6));
    if pemampat.write_all(isi).is_err() {
        return Vec::new();
    }
    let termampat = match pemampat.finish() {
        Ok(termampat) => termampat,
        Err(_) => return Vec::new(),
    };
    let mut bingkai = Vec::new();
    bingkai.extend_from_slice(b"CDGP");
    bingkai.push(versi);
    bingkai.push(metode);
    bingkai.extend_from_slice(&deklarasi.to_be_bytes());
    bingkai.extend_from_slice(&termampat);
    bingkai
}

fn bingkai_json(json: &str, versi: u8) -> Vec<u8> {
    let deklarasi = u32::try_from(json.len()).unwrap_or_default();
    bingkai_bait(json.as_bytes(), versi, 1, deklarasi)
}

fn amplop_snapshot_mentah(snapshot: &str) -> String {
    let mut teks =
        String::from(r#"{"protocol":1,"id":"snap-001","message":{"type":"snapshot","snapshot":"#);
    teks.push_str(snapshot.trim());
    teks.push_str("}}");
    teks
}

fn tolak_bingkai(bingkai: &[u8]) -> Result<Galat, Box<dyn Error>> {
    match Pesan::dari_bingkai(bingkai) {
        Ok(_) => Err("bingkai seharusnya ditolak".into()),
        Err(galat) => Ok(galat),
    }
}

fn tolak_json(teks: &str) -> Result<Galat, Box<dyn Error>> {
    match Pesan::dari_json(teks) {
        Ok(_) => Err("JSON seharusnya ditolak".into()),
        Err(galat) => Ok(galat),
    }
}

fn tolak_teks_bingkai(teks: &str) -> Result<Galat, Box<dyn Error>> {
    tolak_bingkai(&bingkai_json(teks, 1))
}

fn id(teks: &str) -> Result<IdPesan, Box<dyn Error>> {
    IdPesan::new(teks).map_err(Into::into)
}

fn nonce(teks: &str) -> Result<Nonce, Box<dyn Error>> {
    Nonce::dari_hex(teks).map_err(Into::into)
}

fn kunci(teks: &str) -> Result<KunciPublik, Box<dyn Error>> {
    KunciPublik::dari_hex(teks).map_err(Into::into)
}

#[test]
fn semua_pesan_bolak_balik() -> Hasil {
    let machine = "a".repeat(64);
    let snapshot: Snapshot = serde_json::from_str(ACUAN)?;
    let daftar = vec![
        Pesan::new(
            id("pesan-001")?,
            IsiPesan::Daftar(Pendaftaran {
                token: TokenPendaftaran::new("token-0123456789")?,
                machine_id: MachineId::new(machine)?,
                public_key: kunci(&"ab".repeat(32))?,
            }),
        ),
        Pesan::new(
            id("pesan-002")?,
            IsiPesan::Tantangan(Tantangan {
                nonce: nonce(&"34".repeat(32))?,
            }),
        ),
        Pesan::new(
            id("pesan-003")?,
            IsiPesan::Autentikasi(Autentikasi {
                agent_id: IdAgen::dari_hex(&"12".repeat(16))?,
                nonce: nonce(&"56".repeat(32))?,
                signature: TandaTangan::dari_hex(&"78".repeat(64))?,
            }),
        ),
        Pesan::new(id("pesan-004")?, IsiPesan::Snapshot(Box::new(snapshot))),
        Pesan::new(id("pesan-005")?, IsiPesan::Perintah(Perintah::RescanAll)),
        Pesan::new(id("pesan-006")?, IsiPesan::Perintah(Perintah::SmartRefresh)),
        Pesan::new(id("pesan-007")?, IsiPesan::Perintah(Perintah::CpuTestShort)),
        Pesan::new(id("pesan-008")?, IsiPesan::Perintah(Perintah::RamTestQuick)),
        Pesan::new(
            id("pesan-009")?,
            IsiPesan::Perintah(Perintah::SetInterval { detik: 60 }),
        ),
        Pesan::new(
            id("pesan-010")?,
            IsiPesan::Konfirmasi(Konfirmasi {
                merujuk: id("pesan-005")?,
                status: StatusKonfirmasi::Ok,
            }),
        ),
    ];
    assert_eq!(daftar.len(), 10);
    for asal in daftar {
        let bingkai = asal.ke_bingkai()?;
        let dari_bingkai = Pesan::dari_bingkai(&bingkai)?;
        assert_eq!(dari_bingkai, asal, "bolak-balik bingkai harus sama");
        let json = asal.ke_json()?;
        let dari_json = Pesan::dari_json(&json)?;
        assert_eq!(dari_json, asal, "bolak-balik JSON harus sama");
    }
    Ok(())
}

#[test]
fn arah_pesan_diperiksa() -> Hasil {
    let perintah = Pesan::new(id("perintah-1")?, IsiPesan::Perintah(Perintah::RescanAll));
    let bingkai = perintah.ke_bingkai()?;
    assert_eq!(perintah.arah(), Arah::ServerKeAgen);
    assert_eq!(Pesan::dari_bingkai_server(&bingkai)?, perintah);
    assert_eq!(
        tolak_pesan_agen(&bingkai)?,
        Galat::ArahSalah {
            pesan: "command",
            arah: Arah::AgenKeServer,
        }
    );

    let tantangan = Pesan::new(
        id("tantangan-1")?,
        IsiPesan::Tantangan(Tantangan {
            nonce: nonce(&"11".repeat(32))?,
        }),
    );
    let bingkai = tantangan.ke_bingkai()?;
    assert_eq!(tantangan.arah(), Arah::ServerKeAgen);
    assert_eq!(Pesan::dari_bingkai_server(&bingkai)?, tantangan);

    let konfirmasi = Pesan::new(
        id("konfirmasi-1")?,
        IsiPesan::Konfirmasi(Konfirmasi {
            merujuk: id("perintah-1")?,
            status: StatusKonfirmasi::Gagal,
        }),
    );
    let bingkai = konfirmasi.ke_bingkai()?;
    assert_eq!(konfirmasi.arah(), Arah::AgenKeServer);
    assert_eq!(Pesan::dari_bingkai_agen(&bingkai)?, konfirmasi);
    Ok(())
}

fn tolak_pesan_agen(bingkai: &[u8]) -> Result<Galat, Box<dyn Error>> {
    match Pesan::dari_bingkai_agen(bingkai) {
        Ok(_) => Err("seharusnya ditolak sebagai pesan agen".into()),
        Err(galat) => Ok(galat),
    }
}

#[test]
fn perintah_tertutup_tanpa_teks_path_atau_url() -> Hasil {
    let kasus_terlarang = [
        (
            r#"{"protocol":1,"id":"p1","message":{"type":"command","command":"RescanAll","text":"whoami"}}"#,
            "text",
        ),
        (
            r#"{"protocol":1,"id":"p1","message":{"type":"command","command":"RescanAll","path":"C:/Windows/System32"}}"#,
            "path",
        ),
        (
            r#"{"protocol":1,"id":"p1","message":{"type":"command","command":"SmartRefresh","url":"https://contoh.invalid/x"}}"#,
            "url",
        ),
        (
            r#"{"protocol":1,"id":"p1","message":{"type":"command","command":"CpuTestShort","args":{"seconds":5}}}"#,
            "args",
        ),
        (
            r#"{"protocol":1,"id":"p1","message":{"type":"command","command":"CpuTestShort","seconds":300}}"#,
            "seconds",
        ),
    ];
    for (teks, medan) in kasus_terlarang {
        let galat = tolak_teks_bingkai(teks)?;
        match galat {
            Galat::MedanTidakDikenal { medan: dapat } => {
                assert!(
                    dapat.contains(medan),
                    "medan {medan} harus disebut, dapat {dapat}"
                );
            }
            lain => return Err(format!("galat tak terduga: {lain}").into()),
        }
    }

    for nama in ["Exec", "Shell", "rescanall", "RescanAll ", "", "Rescan"] {
        let teks = format!(
            r#"{{"protocol":1,"id":"p1","message":{{"type":"command","command":"{nama}"}}}}"#
        );
        let galat = tolak_teks_bingkai(&teks)?;
        assert!(
            matches!(galat, Galat::PerintahTidakDikenal { .. }),
            "perintah {nama:?} harus tidak dikenal, dapat {galat}"
        );
    }

    let tanpa_detik =
        r#"{"protocol":1,"id":"p1","message":{"type":"command","command":"SetInterval"}}"#;
    assert!(matches!(
        tolak_teks_bingkai(tanpa_detik)?,
        Galat::MedanHilang { .. }
    ));
    for nilai in ["\"60\"", "60.0", "1e2", "-1", "4294967296", "null"] {
        let teks = format!(
            r#"{{"protocol":1,"id":"p1","message":{{"type":"command","command":"SetInterval","seconds":{nilai}}}}}"#
        );
        let galat = tolak_teks_bingkai(&teks)?;
        assert!(
            matches!(
                galat,
                Galat::TipeSalah { .. } | Galat::NilaiTidakValid { .. }
            ),
            "seconds {nilai} harus ditolak, dapat {galat}"
        );
    }
    for nilai in [0_u32, 1, 29, 3601, 86_400] {
        let teks = format!(
            r#"{{"protocol":1,"id":"p1","message":{{"type":"command","command":"SetInterval","seconds":{nilai}}}}}"#
        );
        let galat = tolak_teks_bingkai(&teks)?;
        assert!(
            matches!(galat, Galat::NilaiTidakValid { .. }),
            "seconds {nilai} harus di luar batas, dapat {galat}"
        );
    }
    for nilai in [INTERVAL_DETIK_MIN, 60, INTERVAL_DETIK_MAKS] {
        let teks = format!(
            r#"{{"protocol":1,"id":"p1","message":{{"type":"command","command":"SetInterval","seconds":{nilai}}}}}"#
        );
        let pesan = Pesan::dari_json(&teks)?;
        assert_eq!(
            pesan.isi,
            IsiPesan::Perintah(Perintah::SetInterval { detik: nilai })
        );
    }
    assert!(Perintah::set_interval(29).is_err());
    assert!(Perintah::set_interval(3601).is_err());
    assert_eq!(Perintah::set_interval(60)?.nama(), "SetInterval");
    for perintah in [
        Perintah::RescanAll,
        Perintah::SmartRefresh,
        Perintah::CpuTestShort,
        Perintah::RamTestQuick,
    ] {
        assert!(perintah.periksa_batas().is_ok());
    }
    assert!(Perintah::SetInterval { detik: 60 }.periksa_batas().is_ok());
    assert!(Perintah::SetInterval { detik: 30 }.periksa_batas().is_ok());
    assert!(
        Perintah::SetInterval { detik: 3600 }
            .periksa_batas()
            .is_ok()
    );
    for detik in [0_u32, 29, 3601, u32::MAX] {
        assert!(
            Perintah::SetInterval { detik }.periksa_batas().is_err(),
            "SetInterval {detik} harus ditolak batas protokol"
        );
    }
    assert!(matches!(
        tolak_bingkai(&bingkai_json(
            r#"{"protocol":1,"id":"p1","message":{"type":"command","command":["RescanAll"]}}"#,
            1
        ))?,
        Galat::TipeSalah { .. }
    ));
    assert_eq!(CPU_TEST_SHORT_DETIK, 60);
    Ok(())
}

#[test]
fn pesan_salah_ditolak() -> Hasil {
    // Bingkai: pendek, sihir salah, metode salah, isi rusak, sisa data.
    assert!(matches!(
        tolak_bingkai(&[])?,
        Galat::BingkaiTerlaluPendek {
            panjang: 0,
            minimal: PANJANG_KEPALA
        }
    ));
    let sah = bingkai_json(JSON_RESCAN, 1);
    assert_eq!(Pesan::dari_bingkai(&sah)?, Pesan::dari_json(JSON_RESCAN)?);
    let mut kita = sah.clone();
    if let Some(bit) = kita.first_mut() {
        *bit = b'X';
    }
    assert!(matches!(tolak_bingkai(&kita)?, Galat::SihirSalah));

    let mut kita = sah.clone();
    if let Some(metode) = kita.get_mut(5) {
        *metode = 0;
    }
    assert!(matches!(
        tolak_bingkai(&kita)?,
        Galat::KompresiTidakDidukung { metode: 0 }
    ));

    let mut kita = sah.clone();
    kita.push(0);
    assert!(matches!(tolak_bingkai(&kita)?, Galat::SisaKompresi { .. }));

    let pendek = bingkai_json(JSON_RESCAN, 1);
    let potong = pendek
        .get(..pendek.len().saturating_sub(3))
        .unwrap_or_default();
    let galat = tolak_bingkai(potong)?;
    assert!(
        matches!(
            galat,
            Galat::DekompresiGagal
                | Galat::DekompresiTerpotong { .. }
                | Galat::DekompresiMelebihiDeklarasi { .. }
        ),
        "aliran zlib terpotong harus ditolak, dapat {galat}"
    );

    let bukan_utf8 = bingkai_bait(&[0xFF, 0xFE, 0xFD], 1, 1, 3);
    assert!(matches!(tolak_bingkai(&bukan_utf8)?, Galat::Utf8TidakValid));

    // JSON: kosong, sisa, kunci ganda, medan asing, tipe salah, medan hilang.
    assert!(matches!(tolak_teks_bingkai("")?, Galat::JsonKosong));
    assert!(matches!(
        tolak_teks_bingkai(&format!("{JSON_RESCAN} x"))?,
        Galat::JsonSisa { .. }
    ));
    let ganda = r#"{"protocol":1,"protocol":1,"id":"p1","message":{"type":"command","command":"RescanAll"}}"#;
    assert!(matches!(
        tolak_teks_bingkai(ganda)?,
        Galat::JsonKunciDuplikat { .. }
    ));
    let asing = r#"{"protocol":1,"id":"p1","message":{"type":"command","command":"RescanAll"},"shell":"whoami"}"#;
    assert!(matches!(
        tolak_teks_bingkai(asing)?,
        Galat::MedanTidakDikenal { .. }
    ));
    let tipe = r#"{"protocol":"1","id":"p1","message":{"type":"command","command":"RescanAll"}}"#;
    assert!(matches!(tolak_teks_bingkai(tipe)?, Galat::TipeSalah { .. }));
    let pecahan =
        r#"{"protocol":1.0,"id":"p1","message":{"type":"command","command":"RescanAll"}}"#;
    assert!(matches!(
        tolak_teks_bingkai(pecahan)?,
        Galat::NilaiTidakValid { .. }
    ));
    let eksponen =
        r#"{"protocol":1e0,"id":"p1","message":{"type":"command","command":"RescanAll"}}"#;
    assert!(matches!(
        tolak_teks_bingkai(eksponen)?,
        Galat::NilaiTidakValid { .. }
    ));
    let tanpa_isi = r#"{"protocol":1,"id":"p1"}"#;
    assert!(matches!(
        tolak_teks_bingkai(tanpa_isi)?,
        Galat::MedanHilang { .. }
    ));
    let tanpa_tipe = r#"{"protocol":1,"id":"p1","message":{}}"#;
    assert!(matches!(
        tolak_teks_bingkai(tanpa_tipe)?,
        Galat::MedanHilang { .. }
    ));
    let tipe_asing = r#"{"protocol":1,"id":"p1","message":{"type":"shell","command":"whoami"}}"#;
    assert!(matches!(
        tolak_teks_bingkai(tipe_asing)?,
        Galat::TipePesanTidakDikenal { .. }
    ));
    let pesan_bukan_objek = r#"{"protocol":1,"id":"p1","message":[]}"#;
    assert!(matches!(
        tolak_teks_bingkai(pesan_bukan_objek)?,
        Galat::TipeSalah { .. }
    ));

    // Id dan hex.
    assert!(matches!(
        tolak_teks_bingkai(
            r#"{"protocol":1,"id":"","message":{"type":"command","command":"RescanAll"}}"#
        )?,
        Galat::NilaiTidakValid { .. }
    ));
    let nonce_pendek = format!(
        r#"{{"protocol":1,"id":"p1","message":{{"type":"challenge","nonce":"{}"}}}}"#,
        "1".repeat(62)
    );
    assert!(matches!(
        tolak_teks_bingkai(&nonce_pendek)?,
        Galat::NilaiTidakValid { .. }
    ));
    let nonce_besar = format!(
        r#"{{"protocol":1,"id":"p1","message":{{"type":"challenge","nonce":"{}"}}}}"#,
        "A".repeat(64)
    );
    assert!(matches!(
        tolak_teks_bingkai(&nonce_besar)?,
        Galat::NilaiTidakValid { .. }
    ));
    let enroll_asing = format!(
        r#"{{"protocol":1,"id":"p1","message":{{"type":"enroll","token":"tok-1","machine_id":"{}","public_key":"{}","extra":1}}}}"#,
        "a".repeat(64),
        "b".repeat(64)
    );
    assert!(matches!(
        tolak_teks_bingkai(&enroll_asing)?,
        Galat::MedanTidakDikenal { .. }
    ));
    let enroll_id_salah = format!(
        r#"{{"protocol":1,"id":"p1","message":{{"type":"enroll","token":"tok-1","machine_id":"bukan-id","public_key":"{}"}}}}"#,
        "b".repeat(64)
    );
    assert!(matches!(
        tolak_teks_bingkai(&enroll_id_salah)?,
        Galat::NilaiTidakValid { .. }
    ));
    let ack_asing =
        r#"{"protocol":1,"id":"p1","message":{"type":"ack","ref":"p2","status":"mungkin"}}"#;
    assert!(matches!(
        tolak_teks_bingkai(ack_asing)?,
        Galat::NilaiTidakValid { .. }
    ));

    // Snapshot rusak ditolak; kunci ganda di dalam snapshot juga.
    let schema_salah = amplop_snapshot_mentah(r#"{"schema":"cadiag.snapshot/9"}"#);
    assert!(matches!(
        tolak_teks_bingkai(&schema_salah)?,
        Galat::SnapshotTidakValid { .. }
    ));
    let snapshot_tanpa_isi = r#"{"protocol":1,"id":"s1","message":{"type":"snapshot","snapshot":{"schema":"cadiag.snapshot/1","schema":"cadiag.snapshot/1"}}}"#;
    assert!(matches!(
        tolak_teks_bingkai(snapshot_tanpa_isi)?,
        Galat::JsonKunciDuplikat { .. }
    ));
    let snapshot_bukan_objek =
        r#"{"protocol":1,"id":"s1","message":{"type":"snapshot","snapshot":[]}}"#;
    assert!(matches!(
        tolak_teks_bingkai(snapshot_bukan_objek)?,
        Galat::TipeSalah { .. }
    ));
    Ok(())
}

#[test]
fn snapshot_berkas_acuan_diterima_dan_bolak_balik() -> Hasil {
    let mentah = amplop_snapshot_mentah(ACUAN);
    let bingkai = bingkai_json(&mentah, 1);
    let pesan = Pesan::dari_bingkai(&bingkai)?;
    match &pesan.isi {
        IsiPesan::Snapshot(snapshot) => {
            assert_eq!(snapshot.schema(), "cadiag.snapshot/1");
            assert_eq!(snapshot.taken_at.as_str(), "2026-12-30T08:00:00Z");
        }
        _ => return Err("pesan harus snapshot".into()),
    }
    let lagi = Pesan::dari_bingkai(&pesan.ke_bingkai()?)?;
    assert_eq!(lagi, pesan);
    let lagi_json = Pesan::dari_json(&pesan.ke_json()?)?;
    assert_eq!(lagi_json, pesan);
    Ok(())
}

#[test]
fn pesan_lama_dan_baru_ditolak() -> Hasil {
    assert_eq!(VERSI_PROTOKOL, 1);
    assert_eq!(versi_minimum_didukung(), 1);
    assert!(versi_didukung(1));
    assert!(!versi_didukung(0));
    assert!(!versi_didukung(2));

    // Versi di kepala bingkai.
    let lama = bingkai_json(JSON_RESCAN, 0);
    assert_eq!(tolak_bingkai(&lama)?, Galat::VersiTerlaluLama { versi: 0 });
    let baru = bingkai_json(JSON_RESCAN, 2);
    assert_eq!(tolak_bingkai(&baru)?, Galat::VersiTerlaluBaru { versi: 2 });

    // Versi di dalam JSON.
    let json_lama = JSON_RESCAN.replacen("\"protocol\":1", "\"protocol\":0", 1);
    assert_eq!(
        tolak_teks_bingkai(&json_lama)?,
        Galat::VersiTerlaluLama { versi: 0 }
    );
    let json_baru = JSON_RESCAN.replacen("\"protocol\":1", "\"protocol\":2", 1);
    assert_eq!(
        tolak_teks_bingkai(&json_baru)?,
        Galat::VersiTerlaluBaru { versi: 2 }
    );
    let json_versi_bukan_angka = JSON_RESCAN.replacen("\"protocol\":1", "\"protocol\":null", 1);
    assert!(matches!(
        tolak_teks_bingkai(&json_versi_bukan_angka)?,
        Galat::TipeSalah { .. }
    ));
    Ok(())
}

#[test]
fn batas_ukuran_ketat() -> Hasil {
    // Bingkai melebihi batas ditolak sebelum didekompresi.
    let besar = vec![0_u8; PANJANG_KEPALA + BATAS_PESAN_BITA + 1];
    assert!(matches!(
        tolak_bingkai(&besar)?,
        Galat::BingkaiTerlaluBesar { .. }
    ));

    // Deklarasi panjang di atas batas ditolak tanpa mendekompresi.
    let deklarasi_besar = bingkai_bait(b"{}", 1, 1, u32::try_from(BATAS_PESAN_BITA + 1)?);
    assert!(matches!(
        tolak_bingkai(&deklarasi_besar)?,
        Galat::DeklarasiTerlaluBesar { .. }
    ));

    // JSON terlalu besar ditolak sebelum diurai.
    let teks_besar = " ".repeat(BATAS_PESAN_BITA + 1);
    assert!(matches!(
        tolak_json(&teks_besar)?,
        Galat::PesanTerlaluBesar { .. }
    ));

    // Snapshot yang diserialisasi melebihi batas ditolak saat menulis.
    let snapshot = Snapshot::new(
        MachineId::new("a".repeat(64))?,
        Timestamp::new("2026-12-30T08:00:00Z")?,
        "v".repeat(BATAS_PESAN_BITA + 16),
        false,
    )?;
    let pesan = Pesan::new(id("besar-001")?, IsiPesan::Snapshot(Box::new(snapshot)));
    match pesan.ke_json() {
        Err(Galat::PesanTerlaluBesar { .. }) => {}
        Err(lain) => return Err(format!("galat tak terduga: {lain}").into()),
        Ok(_) => return Err("snapshot raksasa seharusnya ditolak".into()),
    }
    Ok(())
}

#[test]
fn bom_kompresi_ditolak() -> Hasil {
    let besar = vec![b'a'; BATAS_PESAN_BITA + 1024 * 1024];

    // Deklarasi kecil, isi mengembang jauh melebihi deklarasi.
    let bom_kecil = bingkai_bait(&besar, 1, 1, 1024);
    match tolak_bingkai(&bom_kecil)? {
        Galat::DekompresiMelebihiDeklarasi { dinyatakan, dibaca } => {
            assert_eq!(dinyatakan, 1024);
            assert!(dibaca <= 1025, "pembacaan harus berhenti dekat deklarasi");
        }
        lain => return Err(format!("galat tak terduga: {lain}").into()),
    }

    // Deklarasi tepat di batas, isi satu megabita lebih besar.
    let bom_batas = bingkai_bait(&besar, 1, 1, u32::try_from(BATAS_PESAN_BITA)?);
    match tolak_bingkai(&bom_batas)? {
        Galat::DekompresiMelebihiDeklarasi { dinyatakan, dibaca } => {
            assert_eq!(dinyatakan, u32::try_from(BATAS_PESAN_BITA)?);
            assert!(
                dibaca <= BATAS_PESAN_BITA.saturating_add(1),
                "pembacaan tidak boleh melewati batas satu bita"
            );
        }
        lain => return Err(format!("galat tak terduga: {lain}").into()),
    }

    // Deklarasi nol tetapi aliran berisi data.
    let bom_nol = bingkai_bait(b"a", 1, 1, 0);
    assert!(matches!(
        tolak_bingkai(&bom_nol)?,
        Galat::DekompresiMelebihiDeklarasi { .. }
    ));

    // Deklarasi lebih panjang dari isi sebenarnya.
    let terpotong = bingkai_bait(br#"{"a":1}"#, 1, 1, 100);
    assert!(matches!(
        tolak_bingkai(&terpotong)?,
        Galat::DekompresiTerpotong { .. }
    ));
    Ok(())
}

#[test]
fn tipe_bernilai_ketat() -> Hasil {
    assert!(IdPesan::new("").is_err());
    assert!(IdPesan::new("a".repeat(65)).is_err());
    assert!(IdPesan::new("a b").is_err());
    assert!(IdPesan::new("../../etc/passwd").is_err());
    assert!(IdPesan::new("abc_DEF-123").is_ok());

    assert!(TokenPendaftaran::new("").is_err());
    assert!(TokenPendaftaran::new("a b").is_err());
    assert!(TokenPendaftaran::new("a\nb").is_err());
    assert!(TokenPendaftaran::new("a".repeat(513)).is_err());
    assert!(TokenPendaftaran::new("abc-123_XYZ").is_ok());

    assert!(KunciPublik::dari_hex(&"ab".repeat(32)).is_ok());
    assert!(KunciPublik::dari_hex(&"ab".repeat(31)).is_err());
    assert!(KunciPublik::dari_hex(&"AB".repeat(32)).is_err());
    assert!(KunciPublik::dari_hex(&"zz".repeat(32)).is_err());

    let galat = Galat::SihirSalah;
    assert_eq!(galat.to_string(), galat.pesan_id());
    assert!(!galat.pesan_id().is_empty());
    assert!(!galat.pesan_en().is_empty());
    assert_ne!(galat.pesan_id(), galat.pesan_en());
    Ok(())
}

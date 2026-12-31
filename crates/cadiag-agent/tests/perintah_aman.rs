//! Uji CD-043: hanya lima perintah tertutup yang lolos, perintah asing dan
//! parameter/keadaan di luar batas keselamatan ditolak agen, pemberitahuan
//! lokal ditampilkan sebelum perintah siap dijalankan, dan audit tercatat.

use std::error::Error;
use std::io::Write;

use cadiag_agent::{
    AuditAgen, GIB, GalatAgen, GalatKeamanan, HasilAudit, KonteksKeamanan, PemberitahuanGagal,
    PemberitahuanMemori, PerintahSiap, periksa_keamanan, periksa_stres_cpu, proses_perintah,
};
use cadiag_proto::{IdPesan, IsiPesan, Perintah, Pesan};
use flate2::Compression;
use flate2::write::ZlibEncoder;

type Hasil = Result<(), Box<dyn Error>>;

fn konteks_aman() -> KonteksKeamanan {
    KonteksKeamanan::baru(8 * GIB, Some(50.0), Some(100.0), Some(80), false)
}

fn bingkai_perintah(id: &str, perintah: Perintah) -> Result<Vec<u8>, Box<dyn Error>> {
    let pesan = Pesan::new(IdPesan::new(id)?, IsiPesan::Perintah(perintah));
    Ok(pesan.ke_bingkai()?)
}

fn bingkai_mentah(json: &str) -> Result<Vec<u8>, Box<dyn Error>> {
    let mut pemampat = ZlibEncoder::new(Vec::new(), Compression::new(6));
    pemampat.write_all(json.as_bytes())?;
    let termampat = pemampat.finish()?;
    let panjang = u32::try_from(json.len())?;
    let mut bingkai = Vec::new();
    bingkai.extend_from_slice(b"CDGP");
    bingkai.push(1);
    bingkai.push(1);
    bingkai.extend_from_slice(&panjang.to_be_bytes());
    bingkai.extend_from_slice(&termampat);
    Ok(bingkai)
}

fn gagal_keamanan(galat: GalatAgen) -> Result<GalatKeamanan, Box<dyn Error>> {
    match galat {
        GalatAgen::Keamanan(keamanan) => Ok(keamanan),
        lain => Err(format!("harus ditolak batas keselamatan, dapat: {lain}").into()),
    }
}

#[test]
fn lima_perintah_sah_lolos_validasi_pemberitahuan_dan_audit() -> Hasil {
    let konteks = konteks_aman();
    let perintah_sah = [
        Perintah::RescanAll,
        Perintah::SmartRefresh,
        Perintah::CpuTestShort,
        Perintah::RamTestQuick,
        Perintah::SetInterval { detik: 60 },
    ];
    let mut notifikasi = PemberitahuanMemori::baru();
    let mut audit = AuditAgen::baru();
    for (indeks, perintah) in perintah_sah.into_iter().enumerate() {
        let bingkai = bingkai_perintah(&format!("cmd-sah-{indeks}"), perintah)?;
        let siap: PerintahSiap =
            proses_perintah(true, &bingkai, &konteks, &mut notifikasi, &mut audit)?;
        assert_eq!(siap.perintah, perintah);
        assert_eq!(siap.id.as_str(), format!("cmd-sah-{indeks}"));
        assert_eq!(siap.pemberitahuan.perintah, perintah.nama());
        assert!(
            siap.pemberitahuan.teks_id().contains(perintah.nama())
                || !siap.pemberitahuan.isi.id.is_empty()
        );
        assert!(!siap.pemberitahuan.teks_en().is_empty());
    }
    assert_eq!(notifikasi.jumlah(), 5);
    assert_eq!(audit.jumlah(), 5);
    assert_eq!(audit.jumlah_hasil(HasilAudit::Diterima), 5);
    assert_eq!(audit.jumlah_hasil(HasilAudit::Ditolak), 0);
    assert!(
        notifikasi
            .daftar()
            .iter()
            .all(|p| !p.teks_id().is_empty() && !p.teks_en().is_empty())
    );
    assert!(
        audit
            .entri()
            .iter()
            .all(|e| e.rincian.id.contains("disetujui"))
    );
    Ok(())
}

#[test]
fn perintah_asing_dan_medan_bebas_ditolak_dan_diaudit() -> Hasil {
    let konteks = konteks_aman();
    let mut notifikasi = PemberitahuanMemori::baru();
    let mut audit = AuditAgen::baru();
    let kasus = [
        r#"{"protocol":1,"id":"p1","message":{"type":"command","command":"Shell","text":"whoami"}}"#,
        r#"{"protocol":1,"id":"p2","message":{"type":"command","command":"Exec","path":"C:/Windows"}}"#,
        r#"{"protocol":1,"id":"p3","message":{"type":"command","command":"RescanAll","url":"https://contoh.invalid"}}"#,
        r#"{"protocol":1,"id":"p4","message":{"type":"command","command":"rescanall"}}"#,
        r#"{"protocol":1,"id":"p5","message":{"type":"command","command":"CpuTestShort","seconds":300}}"#,
    ];
    for json in kasus {
        let bingkai = bingkai_mentah(json)?;
        let hasil = proses_perintah(true, &bingkai, &konteks, &mut notifikasi, &mut audit);
        assert!(
            matches!(hasil, Err(GalatAgen::Protokol(_))),
            "perintah asing/medan bebas harus ditolak protokol"
        );
    }
    assert_eq!(
        notifikasi.jumlah(),
        0,
        "perintah asing tidak boleh diberi pemberitahuan jalan"
    );
    assert_eq!(audit.jumlah(), kasus.len());
    assert_eq!(audit.jumlah_hasil(HasilAudit::Ditolak), kasus.len());
    Ok(())
}

#[test]
fn parameter_di_luar_batas_keselamatan_ditolak() -> Hasil {
    let konteks = konteks_aman();
    let mut notifikasi = PemberitahuanMemori::baru();
    let mut audit = AuditAgen::baru();

    // Protokol menolak seconds di luar 30..=3600 sebelum sampai agen.
    let json = r#"{"protocol":1,"id":"p-interval","message":{"type":"command","command":"SetInterval","seconds":29}}"#;
    let bingkai = bingkai_mentah(json)?;
    let hasil = proses_perintah(true, &bingkai, &konteks, &mut notifikasi, &mut audit);
    assert!(matches!(
        hasil,
        Err(GalatAgen::Protokol(
            cadiag_proto::Galat::NilaiTidakValid { .. }
        ))
    ));
    assert_eq!(notifikasi.jumlah(), 0);

    // Lapisan agen tetap menolak SetInterval di luar batas lewat enum langsung.
    for detik in [0_u32, 29, 3601] {
        assert_eq!(
            periksa_keamanan(&Perintah::SetInterval { detik }, &konteks),
            Err(GalatKeamanan::IntervalDiLuarBatas { detik })
        );
    }

    // Durasi stres di atas 60 detik tanpa sensor suhu ditolak.
    let mut tanpa_suhu = konteks_aman();
    tanpa_suhu.suhu_cpu_c = None;
    assert_eq!(
        periksa_stres_cpu(61, &tanpa_suhu),
        Err(GalatKeamanan::DurasiStresMelebihiBatas {
            diminta_detik: 61,
            maks_detik: 60
        })
    );
    assert!(periksa_stres_cpu(60, &tanpa_suhu).is_ok());

    // Suhu sudah di atas batas henti -> CpuTestShort ditolak.
    let mut panas = konteks_aman();
    panas.suhu_cpu_c = Some(96.0);
    let bingkai = bingkai_perintah("cmd-panas", Perintah::CpuTestShort)?;
    let ditolak = proses_perintah(true, &bingkai, &panas, &mut notifikasi, &mut audit);
    let galat = match ditolak {
        Err(galat) => gagal_keamanan(galat)?,
        Ok(_) => return Err("CpuTestShort pada suhu 96 °C harus ditolak".into()),
    };
    assert!(matches!(galat, GalatKeamanan::SuhuTerlaluTinggi { .. }));

    // Baterai 20% tanpa charger -> stres ditolak; dengan charger lolos.
    let mut baterai_rendah = konteks_aman();
    baterai_rendah.baterai_persen = Some(20);
    assert!(matches!(
        periksa_keamanan(&Perintah::CpuTestShort, &baterai_rendah),
        Err(GalatKeamanan::BateraiTerlaluRendah { persen: 20, .. })
    ));
    let bingkai = bingkai_perintah("cmd-baterai", Perintah::CpuTestShort)?;
    let ditolak = proses_perintah(true, &bingkai, &baterai_rendah, &mut notifikasi, &mut audit);
    match ditolak {
        Err(galat) => {
            assert!(matches!(
                gagal_keamanan(galat)?,
                GalatKeamanan::BateraiTerlaluRendah { persen: 20, .. }
            ));
        }
        Ok(_) => return Err("CpuTestShort baterai 20% tanpa charger harus ditolak".into()),
    }
    baterai_rendah.memakai_charger = true;
    assert!(periksa_keamanan(&Perintah::CpuTestShort, &baterai_rendah).is_ok());

    // RAM kosong 1 GiB -> RamTestQuick ditolak (sisakan minimal 1 GiB).
    let mut ram_kecil = konteks_aman();
    ram_kecil.ram_tersedia_bytes = GIB;
    let bingkai = bingkai_perintah("cmd-ram", Perintah::RamTestQuick)?;
    let ditolak = proses_perintah(true, &bingkai, &ram_kecil, &mut notifikasi, &mut audit);
    let galat = match ditolak {
        Err(galat) => gagal_keamanan(galat)?,
        Ok(_) => return Err("RamTestQuick dengan RAM kosong 1 GiB harus ditolak".into()),
    };
    assert_eq!(
        galat,
        GalatKeamanan::RamTidakCukup {
            tersedia_bytes: GIB
        }
    );
    assert_eq!(
        notifikasi.jumlah(),
        0,
        "tes tidak aman tidak boleh diberi pemberitahuan jalan"
    );
    assert!(audit.jumlah_hasil(HasilAudit::Ditolak) >= 4);
    Ok(())
}

#[test]
fn pemberitahuan_gagal_mencegah_perintah_dijalankan() -> Hasil {
    let konteks = konteks_aman();
    let mut notifikasi = PemberitahuanGagal::default();
    let mut audit = AuditAgen::baru();
    let bingkai = bingkai_perintah("cmd-pesan", Perintah::RescanAll)?;
    let hasil = proses_perintah(true, &bingkai, &konteks, &mut notifikasi, &mut audit);
    assert!(
        hasil.is_err(),
        "pemberitahuan gagal harus membatalkan perintah"
    );
    assert_eq!(notifikasi.percobaan(), 1);
    assert_eq!(audit.jumlah(), 1);
    assert_eq!(audit.jumlah_hasil(HasilAudit::Ditolak), 1);
    Ok(())
}

#[test]
fn sesi_belum_ada_ditolak_dan_diaudit() -> Hasil {
    let konteks = konteks_aman();
    let mut notifikasi = PemberitahuanMemori::baru();
    let mut audit = AuditAgen::baru();
    let bingkai = bingkai_perintah("cmd-sesi", Perintah::SmartRefresh)?;
    let hasil = proses_perintah(false, &bingkai, &konteks, &mut notifikasi, &mut audit);
    assert!(matches!(hasil, Err(GalatAgen::SesiBelumAda)));
    assert_eq!(notifikasi.jumlah(), 0);
    assert_eq!(audit.jumlah_hasil(HasilAudit::Ditolak), 1);
    Ok(())
}

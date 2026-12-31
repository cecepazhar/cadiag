//! Uji engine: merangkai probe dan rules, batas waktu, panic, tanpa izin,
//! bagian ganda, serta titik sambung fitur tambahan.

use std::error::Error;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use cadiag_engine::{Engine, FiturTambahan, Gagal, Hasil, Sampul, SebabGagal};
use cadiag_model::{
    Battery, Crash, CrashEvent, Disk, MachineId, Os, Reason, Section, Snapshot, Source, Storage,
    Timestamp, Value,
};
use cadiag_probe::{Bagian, DataBagian, Konteks, Probe, adalah_admin};
use cadiag_rules::{HasilUji, Nilai, Penilaian};

type Galat = Box<dyn Error>;
type HasilUji2 = Result<(), Galat>;

fn sumber(teks: &str) -> Result<Source, Galat> {
    Ok(Source::new(teks)?)
}

fn sampul() -> Result<Sampul, Galat> {
    Ok(Sampul {
        machine_id: MachineId::new(
            "0000000000000000000000000000000000000000000000000000000000000001",
        )?,
        taken_at: Timestamp::new("2026-12-30T08:00:00Z")?,
        tool_version: "0.1.0".to_string(),
    })
}

fn baterai(wear: f64) -> Result<DataBagian, Galat> {
    let sumber_baterai = sumber("IOCTL_BATTERY_QUERY_INFORMATION")?;
    Ok(DataBagian::Battery(Battery {
        name: Value::reported("Baterai Uji".to_string(), sumber_baterai.clone()),
        design_mwh: Value::reported(50_000, sumber_baterai.clone()),
        full_mwh: Value::reported(45_000, sumber_baterai),
        wear_percent: Value::estimated(wear, sumber("turunan design dan full")?),
        cycles: Value::absent(Reason::new("tidak dilaporkan firmware")?),
        power_rate_mw: Value::measured(-8_000, sumber("IOCTL_BATTERY_QUERY_STATUS")?),
    }))
}

fn storage_nvme(kritis: u64, terpakai: u8) -> Result<DataBagian, Galat> {
    let sifat = sumber("IOCTL_STORAGE_QUERY_PROPERTY")?;
    let smart = sumber("NVMe SMART")?;
    let bukan_sata = Reason::new("bukan disk SATA")?;
    let disk = Disk {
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
    };
    Ok(DataBagian::Storage(Storage {
        disks: Value::measured(vec![disk], sumber("IOCTL_STORAGE_QUERY_PROPERTY")?),
    }))
}

fn os_kosong() -> Result<DataBagian, Galat> {
    let s = sumber("uji")?;
    Ok(DataBagian::Os(Os {
        name: Value::reported("OS Uji".to_string(), s.clone()),
        version: Value::reported("1.0".to_string(), s.clone()),
        build: Value::reported("100".to_string(), s.clone()),
        architecture: Value::reported("x86_64".to_string(), s.clone()),
        installed_at: Value::reported("2026-01-01".to_string(), s),
    }))
}

fn crash_kosong() -> Result<Crash, Galat> {
    Ok(Crash {
        events: Value::measured(Vec::new(), sumber("uji")?),
    })
}

fn crash_berisi() -> Result<Crash, Galat> {
    let kejadian = CrashEvent {
        occurred_at: Value::reported("2026-12-01T00:00:00Z".to_string(), sumber("uji")?),
        code: Value::reported("0x0000009F".to_string(), sumber("uji")?),
        source: Value::reported("BugCheck".to_string(), sumber("uji")?),
    };
    Ok(Crash {
        events: Value::reported(vec![kejadian], sumber("uji")?),
    })
}

enum Perilaku {
    Data(DataBagian),
    Galat(Reason),
    Panik(&'static str),
    Tidur(Duration, DataBagian),
}

struct ProbeUji {
    bagian: Bagian,
    nama: &'static str,
    butuh_admin: bool,
    perilaku: Perilaku,
    dipanggil: Arc<AtomicBool>,
}

impl ProbeUji {
    fn baru(bagian: Bagian, nama: &'static str, perilaku: Perilaku) -> Self {
        ProbeUji {
            bagian,
            nama,
            butuh_admin: false,
            perilaku,
            dipanggil: Arc::new(AtomicBool::new(false)),
        }
    }

    fn admin(mut self) -> Self {
        self.butuh_admin = true;
        self
    }

    fn penanda(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.dipanggil)
    }
}

impl Probe for ProbeUji {
    fn bagian(&self) -> Bagian {
        self.bagian
    }

    fn nama(&self) -> &'static str {
        self.nama
    }

    fn butuh_admin(&self) -> bool {
        self.butuh_admin
    }

    fn baca(&self, _konteks: &Konteks) -> Result<DataBagian, Reason> {
        self.dipanggil.store(true, Ordering::SeqCst);
        match &self.perilaku {
            Perilaku::Data(data) => Ok(data.clone()),
            Perilaku::Galat(alasan) => Err(alasan.clone()),
            Perilaku::Panik(pesan) => std::panic::panic_any(*pesan),
            Perilaku::Tidur(durasi, data) => {
                std::thread::sleep(*durasi);
                Ok(data.clone())
            }
        }
    }
}

/// Catatan yang dikirim fitur uji ke penguji.
struct Catatan {
    nama: &'static str,
    elevated: bool,
    nilai: String,
}

struct FiturUji {
    nama: &'static str,
    gagal: Option<Reason>,
    kirim: mpsc::Sender<Catatan>,
}

impl FiturTambahan for FiturUji {
    fn nama(&self) -> &'static str {
        self.nama
    }

    fn proses(&self, snapshot: &Snapshot, penilaian: &Penilaian) -> Result<(), Reason> {
        let _ = self.kirim.send(Catatan {
            nama: self.nama,
            elevated: snapshot.elevated,
            nilai: penilaian.nilai.as_str().to_string(),
        });
        match &self.gagal {
            Some(alasan) => Err(alasan.clone()),
            None => Ok(()),
        }
    }
}

fn rincian(hasil: &Hasil, bagian: Bagian) -> Option<String> {
    let gagal: &Gagal = hasil.gagal.iter().find(|g| g.bagian == bagian)?;
    Some(gagal.sebab.teks())
}

fn ada_temuan(hasil: &Hasil, id: &str) -> bool {
    hasil.penilaian.temuan.iter().any(|t| t.aturan == id)
}

#[test]
fn engine_mengisi_bagian_dan_menilai_kesehatan() -> HasilUji2 {
    let engine = Engine::baru()
        .dengan_admin(false)
        .dengan_probe(ProbeUji::baru(
            Bagian::Battery,
            "baterai",
            Perilaku::Data(baterai(40.0)?),
        ))
        .dengan_probe(ProbeUji::baru(
            Bagian::Storage,
            "nvme",
            Perilaku::Data(storage_nvme(0, 100)?),
        ));
    let sampul = sampul()?;
    let hasil = engine.jalankan(&sampul)?;

    assert_eq!(hasil.snapshot.machine_id, sampul.machine_id);
    assert_eq!(hasil.snapshot.taken_at, sampul.taken_at);
    assert_eq!(hasil.snapshot.tool_version, "0.1.0");
    assert!(!hasil.snapshot.elevated);
    assert!(hasil.gagal.is_empty(), "tidak ada bagian yang boleh gagal");
    assert!(hasil.fitur.is_empty());

    let baterai_section = hasil
        .snapshot
        .sections
        .battery
        .as_ref()
        .ok_or("bagian baterai harus ada")?;
    assert!(baterai_section.is_ready());
    let storage_section = hasil
        .snapshot
        .sections
        .storage
        .as_ref()
        .ok_or("bagian storage harus ada")?;
    assert!(storage_section.is_ready());

    assert_eq!(hasil.penilaian.nilai, Nilai::C);
    assert!(ada_temuan(&hasil, "BAT-WEAR-40"));
    assert!(ada_temuan(&hasil, "NVME-USED-100"));
    Ok(())
}

#[test]
fn probe_macet_menjadi_alasan_bagian_lain_tetap_terbaca() -> HasilUji2 {
    let macet = ProbeUji::baru(
        Bagian::Crash,
        "macet",
        Perilaku::Tidur(Duration::from_secs(2), DataBagian::Crash(crash_kosong()?)),
    );
    let engine = Engine::baru()
        .dengan_admin(false)
        .dengan_batas(Duration::from_millis(80))
        .dengan_probe(macet)
        .dengan_probe(ProbeUji::baru(
            Bagian::Os,
            "os",
            Perilaku::Data(os_kosong()?),
        ));
    let hasil = engine.jalankan(&sampul()?)?;

    let crash = hasil
        .snapshot
        .sections
        .crash
        .as_ref()
        .ok_or("bagian crash harus ada")?;
    assert_eq!(
        crash.reason().map(Reason::as_str),
        Some("batas waktu 80 milidetik terlampaui")
    );
    assert_eq!(
        rincian(&hasil, Bagian::Crash).as_deref(),
        Some("batas waktu 80 milidetik terlampaui")
    );
    match hasil.gagal.first().map(|g| &g.sebab) {
        Some(SebabGagal::BatasWaktu { batas }) => assert_eq!(*batas, Duration::from_millis(80)),
        lain => return Err(format!("sebab harus BatasWaktu, dapat {lain:?}").into()),
    }
    assert!(
        hasil
            .snapshot
            .sections
            .os
            .as_ref()
            .is_some_and(Section::is_ready)
    );
    Ok(())
}

#[test]
fn probe_panic_menjadi_alasan_bagian_lain_tetap_terbaca() -> HasilUji2 {
    let engine = Engine::baru()
        .dengan_admin(false)
        .dengan_probe(ProbeUji::baru(
            Bagian::Crash,
            "panik",
            Perilaku::Panik("ledakan uji"),
        ))
        .dengan_probe(ProbeUji::baru(
            Bagian::Os,
            "os",
            Perilaku::Data(os_kosong()?),
        ));
    let hasil = engine.jalankan(&sampul()?)?;

    let crash = hasil
        .snapshot
        .sections
        .crash
        .as_ref()
        .ok_or("bagian crash harus ada")?;
    assert_eq!(
        crash.reason().map(Reason::as_str),
        Some("probe panic: ledakan uji")
    );
    match hasil.gagal.first().map(|g| &g.sebab) {
        Some(SebabGagal::Panik { pesan }) => {
            assert_eq!(pesan.as_deref(), Some("ledakan uji"));
        }
        lain => return Err(format!("sebab harus Panik, dapat {lain:?}").into()),
    }
    assert!(
        hasil
            .snapshot
            .sections
            .os
            .as_ref()
            .is_some_and(Section::is_ready)
    );
    Ok(())
}

#[test]
fn probe_butuh_admin_tanpa_izin_menjadi_alasan_izin() -> HasilUji2 {
    let probe = ProbeUji::baru(
        Bagian::Crash,
        "admin",
        Perilaku::Data(DataBagian::Crash(crash_kosong()?)),
    )
    .admin();
    let penanda = probe.penanda();
    let engine = Engine::baru()
        .dengan_admin(false)
        .dengan_probe(probe)
        .dengan_probe(ProbeUji::baru(
            Bagian::Os,
            "os",
            Perilaku::Data(os_kosong()?),
        ));
    let hasil = engine.jalankan(&sampul()?)?;

    assert!(
        !penanda.load(Ordering::SeqCst),
        "probe tanpa izin tidak boleh dijalankan"
    );
    assert!(!hasil.snapshot.elevated);
    let crash = hasil
        .snapshot
        .sections
        .crash
        .as_ref()
        .ok_or("bagian crash harus ada")?;
    assert_eq!(
        crash.reason().map(Reason::as_str),
        Some("probe bagian crash butuh hak administrator")
    );
    match hasil.gagal.first().map(|g| &g.sebab) {
        Some(SebabGagal::TanpaIzin { bagian }) => assert_eq!(*bagian, Bagian::Crash),
        lain => return Err(format!("sebab harus TanpaIzin, dapat {lain:?}").into()),
    }
    assert!(
        hasil
            .snapshot
            .sections
            .os
            .as_ref()
            .is_some_and(Section::is_ready)
    );
    Ok(())
}

#[test]
fn probe_butuh_admin_dengan_izin_dijalankan() -> HasilUji2 {
    let probe = ProbeUji::baru(
        Bagian::Crash,
        "admin",
        Perilaku::Data(DataBagian::Crash(crash_kosong()?)),
    )
    .admin();
    let penanda = probe.penanda();
    let engine = Engine::baru().dengan_admin(true).dengan_probe(probe);
    let hasil = engine.jalankan(&sampul()?)?;

    assert!(penanda.load(Ordering::SeqCst));
    assert!(hasil.snapshot.elevated);
    assert!(hasil.gagal.is_empty());
    assert!(
        hasil
            .snapshot
            .sections
            .crash
            .as_ref()
            .is_some_and(Section::is_ready)
    );
    Ok(())
}

#[test]
fn probe_galat_membawa_alasan_sendiri() -> HasilUji2 {
    let alasan = Reason::new("tidak dilaporkan firmware")?;
    let engine = Engine::baru()
        .dengan_admin(false)
        .dengan_probe(ProbeUji::baru(
            Bagian::Crash,
            "galat",
            Perilaku::Galat(alasan),
        ));
    let hasil = engine.jalankan(&sampul()?)?;
    let crash = hasil
        .snapshot
        .sections
        .crash
        .as_ref()
        .ok_or("bagian crash harus ada")?;
    assert_eq!(
        crash.reason().map(Reason::as_str),
        Some("tidak dilaporkan firmware")
    );
    match hasil.gagal.first().map(|g| &g.sebab) {
        Some(SebabGagal::Galat(tercatat)) => {
            assert_eq!(tercatat.as_str(), "tidak dilaporkan firmware");
        }
        lain => return Err(format!("sebab harus Galat, dapat {lain:?}").into()),
    }
    Ok(())
}

#[test]
fn probe_salah_bagian_ditolak_engine() -> HasilUji2 {
    let engine = Engine::baru()
        .dengan_admin(false)
        .dengan_probe(ProbeUji::baru(
            Bagian::Cpu,
            "salah",
            Perilaku::Data(DataBagian::Crash(crash_kosong()?)),
        ));
    let hasil = engine.jalankan(&sampul()?)?;
    let cpu = hasil
        .snapshot
        .sections
        .cpu
        .as_ref()
        .ok_or("bagian cpu harus ada")?;
    assert_eq!(
        cpu.reason().map(Reason::as_str),
        Some("probe mengembalikan data bagian crash, bukan cpu")
    );
    assert!(hasil.snapshot.sections.crash.is_none());
    match hasil.gagal.first().map(|g| &g.sebab) {
        Some(SebabGagal::BagianTidakCocok {
            diharapkan,
            didapat,
        }) => {
            assert_eq!(*diharapkan, Bagian::Cpu);
            assert_eq!(*didapat, Bagian::Crash);
        }
        lain => return Err(format!("sebab harus BagianTidakCocok, dapat {lain:?}").into()),
    }
    Ok(())
}

#[test]
fn bagian_ganda_probe_kedua_diabaikan() -> HasilUji2 {
    let probe_kedua = ProbeUji::baru(
        Bagian::Crash,
        "kedua",
        Perilaku::Data(DataBagian::Crash(crash_berisi()?)),
    );
    let penanda_kedua = probe_kedua.penanda();
    let engine = Engine::baru()
        .dengan_admin(false)
        .dengan_probe(ProbeUji::baru(
            Bagian::Crash,
            "pertama",
            Perilaku::Data(DataBagian::Crash(crash_kosong()?)),
        ))
        .dengan_probe(probe_kedua);
    let hasil = engine.jalankan(&sampul()?)?;

    assert!(
        !penanda_kedua.load(Ordering::SeqCst),
        "probe kedua untuk bagian yang sama tidak boleh dijalankan"
    );
    let crash = hasil
        .snapshot
        .sections
        .crash
        .as_ref()
        .ok_or("bagian crash harus ada")?;
    assert_eq!(
        crash.data(),
        Some(&crash_kosong()?),
        "data probe pertama yang dipakai"
    );
    assert_eq!(
        rincian(&hasil, Bagian::Crash).as_deref(),
        Some("bagian crash sudah diisi probe lain")
    );
    Ok(())
}

#[test]
fn probe_berjalan_serentak() -> HasilUji2 {
    let a = ProbeUji::baru(
        Bagian::Crash,
        "a",
        Perilaku::Tidur(
            Duration::from_millis(250),
            DataBagian::Crash(crash_kosong()?),
        ),
    );
    let b = ProbeUji::baru(
        Bagian::Os,
        "b",
        Perilaku::Tidur(Duration::from_millis(250), os_kosong()?),
    );
    let engine = Engine::baru()
        .dengan_admin(false)
        .dengan_probe(a)
        .dengan_probe(b);
    let mulai = Instant::now();
    let hasil = engine.jalankan(&sampul()?)?;
    let lama = mulai.elapsed();
    assert!(
        lama < Duration::from_millis(450),
        "dua probe 250 ms harus selesai serentak, dapat {lama:?}"
    );
    assert!(hasil.snapshot.sections.crash.is_some());
    assert!(hasil.snapshot.sections.os.is_some());
    Ok(())
}

#[test]
fn fitur_tambahan_dipanggil_setelah_penilaian() -> HasilUji2 {
    let (kirim, terima) = mpsc::channel();
    let engine = Engine::baru()
        .dengan_admin(false)
        .dengan_probe(ProbeUji::baru(
            Bagian::Battery,
            "baterai",
            Perilaku::Data(baterai(40.0)?),
        ))
        .dengan_fitur(FiturUji {
            nama: "satu",
            gagal: None,
            kirim: kirim.clone(),
        })
        .dengan_fitur(FiturUji {
            nama: "dua",
            gagal: Some(Reason::new("riwayat tidak bisa ditulis")?),
            kirim,
        });
    let hasil = engine.jalankan(&sampul()?)?;

    assert_eq!(hasil.fitur.len(), 2, "dua fitur harus dicatat");
    let nama: Vec<&str> = hasil.fitur.iter().map(|f| f.nama).collect();
    assert_eq!(nama, vec!["satu", "dua"]);
    assert!(hasil.fitur.first().ok_or("fitur kosong")?.berhasil);
    assert!(hasil.fitur.first().ok_or("fitur kosong")?.alasan.is_none());
    let kedua = hasil.fitur.get(1).ok_or("fitur kosong")?;
    assert!(!kedua.berhasil);
    assert_eq!(
        kedua.alasan.as_ref().map(Reason::as_str),
        Some("riwayat tidak bisa ditulis")
    );
    assert_eq!(
        hasil.penilaian.nilai,
        Nilai::C,
        "penilaian tetap sah walau fitur kedua gagal"
    );

    let catatan: Vec<Catatan> = terima.try_iter().collect();
    assert_eq!(catatan.len(), 2);
    assert_eq!(catatan.first().map(|c| c.nama), Some("satu"));
    assert!(catatan.iter().all(|c| !c.elevated));
    assert!(catatan.iter().all(|c| c.nilai == "C"));
    Ok(())
}

#[test]
fn hasil_uji_diteruskan_ke_rules() -> HasilUji2 {
    let uji = HasilUji {
        ram_salah: Some(Value::measured(true, sumber("uji RAM CADiag")?)),
        throttling_stres: None,
    };
    let engine = Engine::baru()
        .dengan_admin(false)
        .dengan_probe(ProbeUji::baru(
            Bagian::Battery,
            "baterai",
            Perilaku::Data(baterai(5.0)?),
        ));
    let hasil = engine.jalankan_dengan_uji(&sampul()?, &uji)?;
    assert_eq!(hasil.penilaian.nilai, Nilai::D);
    assert!(ada_temuan(&hasil, "RAM-TEST-ERR"));
    Ok(())
}

#[test]
fn engine_tanpa_probe_menilai_tidak_cukup() -> HasilUji2 {
    let hasil = Engine::baru().dengan_admin(false).jalankan(&sampul()?)?;
    assert!(hasil.gagal.is_empty());
    assert!(hasil.fitur.is_empty());
    assert!(hasil.snapshot.sections.os.is_none());
    assert_eq!(hasil.penilaian.nilai, Nilai::TidakCukup);
    assert_eq!(hasil.penilaian.nilai.as_str(), "?");
    Ok(())
}

#[test]
fn elevated_nyata_sesuai_deteksi() -> HasilUji2 {
    let hasil = Engine::baru()
        .dengan_probe(ProbeUji::baru(
            Bagian::Os,
            "os",
            Perilaku::Data(os_kosong()?),
        ))
        .jalankan(&sampul()?)?;
    assert_eq!(hasil.snapshot.elevated, adalah_admin());
    Ok(())
}

#[test]
fn probe_bersama_dari_arc_ikut_berjalan() -> HasilUji2 {
    let probe: Arc<dyn Probe> = Arc::new(ProbeUji::baru(
        Bagian::Os,
        "os",
        Perilaku::Data(os_kosong()?),
    ));
    let hasil = Engine::baru()
        .dengan_admin(false)
        .dengan_probe_bersama(probe)
        .jalankan(&sampul()?)?;
    assert!(hasil.gagal.is_empty());
    let os = hasil
        .snapshot
        .sections
        .os
        .as_ref()
        .ok_or("bagian os harus ada")?;
    assert!(os.is_ready());
    Ok(())
}

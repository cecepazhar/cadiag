//! Uji trait `Probe`: batas waktu, panic, tanpa izin, galat, data salah
//! bagian, urutan hasil, dan deteksi hak administrator.

use std::error::Error;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use cadiag_model::{Crash, Os, Reason, Source, Value};
use cadiag_probe::{
    BATAS_BAKU, Bagian, DataBagian, Konteks, Probe, SebabGagal, adalah_admin, jalankan_semua,
};

type Galat = Box<dyn Error>;
type Hasil = Result<(), Galat>;

fn crash_kosong() -> Result<DataBagian, Galat> {
    let sumber = Source::new("uji")?;
    Ok(DataBagian::Crash(Crash {
        events: Value::measured(Vec::new(), sumber),
    }))
}

fn os_kosong() -> Result<DataBagian, Galat> {
    let sumber = Source::new("uji")?;
    Ok(DataBagian::Os(Os {
        name: Value::reported("OS Uji".to_string(), sumber.clone()),
        version: Value::reported("1.0".to_string(), sumber.clone()),
        build: Value::reported("100".to_string(), sumber.clone()),
        architecture: Value::reported("x86_64".to_string(), sumber.clone()),
        installed_at: Value::reported("2026-01-01".to_string(), sumber),
    }))
}

/// Perilaku probe uji.
enum Perilaku {
    Data(DataBagian),
    Galat(Reason),
    PanikTeks(&'static str),
    PanikString(&'static str),
    PanikBukanTeks,
    Tidur(Duration, DataBagian),
}

/// Probe uji yang perilakunya bisa diatur.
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
            Perilaku::PanikTeks(pesan) => std::panic::panic_any(*pesan),
            Perilaku::PanikString(pesan) => std::panic::panic_any((*pesan).to_string()),
            Perilaku::PanikBukanTeks => std::panic::panic_any(42_u32),
            Perilaku::Tidur(durasi, data) => {
                std::thread::sleep(*durasi);
                Ok(data.clone())
            }
        }
    }
}

#[test]
fn batas_baku_lima_detik() {
    assert_eq!(BATAS_BAKU, Duration::from_secs(5));
}

#[test]
fn semua_bagian_unik_dan_berkunci() -> Hasil {
    let semua = Bagian::SEMUA;
    assert_eq!(semua.len(), 11);
    let mut kunci: Vec<&str> = semua.iter().map(|b| b.kunci()).collect();
    kunci.sort_unstable();
    kunci.dedup();
    assert_eq!(kunci.len(), 11, "kunci bagian harus unik");
    assert!(kunci.iter().all(|k| !k.trim().is_empty()));
    assert_eq!(Bagian::Cpu.kunci(), "cpu");
    assert_eq!(Bagian::Crash.to_string(), "crash");
    Ok(())
}

#[test]
fn probe_normal_menghasilkan_data() -> Hasil {
    let probe = ProbeUji::baru(Bagian::Crash, "crash", Perilaku::Data(crash_kosong()?));
    let hasil = jalankan_semua(&[Arc::new(probe)], &Konteks::biasa(), BATAS_BAKU);
    let satu = hasil.first().ok_or("hasil kosong")?;
    assert_eq!(satu.bagian(), Bagian::Crash);
    assert_eq!(satu.data().ok_or("harus terbaca")?.bagian(), Bagian::Crash);
    assert!(satu.gagal().is_none());
    Ok(())
}

#[test]
fn probe_macet_menghasilkan_batas_waktu() -> Hasil {
    let probe = ProbeUji::baru(
        Bagian::Crash,
        "macet",
        Perilaku::Tidur(Duration::from_secs(2), crash_kosong()?),
    );
    let mulai = Instant::now();
    let batas = Duration::from_millis(50);
    let hasil = jalankan_semua(&[Arc::new(probe)], &Konteks::biasa(), batas);
    let lama = mulai.elapsed();
    assert!(
        lama < Duration::from_millis(600),
        "tidak boleh menunggu probe macet: {lama:?}"
    );
    let gagal = hasil
        .first()
        .ok_or("hasil kosong")?
        .gagal()
        .ok_or("harus gagal")?;
    assert_eq!(gagal.bagian, Bagian::Crash);
    match &gagal.sebab {
        SebabGagal::BatasWaktu { batas: tercatat } => assert_eq!(*tercatat, batas),
        lain => return Err(format!("sebab harus BatasWaktu, dapat {lain:?}").into()),
    }
    assert_eq!(gagal.sebab.teks(), "batas waktu 50 milidetik terlampaui");
    Ok(())
}

#[test]
fn probe_panic_teks_menjadi_alasan() -> Hasil {
    let probe = ProbeUji::baru(
        Bagian::Crash,
        "panik",
        Perilaku::PanikTeks("meledak di probe"),
    );
    let hasil = jalankan_semua(&[Arc::new(probe)], &Konteks::biasa(), BATAS_BAKU);
    let gagal = hasil
        .first()
        .ok_or("hasil kosong")?
        .gagal()
        .ok_or("harus gagal")?;
    assert_eq!(
        gagal.sebab,
        SebabGagal::Panik {
            pesan: Some("meledak di probe".to_string())
        }
    );
    assert_eq!(gagal.sebab.teks(), "probe panic: meledak di probe");
    Ok(())
}

#[test]
fn probe_panic_string_menjadi_alasan() -> Hasil {
    let probe = ProbeUji::baru(
        Bagian::Crash,
        "panik",
        Perilaku::PanikString("teks dinamis"),
    );
    let hasil = jalankan_semua(&[Arc::new(probe)], &Konteks::biasa(), BATAS_BAKU);
    let gagal = hasil
        .first()
        .ok_or("hasil kosong")?
        .gagal()
        .ok_or("harus gagal")?;
    assert_eq!(
        gagal.sebab,
        SebabGagal::Panik {
            pesan: Some("teks dinamis".to_string())
        }
    );
    Ok(())
}

#[test]
fn probe_panic_bukan_teks_tanpa_pesan() -> Hasil {
    let probe = ProbeUji::baru(Bagian::Crash, "panik", Perilaku::PanikBukanTeks);
    let hasil = jalankan_semua(&[Arc::new(probe)], &Konteks::biasa(), BATAS_BAKU);
    let gagal = hasil
        .first()
        .ok_or("hasil kosong")?
        .gagal()
        .ok_or("harus gagal")?;
    assert_eq!(gagal.sebab, SebabGagal::Panik { pesan: None });
    assert_eq!(gagal.sebab.teks(), "probe panic tanpa pesan");
    Ok(())
}

#[test]
fn probe_panic_teks_kosong_tanpa_pesan() -> Hasil {
    let probe = ProbeUji::baru(Bagian::Crash, "panik", Perilaku::PanikTeks("   "));
    let hasil = jalankan_semua(&[Arc::new(probe)], &Konteks::biasa(), BATAS_BAKU);
    let gagal = hasil
        .first()
        .ok_or("hasil kosong")?
        .gagal()
        .ok_or("harus gagal")?;
    assert_eq!(gagal.sebab, SebabGagal::Panik { pesan: None });
    Ok(())
}

#[test]
fn probe_butuh_admin_tanpa_izin_tidak_dijalankan() -> Hasil {
    let probe = ProbeUji::baru(Bagian::Crash, "admin", Perilaku::Data(crash_kosong()?)).admin();
    let penanda = probe.penanda();
    let hasil = jalankan_semua(&[Arc::new(probe)], &Konteks::biasa(), BATAS_BAKU);
    assert!(
        !penanda.load(Ordering::SeqCst),
        "probe tanpa izin tidak boleh dijalankan sama sekali"
    );
    let gagal = hasil
        .first()
        .ok_or("hasil kosong")?
        .gagal()
        .ok_or("harus gagal")?;
    assert_eq!(
        gagal.sebab,
        SebabGagal::TanpaIzin {
            bagian: Bagian::Crash
        }
    );
    assert_eq!(
        gagal.sebab.teks(),
        "probe bagian crash butuh hak administrator"
    );
    Ok(())
}

#[test]
fn probe_butuh_admin_dengan_izin_dijalankan() -> Hasil {
    let probe = ProbeUji::baru(Bagian::Crash, "admin", Perilaku::Data(crash_kosong()?)).admin();
    let penanda = probe.penanda();
    let hasil = jalankan_semua(&[Arc::new(probe)], &Konteks::admin(), BATAS_BAKU);
    assert!(penanda.load(Ordering::SeqCst));
    assert!(hasil.first().ok_or("hasil kosong")?.data().is_some());
    Ok(())
}

#[test]
fn probe_galat_meneruskan_alasan() -> Hasil {
    let alasan = Reason::new("tidak dilaporkan firmware")?;
    let probe = ProbeUji::baru(Bagian::Crash, "galat", Perilaku::Galat(alasan));
    let hasil = jalankan_semua(&[Arc::new(probe)], &Konteks::biasa(), BATAS_BAKU);
    let gagal = hasil
        .first()
        .ok_or("hasil kosong")?
        .gagal()
        .ok_or("harus gagal")?;
    match &gagal.sebab {
        SebabGagal::Galat(tercatat) => assert_eq!(tercatat.as_str(), "tidak dilaporkan firmware"),
        lain => return Err(format!("sebab harus Galat, dapat {lain:?}").into()),
    }
    assert_eq!(gagal.sebab.teks(), "tidak dilaporkan firmware");
    Ok(())
}

#[test]
fn probe_salah_bagian_ditolak() -> Hasil {
    let probe = ProbeUji::baru(Bagian::Cpu, "salah", Perilaku::Data(crash_kosong()?));
    let hasil = jalankan_semua(&[Arc::new(probe)], &Konteks::biasa(), BATAS_BAKU);
    let gagal = hasil
        .first()
        .ok_or("hasil kosong")?
        .gagal()
        .ok_or("harus gagal")?;
    assert_eq!(gagal.bagian, Bagian::Cpu);
    assert_eq!(
        gagal.sebab,
        SebabGagal::BagianTidakCocok {
            diharapkan: Bagian::Cpu,
            didapat: Bagian::Crash
        }
    );
    assert_eq!(
        gagal.sebab.teks(),
        "probe mengembalikan data bagian crash, bukan cpu"
    );
    Ok(())
}

#[test]
fn urutan_hasil_sesuai_daftar_probe() -> Hasil {
    let galat = Reason::new("gagal sendiri")?;
    let probes: Vec<Arc<dyn Probe>> = vec![
        Arc::new(ProbeUji::baru(Bagian::Crash, "a", Perilaku::Galat(galat))),
        Arc::new(ProbeUji::baru(
            Bagian::Os,
            "b",
            Perilaku::Data(os_kosong()?),
        )),
        Arc::new(ProbeUji::baru(
            Bagian::Cpu,
            "c",
            Perilaku::Data(crash_kosong()?),
        )),
        Arc::new(ProbeUji::baru(
            Bagian::Ram,
            "d",
            Perilaku::Data(crash_kosong()?),
        )),
    ];
    let hasil = jalankan_semua(&probes, &Konteks::biasa(), BATAS_BAKU);
    let urutan: Vec<Bagian> = hasil.iter().map(|h| h.bagian()).collect();
    assert_eq!(
        urutan,
        vec![Bagian::Crash, Bagian::Os, Bagian::Cpu, Bagian::Ram],
        "hasil harus urut seperti daftar probe"
    );
    assert!(hasil.first().ok_or("kosong")?.gagal().is_some());
    assert!(hasil.get(1).ok_or("kosong")?.data().is_some());
    assert!(hasil.get(2).ok_or("kosong")?.gagal().is_some());
    assert!(hasil.get(3).ok_or("kosong")?.gagal().is_some());
    Ok(())
}

#[test]
fn probe_berjalan_serentak() -> Hasil {
    let a = ProbeUji::baru(
        Bagian::Crash,
        "a",
        Perilaku::Tidur(Duration::from_millis(250), crash_kosong()?),
    );
    let b = ProbeUji::baru(
        Bagian::Os,
        "b",
        Perilaku::Tidur(Duration::from_millis(250), os_kosong()?),
    );
    let mulai = Instant::now();
    let hasil = jalankan_semua(&[Arc::new(a), Arc::new(b)], &Konteks::biasa(), BATAS_BAKU);
    let lama = mulai.elapsed();
    assert!(
        lama < Duration::from_millis(450),
        "dua probe 250 ms harus selesai serentak (< 450 ms), dapat {lama:?}"
    );
    assert!(hasil.iter().all(|h| h.data().is_some()));
    Ok(())
}

#[test]
fn probe_cepat_tidak_menunggu_yang_macet() -> Hasil {
    let cepat = ProbeUji::baru(Bagian::Crash, "cepat", Perilaku::Data(crash_kosong()?));
    let macet = ProbeUji::baru(
        Bagian::Os,
        "macet",
        Perilaku::Tidur(Duration::from_secs(2), os_kosong()?),
    );
    let mulai = Instant::now();
    let hasil = jalankan_semua(
        &[Arc::new(cepat), Arc::new(macet)],
        &Konteks::biasa(),
        Duration::from_millis(100),
    );
    let lama = mulai.elapsed();
    assert!(
        lama < Duration::from_millis(600),
        "hasil cepat tidak boleh menunggu probe macet: {lama:?}"
    );
    assert!(hasil.first().ok_or("hasil kosong")?.data().is_some());
    assert!(hasil.get(1).ok_or("hasil kosong")?.gagal().is_some());
    Ok(())
}

#[test]
fn semua_sebab_punya_teks_yang_sah() -> Hasil {
    let daftar = [
        SebabGagal::BatasWaktu {
            batas: Duration::from_secs(5),
        },
        SebabGagal::BatasWaktu {
            batas: Duration::from_millis(100),
        },
        SebabGagal::BatasWaktu {
            batas: Duration::from_millis(1500),
        },
        SebabGagal::Panik {
            pesan: Some("x".to_string()),
        },
        SebabGagal::Panik { pesan: None },
        SebabGagal::TanpaIzin {
            bagian: Bagian::Battery,
        },
        SebabGagal::Galat(Reason::new("tidak dilaporkan firmware")?),
        SebabGagal::BagianTidakCocok {
            diharapkan: Bagian::Cpu,
            didapat: Bagian::Ram,
        },
        SebabGagal::BagianGanda { bagian: Bagian::Os },
        SebabGagal::GagalMulai {
            pesan: "sumber daya habis".to_string(),
        },
        SebabGagal::TanpaHasil,
    ];
    for sebab in daftar {
        let teks = sebab.teks();
        assert!(!teks.trim().is_empty(), "teks kosong untuk {sebab:?}");
        assert!(Reason::new(teks).is_ok(), "teks harus sah untuk alasan");
    }
    assert_eq!(
        SebabGagal::BatasWaktu {
            batas: Duration::from_secs(5)
        }
        .teks(),
        "batas waktu 5 detik terlampaui"
    );
    assert_eq!(
        SebabGagal::BatasWaktu {
            batas: Duration::from_millis(1500)
        }
        .teks(),
        "batas waktu 1.5 detik terlampaui"
    );
    Ok(())
}

#[test]
fn deteksi_admin_mengembalikan_jawaban_stabil() {
    let pertama = adalah_admin();
    let kedua = adalah_admin();
    assert_eq!(pertama, kedua, "dua panggilan harus sama");
    println!("adalah_admin={pertama}");
}

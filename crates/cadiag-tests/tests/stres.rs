//! Uji batas keselamatan stres CPU dengan sensor tiruan.
//!
//! Semua uji berjalan di Windows (dan platform lain) tanpa hardware khusus:
//! sumber sensor berupa trait [`SumberStres`] tiruan. Yang dibuktikan:
//! berhenti pada 95 °C atau 5 °C di bawah batas CPU, berhenti tanpa suhu
//! paling lama 60 detik, berhenti saat sensor hilang, pembatalan di bawah
//! 1 detik, dan pencatatan frekuensi/suhu/throttling.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use cadiag_model::{Reason, Source, Value};
use cadiag_tests::{
    BATAS_SUHU_C, BATAS_WAKTU_TANPA_SUHU, HasilStres, NilaiSensor, OpsiStres, Pembatalan,
    SebabBerhenti, SumberStres, batas_waktu_efektif, jalankan_stres, suhu_henti_c,
};

fn sumber() -> Source {
    Source::dari_teks("sensor tiruan uji")
}

fn suhu(nilai: f64) -> Value<f64> {
    Value::reported(nilai, sumber())
}

fn suhu_tidak(sebab: &str) -> Value<f64> {
    Value::absent(Reason::dari_teks(sebab))
}

fn freq(nilai: f64) -> Value<f64> {
    Value::reported(nilai, sumber())
}

fn throttle(nilai: bool) -> Value<bool> {
    Value::reported(nilai, sumber())
}

/// Sensor tiruan dengan urutan bacaan; bacaan terakhir diulang.
struct SensorTiruan {
    batas: Value<f64>,
    suhu: Vec<Value<f64>>,
    frekuensi: Vec<Value<f64>>,
    throttling: Vec<Value<bool>>,
    indeks: usize,
    panggilan: Arc<AtomicUsize>,
    tunda: Duration,
}

impl SensorTiruan {
    fn baru(suhu: Vec<Value<f64>>) -> Self {
        Self {
            batas: Value::absent(Reason::dari_teks("batas CPU tidak tersedia (tiruan)")),
            suhu,
            frekuensi: vec![freq(3000.0)],
            throttling: vec![throttle(false)],
            indeks: 0,
            panggilan: Arc::new(AtomicUsize::new(0)),
            tunda: Duration::ZERO,
        }
    }

    fn dengan_batas(mut self, batas: f64) -> Self {
        self.batas = Value::reported(batas, sumber());
        self
    }

    fn dengan_frekuensi(mut self, daftar: Vec<Value<f64>>) -> Self {
        self.frekuensi = daftar;
        self
    }

    fn dengan_throttling(mut self, daftar: Vec<Value<bool>>) -> Self {
        self.throttling = daftar;
        self
    }

    fn dengan_tunda(mut self, tunda: Duration) -> Self {
        self.tunda = tunda;
        self
    }

    fn panggilan(&self) -> Arc<AtomicUsize> {
        Arc::clone(&self.panggilan)
    }

    fn pilih<T: Clone>(daftar: &[T], indeks: usize, cadangan: impl FnOnce() -> T) -> T {
        if daftar.is_empty() {
            return cadangan();
        }
        let posisi = indeks.min(daftar.len().saturating_sub(1));
        daftar.get(posisi).cloned().unwrap_or_else(cadangan)
    }
}

impl SumberStres for SensorTiruan {
    fn batas_cpu_c(&mut self) -> Value<f64> {
        self.batas.clone()
    }

    fn sampel(&mut self) -> NilaiSensor {
        if !self.tunda.is_zero() {
            thread::sleep(self.tunda);
        }
        let i = self.indeks;
        self.indeks = self.indeks.saturating_add(1);
        self.panggilan.fetch_add(1, Ordering::SeqCst);
        NilaiSensor {
            suhu_c: Self::pilih(&self.suhu, i, || suhu_tidak("tidak ada suhu tiruan")),
            frekuensi_mhz: Self::pilih(&self.frekuensi, i, || {
                Value::absent(Reason::dari_teks("tidak ada frekuensi tiruan"))
            }),
            throttling: Self::pilih(&self.throttling, i, || {
                Value::absent(Reason::dari_teks("tidak ada throttling tiruan"))
            }),
        }
    }
}

/// Sensor tiruan bersama yang bisa dibaca/diubah uji.
struct SensorBersama {
    nilai: Arc<Mutex<NilaiSensor>>,
}

impl SumberStres for SensorBersama {
    fn sampel(&mut self) -> NilaiSensor {
        match self.nilai.lock() {
            Ok(guard) => guard.clone(),
            Err(_) => NilaiSensor::tidak_tersedia("kunci sensor tiruan rusak"),
        }
    }
}

fn uji_opsi(durasi: Duration, interval: Duration) -> OpsiStres {
    OpsiStres::baru()
        .dengan_durasi(durasi)
        .dengan_interval(interval)
        .dengan_thread(1)
}

fn panggilan(hasil: &HasilStres) -> usize {
    hasil.sampel.len()
}

#[test]
fn suhu_henti_memilih_yang_lebih_rendah() {
    assert_eq!(suhu_henti_c(None), BATAS_SUHU_C);
    assert_eq!(suhu_henti_c(Some(100.0)), 95.0);
    assert_eq!(suhu_henti_c(Some(110.0)), 95.0);
    assert_eq!(suhu_henti_c(Some(90.0)), 85.0);
    assert_eq!(suhu_henti_c(Some(98.0)), 93.0);
    assert_eq!(suhu_henti_c(Some(f64::NAN)), 95.0);
}

#[test]
fn batas_waktu_tanpa_suhu_60_detik() {
    assert_eq!(
        batas_waktu_efektif(Duration::from_secs(1800), false),
        BATAS_WAKTU_TANPA_SUHU
    );
    assert_eq!(BATAS_WAKTU_TANPA_SUHU, Duration::from_secs(60));
    assert_eq!(
        batas_waktu_efektif(Duration::from_secs(1800), true),
        Duration::from_secs(1800)
    );
    assert_eq!(
        batas_waktu_efektif(Duration::from_millis(150), false),
        Duration::from_millis(150)
    );
}

#[test]
fn berhenti_pada_95_derajat() {
    let sensor = SensorTiruan::baru(vec![suhu(80.0), suhu(94.9), suhu(95.0), suhu(99.0)]);
    let opsi = uji_opsi(Duration::from_secs(5), Duration::from_millis(10));
    let hasil = jalankan_stres(sensor, opsi);
    assert_eq!(hasil.sebab_berhenti, SebabBerhenti::SuhuBatas);
    assert_eq!(hasil.suhu_henti_c, 95.0);
    assert_eq!(hasil.suhu_tertinggi_c.value().copied(), Some(95.0));
    assert!(panggilan(&hasil) >= 3, "sampel: {}", panggilan(&hasil));
    assert!(
        hasil.durasi_ms < 3_000,
        "harus berhenti jauh sebelum durasi: {} ms",
        hasil.durasi_ms
    );
}

#[test]
fn berhenti_pada_5_derajat_di_bawah_batas_cpu() {
    let sensor =
        SensorTiruan::baru(vec![suhu(80.0), suhu(84.9), suhu(85.0), suhu(90.0)]).dengan_batas(90.0);
    let opsi = uji_opsi(Duration::from_secs(5), Duration::from_millis(10));
    let hasil = jalankan_stres(sensor, opsi);
    assert_eq!(hasil.sebab_berhenti, SebabBerhenti::SuhuBatas);
    assert_eq!(hasil.suhu_henti_c, 85.0);
    assert_eq!(hasil.batas_cpu_c.value().copied(), Some(90.0));
    assert_eq!(hasil.suhu_tertinggi_c.value().copied(), Some(85.0));
}

#[test]
fn batas_cpu_tinggi_tetap_berhenti_di_95() {
    let sensor = SensorTiruan::baru(vec![suhu(96.0)]).dengan_batas(110.0);
    let opsi = uji_opsi(Duration::from_secs(5), Duration::from_millis(10));
    let hasil = jalankan_stres(sensor, opsi);
    assert_eq!(hasil.sebab_berhenti, SebabBerhenti::SuhuBatas);
    assert_eq!(hasil.suhu_henti_c, 95.0);
}

#[test]
fn tanpa_suhu_berhenti_saat_waktu_habis() {
    let sensor = SensorTiruan::baru(vec![suhu_tidak("sensor suhu tidak terpasang")]);
    let opsi = uji_opsi(Duration::from_millis(500), Duration::from_millis(20));
    let hasil = jalankan_stres(sensor, opsi);
    assert_eq!(hasil.sebab_berhenti, SebabBerhenti::WaktuHabis);
    assert!(hasil.durasi_ms >= 450, "durasi {} ms", hasil.durasi_ms);
    assert!(hasil.durasi_ms < 2_000, "durasi {} ms", hasil.durasi_ms);
    let alasan = hasil
        .suhu_tertinggi_c
        .reason()
        .map(|r| r.as_str().to_string())
        .unwrap_or_default();
    assert!(
        alasan.contains("tidak terpasang") || alasan.contains("tidak ada bacaan suhu"),
        "{alasan}"
    );
    assert!(panggilan(&hasil) >= 1, "sampel: {}", panggilan(&hasil));
}

#[test]
fn sensor_hilang_setelah_terbaca_menghentikan_tes() {
    let sensor = SensorTiruan::baru(vec![
        suhu(60.0),
        suhu(62.0),
        suhu_tidak("sensor suhu dicabut"),
        suhu(63.0),
    ]);
    let opsi = uji_opsi(Duration::from_secs(30), Duration::from_millis(10));
    let hasil = jalankan_stres(sensor, opsi);
    assert_eq!(hasil.sebab_berhenti, SebabBerhenti::SensorSuhuHilang);
    assert_eq!(hasil.suhu_tertinggi_c.value().copied(), Some(62.0));
    assert!(
        hasil.durasi_ms < 2_000,
        "tidak boleh menunggu 30 detik: {} ms",
        hasil.durasi_ms
    );
    let terakhir = hasil.sampel.last().map(|s| s.suhu_c.clone());
    let alasan = terakhir
        .as_ref()
        .and_then(|v| v.reason())
        .map(|r| r.as_str().to_string())
        .unwrap_or_default();
    assert!(alasan.contains("dicabut"), "{alasan}");
}

#[test]
fn pembatalan_selesai_di_bawah_satu_detik() {
    let batal = Pembatalan::baru();
    let nilai = Arc::new(Mutex::new(NilaiSensor {
        suhu_c: suhu(50.0),
        frekuensi_mhz: freq(3200.0),
        throttling: throttle(false),
    }));
    let sensor = SensorBersama { nilai };
    let opsi = uji_opsi(Duration::from_secs(30), Duration::from_millis(20))
        .dengan_pembatalan(batal.clone());
    let (pengirim, penerima) = std::sync::mpsc::channel();
    let pegangan = thread::spawn(move || {
        let hasil = jalankan_stres(sensor, opsi);
        let _ = pengirim.send(hasil);
    });
    thread::sleep(Duration::from_millis(120));
    let sebelum = Instant::now();
    batal.batalkan();
    let hasil = match penerima.recv_timeout(Duration::from_secs(3)) {
        Ok(hasil) => hasil,
        Err(_) => {
            let _ = pegangan.join();
            panic!("tes tidak berhenti setelah pembatalan");
        }
    };
    let latensi = sebelum.elapsed();
    let _ = pegangan.join();
    assert_eq!(hasil.sebab_berhenti, SebabBerhenti::Dibatalkan);
    assert!(
        latensi < Duration::from_secs(1),
        "latensi pembatalan {} ms harus di bawah 1000 ms",
        latensi.as_millis()
    );
    assert!(hasil.durasi_ms < 1_000, "durasi {} ms", hasil.durasi_ms);
}

#[test]
fn pembatalan_tetap_cepat_saat_sensor_lambat() {
    let batal = Pembatalan::baru();
    let sensor = SensorTiruan::baru(vec![suhu(50.0)]).dengan_tunda(Duration::from_millis(1500));
    let opsi = uji_opsi(Duration::from_secs(30), Duration::from_millis(20))
        .dengan_pembatalan(batal.clone());
    let (pengirim, penerima) = std::sync::mpsc::channel();
    let pegangan = thread::spawn(move || {
        let hasil = jalankan_stres(sensor, opsi);
        let _ = pengirim.send(hasil);
    });
    thread::sleep(Duration::from_millis(80));
    let sebelum = Instant::now();
    batal.batalkan();
    let hasil = match penerima.recv_timeout(Duration::from_secs(2)) {
        Ok(hasil) => hasil,
        Err(_) => {
            let _ = pegangan.join();
            panic!("pembatalan tertahan sensor lambat");
        }
    };
    let latensi = sebelum.elapsed();
    let _ = pegangan.join();
    assert_eq!(hasil.sebab_berhenti, SebabBerhenti::Dibatalkan);
    assert!(
        latensi < Duration::from_secs(1),
        "latensi pembatalan {} ms saat sensor lambat",
        latensi.as_millis()
    );
}

#[test]
fn pembatalan_sebelum_mulai_langsung_berhenti() {
    let batal = Pembatalan::baru();
    batal.batalkan();
    let sensor = SensorTiruan::baru(vec![suhu(50.0)]);
    let panggilan_sensor = sensor.panggilan();
    let opsi =
        uji_opsi(Duration::from_secs(30), Duration::from_millis(20)).dengan_pembatalan(batal);
    let mulai = Instant::now();
    let hasil = jalankan_stres(sensor, opsi);
    assert_eq!(hasil.sebab_berhenti, SebabBerhenti::Dibatalkan);
    assert!(mulai.elapsed() < Duration::from_millis(200));
    assert_eq!(panggilan_sensor.load(Ordering::SeqCst), 0);
    assert!(hasil.sampel.is_empty());
}

#[test]
fn mencatat_frekuensi_suhu_dan_throttling() {
    let sensor = SensorTiruan::baru(vec![suhu(70.0)])
        .dengan_frekuensi(vec![freq(3600.0), freq(3200.0), freq(3400.0)])
        .dengan_throttling(vec![throttle(true), throttle(true), throttle(false)]);
    let opsi = uji_opsi(Duration::from_millis(500), Duration::from_millis(20));
    let hasil = jalankan_stres(sensor, opsi);
    assert_eq!(hasil.sebab_berhenti, SebabBerhenti::WaktuHabis);
    assert_eq!(hasil.suhu_tertinggi_c.value().copied(), Some(70.0));
    let maks = hasil
        .frekuensi_tertinggi_mhz
        .value()
        .copied()
        .unwrap_or(0.0);
    let rata = hasil.frekuensi_rata_mhz.value().copied().unwrap_or(0.0);
    assert!(maks >= 3600.0, "frekuensi maks {maks}");
    assert!((3200.0..=3600.0).contains(&rata), "frekuensi rata {rata}");
    assert_eq!(hasil.throttling.value().copied(), Some(true));
    assert!(panggilan(&hasil) >= 1, "sampel: {}", panggilan(&hasil));
    assert!(hasil.sampel.iter().all(|s| s.suhu_c.is_available()));
}

#[test]
fn nilai_tidak_terbaca_menjadi_tidak_tersedia_beralasan() {
    let sensor = SensorTiruan::baru(vec![suhu_tidak("sensor suhu tidak ada")])
        .dengan_frekuensi(vec![Value::absent(Reason::dari_teks(
            "frekuensi CPU tidak terbaca",
        ))])
        .dengan_throttling(vec![Value::absent(Reason::dari_teks(
            "throttling tidak tersedia tanpa driver",
        ))]);
    let opsi = uji_opsi(Duration::from_millis(120), Duration::from_millis(20));
    let hasil = jalankan_stres(sensor, opsi);
    for (nama, nilai) in [
        ("suhu", hasil.suhu_tertinggi_c.reason()),
        ("frekuensi maks", hasil.frekuensi_tertinggi_mhz.reason()),
        ("frekuensi rata", hasil.frekuensi_rata_mhz.reason()),
        ("throttling", hasil.throttling.reason()),
    ] {
        let alasan = nilai.map(|r| r.as_str().to_string()).unwrap_or_default();
        assert!(!alasan.is_empty(), "{nama} harus punya alasan");
    }
    assert!(hasil.frekuensi_tertinggi_mhz.value().is_none());
    assert!(hasil.throttling.value().is_none());
}

#[test]
fn tanpa_batas_cpu_memakai_95() {
    let sensor = SensorTiruan::baru(vec![suhu(95.1)]);
    let opsi = uji_opsi(Duration::from_secs(5), Duration::from_millis(10));
    let hasil = jalankan_stres(sensor, opsi);
    assert_eq!(hasil.sebab_berhenti, SebabBerhenti::SuhuBatas);
    assert_eq!(hasil.suhu_henti_c, 95.0);
    assert!(hasil.batas_cpu_c.reason().is_some());
}

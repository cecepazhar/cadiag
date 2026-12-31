//! Stres CPU aman (FR-13, 02-Arsitektur bagian 5).
//!
//! Aturan keselamatan:
//!
//! - Tes berhenti pada 95 °C atau 5 °C di bawah batas suhu CPU, mana yang
//!   lebih rendah ([`suhu_henti_c`]). Tanpa batas CPU yang terbaca, batas
//!   tetap 95 °C.
//! - Tanpa bacaan suhu sama sekali, tes paling lama berjalan 60 detik
//!   ([`BATAS_WAKTU_TANPA_SUHU`]).
//! - Bila suhu pernah terbaca lalu sensor hilang, tes berhenti segera; suhu
//!   yang tidak bisa dipantau tidak boleh dibiarkan tanpa batas suhu.
//! - Pembatalan selalu tersedia lewat [`Pembatalan`]. Koordinator memeriksa
//!   tanda batal di bawah 25 ms dan pembacaan sensor berjalan di thread
//!   sendiri, sehingga pembatalan selesai di bawah 1 detik meskipun sensor
//!   lambat atau macet.
//!
//! Frekuensi, suhu, dan throttling dicatat per sampel dan diringkas bila
//! sumbernya menyediakan nilai. Nilai yang tidak tersedia selalu membawa
//! alasan (`Value::Absent`), bukan nol.
//!
//! Beban CPU dihasilkan oleh loop aritmetika Rust yang aman: tidak ada
//! penulisan MSR, register, atau berkas.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use cadiag_model::{Quality, Reason, Source, Value};

/// Batas suhu tetap dalam derajat Celsius (02 bagian 5).
pub const BATAS_SUHU_C: f64 = 95.0;
/// Selisih dari batas suhu CPU dalam derajat Celsius (02 bagian 5).
pub const SELISIH_BATAS_CPU_C: f64 = 5.0;
/// Batas waktu tes bila suhu tidak pernah terbaca (02 bagian 5).
pub const BATAS_WAKTU_TANPA_SUHU: Duration = Duration::from_secs(60);
/// Jarak sampel bawaan.
pub const INTERVAL_SAMPEL_BAKU: Duration = Duration::from_millis(200);
/// Jarak sampel terpendek yang dipakai.
pub const INTERVAL_SAMPEL_MIN: Duration = Duration::from_millis(10);
/// Batas atas jumlah thread beban CPU.
const THREAD_MAKS: usize = 256;
/// Jeda tunggu koordinator saat menunggu sampel; menentukan kesigapan batal.
const JEDA_KOORDINATOR: Duration = Duration::from_millis(25);

/// Suhu henti: 95 °C atau 5 °C di bawah batas CPU, mana yang lebih rendah.
///
/// Batas CPU yang tidak ada atau tidak wajar (bukan angka hingga) memakai
/// batas tetap 95 °C.
pub fn suhu_henti_c(batas_cpu_c: Option<f64>) -> f64 {
    match batas_cpu_c {
        Some(batas) if batas.is_finite() => BATAS_SUHU_C.min(batas - SELISIH_BATAS_CPU_C),
        _ => BATAS_SUHU_C,
    }
}

/// Batas waktu efektif: tanpa suhu, paling lama 60 detik.
pub fn batas_waktu_efektif(durasi: Duration, ada_suhu: bool) -> Duration {
    if ada_suhu {
        durasi
    } else {
        durasi.min(BATAS_WAKTU_TANPA_SUHU)
    }
}

/// Tanda batal yang bisa dibagikan ke pemanggil dan ke koordinator tes.
///
/// Tombol batal di UI memegang salinan [`Pembatalan`] ini dan memanggil
/// [`Pembatalan::batalkan`]; tes memeriksanya di bawah 1 detik.
#[derive(Debug, Clone, Default)]
pub struct Pembatalan {
    tanda: Arc<AtomicBool>,
}

impl Pembatalan {
    /// Tanda batal baru yang belum aktif.
    pub fn baru() -> Self {
        Self::default()
    }

    /// Meminta tes berhenti.
    pub fn batalkan(&self) {
        self.tanda.store(true, Ordering::SeqCst);
    }

    /// Benar bila pembatalan sudah diminta.
    pub fn dibatalkan(&self) -> bool {
        self.tanda.load(Ordering::SeqCst)
    }
}

/// Satu bacaan sensor untuk satu sampel stres.
#[derive(Debug, Clone, PartialEq)]
pub struct NilaiSensor {
    /// Suhu CPU dalam derajat Celsius.
    pub suhu_c: Value<f64>,
    /// Frekuensi CPU dalam MHz.
    pub frekuensi_mhz: Value<f64>,
    /// Throttling termal saat sampel diambil.
    pub throttling: Value<bool>,
}

impl NilaiSensor {
    /// Semua medan tidak tersedia dengan alasan yang sama.
    pub fn tidak_tersedia(alasan: &str) -> Self {
        Self {
            suhu_c: Value::absent(Reason::dari_teks(alasan)),
            frekuensi_mhz: Value::absent(Reason::dari_teks(alasan)),
            throttling: Value::absent(Reason::dari_teks(alasan)),
        }
    }
}

/// Sumber sensor untuk tes stres. Implementasi tiruan dipakai uji; implementasi
/// nyata ada di [`crate::sumber::SumberSistem`].
pub trait SumberStres: Send {
    /// Batas suhu CPU (TjMax) dalam derajat Celsius bila diketahui.
    fn batas_cpu_c(&mut self) -> Value<f64> {
        Value::absent(Reason::dari_teks(
            "batas suhu CPU tidak dilaporkan sumber sensor",
        ))
    }

    /// Satu bacaan suhu, frekuensi, dan throttling.
    fn sampel(&mut self) -> NilaiSensor;
}

/// Pilihan tes. Batas keselamatan suhu tidak bisa diubah lewat pilihan ini.
#[derive(Debug, Clone)]
pub struct OpsiStres {
    /// Durasi yang diminta; tanpa bacaan suhu dipotong menjadi 60 detik.
    pub durasi: Duration,
    /// Jarak antar sampel; minimal [`INTERVAL_SAMPEL_MIN`].
    pub interval_sampel: Duration,
    /// Jumlah thread beban; `None` memakai semua prosesor logis.
    pub jumlah_thread: Option<usize>,
    /// Tanda batal.
    pub pembatalan: Pembatalan,
}

impl Default for OpsiStres {
    fn default() -> Self {
        Self {
            durasi: BATAS_WAKTU_TANPA_SUHU,
            interval_sampel: INTERVAL_SAMPEL_BAKU,
            jumlah_thread: None,
            pembatalan: Pembatalan::baru(),
        }
    }
}

impl OpsiStres {
    /// Pilihan bawaan: 60 detik, sampel tiap 200 ms, semua thread.
    pub fn baru() -> Self {
        Self::default()
    }

    /// Mengganti durasi yang diminta.
    pub fn dengan_durasi(mut self, durasi: Duration) -> Self {
        self.durasi = durasi;
        self
    }

    /// Mengganti jarak sampel (dibatasi minimal [`INTERVAL_SAMPEL_MIN`]).
    pub fn dengan_interval(mut self, interval: Duration) -> Self {
        self.interval_sampel = interval.max(INTERVAL_SAMPEL_MIN);
        self
    }

    /// Mengganti jumlah thread beban (minimal 1).
    pub fn dengan_thread(mut self, jumlah: usize) -> Self {
        self.jumlah_thread = Some(jumlah.max(1));
        self
    }

    /// Memakai tanda batal tertentu.
    pub fn dengan_pembatalan(mut self, pembatalan: Pembatalan) -> Self {
        self.pembatalan = pembatalan;
        self
    }
}

/// Sebab tes stres berhenti.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SebabBerhenti {
    /// Suhu mencapai batas henti.
    SuhuBatas,
    /// Durasi habis (paling lama 60 detik bila tanpa suhu).
    WaktuHabis,
    /// Pengguna membatalkan.
    Dibatalkan,
    /// Sensor suhu hilang setelah sebelumnya memberi bacaan.
    SensorSuhuHilang,
}

impl SebabBerhenti {
    /// Kode singkat yang stabil untuk log/JSON.
    pub fn as_str(self) -> &'static str {
        match self {
            SebabBerhenti::SuhuBatas => "suhu_batas",
            SebabBerhenti::WaktuHabis => "waktu_habis",
            SebabBerhenti::Dibatalkan => "dibatalkan",
            SebabBerhenti::SensorSuhuHilang => "sensor_suhu_hilang",
        }
    }
}

/// Satu sampel yang tercatat selama tes.
#[derive(Debug, Clone, PartialEq)]
pub struct Sampel {
    /// Waktu sejak tes mulai, dalam milidetik.
    pub waktu_ms: u64,
    /// Suhu CPU saat sampel.
    pub suhu_c: Value<f64>,
    /// Frekuensi CPU saat sampel.
    pub frekuensi_mhz: Value<f64>,
    /// Throttling saat sampel.
    pub throttling: Value<bool>,
}

/// Hasil lengkap satu tes stres.
#[derive(Debug, Clone, PartialEq)]
pub struct HasilStres {
    /// Sebab tes berhenti.
    pub sebab_berhenti: SebabBerhenti,
    /// Lama tes berjalan, dalam milidetik.
    pub durasi_ms: u64,
    /// Batas suhu henti yang berlaku.
    pub suhu_henti_c: f64,
    /// Batas suhu CPU yang dilaporkan sensor, atau alasan tidak tersedia.
    pub batas_cpu_c: Value<f64>,
    /// Suhu tertinggi yang tercatat.
    pub suhu_tertinggi_c: Value<f64>,
    /// Frekuensi tertinggi yang tercatat.
    pub frekuensi_tertinggi_mhz: Value<f64>,
    /// Rata-rata frekuensi dari sampel yang terbaca.
    pub frekuensi_rata_mhz: Value<f64>,
    /// `true` bila ada sampel yang melaporkan throttling.
    pub throttling: Value<bool>,
    /// Jumlah thread beban yang dipakai.
    pub jumlah_thread: usize,
    /// Semua sampel yang tercatat, urut waktu.
    pub sampel: Vec<Sampel>,
}

/// Paket dari thread sampler ke koordinator.
struct Paket {
    nilai: NilaiSensor,
    batas: Option<Value<f64>>,
}

/// Menjalankan tes stres CPU dengan batas keselamatan 02 bagian 5.
pub fn jalankan_stres<S>(sumber: S, opsi: OpsiStres) -> HasilStres
where
    S: SumberStres + 'static,
{
    let interval = opsi.interval_sampel.max(INTERVAL_SAMPEL_MIN);
    let durasi = opsi.durasi;

    if opsi.pembatalan.dibatalkan() {
        return hasil_batal_awal();
    }

    let berhenti = Arc::new(AtomicBool::new(false));
    let jumlah_thread = hitung_thread(opsi.jumlah_thread);
    let mut pekerja = Vec::with_capacity(jumlah_thread);
    for indeks in 0..jumlah_thread {
        let tanda = Arc::clone(&berhenti);
        let pegangan = thread::spawn(move || beban_kerja(tanda, indeks as u64));
        pekerja.push(pegangan);
    }

    let (pengirim, penerima) = mpsc::channel::<Paket>();
    {
        let tanda = Arc::clone(&berhenti);
        let batal = opsi.pembatalan.clone();
        let pegangan = thread::spawn(move || {
            jalankan_sampler(sumber, interval, tanda, batal, pengirim);
        });
        // Sampler sengaja dilepas: bila sensor macet, pembatalan tetap tepat
        // waktu dan thread itu keluar sendiri setelah pembacaannya selesai.
        drop(pegangan);
    }

    let mulai = Instant::now();
    let mut sampel: Vec<Sampel> = Vec::new();
    let mut batas_cpu = Value::absent(Reason::dari_teks(
        "batas suhu CPU belum terbaca sebelum tes berhenti",
    ));
    let mut suhu_henti = BATAS_SUHU_C;
    let mut pernah_suhu = false;
    let mut suhu_maks: Option<(f64, Quality, Source)> = None;
    let mut suhu_alasan: Option<String> = None;
    let mut frekuensi_maks: Option<(f64, Quality, Source)> = None;
    let mut frekuensi_jumlah = 0_usize;
    let mut frekuensi_total = 0.0_f64;
    let mut frekuensi_contoh: Option<(Quality, Source)> = None;
    let mut frekuensi_alasan: Option<String> = None;
    let mut throttling_hasil: Option<Value<bool>> = None;
    let mut throttling_alasan: Option<String> = None;

    let sebab = loop {
        if opsi.pembatalan.dibatalkan() {
            break SebabBerhenti::Dibatalkan;
        }
        let batas_waktu = batas_waktu_efektif(durasi, pernah_suhu);
        let lewat = mulai.elapsed();
        if lewat >= batas_waktu {
            break SebabBerhenti::WaktuHabis;
        }
        let tunggu = batas_waktu.saturating_sub(lewat).min(JEDA_KOORDINATOR);
        let paket = match penerima.recv_timeout(tunggu) {
            Ok(paket) => paket,
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => {
                if opsi.pembatalan.dibatalkan() {
                    break SebabBerhenti::Dibatalkan;
                }
                suhu_alasan.get_or_insert_with(|| {
                    "sumber sampel berhenti sebelum tes selesai".to_string()
                });
                break SebabBerhenti::SensorSuhuHilang;
            }
        };

        if let Some(batas) = paket.batas {
            if let Some(nilai) = batas.value() {
                suhu_henti = suhu_henti_c(Some(*nilai));
            }
            if batas_cpu.reason().is_some() {
                batas_cpu = batas;
            }
        }

        let waktu_ms = ke_ms(mulai.elapsed());
        let mut kena_suhu = false;
        let mut sensor_hilang = false;

        match &paket.nilai.suhu_c {
            Value::Present {
                value,
                quality,
                source,
            } => {
                pernah_suhu = true;
                let lebih_tinggi = suhu_maks.as_ref().is_none_or(|(maks, _, _)| *value > *maks);
                if lebih_tinggi {
                    suhu_maks = Some((*value, *quality, source.clone()));
                }
                if *value >= suhu_henti {
                    kena_suhu = true;
                }
            }
            Value::Absent { reason } => {
                suhu_alasan = Some(reason.as_str().to_string());
                if pernah_suhu {
                    sensor_hilang = true;
                }
            }
        }

        match &paket.nilai.frekuensi_mhz {
            Value::Present {
                value,
                quality,
                source,
            } => {
                frekuensi_jumlah += 1;
                frekuensi_total += *value;
                let lebih_tinggi = frekuensi_maks
                    .as_ref()
                    .is_none_or(|(maks, _, _)| *value > *maks);
                if lebih_tinggi {
                    frekuensi_maks = Some((*value, *quality, source.clone()));
                }
                if frekuensi_contoh.is_none() {
                    frekuensi_contoh = Some((*quality, source.clone()));
                }
            }
            Value::Absent { reason } => {
                frekuensi_alasan = Some(reason.as_str().to_string());
            }
        }

        match &paket.nilai.throttling {
            Value::Present { value, .. } => {
                if *value || throttling_hasil.is_none() {
                    throttling_hasil = Some(paket.nilai.throttling.clone());
                }
            }
            Value::Absent { reason } => {
                if throttling_hasil.is_none() {
                    throttling_alasan = Some(reason.as_str().to_string());
                }
            }
        }

        sampel.push(Sampel {
            waktu_ms,
            suhu_c: paket.nilai.suhu_c,
            frekuensi_mhz: paket.nilai.frekuensi_mhz,
            throttling: paket.nilai.throttling,
        });

        if sensor_hilang {
            break SebabBerhenti::SensorSuhuHilang;
        }
        if kena_suhu {
            break SebabBerhenti::SuhuBatas;
        }
    };

    berhenti.store(true, Ordering::SeqCst);
    for pegangan in pekerja {
        let _ = pegangan.join();
    }
    let durasi_ms = ke_ms(mulai.elapsed());

    let suhu_tertinggi_c = match suhu_maks {
        Some((value, quality, source)) => Value::Present {
            value,
            quality,
            source,
        },
        None => {
            Value::absent(Reason::dari_teks(suhu_alasan.unwrap_or_else(|| {
                "tidak ada bacaan suhu CPU yang terbaca".to_string()
            })))
        }
    };
    let frekuensi_tertinggi_mhz = match frekuensi_maks {
        Some((value, quality, source)) => Value::Present {
            value,
            quality,
            source,
        },
        None => Value::absent(Reason::dari_teks(
            frekuensi_alasan
                .as_deref()
                .unwrap_or("tidak ada bacaan frekuensi CPU yang terbaca"),
        )),
    };
    let frekuensi_rata_mhz = match frekuensi_contoh {
        Some((_, source)) if frekuensi_jumlah > 0 => Value::estimated(
            frekuensi_total / frekuensi_jumlah as f64,
            Source::dari_teks(format!(
                "rata-rata {} sampel {}",
                frekuensi_jumlah,
                source.as_str()
            )),
        ),
        _ => Value::absent(Reason::dari_teks(
            frekuensi_alasan
                .as_deref()
                .unwrap_or("tidak ada bacaan frekuensi CPU yang terbaca"),
        )),
    };
    let throttling = throttling_hasil.unwrap_or_else(|| {
        Value::absent(Reason::dari_teks(throttling_alasan.unwrap_or_else(|| {
            "tidak ada bacaan throttling yang terbaca".to_string()
        })))
    });

    HasilStres {
        sebab_berhenti: sebab,
        durasi_ms,
        suhu_henti_c: suhu_henti,
        batas_cpu_c: batas_cpu,
        suhu_tertinggi_c,
        frekuensi_tertinggi_mhz,
        frekuensi_rata_mhz,
        throttling,
        jumlah_thread,
        sampel,
    }
}

/// Hasil saat tes dibatalkan sebelum sempat mulai.
fn hasil_batal_awal() -> HasilStres {
    let alasan = "tes dibatalkan sebelum mulai";
    HasilStres {
        sebab_berhenti: SebabBerhenti::Dibatalkan,
        durasi_ms: 0,
        suhu_henti_c: BATAS_SUHU_C,
        batas_cpu_c: Value::absent(Reason::dari_teks(alasan)),
        suhu_tertinggi_c: Value::absent(Reason::dari_teks(alasan)),
        frekuensi_tertinggi_mhz: Value::absent(Reason::dari_teks(alasan)),
        frekuensi_rata_mhz: Value::absent(Reason::dari_teks(alasan)),
        throttling: Value::absent(Reason::dari_teks(alasan)),
        jumlah_thread: 0,
        sampel: Vec::new(),
    }
}

fn hitung_thread(pilihan: Option<usize>) -> usize {
    let nilai = match pilihan {
        Some(n) if n > 0 => n,
        _ => thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1),
    };
    nilai.clamp(1, THREAD_MAKS)
}

/// Loop beban CPU yang aman: aritmetika Rust, tanpa register atau MSR.
fn beban_kerja(berhenti: Arc<AtomicBool>, indeks: u64) {
    let mut x = indeks
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(0x2545_F491_4F6C_DD1D)
        | 1;
    while !berhenti.load(Ordering::Relaxed) {
        for _ in 0..4096 {
            x = x
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            x ^= x >> 33;
            x = x.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
            x ^= x >> 33;
        }
        std::hint::black_box(x);
    }
}

/// Membaca sensor sampai diminta berhenti, lalu mengirim sampel ke koordinator.
fn jalankan_sampler<S>(
    mut sumber: S,
    interval: Duration,
    berhenti: Arc<AtomicBool>,
    pembatalan: Pembatalan,
    pengirim: mpsc::Sender<Paket>,
) where
    S: SumberStres,
{
    let batas = sumber.batas_cpu_c();
    let mut batas_pertama = Some(batas);
    loop {
        if berhenti.load(Ordering::Relaxed) || pembatalan.dibatalkan() {
            break;
        }
        let nilai = sumber.sampel();
        let paket = Paket {
            nilai,
            batas: batas_pertama.take(),
        };
        if pengirim.send(paket).is_err() {
            break;
        }
        let mut sisa = interval;
        while !sisa.is_zero() {
            if berhenti.load(Ordering::Relaxed) || pembatalan.dibatalkan() {
                return;
            }
            let langkah = sisa.min(Duration::from_millis(5));
            thread::sleep(langkah);
            sisa = sisa.saturating_sub(langkah);
        }
    }
}

fn ke_ms(lama: Duration) -> u64 {
    u64::try_from(lama.as_millis()).unwrap_or(u64::MAX)
}

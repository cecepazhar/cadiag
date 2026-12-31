//! Integrasi `cpal` yang tipis untuk pemutaran nada dan pengukuran mikrofon.
//!
//! Semua sampel dihasilkan atau diakumulasi di memori. Tidak ada berkas,
//! perekaman, atau penulisan disk di modul ini.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, Sample, SampleFormat, SizedSample, SupportedStreamConfig};

use super::penjaga::{FaseAudio, PenjagaAudio};
use super::sinyal::{
    AkumulatorLevel, BacaanLevel, BingkaiStereo, GeneratorNada, GeneratorSapuan, Kanal,
};
use super::teks::{self, Teks};

/// Ketersediaan perangkat audio bawaan sistem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KetersediaanPerangkat {
    /// Ada perangkat keluaran bawaan.
    pub keluaran: bool,
    /// Ada perangkat masukan bawaan.
    pub masukan: bool,
}

/// Memeriksa perangkat audio bawaan tanpa membuka aliran atau berbunyi.
pub fn ketersediaan_perangkat() -> KetersediaanPerangkat {
    let host = cpal::default_host();
    KetersediaanPerangkat {
        keluaran: host.default_output_device().is_some(),
        masukan: host.default_input_device().is_some(),
    }
}

/// Permintaan tes audio.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum UjiAudio {
    /// Nada tetap pada satu kanal.
    Kanal {
        /// Kanal yang berbunyi.
        kanal: Kanal,
        /// Frekuensi nada dalam Hz.
        frekuensi_hz: f32,
        /// Lama nada dalam milidetik.
        durasi_ms: u32,
    },
    /// Sapuan nada dari frekuensi awal ke akhir pada kedua kanal.
    Sapuan {
        /// Frekuensi awal dalam Hz.
        awal_hz: f32,
        /// Frekuensi akhir dalam Hz.
        akhir_hz: f32,
        /// Lama sapuan dalam milidetik.
        durasi_ms: u32,
    },
    /// Pengukuran level mikrofon selama durasi tertentu.
    Mikrofon {
        /// Lama pengukuran dalam milidetik.
        durasi_ms: u32,
    },
}

/// Hasil tes audio.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HasilAudio {
    /// Nada selesai diputar.
    SelesaiNada {
        /// Kanal yang diputar.
        kanal: Kanal,
        /// Frekuensi nada dalam Hz.
        frekuensi_hz: f32,
        /// Volume yang dipakai dalam persen.
        volume_persen: u8,
        /// Jumlah bingkai yang ditulis ke aliran.
        bingkai: u64,
    },
    /// Sapuan nada selesai diputar.
    SelesaiSapuan {
        /// Frekuensi awal dalam Hz.
        awal_hz: f32,
        /// Frekuensi akhir dalam Hz.
        akhir_hz: f32,
        /// Volume yang dipakai dalam persen.
        volume_persen: u8,
        /// Jumlah bingkai yang ditulis ke aliran.
        bingkai: u64,
    },
    /// Level mikrofon terukur di memori.
    LevelMikrofon(BacaanLevel),
    /// Tes tidak dapat dijalankan.
    TidakTersedia {
        /// Alasan dua bahasa.
        alasan: Teks,
    },
}

/// Menjalankan satu tes audio dengan hitung mundur 3 detik dan volume awal 30%.
///
/// `lapor` menerima teks dua bahasa untuk tiap tahap. Fungsi ini memakai
/// perangkat audio nyata; bila tidak ada perangkat, hasilnya
/// [`HasilAudio::TidakTersedia`] tanpa panic.
pub fn jalankan_uji(uji: UjiAudio, lapor: &mut dyn FnMut(Teks)) -> HasilAudio {
    jalankan_uji_dengan_batal(uji, lapor, &|| false)
}

/// Menjalankan satu tes audio dengan tanda batal tambahan.
///
/// `batal` dipanggil selama hitung mundur dan selama pemutaran; bila
/// mengembalikan `true`, aliran segera ditutup dan hasilnya adalah
/// [`HasilAudio::TidakTersedia`] dengan alasan dibatalkan.
pub fn jalankan_uji_dengan_batal(
    uji: UjiAudio,
    lapor: &mut dyn FnMut(Teks),
    batal: &dyn Fn() -> bool,
) -> HasilAudio {
    let durasi_ms = match uji {
        UjiAudio::Kanal { durasi_ms, .. }
        | UjiAudio::Sapuan { durasi_ms, .. }
        | UjiAudio::Mikrofon { durasi_ms } => durasi_ms,
    };
    if durasi_ms == 0 {
        return HasilAudio::TidakTersedia {
            alasan: teks::DURASI_TIDAK_VALID,
        };
    }

    let mut penjaga = PenjagaAudio::baru();
    for detik in [3u8, 2, 1] {
        if penjaga.fase() != FaseAudio::HitungMundur {
            break;
        }
        if batal() {
            return HasilAudio::TidakTersedia {
                alasan: teks::DIBATALKAN,
            };
        }
        lapor(teks::teks_hitung_mundur(detik));
        if !tunggu(1000, batal) {
            return HasilAudio::TidakTersedia {
                alasan: teks::DIBATALKAN,
            };
        }
        penjaga.maju(1000);
    }
    if penjaga.fase() != FaseAudio::Memutar {
        return HasilAudio::TidakTersedia {
            alasan: teks::DIBATALKAN,
        };
    }

    let hasil = match uji {
        UjiAudio::Kanal {
            kanal,
            frekuensi_hz,
            durasi_ms,
        } => match kanal {
            Kanal::Kiri => {
                lapor(teks::MULAI_KIRI);
                putar_nada(kanal, frekuensi_hz, durasi_ms, &penjaga, batal)
            }
            Kanal::Kanan => {
                lapor(teks::MULAI_KANAN);
                putar_nada(kanal, frekuensi_hz, durasi_ms, &penjaga, batal)
            }
            Kanal::Keduanya => {
                lapor(teks::MULAI_KEDUANYA);
                putar_nada(kanal, frekuensi_hz, durasi_ms, &penjaga, batal)
            }
        },
        UjiAudio::Sapuan {
            awal_hz,
            akhir_hz,
            durasi_ms,
        } => {
            lapor(teks::SAPUAN);
            putar_sapuan(awal_hz, akhir_hz, durasi_ms, &penjaga, batal)
        }
        UjiAudio::Mikrofon { durasi_ms } => {
            lapor(teks::MIKROFON);
            ukur_mikrofon(durasi_ms, batal)
        }
    };
    if !matches!(hasil, HasilAudio::TidakTersedia { .. }) {
        lapor(teks::SELESAI);
        penjaga.selesaikan();
    }
    hasil
}

/// Menunggu `ms` milidetik sambil memeriksa pembatalan tiap 50 ms.
fn tunggu(ms: u32, batal: &dyn Fn() -> bool) -> bool {
    let mut sisa = ms;
    while sisa > 0 {
        if batal() {
            return false;
        }
        let langkah = sisa.min(50);
        std::thread::sleep(Duration::from_millis(u64::from(langkah)));
        sisa -= langkah;
    }
    !batal()
}

fn siapkan_keluaran() -> Result<(cpal::Device, SupportedStreamConfig), Teks> {
    let host = cpal::default_host();
    let device = host.default_output_device().ok_or(teks::TANPA_PERANGKAT)?;
    let config = pilih_keluaran(&device)?;
    Ok((device, config))
}

fn pilih_keluaran(device: &cpal::Device) -> Result<SupportedStreamConfig, Teks> {
    if let Ok(bawaan) = device.default_output_config()
        && bawaan.channels() == 2
    {
        return Ok(bawaan);
    }
    match device.supported_output_configs() {
        Ok(daftar) => {
            for rentang in daftar {
                if rentang.channels() == 2 {
                    return Ok(rentang.with_max_sample_rate());
                }
            }
            Err(teks::KANAL_TIDAK_DIDUKUNG)
        }
        Err(_) => Err(teks::TANPA_PERANGKAT),
    }
}

fn putar_nada(
    kanal: Kanal,
    frekuensi_hz: f32,
    durasi_ms: u32,
    penjaga: &PenjagaAudio,
    batal: &dyn Fn() -> bool,
) -> HasilAudio {
    let (device, config) = match siapkan_keluaran() {
        Ok(pasangan) => pasangan,
        Err(alasan) => return HasilAudio::TidakTersedia { alasan },
    };
    let volume_persen = penjaga.volume_persen();
    let generator = match GeneratorNada::dengan_volume(
        config.sample_rate(),
        frekuensi_hz,
        kanal,
        volume_persen,
    ) {
        Ok(g) => g,
        Err(galat) => {
            return HasilAudio::TidakTersedia {
                alasan: galat.pesan(),
            };
        }
    };
    let penghitung = Arc::new(AtomicU64::new(0));
    let mut sumber = generator;
    let stream = match bangun_keluaran(&device, &config, Arc::clone(&penghitung), move || {
        sumber.next().unwrap_or(BingkaiStereo::DIAM)
    }) {
        Ok(s) => s,
        Err(alasan) => return HasilAudio::TidakTersedia { alasan },
    };
    if stream.play().is_err() {
        return HasilAudio::TidakTersedia {
            alasan: teks::GAGAL_STREAM,
        };
    }
    if !tunggu(durasi_ms, batal) {
        drop(stream);
        return HasilAudio::TidakTersedia {
            alasan: teks::DIBATALKAN,
        };
    }
    drop(stream);
    HasilAudio::SelesaiNada {
        kanal,
        frekuensi_hz,
        volume_persen,
        bingkai: penghitung.load(Ordering::Relaxed),
    }
}

fn putar_sapuan(
    awal_hz: f32,
    akhir_hz: f32,
    durasi_ms: u32,
    penjaga: &PenjagaAudio,
    batal: &dyn Fn() -> bool,
) -> HasilAudio {
    let (device, config) = match siapkan_keluaran() {
        Ok(pasangan) => pasangan,
        Err(alasan) => return HasilAudio::TidakTersedia { alasan },
    };
    let volume_persen = penjaga.volume_persen();
    let generator = match GeneratorSapuan::dengan_volume(
        config.sample_rate(),
        awal_hz,
        akhir_hz,
        durasi_ms,
        Kanal::Keduanya,
        volume_persen,
    ) {
        Ok(g) => g,
        Err(galat) => {
            return HasilAudio::TidakTersedia {
                alasan: galat.pesan(),
            };
        }
    };
    let penghitung = Arc::new(AtomicU64::new(0));
    let mut sumber = generator;
    let stream = match bangun_keluaran(&device, &config, Arc::clone(&penghitung), move || {
        sumber.next().unwrap_or(BingkaiStereo::DIAM)
    }) {
        Ok(s) => s,
        Err(alasan) => return HasilAudio::TidakTersedia { alasan },
    };
    if stream.play().is_err() {
        return HasilAudio::TidakTersedia {
            alasan: teks::GAGAL_STREAM,
        };
    }
    if !tunggu(durasi_ms, batal) {
        drop(stream);
        return HasilAudio::TidakTersedia {
            alasan: teks::DIBATALKAN,
        };
    }
    drop(stream);
    HasilAudio::SelesaiSapuan {
        awal_hz,
        akhir_hz,
        volume_persen,
        bingkai: penghitung.load(Ordering::Relaxed),
    }
}

fn bangun_keluaran<F>(
    device: &cpal::Device,
    config: &SupportedStreamConfig,
    penghitung: Arc<AtomicU64>,
    sumber: F,
) -> Result<cpal::Stream, Teks>
where
    F: FnMut() -> BingkaiStereo + Send + 'static,
{
    let stream_config = config.config();
    let hasil = match config.sample_format() {
        SampleFormat::F32 => {
            bangun_keluaran_stream::<f32, F>(device, &stream_config, penghitung, sumber)
        }
        SampleFormat::I16 => {
            bangun_keluaran_stream::<i16, F>(device, &stream_config, penghitung, sumber)
        }
        SampleFormat::U16 => {
            bangun_keluaran_stream::<u16, F>(device, &stream_config, penghitung, sumber)
        }
        SampleFormat::I32 => {
            bangun_keluaran_stream::<i32, F>(device, &stream_config, penghitung, sumber)
        }
        _ => return Err(teks::FORMAT_TIDAK_DIDUKUNG),
    };
    hasil.map_err(|_| teks::GAGAL_STREAM)
}

fn bangun_keluaran_stream<T, F>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    penghitung: Arc<AtomicU64>,
    mut sumber: F,
) -> Result<cpal::Stream, cpal::BuildStreamError>
where
    T: SizedSample + FromSample<f32>,
    F: FnMut() -> BingkaiStereo + Send + 'static,
{
    let kanal_per_bingkai = usize::from(config.channels).max(1);
    let galat_sunyi = |_kesalahan: cpal::StreamError| {};
    device.build_output_stream(
        config,
        move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
            let mut jumlah = 0u64;
            for bingkai in data.chunks_exact_mut(kanal_per_bingkai) {
                let nilai = sumber();
                for (ke, slot) in bingkai.iter_mut().enumerate() {
                    let linear = match ke {
                        0 => nilai.kiri,
                        1 => nilai.kanan,
                        _ => 0.0,
                    };
                    *slot = T::from_sample(linear);
                }
                jumlah = jumlah.saturating_add(1);
            }
            penghitung.fetch_add(jumlah, Ordering::Relaxed);
        },
        galat_sunyi,
        None,
    )
}

fn ukur_mikrofon(durasi_ms: u32, batal: &dyn Fn() -> bool) -> HasilAudio {
    let host = cpal::default_host();
    let device = match host.default_input_device() {
        Some(d) => d,
        None => {
            return HasilAudio::TidakTersedia {
                alasan: teks::MIKROFON_TANPA_PERANGKAT,
            };
        }
    };
    let config = match device.default_input_config() {
        Ok(c) => c,
        Err(_) => {
            return HasilAudio::TidakTersedia {
                alasan: teks::MIKROFON_TANPA_PERANGKAT,
            };
        }
    };
    let akumulator = Arc::new(Mutex::new(AkumulatorLevel::baru()));
    let stream = match bangun_masukan(&device, &config, Arc::clone(&akumulator)) {
        Ok(s) => s,
        Err(alasan) => return HasilAudio::TidakTersedia { alasan },
    };
    if stream.play().is_err() {
        return HasilAudio::TidakTersedia {
            alasan: teks::GAGAL_STREAM,
        };
    }
    if !tunggu(durasi_ms, batal) {
        drop(stream);
        return HasilAudio::TidakTersedia {
            alasan: teks::DIBATALKAN,
        };
    }
    drop(stream);
    let bacaan = match akumulator.lock() {
        Ok(penampung) => penampung.selesai(),
        Err(_) => {
            return HasilAudio::TidakTersedia {
                alasan: teks::GAGAL_STREAM,
            };
        }
    };
    HasilAudio::LevelMikrofon(bacaan)
}

fn bangun_masukan(
    device: &cpal::Device,
    config: &SupportedStreamConfig,
    akumulator: Arc<Mutex<AkumulatorLevel>>,
) -> Result<cpal::Stream, Teks> {
    let stream_config = config.config();
    let hasil = match config.sample_format() {
        SampleFormat::F32 => bangun_masukan_stream::<f32>(device, &stream_config, akumulator),
        SampleFormat::I16 => bangun_masukan_stream::<i16>(device, &stream_config, akumulator),
        SampleFormat::U16 => bangun_masukan_stream::<u16>(device, &stream_config, akumulator),
        SampleFormat::I32 => bangun_masukan_stream::<i32>(device, &stream_config, akumulator),
        _ => return Err(teks::FORMAT_TIDAK_DIDUKUNG),
    };
    hasil.map_err(|_| teks::GAGAL_STREAM)
}

fn bangun_masukan_stream<T>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    akumulator: Arc<Mutex<AkumulatorLevel>>,
) -> Result<cpal::Stream, cpal::BuildStreamError>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let galat_sunyi = |_kesalahan: cpal::StreamError| {};
    device.build_input_stream(
        config,
        move |data: &[T], _: &cpal::InputCallbackInfo| {
            let Ok(mut penampung) = akumulator.lock() else {
                return;
            };
            for sampel in data {
                let nilai: f32 = f32::from_sample(*sampel);
                penampung.tambah(nilai);
            }
        },
        galat_sunyi,
        None,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ketersediaan_perangkat_tidak_panic() {
        let ketersediaan = ketersediaan_perangkat();
        println!(
            "perangkat keluaran={} masukan={}",
            ketersediaan.keluaran, ketersediaan.masukan
        );
    }

    #[test]
    fn batal_saat_hitung_mundur_berhenti_tanpa_membuka_perangkat() {
        let mulai = std::time::Instant::now();
        let mut laporan = Vec::new();
        let mut lapor = |teks: Teks| laporan.push(teks);
        let hasil = jalankan_uji_dengan_batal(
            UjiAudio::Kanal {
                kanal: Kanal::Kiri,
                frekuensi_hz: 440.0,
                durasi_ms: 1000,
            },
            &mut lapor,
            &|| true,
        );
        assert_eq!(
            hasil,
            HasilAudio::TidakTersedia {
                alasan: teks::DIBATALKAN
            }
        );
        assert!(laporan.is_empty());
        assert!(mulai.elapsed() < Duration::from_millis(500));
    }

    #[test]
    fn durasi_nol_ditolak_sebelum_perangkat_dibuka() {
        let mut laporan = Vec::new();
        let mut lapor = |teks: Teks| laporan.push(teks);
        let hasil = jalankan_uji(UjiAudio::Mikrofon { durasi_ms: 0 }, &mut lapor);
        assert_eq!(
            hasil,
            HasilAudio::TidakTersedia {
                alasan: teks::DURASI_TIDAK_VALID
            }
        );
        assert!(laporan.is_empty());
    }
}

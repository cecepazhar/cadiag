//! Menjalankan semua probe serentak dengan batas waktu per bagian dan isolasi
//! panic.
//!
//! Setiap probe berjalan di thread sendiri. Hasil dikumpulkan sesuai urutan
//! daftar probe; probe yang melewati batas waktu, panic, atau mengembalikan
//! galat menjadi kegagalan bagian itu saja. Thread yang macet tidak bisa
//! dihentikan paksa dari Rust, jadi dibiarkan selesai sendiri dan hasilnya
//! diabaikan.

use std::any::Any;
use std::panic::AssertUnwindSafe;
use std::sync::Arc;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use cadiag_model::Reason;

use crate::probe::{Bagian, DataBagian, Konteks, Probe};

/// Batas waktu baku tiap bagian (03-Data-Protokol-Keamanan bagian 1): 5 detik.
pub const BATAS_BAKU: Duration = Duration::from_secs(5);

/// Sebab sebuah probe tidak menghasilkan data.
#[derive(Debug, Clone, PartialEq)]
pub enum SebabGagal {
    /// Probe belum selesai dalam batas waktu.
    BatasWaktu {
        /// Batas waktu yang berlaku untuk bagian ini.
        batas: Duration,
    },
    /// Probe panic.
    Panik {
        /// Pesan panic bila berupa teks; `None` bila bukan teks atau kosong.
        pesan: Option<String>,
    },
    /// Probe butuh hak administrator, tetapi proses tidak punya hak itu.
    TanpaIzin {
        /// Bagian yang tidak terbaca karena izin.
        bagian: Bagian,
    },
    /// Probe mengembalikan galat dengan alasannya sendiri.
    Galat(Reason),
    /// Probe mengembalikan data untuk bagian lain.
    BagianTidakCocok {
        /// Bagian yang dijanjikan probe.
        diharapkan: Bagian,
        /// Bagian dari data yang dikembalikan.
        didapat: Bagian,
    },
    /// Bagian sudah diisi probe sebelumnya; hasil probe ini diabaikan.
    BagianGanda {
        /// Bagian yang sudah terisi.
        bagian: Bagian,
    },
    /// Thread probe gagal dibuat.
    GagalMulai {
        /// Pesan dari sistem operasi.
        pesan: String,
    },
    /// Thread probe berhenti tanpa mengirim hasil (misalnya dibatalkan paksa).
    TanpaHasil,
}

impl SebabGagal {
    /// Teks alasan yang disimpan di bagian `unavailable`.
    pub fn teks(&self) -> String {
        match self {
            SebabGagal::BatasWaktu { batas } => {
                format!("batas waktu {} terlampaui", teks_durasi(*batas))
            }
            SebabGagal::Panik { pesan } => match pesan {
                Some(pesan) => format!("probe panic: {pesan}"),
                None => "probe panic tanpa pesan".to_string(),
            },
            SebabGagal::TanpaIzin { bagian } => {
                format!("probe bagian {bagian} butuh hak administrator")
            }
            SebabGagal::Galat(alasan) => alasan.as_str().to_string(),
            SebabGagal::BagianTidakCocok {
                diharapkan,
                didapat,
            } => format!("probe mengembalikan data bagian {didapat}, bukan {diharapkan}"),
            SebabGagal::BagianGanda { bagian } => {
                format!("bagian {bagian} sudah diisi probe lain")
            }
            SebabGagal::GagalMulai { pesan } => format!("probe gagal dijalankan: {pesan}"),
            SebabGagal::TanpaHasil => "probe berhenti tanpa mengirim hasil".to_string(),
        }
    }
}

/// Teks durasi untuk alasan, misalnya `5 detik` atau `100 milidetik`.
fn teks_durasi(durasi: Duration) -> String {
    let detik = durasi.as_secs();
    if durasi.subsec_nanos() == 0 {
        format!("{detik} detik")
    } else if detik == 0 {
        format!("{} milidetik", durasi.as_millis())
    } else {
        format!("{:.1} detik", durasi.as_secs_f64())
    }
}

/// Satu probe yang gagal mengisi bagiannya.
#[derive(Debug, Clone, PartialEq)]
pub struct Gagal {
    /// Bagian yang gagal diisi.
    pub bagian: Bagian,
    /// Sebab kegagalan.
    pub sebab: SebabGagal,
}

/// Hasil satu probe.
#[derive(Debug, Clone, PartialEq)]
pub enum HasilProbe {
    /// Probe berhasil membaca bagiannya.
    Terbaca(Box<DataBagian>),
    /// Probe gagal; bagiannya menjadi `unavailable` dengan alasan.
    Gagal(Gagal),
}

impl HasilProbe {
    /// Bagian yang dituju probe ini.
    pub fn bagian(&self) -> Bagian {
        match self {
            HasilProbe::Terbaca(data) => data.bagian(),
            HasilProbe::Gagal(gagal) => gagal.bagian,
        }
    }

    /// Data bagian, bila berhasil.
    pub fn data(&self) -> Option<&DataBagian> {
        match self {
            HasilProbe::Terbaca(data) => Some(data),
            HasilProbe::Gagal(_) => None,
        }
    }

    /// Kegagalan, bila gagal.
    pub fn gagal(&self) -> Option<&Gagal> {
        match self {
            HasilProbe::Terbaca(_) => None,
            HasilProbe::Gagal(gagal) => Some(gagal),
        }
    }
}

/// Pesan panic bila payload berupa teks yang tidak kosong.
fn pesan_panik(payload: &(dyn Any + Send)) -> Option<String> {
    if let Some(teks) = payload.downcast_ref::<&str>() {
        let teks = (*teks).trim();
        return (!teks.is_empty()).then(|| teks.to_string());
    }
    if let Some(teks) = payload.downcast_ref::<String>() {
        let teks = teks.trim();
        return (!teks.is_empty()).then(|| teks.to_string());
    }
    None
}

/// Satu penerima yang sedang ditunggu.
struct Tunggu {
    urutan: usize,
    bagian: Bagian,
    penerima: mpsc::Receiver<HasilProbe>,
    tenggat: Instant,
}

/// Menjalankan semua probe serentak, masing-masing dengan batas `batas`.
///
/// `konteks` menentukan apakah probe yang butuh hak administrator dijalankan.
/// Hasil selalu urut sesuai urutan `probes`.
pub fn jalankan_semua(
    probes: &[Arc<dyn Probe>],
    konteks: &Konteks,
    batas: Duration,
) -> Vec<HasilProbe> {
    let mut hasil: Vec<(usize, HasilProbe)> = Vec::with_capacity(probes.len());
    let mut menunggu: Vec<Tunggu> = Vec::new();

    for (urutan, probe) in probes.iter().enumerate() {
        let bagian = probe.bagian();
        if probe.butuh_admin() && !konteks.elevated {
            hasil.push((
                urutan,
                HasilProbe::Gagal(Gagal {
                    bagian,
                    sebab: SebabGagal::TanpaIzin { bagian },
                }),
            ));
            continue;
        }
        let (pengirim, penerima) = mpsc::channel::<HasilProbe>();
        let probe = Arc::clone(probe);
        let konteks = *konteks;
        let nama = format!("probe-{}", probe.nama());
        let dibuat = thread::Builder::new().name(nama).spawn(move || {
            let keluaran = std::panic::catch_unwind(AssertUnwindSafe(|| probe.baca(&konteks)));
            let keluaran = match keluaran {
                Ok(Ok(data)) => {
                    let diharapkan = probe.bagian();
                    let didapat = data.bagian();
                    if didapat == diharapkan {
                        HasilProbe::Terbaca(Box::new(data))
                    } else {
                        HasilProbe::Gagal(Gagal {
                            bagian: diharapkan,
                            sebab: SebabGagal::BagianTidakCocok {
                                diharapkan,
                                didapat,
                            },
                        })
                    }
                }
                Ok(Err(alasan)) => HasilProbe::Gagal(Gagal {
                    bagian: probe.bagian(),
                    sebab: SebabGagal::Galat(alasan),
                }),
                Err(payload) => HasilProbe::Gagal(Gagal {
                    bagian: probe.bagian(),
                    sebab: SebabGagal::Panik {
                        pesan: pesan_panik(payload.as_ref()),
                    },
                }),
            };
            let _ = pengirim.send(keluaran);
        });
        match dibuat {
            Ok(_) => menunggu.push(Tunggu {
                urutan,
                bagian,
                penerima,
                tenggat: Instant::now() + batas,
            }),
            Err(galat) => hasil.push((
                urutan,
                HasilProbe::Gagal(Gagal {
                    bagian,
                    sebab: SebabGagal::GagalMulai {
                        pesan: galat.to_string(),
                    },
                }),
            )),
        }
    }

    for tunggu in menunggu {
        let sisa = tunggu.tenggat.saturating_duration_since(Instant::now());
        let satu = match tunggu.penerima.recv_timeout(sisa) {
            Ok(hasil_probe) => hasil_probe,
            Err(RecvTimeoutError::Timeout) => HasilProbe::Gagal(Gagal {
                bagian: tunggu.bagian,
                sebab: SebabGagal::BatasWaktu { batas },
            }),
            Err(RecvTimeoutError::Disconnected) => HasilProbe::Gagal(Gagal {
                bagian: tunggu.bagian,
                sebab: SebabGagal::TanpaHasil,
            }),
        };
        hasil.push((tunggu.urutan, satu));
    }

    hasil.sort_unstable_by_key(|(urutan, _)| *urutan);
    hasil.into_iter().map(|(_, satu)| satu).collect()
}

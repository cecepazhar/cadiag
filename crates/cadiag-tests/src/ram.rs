//! Pengujian RAM kosong yang dapat dipakai aplikasi (FR-14).
//!
//! Baris besar: ukur RAM kosong lewat OS, hitung batas aman
//! (`min(70% tersedia, tersedia - 1 GiB)`), alokasikan sendiri sebesar
//! `min(permintaan, batas)`, lalu jalankan pola tetap, acak, dan alamat pada
//! penyangga yang sama tanpa menyentuh memori proses lain.

use std::fmt;

use crate::batas::{GIB, PERSEN_MAKS, SISA_MINIMAL_BYTES, batas_uji_ram};
use crate::memori;
use crate::pola::{HasilPola, Pola, isi_pola, periksa_pola};
use crate::teks::{Bahasa, TeksDua};

/// Benih baku untuk pola acak dan pola alamat.
pub const BENIH_BAKU: u64 = 0x4341_4449_4147_3230;

/// Pola baku yang dijalankan berurutan pada RAM kosong yang sama.
pub fn pola_baku() -> [Pola; 3] {
    [
        Pola::Tetap { bita: 0xAA },
        Pola::Acak { benih: BENIH_BAKU },
        Pola::Alamat { benih: BENIH_BAKU },
    ]
}

/// Hasil satu pola pada uji RAM.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HasilPolaUji {
    /// Pola yang ditulis dan diperiksa.
    pub pola: Pola,
    /// Jumlah bita yang diuji untuk pola ini.
    pub bytes_diuji: u64,
    /// Total ketidakcocokan.
    pub jumlah_kesalahan: u64,
    /// Contoh ketidakcocokan pertama (paling banyak 16).
    pub contoh_kesalahan: Vec<crate::pola::Kesalahan>,
}

impl HasilPolaUji {
    /// Benar bila tidak ada ketidakcocokan.
    pub fn lulus(&self) -> bool {
        self.jumlah_kesalahan == 0
    }
}

/// Laporan lengkap satu kali uji RAM.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaporanUjiRam {
    /// RAM kosong yang dilaporkan OS saat uji dimulai (bita).
    pub tersedia_bytes: u64,
    /// Batas aman yang dihitung dari RAM kosong (bita).
    pub batas_bytes: u64,
    /// Jumlah bita yang benar-benar diuji (bita).
    pub bytes_diuji: u64,
    /// Hasil tiap pola.
    pub hasil: Vec<HasilPolaUji>,
}

impl LaporanUjiRam {
    /// Jumlah GB yang diuji (1 GB = 1.000.000.000 bita).
    pub fn gb_diuji(&self) -> f64 {
        self.bytes_diuji as f64 / 1_000_000_000.0
    }

    /// Jumlah GiB yang diuji (1 GiB = 1.073.741.824 bita).
    pub fn gib_diuji(&self) -> f64 {
        self.bytes_diuji as f64 / GIB as f64
    }

    /// Benar bila semua pola lulus.
    pub fn lulus(&self) -> bool {
        self.hasil.iter().all(HasilPolaUji::lulus)
    }

    /// Total kesalahan semua pola.
    pub fn total_kesalahan(&self) -> u64 {
        self.hasil
            .iter()
            .map(|h| h.jumlah_kesalahan)
            .fold(0u64, u64::saturating_add)
    }

    /// Ringkasan untuk pengguna dalam bahasa yang dipilih.
    pub fn teks_ringkas(&self, bahasa: Bahasa) -> String {
        let status = match (self.lulus(), bahasa) {
            (true, Bahasa::Indonesia) => "LULUS",
            (true, Bahasa::Inggris) => "PASS",
            (false, Bahasa::Indonesia) => "GAGAL",
            (false, Bahasa::Inggris) => "FAIL",
        };
        match bahasa {
            Bahasa::Indonesia => format!(
                "Uji RAM: {} GB ({} GiB, {} bita) diuji dari {} GB tersedia; batas aman {} GB (maks {}%, sisa min 1 GiB); {} pola; {} kesalahan; {status}",
                format_gb(self.gb_diuji()),
                format_gb(self.gib_diuji()),
                self.bytes_diuji,
                format_gb(bytes_ke_gb(self.tersedia_bytes)),
                format_gb(bytes_ke_gb(self.batas_bytes)),
                PERSEN_MAKS,
                self.hasil.len(),
                self.total_kesalahan(),
            ),
            Bahasa::Inggris => format!(
                "RAM test: {} GB ({} GiB, {} bytes) tested out of {} GB available; safe limit {} GB (max {}%, keep at least 1 GiB); {} patterns; {} errors; {status}",
                format_gb(self.gb_diuji()),
                format_gb(self.gib_diuji()),
                self.bytes_diuji,
                format_gb(bytes_ke_gb(self.tersedia_bytes)),
                format_gb(bytes_ke_gb(self.batas_bytes)),
                PERSEN_MAKS,
                self.hasil.len(),
                self.total_kesalahan(),
            ),
        }
    }
}

fn bytes_ke_gb(bytes: u64) -> f64 {
    bytes as f64 / 1_000_000_000.0
}

fn format_gb(nilai: f64) -> String {
    format!("{nilai:.3}")
}

/// Alasan uji RAM tidak bisa berjalan atau gagal dialokasikan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GalatUjiRam {
    /// RAM kosong tidak terbaca dari OS.
    MemoriTidakTerbaca(TeksDua),
    /// Setelah menyisakan 1 GiB tidak ada sisa yang boleh diuji.
    TidakCukupMemori {
        /// RAM kosong yang dilaporkan OS (bita).
        tersedia_bytes: u64,
    },
    /// Pemanggil meminta nol bita.
    DimintaNol,
    /// Ukuran tidak muat di `usize` platform ini.
    TerlaluBesar {
        /// Ukuran yang diminta (bita).
        bytes: u64,
    },
    /// Alokasi gagal (misalnya batas komit OS).
    AlokasiGagal {
        /// Ukuran yang dicoba dialokasikan (bita).
        diminta_bytes: u64,
        /// Pesan galat alokator.
        sebab: String,
    },
}

impl GalatUjiRam {
    /// Alasan untuk pengguna dalam bahasa yang dipilih.
    pub fn alasan(&self, bahasa: Bahasa) -> String {
        match self {
            GalatUjiRam::MemoriTidakTerbaca(teks) => teks.pilih(bahasa).to_string(),
            GalatUjiRam::TidakCukupMemori { tersedia_bytes } => match bahasa {
                Bahasa::Indonesia => format!(
                    "RAM kosong {} GB tidak cukup untuk uji: setelah menyisakan minimal 1 GiB sisa aman {} bita",
                    format_gb(bytes_ke_gb(*tersedia_bytes)),
                    SISA_MINIMAL_BYTES
                ),
                Bahasa::Inggris => format!(
                    "free RAM {} GB is not enough to test: after keeping at least 1 GiB the safe remainder is {} bytes",
                    format_gb(bytes_ke_gb(*tersedia_bytes)),
                    SISA_MINIMAL_BYTES
                ),
            },
            GalatUjiRam::DimintaNol => match bahasa {
                Bahasa::Indonesia => "jumlah RAM yang diminta 0 bita".to_string(),
                Bahasa::Inggris => "requested RAM size is 0 bytes".to_string(),
            },
            GalatUjiRam::TerlaluBesar { bytes } => match bahasa {
                Bahasa::Indonesia => {
                    format!("ukuran uji {bytes} bita tidak muat di alamat memori platform ini")
                }
                Bahasa::Inggris => {
                    format!("test size {bytes} bytes does not fit this platform address space")
                }
            },
            GalatUjiRam::AlokasiGagal {
                diminta_bytes,
                sebab,
            } => match bahasa {
                Bahasa::Indonesia => format!(
                    "alokasi {} GB gagal: {sebab}",
                    format_gb(bytes_ke_gb(*diminta_bytes))
                ),
                Bahasa::Inggris => format!(
                    "allocation of {} GB failed: {sebab}",
                    format_gb(bytes_ke_gb(*diminta_bytes))
                ),
            },
        }
    }
}

impl fmt::Display for GalatUjiRam {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.alasan(Bahasa::Indonesia))
    }
}

impl std::error::Error for GalatUjiRam {}

/// Menjalankan uji RAM pada RAM kosong mesin ini, dibatasi `diminta_bytes`
/// dan batas aman 02-Arsitektur bagian 5.
///
/// Ukuran sebenarnya yang diuji adalah `min(diminta_bytes, batas_aman)`.
pub fn uji_ram(diminta_bytes: u64) -> Result<LaporanUjiRam, GalatUjiRam> {
    let status = memori::status_memori().map_err(GalatUjiRam::MemoriTidakTerbaca)?;
    uji_ram_dengan_tersedia(status.tersedia_bytes, diminta_bytes)
}

/// Sama dengan [`uji_ram`], tetapi jumlah RAM kosong diberikan pemanggil
/// (dipakai uji dan alat bukti bila ingin menguji batas tanpa membaca OS).
pub fn uji_ram_dengan_tersedia(
    tersedia_bytes: u64,
    diminta_bytes: u64,
) -> Result<LaporanUjiRam, GalatUjiRam> {
    let batas = batas_uji_ram(tersedia_bytes);
    if batas.batas_bytes == 0 {
        return Err(GalatUjiRam::TidakCukupMemori { tersedia_bytes });
    }
    if diminta_bytes == 0 {
        return Err(GalatUjiRam::DimintaNol);
    }
    let bytes_diuji = diminta_bytes.min(batas.batas_bytes);
    let ukuran = usize::try_from(bytes_diuji)
        .map_err(|_| GalatUjiRam::TerlaluBesar { bytes: bytes_diuji })?;

    let mut penyangga: Vec<u8> = Vec::new();
    penyangga
        .try_reserve_exact(ukuran)
        .map_err(|galat| GalatUjiRam::AlokasiGagal {
            diminta_bytes: bytes_diuji,
            sebab: galat.to_string(),
        })?;
    penyangga.resize(ukuran, 0);

    let mut hasil = Vec::with_capacity(pola_baku().len());
    for pola in pola_baku() {
        isi_pola(&mut penyangga, pola);
        let diperiksa: HasilPola = periksa_pola(&penyangga, pola);
        hasil.push(HasilPolaUji {
            pola,
            bytes_diuji,
            jumlah_kesalahan: diperiksa.jumlah_kesalahan,
            contoh_kesalahan: diperiksa.kesalahan,
        });
    }
    drop(penyangga);

    Ok(LaporanUjiRam {
        tersedia_bytes,
        batas_bytes: batas.batas_bytes,
        bytes_diuji,
        hasil,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn permintaan_dibatasi_batas_aman_pada_alokasi_nyata() {
        // 1 GiB + 4 MiB tersedia: sisa 1 GiB membatasi uji ke 4 MiB.
        let tersedia = GIB + 4 * 1024 * 1024;
        let laporan = uji_ram_dengan_tersedia(tersedia, 2 * GIB);
        assert!(laporan.is_ok());
        if let Ok(laporan) = laporan {
            assert_eq!(laporan.batas_bytes, 4 * 1024 * 1024);
            assert_eq!(laporan.bytes_diuji, 4 * 1024 * 1024);
            assert!(laporan.tersedia_bytes - laporan.bytes_diuji >= SISA_MINIMAL_BYTES);
            assert!(laporan.lulus());
            assert_eq!(laporan.hasil.len(), 3);
            for hasil in &laporan.hasil {
                assert_eq!(hasil.bytes_diuji, laporan.bytes_diuji);
                assert_eq!(hasil.jumlah_kesalahan, 0);
            }
        }
    }

    #[test]
    fn permintaan_kecil_tidak_dilebihkan() {
        let laporan = uji_ram_dengan_tersedia(8 * GIB, 64 * 1024);
        assert!(laporan.is_ok());
        if let Ok(laporan) = laporan {
            assert_eq!(laporan.bytes_diuji, 64 * 1024);
            assert!(laporan.bytes_diuji < laporan.batas_bytes);
            assert!(laporan.lulus());
        }
    }

    #[test]
    fn ram_kosong_kurang_dari_satu_gib_ditolak_beralasan() {
        let galat = uji_ram_dengan_tersedia(GIB, 1024);
        assert!(matches!(galat, Err(GalatUjiRam::TidakCukupMemori { .. })));
        if let Err(galat) = galat {
            let id = galat.alasan(Bahasa::Indonesia);
            let en = galat.alasan(Bahasa::Inggris);
            assert!(id.contains("tidak cukup"));
            assert!(en.contains("not enough"));
        }
    }

    #[test]
    fn permintaan_nol_ditolak() {
        assert_eq!(
            uji_ram_dengan_tersedia(8 * GIB, 0),
            Err(GalatUjiRam::DimintaNol)
        );
    }

    #[test]
    fn laporan_menyebut_gb_dan_dua_bahasa() {
        let laporan = LaporanUjiRam {
            tersedia_bytes: 8 * 1_000_000_000,
            batas_bytes: 5_600_000_000,
            bytes_diuji: 1_000_000_000,
            hasil: vec![HasilPolaUji {
                pola: Pola::Tetap { bita: 0xAA },
                bytes_diuji: 1_000_000_000,
                jumlah_kesalahan: 0,
                contoh_kesalahan: Vec::new(),
            }],
        };
        assert!((laporan.gb_diuji() - 1.0).abs() < 1e-9);
        let id = laporan.teks_ringkas(Bahasa::Indonesia);
        let en = laporan.teks_ringkas(Bahasa::Inggris);
        assert!(id.contains("1.000 GB"));
        assert!(id.contains("LULUS"));
        assert!(en.contains("1.000 GB"));
        assert!(en.contains("PASS"));
    }
}

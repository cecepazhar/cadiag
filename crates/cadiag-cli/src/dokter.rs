//! `cadiag doctor`: menampilkan bagian yang bisa dan tidak bisa dibaca.
//!
//! Doctor menjalankan probe yang terpasang pada CLI (tanpa menyusun snapshot
//! penuh) lalu melaporkan, untuk setiap bagian `Bagian::SEMUA`, apakah datanya
//! terbaca atau tidak beserta alasannya. Bagian tanpa pembaca dilaporkan
//! "belum ada pembaca", bukan sehat dan bukan nol.

use std::sync::Arc;

use cadiag_probe::{BATAS_BAKU, Bagian, HasilProbe, Konteks, Probe, SebabGagal, jalankan_semua};
use cadiag_rules::{Bahasa, Teks};

use crate::kode::KodeKeluar;

/// Daftar probe yang terpasang pada CLI tahap ini.
///
/// Sejak CD-007 terpasang probe tahap 2: CPU, RAM, board/BIOS, dan sistem
/// operasi. Sejak CD-008 ditambah GPU dan monitor. Sejak CD-009 ditambah
/// baterai dan daya. Sejak CD-010 ditambah port dan perangkat. Sejak CD-023
/// ditambah penyimpanan lewat `ca-storage`; bagian `crash` belum punya
/// pembaca dan dilaporkan begitu oleh doctor.
pub fn probe_terpasang() -> Vec<Arc<dyn Probe>> {
    cadiag_probe::probe_tahap2()
}

/// Status satu bagian menurut doctor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StatusBagian {
    /// Bagian terbaca oleh probenya.
    Terbaca,
    /// Bagian tidak terbaca, dengan alasan yang bisa dibaca manusia.
    TidakTersedia { alasan: String },
}

/// Satu baris doctor: bagian dan statusnya.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BarisDokter {
    /// Bagian snapshot yang diperiksa.
    pub bagian: Bagian,
    /// Hasil pemeriksaan bagian ini.
    pub status: StatusBagian,
}

/// Hasil `cadiag doctor`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaporanDokter {
    /// Versi alat yang menjalankan doctor.
    pub tool_version: String,
    /// Bahasa keluaran yang dipilih.
    pub bahasa: Bahasa,
    /// Benar bila proses berjalan dengan hak administrator.
    pub elevated: bool,
    /// Satu baris per bagian, urut `Bagian::SEMUA`.
    pub baris: Vec<BarisDokter>,
    /// Jumlah bagian yang terbaca.
    pub terbaca: usize,
    /// Benar bila ada bagian yang tidak terbaca karena butuh hak administrator.
    pub butuh_hak: bool,
}

impl LaporanDokter {
    /// Jumlah bagian yang tidak terbaca.
    pub fn tidak_tersedia(&self) -> usize {
        self.baris.len().saturating_sub(self.terbaca)
    }

    /// Kode keluar doctor: 3 bila ada bagian yang menunggu hak administrator,
    /// selain itu 0. Doctor tidak menilai kesehatan mesin.
    pub fn kode(&self) -> KodeKeluar {
        if self.butuh_hak {
            KodeKeluar::ButuhHak
        } else {
            KodeKeluar::Sehat
        }
    }
}

/// Menjalankan probe yang terpasang lalu menyusun laporan per bagian.
pub fn periksa(probes: &[Arc<dyn Probe>], elevated: bool, bahasa: Bahasa) -> LaporanDokter {
    let konteks = Konteks { elevated };
    let hasil = jalankan_semua(probes, &konteks, BATAS_BAKU);
    susun(&hasil, elevated, bahasa)
}

/// Menyusun laporan doctor dari hasil penjalan probe.
pub fn susun(hasil: &[HasilProbe], elevated: bool, bahasa: Bahasa) -> LaporanDokter {
    let alasan_tanpa_pembaca = Teks::new(
        "belum ada pembaca untuk bagian ini",
        "no reader for this section yet",
    )
    .pilih(bahasa)
    .to_string();

    let mut baris = Vec::with_capacity(Bagian::SEMUA.len());
    let mut terbaca = 0;
    let mut butuh_hak = false;

    for bagian in Bagian::SEMUA {
        let temuan = hasil.iter().find(|h| h.bagian() == bagian);
        let status = match temuan {
            Some(HasilProbe::Terbaca(_)) => {
                terbaca += 1;
                StatusBagian::Terbaca
            }
            Some(HasilProbe::Gagal(gagal)) => {
                if matches!(gagal.sebab, SebabGagal::TanpaIzin { .. }) {
                    butuh_hak = true;
                }
                StatusBagian::TidakTersedia {
                    alasan: gagal.sebab.teks(),
                }
            }
            None => StatusBagian::TidakTersedia {
                alasan: alasan_tanpa_pembaca.clone(),
            },
        };
        baris.push(BarisDokter { bagian, status });
    }

    LaporanDokter {
        tool_version: crate::perintah::VERSI.to_string(),
        bahasa,
        elevated,
        baris,
        terbaca,
        butuh_hak,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cadiag_model::{Os, Reason, Value};
    use cadiag_probe::DataBagian;

    type Galat = Box<dyn std::error::Error>;

    /// Probe uji dengan hasil yang sudah disiapkan.
    struct ProbeUji {
        bagian: Bagian,
        nama: &'static str,
        butuh_admin: bool,
        hasil: Result<DataBagian, Reason>,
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
            self.hasil.clone()
        }
    }

    fn probe_terbaca() -> Result<Arc<dyn Probe>, Galat> {
        let alasan = Reason::new("tidak diuji")?;
        let data = DataBagian::Os(Os {
            name: Value::absent(alasan.clone()),
            version: Value::absent(alasan.clone()),
            build: Value::absent(alasan.clone()),
            architecture: Value::absent(alasan.clone()),
            installed_at: Value::absent(alasan),
        });
        Ok(Arc::new(ProbeUji {
            bagian: Bagian::Os,
            nama: "os-uji",
            butuh_admin: false,
            hasil: Ok(data),
        }))
    }

    fn probe_gagal() -> Result<Arc<dyn Probe>, Galat> {
        Ok(Arc::new(ProbeUji {
            bagian: Bagian::Sensors,
            nama: "sensor-uji",
            butuh_admin: false,
            hasil: Err(Reason::new("sensor tidak ada")?),
        }))
    }

    fn probe_admin() -> Result<Arc<dyn Probe>, Galat> {
        Ok(Arc::new(ProbeUji {
            bagian: Bagian::Crash,
            nama: "crash-uji",
            butuh_admin: true,
            hasil: Err(Reason::new("tidak dipanggil tanpa izin")?),
        }))
    }

    #[test]
    fn tanpa_probe_semua_bagian_belum_punya_pembaca() {
        let laporan = periksa(&[], false, Bahasa::Indonesia);
        assert_eq!(laporan.baris.len(), Bagian::SEMUA.len());
        assert_eq!(laporan.terbaca, 0);
        assert_eq!(laporan.tidak_tersedia(), 11);
        assert!(!laporan.butuh_hak);
        assert_eq!(laporan.kode(), KodeKeluar::Sehat);
        for baris in &laporan.baris {
            assert_eq!(
                baris.status,
                StatusBagian::TidakTersedia {
                    alasan: "belum ada pembaca untuk bagian ini".to_string()
                }
            );
        }
    }

    #[test]
    fn alasan_tanpa_pembaca_ikut_bahasa() {
        let laporan = periksa(&[], false, Bahasa::Inggris);
        let pertama = laporan.baris.first();
        assert_eq!(
            pertama.map(|b| b.status.clone()),
            Some(StatusBagian::TidakTersedia {
                alasan: "no reader for this section yet".to_string()
            })
        );
    }

    #[test]
    fn urutan_baris_mengikuti_bagian_semua() {
        let laporan = periksa(&[], false, Bahasa::Indonesia);
        let urutan: Vec<Bagian> = laporan.baris.iter().map(|b| b.bagian).collect();
        assert_eq!(urutan, Bagian::SEMUA.to_vec());
    }

    #[test]
    fn probe_berhasil_terhitung_terbaca() -> Result<(), Galat> {
        let probes = vec![probe_terbaca()?];
        let laporan = periksa(&probes, false, Bahasa::Indonesia);
        assert_eq!(laporan.terbaca, 1);
        let os = laporan.baris.iter().find(|b| b.bagian == Bagian::Os);
        assert_eq!(os.map(|b| b.status.clone()), Some(StatusBagian::Terbaca));
        assert_eq!(laporan.kode(), KodeKeluar::Sehat);
        Ok(())
    }

    #[test]
    fn probe_gagal_membawa_alasannya() -> Result<(), Galat> {
        let probes = vec![probe_gagal()?];
        let laporan = periksa(&probes, false, Bahasa::Indonesia);
        let sensor = laporan.baris.iter().find(|b| b.bagian == Bagian::Sensors);
        assert_eq!(
            sensor.map(|b| b.status.clone()),
            Some(StatusBagian::TidakTersedia {
                alasan: "sensor tidak ada".to_string()
            })
        );
        assert_eq!(laporan.terbaca, 0);
        assert!(!laporan.butuh_hak);
        assert_eq!(laporan.kode(), KodeKeluar::Sehat);
        Ok(())
    }

    #[test]
    fn probe_butuh_admin_tanpa_hak_memaksa_kode_3() -> Result<(), Galat> {
        let probes = vec![probe_admin()?];
        let laporan = periksa(&probes, false, Bahasa::Indonesia);
        assert!(laporan.butuh_hak);
        assert_eq!(laporan.kode(), KodeKeluar::ButuhHak);
        let crash = laporan.baris.iter().find(|b| b.bagian == Bagian::Crash);
        assert!(matches!(
            crash.map(|b| &b.status),
            Some(StatusBagian::TidakTersedia { alasan }) if alasan.contains("hak administrator")
        ));
        Ok(())
    }

    #[test]
    fn probe_butuh_admin_dengan_hak_terbaca() -> Result<(), Galat> {
        let probes = vec![probe_admin()?];
        let laporan = periksa(&probes, true, Bahasa::Indonesia);
        assert!(laporan.elevated);
        assert!(!laporan.butuh_hak);
        assert_eq!(laporan.kode(), KodeKeluar::Sehat);
        let crash = laporan.baris.iter().find(|b| b.bagian == Bagian::Crash);
        assert_eq!(
            crash.map(|b| b.status.clone()),
            Some(StatusBagian::TidakTersedia {
                alasan: "tidak dipanggil tanpa izin".to_string()
            })
        );
        Ok(())
    }

    #[test]
    fn susun_menghitung_terbaca_dan_tidak_tersedia() {
        let laporan = susun(&[], true, Bahasa::Indonesia);
        assert!(laporan.elevated);
        assert_eq!(laporan.terbaca, 0);
        assert_eq!(laporan.tidak_tersedia(), 11);
        assert_eq!(laporan.tool_version, crate::perintah::VERSI);
    }
}

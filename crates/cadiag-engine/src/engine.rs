//! Engine: menjalankan probe, menyusun snapshot, menilai kesehatan, lalu
//! memanggil fitur tambahan.

use std::sync::Arc;
use std::time::Duration;

use cadiag_model::{ModelError, Reason, Section, Sections, Snapshot};
use cadiag_probe::{
    BATAS_BAKU, Bagian, DataBagian, Gagal, HasilProbe, Konteks, Probe, SebabGagal, adalah_admin,
    jalankan_semua,
};
use cadiag_rules::{HasilUji, nilai_kesehatan};

use crate::fitur::FiturTambahan;
use crate::sampul::{Hasil, HasilFitur, Sampul};

/// Merangkai probe, aturan kesehatan, dan fitur tambahan.
///
/// Engine dibuat lewat [`Engine::baru`], lalu probe dan fitur didaftarkan
/// dengan [`Engine::dengan_probe`] dan [`Engine::dengan_fitur`]. Satu
/// bagian snapshot diisi paling banyak satu probe; probe kedua untuk bagian
/// yang sama diabaikan dan dicatat sebagai [`SebabGagal::BagianGanda`].
#[derive(Clone)]
pub struct Engine {
    probes: Vec<Arc<dyn Probe>>,
    fitur: Vec<Arc<dyn FiturTambahan>>,
    batas: Duration,
    admin: Option<bool>,
}

impl Default for Engine {
    fn default() -> Self {
        Engine::baru()
    }
}

impl Engine {
    /// Engine kosong: batas waktu baku 5 detik per bagian, hak administrator
    /// dideteksi saat dijalankan.
    pub fn baru() -> Self {
        Engine {
            probes: Vec::new(),
            fitur: Vec::new(),
            batas: BATAS_BAKU,
            admin: None,
        }
    }

    /// Mendaftarkan satu probe.
    pub fn dengan_probe(mut self, probe: impl Probe + 'static) -> Self {
        self.probes.push(Arc::new(probe));
        self
    }

    /// Mendaftarkan satu probe yang sudah dibungkus `Arc`, misalnya dari
    /// [`cadiag_probe::probe_tahap2`] atau kumpulan probe milik pemanggil.
    pub fn dengan_probe_bersama(mut self, probe: Arc<dyn Probe>) -> Self {
        self.probes.push(probe);
        self
    }

    /// Mendaftarkan satu fitur tambahan.
    pub fn dengan_fitur(mut self, fitur: impl FiturTambahan + 'static) -> Self {
        self.fitur.push(Arc::new(fitur));
        self
    }

    /// Mengganti batas waktu per bagian; bawaannya [`BATAS_BAKU`] (5 detik).
    pub fn dengan_batas(mut self, batas: Duration) -> Self {
        self.batas = batas;
        self
    }

    /// Menetapkan status hak administrator tanpa mendeteksinya; untuk uji dan
    /// pemanggil yang sudah tahu keadaannya.
    pub fn dengan_admin(mut self, admin: bool) -> Self {
        self.admin = Some(admin);
        self
    }

    /// Menjalankan engine tanpa hasil uji.
    pub fn jalankan(&self, sampul: &Sampul) -> Result<Hasil, ModelError> {
        self.jalankan_dengan_uji(sampul, &HasilUji::default())
    }

    /// Menjalankan engine dengan hasil uji (RAM, stres) yang sudah ada.
    pub fn jalankan_dengan_uji(
        &self,
        sampul: &Sampul,
        uji: &HasilUji,
    ) -> Result<Hasil, ModelError> {
        let elevated = self.admin.unwrap_or_else(adalah_admin);
        let konteks = Konteks { elevated };

        let mut unik: Vec<Arc<dyn Probe>> = Vec::with_capacity(self.probes.len());
        let mut gagal: Vec<Gagal> = Vec::new();
        for probe in &self.probes {
            let bagian = probe.bagian();
            if unik.iter().any(|lain| lain.bagian() == bagian) {
                gagal.push(Gagal {
                    bagian,
                    sebab: SebabGagal::BagianGanda { bagian },
                });
            } else {
                unik.push(Arc::clone(probe));
            }
        }

        let mut sections = Sections::default();
        for hasil in jalankan_semua(&unik, &konteks, self.batas) {
            match hasil {
                HasilProbe::Terbaca(data) => pasang(&mut sections, *data),
                HasilProbe::Gagal(satu) => {
                    let alasan = Reason::new(satu.sebab.teks())?;
                    kosongkan(&mut sections, satu.bagian, alasan);
                    gagal.push(satu);
                }
            }
        }

        let mut snapshot = Snapshot::new(
            sampul.machine_id.clone(),
            sampul.taken_at.clone(),
            sampul.tool_version.clone(),
            elevated,
        )?;
        snapshot.sections = sections;

        let penilaian = nilai_kesehatan(&snapshot, uji);

        let mut hasil_fitur = Vec::with_capacity(self.fitur.len());
        for fitur in &self.fitur {
            let hasil = fitur.proses(&snapshot, &penilaian);
            let (berhasil, alasan) = match hasil {
                Ok(()) => (true, None),
                Err(alasan) => (false, Some(alasan)),
            };
            hasil_fitur.push(HasilFitur {
                nama: fitur.nama(),
                berhasil,
                alasan,
            });
        }

        Ok(Hasil {
            snapshot,
            penilaian,
            gagal,
            fitur: hasil_fitur,
        })
    }
}

/// Menempatkan data ke bagiannya.
fn pasang(sections: &mut Sections, data: DataBagian) {
    match data {
        DataBagian::Cpu(isi) => sections.cpu = Some(Section::ready(isi)),
        DataBagian::Ram(isi) => sections.ram = Some(Section::ready(isi)),
        DataBagian::Board(isi) => sections.board = Some(Section::ready(isi)),
        DataBagian::Gpu(isi) => sections.gpu = Some(Section::ready(isi)),
        DataBagian::Storage(isi) => sections.storage = Some(Section::ready(isi)),
        DataBagian::Battery(isi) => sections.battery = Some(Section::ready(isi)),
        DataBagian::Ports(isi) => sections.ports = Some(Section::ready(isi)),
        DataBagian::Sensors(isi) => sections.sensors = Some(Section::ready(isi)),
        DataBagian::Software(isi) => sections.software = Some(Section::ready(isi)),
        DataBagian::Os(isi) => sections.os = Some(Section::ready(isi)),
        DataBagian::Crash(isi) => sections.crash = Some(Section::ready(isi)),
    }
}

/// Menandai bagian sebagai `unavailable` dengan alasan kegagalannya.
fn kosongkan(sections: &mut Sections, bagian: Bagian, alasan: Reason) {
    match bagian {
        Bagian::Cpu => sections.cpu = Some(Section::unavailable(alasan)),
        Bagian::Ram => sections.ram = Some(Section::unavailable(alasan)),
        Bagian::Board => sections.board = Some(Section::unavailable(alasan)),
        Bagian::Gpu => sections.gpu = Some(Section::unavailable(alasan)),
        Bagian::Storage => sections.storage = Some(Section::unavailable(alasan)),
        Bagian::Battery => sections.battery = Some(Section::unavailable(alasan)),
        Bagian::Ports => sections.ports = Some(Section::unavailable(alasan)),
        Bagian::Sensors => sections.sensors = Some(Section::unavailable(alasan)),
        Bagian::Software => sections.software = Some(Section::unavailable(alasan)),
        Bagian::Os => sections.os = Some(Section::unavailable(alasan)),
        Bagian::Crash => sections.crash = Some(Section::unavailable(alasan)),
    }
}

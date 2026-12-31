//! Mesin audio CADiag (FR-11).
//!
//! Batas keselamatan (02-Arsitektur bagian 5): audio dimulai pada volume 30%
//! dan didahului hitung mundur 3 detik. Suara hanya diproses di memori; tidak
//! ada API di modul ini yang menulis ke disk, dan buffer mikrofon tidak pernah
//! disimpan — hanya akumulasi level RMS dan puncak.

pub mod penjaga;
pub mod perangkat;
pub mod sinyal;
pub mod teks;

use std::fmt;

pub use penjaga::{FaseAudio, HITUNG_MUNDUR_MS, PenjagaAudio, VOLUME_MULAI_PERSEN};
pub use perangkat::{
    HasilAudio, KetersediaanPerangkat, UjiAudio, jalankan_uji, jalankan_uji_dengan_batal,
    ketersediaan_perangkat,
};
pub use sinyal::{
    AkumulatorLevel, BacaanLevel, BingkaiStereo, GeneratorNada, GeneratorSapuan, Kanal,
    LevelMikrofon, faktor_volume, hitung_level_mikrofon, ukur_frekuensi, ukur_puncak, ukur_rms,
};
pub use teks::{Bahasa, Teks};

/// Galat pilihan atau parameter mesin audio, dengan pesan dua bahasa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GalatAudio {
    pesan: Teks,
}

impl GalatAudio {
    /// Membungkus pesan galat dua bahasa.
    pub const fn new(pesan: Teks) -> Self {
        GalatAudio { pesan }
    }

    /// Pesan galat dua bahasa.
    pub const fn pesan(&self) -> Teks {
        self.pesan
    }

    /// Pesan galat dalam bahasa yang dipilih.
    pub fn pilih(&self, bahasa: Bahasa) -> &'static str {
        self.pesan.pilih(bahasa)
    }
}

impl fmt::Display for GalatAudio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.pesan.id)
    }
}

impl std::error::Error for GalatAudio {}

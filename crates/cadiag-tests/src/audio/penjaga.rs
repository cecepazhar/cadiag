//! Batas keselamatan audio: volume awal 30% dan hitung mundur 3 detik.

use super::GalatAudio;
use super::sinyal::faktor_volume;

/// Volume awal wajib, dalam persen.
pub const VOLUME_MULAI_PERSEN: u8 = 30;

/// Lama hitung mundur sebelum suara dimulai, dalam milidetik.
pub const HITUNG_MUNDUR_MS: u32 = 3000;

/// Lama hitung mundur dalam detik.
pub const HITUNG_MUNDUR_DETIK: u8 = 3;

/// Fase mesin audio.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaseAudio {
    /// Masih menghitung mundur; belum boleh bersuara.
    HitungMundur,
    /// Hitung mundur selesai; suara boleh dimulai.
    Memutar,
    /// Tes selesai.
    Selesai,
    /// Tes dibatalkan pengguna.
    Dibatalkan,
}

/// Penjaga batas keselamatan audio yang murni dan dapat diuji dengan waktu
/// simulasi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PenjagaAudio {
    volume_persen: u8,
    sisa_ms: u32,
    fase: FaseAudio,
}

impl PenjagaAudio {
    /// Keadaan awal: volume 30% dan hitung mundur 3 detik.
    pub const fn baru() -> Self {
        PenjagaAudio {
            volume_persen: VOLUME_MULAI_PERSEN,
            sisa_ms: HITUNG_MUNDUR_MS,
            fase: FaseAudio::HitungMundur,
        }
    }

    /// Fase saat ini.
    pub const fn fase(&self) -> FaseAudio {
        self.fase
    }

    /// Volume saat ini dalam persen.
    pub const fn volume_persen(&self) -> u8 {
        self.volume_persen
    }

    /// Sisa hitung mundur dalam milidetik.
    pub const fn sisa_hitung_mundur_ms(&self) -> u32 {
        self.sisa_ms
    }

    /// Faktor amplitudo dari volume saat ini.
    pub fn faktor_volume(&self) -> f32 {
        f32::from(self.volume_persen) / 100.0
    }

    /// Memajukan waktu simulasi. Mengembalikan fase setelah kemajuan.
    pub fn maju(&mut self, delta_ms: u32) -> FaseAudio {
        if self.fase == FaseAudio::HitungMundur {
            self.sisa_ms = self.sisa_ms.saturating_sub(delta_ms);
            if self.sisa_ms == 0 {
                self.fase = FaseAudio::Memutar;
            }
        }
        self.fase
    }

    /// Mengubah volume; hanya 0..=100 persen yang diterima.
    pub fn atur_volume(&mut self, persen: u8) -> Result<(), GalatAudio> {
        faktor_volume(persen)?;
        self.volume_persen = persen;
        Ok(())
    }

    /// Menandai pemutaran selesai.
    pub fn selesaikan(&mut self) {
        if self.fase == FaseAudio::Memutar {
            self.fase = FaseAudio::Selesai;
        }
    }

    /// Membatalkan tes; suara harus segera dihentikan pemanggil.
    pub fn batalkan(&mut self) {
        if self.fase != FaseAudio::Selesai {
            self.fase = FaseAudio::Dibatalkan;
        }
    }
}

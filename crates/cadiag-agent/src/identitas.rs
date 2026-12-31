//! Identitas agen: pasangan kunci Ed25519 yang dibuat di PC agen.
//!
//! Kunci privat hanya disimpan di memori proses agen dan tidak pernah masuk
//! pesan protokol; pesan hanya membawa kunci publik 32 bita dan tanda tangan
//! 64 bita.

use cadiag_proto::{KunciPublik, TandaTangan};
use ed25519_dalek::{Signer, SigningKey};

use crate::galat::GalatAgen;

/// Pasangan kunci Ed25519 milik agen.
pub struct IdentitasAgen {
    kunci: SigningKey,
}

impl IdentitasAgen {
    /// Membuat pasangan kunci baru dari sumber acak sistem.
    pub fn baru() -> Result<Self, GalatAgen> {
        let mut benih = [0_u8; 32];
        getrandom::getrandom(&mut benih)
            .map_err(|e| GalatAgen::Acak(format!("getrandom gagal: {e}")))?;
        Ok(Self::dari_benih(benih))
    }

    /// Membentuk identitas dari benih 32 bita (untuk uji deterministik).
    pub fn dari_benih(benih: [u8; 32]) -> Self {
        Self {
            kunci: SigningKey::from_bytes(&benih),
        }
    }

    /// Benih kunci privat 32 bita untuk disimpan di berkas terlindungi.
    ///
    /// Pemanggil wajib menyimpan benih ini hanya di berkas yang dapat dibaca
    /// administrator dan akun service agen (03 bagian 4).
    pub fn ke_benih(&self) -> [u8; 32] {
        self.kunci.to_bytes()
    }

    /// Kunci publik 32 bita untuk pesan `enroll`.
    pub fn kunci_publik(&self) -> KunciPublik {
        KunciPublik::dari_bytes(self.kunci.verifying_key().to_bytes())
    }

    /// Menandatangani bytes pesan (tantangan yang sudah dikodekan) dengan
    /// Ed25519.
    pub fn tanda_tangan(&self, pesan: &[u8]) -> TandaTangan {
        let tanda = self.kunci.sign(pesan);
        TandaTangan::dari_bytes(tanda.to_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signature, Verifier, VerifyingKey};

    #[test]
    fn tanda_tangan_ed25519_terverifikasi_dan_kunci_berbeda() {
        let a = IdentitasAgen::dari_benih([7_u8; 32]);
        let b = IdentitasAgen::dari_benih([8_u8; 32]);
        assert_ne!(a.kunci_publik(), b.kunci_publik());
        let pesan = b"contoh tantangan";
        let tanda = a.tanda_tangan(pesan);
        let kunci = a.kunci_publik();
        let verifikasi = match VerifyingKey::from_bytes(kunci.as_bytes()) {
            Ok(k) => k,
            Err(e) => panic!("kunci publik tidak sah: {e}"),
        };
        let sig = Signature::from_bytes(tanda.as_bytes());
        assert!(verifikasi.verify(pesan, &sig).is_ok());
        assert!(verifikasi.verify(b"pesan lain", &sig).is_err());
        let tanda_b = b.tanda_tangan(pesan);
        assert_ne!(tanda, tanda_b);
    }

    #[test]
    fn kunci_acak_baru_terbentuk() {
        let a = match IdentitasAgen::baru() {
            Ok(i) => i,
            Err(e) => panic!("gagal membuat identitas: {e}"),
        };
        let b = match IdentitasAgen::baru() {
            Ok(i) => i,
            Err(e) => panic!("gagal membuat identitas: {e}"),
        };
        assert_ne!(a.kunci_publik(), b.kunci_publik());
    }
}

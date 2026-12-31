//! Pin sidik jari sertifikat TLS server (03 bagian 3).
//!
//! Agen tidak memakai daftar CA publik. Setelah handshake, sertifikat daun
//! server di-hash SHA-256 dan dibandingkan dengan sidik jari di token
//! pendaftaran; sertifikat lain ditolak sebelum pesan apa pun dikirim.

use sha2::{Digest, Sha256};

use cadiag_proto::SidikJari;

/// Sidik jari SHA-256 DER sertifikat daun, 32 bita.
pub fn sidik_jari_dari_der(der: &[u8]) -> SidikJari {
    let hasil = Sha256::digest(der);
    let mut bita = [0_u8; 32];
    bita.copy_from_slice(&hasil);
    SidikJari::dari_bytes(bita)
}

/// Benar bila sidik jari sertifikat `der` sama dengan `diharapkan`
/// (dibandingkan waktu konstan).
pub fn pin_cocok(diharapkan: &SidikJari, der: &[u8]) -> bool {
    let nyata = sidik_jari_dari_der(der);
    let kiri = diharapkan.as_bytes();
    let kanan = nyata.as_bytes();
    let mut beda = 0_u8;
    for (a, b) in kiri.iter().zip(kanan.iter()) {
        beda |= a ^ b;
    }
    beda == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sidik_jari_cocok_dan_beda_ditolak() {
        let der = b"sertifikat-uji-palsu";
        let sidik = sidik_jari_dari_der(der);
        assert_eq!(sidik.ke_hex().len(), 64);
        assert!(pin_cocok(&sidik, der));
        assert!(!pin_cocok(&sidik, b"sertifikat-lain"));
        let lain = SidikJari::dari_hex(&"00".repeat(32)).unwrap_or(sidik.clone());
        if lain != sidik {
            assert!(!pin_cocok(&lain, der));
        }
    }

    #[test]
    fn sidik_jari_sesuai_vektor_sha256() {
        let kosong = sidik_jari_dari_der(b"");
        assert_eq!(
            kosong.ke_hex(),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }
}

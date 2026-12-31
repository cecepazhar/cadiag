//! Service agen CADiag: identitas Ed25519, pin sertifikat, klien pendaftaran
//! dan sesi, antrean saat putus, serta penerimaan perintah tertutup.
//!
//! Aturan keamanan (03 bagian 3, AGENTS.md 6): agen tidak membuka port, semua
//! sambungan dimulai agen; kunci privat tidak pernah keluar dari PC; perintah
//! server hanya daftar tertutup dan tidak pernah membawa teks, path, atau URL.

#![forbid(unsafe_code)]

mod antrean;
mod galat;
mod identitas;
mod jeda;
mod klien;
mod perintah;
mod pin;

pub use antrean::{Antrean, BATAS_BITA_MAKS, ItemAntrean, UMUR_MAKS_DETIK};
pub use galat::GalatAgen;
pub use identitas::IdentitasAgen;
pub use jeda::{JEDA_MAKS_DETIK, JedaSambung};
pub use klien::{HasilDaftar, HasilKirim, JawabanHttp, KlienAgen};
pub use perintah::perintah_dari_bingkai_server;
pub use pin::{pin_cocok, sidik_jari_dari_der};

#[cfg(test)]
mod tests {
    #[test]
    fn modul_terbangun() {
        assert_eq!(env!("CARGO_PKG_NAME"), "cadiag-agent");
    }
}

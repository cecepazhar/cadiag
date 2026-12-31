//! Service agen CADiag: identitas Ed25519, pin sertifikat, klien pendaftaran
//! dan sesi, antrean saat putus, penerimaan perintah tertutup beserta
//! pemeriksaan batas keselamatan, pemberitahuan lokal, dan audit, serta
//! penyimpanan konfigurasi/kunci/antrean di folder data untuk service.
//!
//! Aturan keamanan (03 bagian 3, AGENTS.md 6): agen tidak membuka port, semua
//! sambungan dimulai agen; kunci privat tidak pernah keluar dari PC; perintah
//! server hanya daftar tertutup dan tidak pernah membawa teks, path, atau URL.
//! Skrip pasang/copot service untuk pemilik ada di `packaging/` (bukan dipasang
//! otomatis oleh crate ini).

#![forbid(unsafe_code)]

mod antrean;
mod audit;
mod galat;
mod heks;
mod identitas;
mod jeda;
mod keamanan;
mod klien;
mod pemberitahuan;
mod perintah;
mod pin;
mod simpanan;
mod teks;

pub use antrean::{Antrean, BATAS_BITA_MAKS, ItemAntrean, UMUR_MAKS_DETIK};
pub use audit::{AuditAgen, EntriAudit, HasilAudit};
pub use galat::GalatAgen;
pub use identitas::IdentitasAgen;
pub use jeda::{JEDA_MAKS_DETIK, JedaSambung, acak_u8};
pub use keamanan::{
    BATERAI_MIN_STRES_PERSEN, GIB, GalatKeamanan, KonteksKeamanan, batas_ram_bytes,
    periksa_keamanan, periksa_stres_cpu, suhu_henti_c,
};
pub use klien::{HasilDaftar, HasilKirim, JawabanHttp, KlienAgen, id_pesan_baru};
pub use pemberitahuan::{
    Pemberitahuan, PemberitahuanGagal, PemberitahuanLokal, PemberitahuanMemori,
};
pub use perintah::{
    PerintahServer, PerintahSiap, perintah_dan_id_dari_bingkai_server,
    perintah_dari_bingkai_server, pesan_perintah_dari_bingkai_server, proses_perintah,
};
pub use pin::{pin_cocok, sidik_jari_dari_der};
pub use simpanan::{
    INTERVAL_BAWAAN_DETIK, KonfigurasiAgen, NAMA_BERKAS_ANTREAN, NAMA_BERKAS_KONFIGURASI,
    NAMA_BERKAS_KUNCI, SimpananAgen, folder_data_baku,
};
pub use teks::TeksDua;

#[cfg(test)]
mod tests {
    #[test]
    fn modul_terbangun() {
        assert_eq!(env!("CARGO_PKG_NAME"), "cadiag-agent");
    }
}

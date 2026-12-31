//! Protokol agen dan server CADiag.
//!
//! Crate ini mengikuti 03-Data-Protokol-Keamanan bagian 3: pesan adalah JSON
//! terkompresi zlib yang berversi, maksimal 5 MiB setelah dekompresi, dan
//! perintah server adalah daftar tertutup
//! (`RescanAll`, `SmartRefresh`, `CpuTestShort`, `RamTestQuick`, `SetInterval`).
//!
//! # Bingkai
//!
//! ```text
//! "CDGP" | versi u8 | metode u8 (1=zlib) | panjang JSON u32 BE | zlib(JSON)
//! ```
//!
//! - Versi protokol yang dilayani: versi saat ini dan satu versi sebelumnya.
//!   Versi 0 tidak pernah diterbitkan sehingga ditolak sebagai versi lama.
//! - Batas ukuran 5 MiB berlaku untuk isi terkompresi dan JSON setelah
//!   dekompresi. Kepala bingkai 10 bita.
//! - Panjang JSON yang dinyatakan di kepala bingkai wajib sama dengan hasil
//!   dekompresi. Pembaca berhenti satu bita setelah panjang yang dinyatakan,
//!   sehingga bom kompresi ditolak tanpa menghabiskan memori.
//! - Hanya zlib (metode 1); bita sisa setelah aliran zlib ditolak.
//!
//! # Skema pesan
//!
//! Amplop hanya boleh memuat `protocol`, `id`, dan `message`. Medan asing,
//! kunci ganda, tipe yang salah, angka pecahan untuk bilangan bulat, dan versi
//! yang tidak cocok ditolak. Pengurai JSON amplop ditulis sendiri di crate ini
//! (ketat, berbatas kedalaman 64, tanpa kunci ganda); badan `snapshot` tetap
//! divalidasi oleh skema `cadiag-model`.
//!
//! Tipe pesan tertutup: `enroll`, `challenge`, `auth`, `snapshot`, `command`,
//! `ack`. Arahnya diperiksa lewat [`Pesan::dari_bingkai_agen`] dan
//! [`Pesan::dari_bingkai_server`]. [`Perintah`] tidak membawa teks bebas, path,
//! atau URL; `SetInterval` hanya menerima `seconds` 30 sampai 3600.
//!
//! ```rust
//! use cadiag_proto::{IsiPesan, IdPesan, Perintah, Pesan};
//!
//! # fn main() -> Result<(), cadiag_proto::Galat> {
//! let id = IdPesan::new("pesan-001")?;
//! let pesan = Pesan::new(id, IsiPesan::Perintah(Perintah::RescanAll));
//! let bingkai = pesan.ke_bingkai()?;
//! let lagi = Pesan::dari_bingkai(&bingkai)?;
//! assert_eq!(lagi, pesan);
//! # Ok(())
//! # }
//! ```

#![forbid(unsafe_code)]

mod bingkai;
mod galat;
mod json;
mod otentikasi;
mod pesan;

pub use bingkai::{
    BATAS_PESAN_BITA, METODE_ZLIB, PANJANG_KEPALA, SIHIR, VERSI_PROTOKOL, versi_didukung,
    versi_minimum_didukung,
};
pub use galat::Galat;
pub use otentikasi::{
    AWALAN_TOKEN_PENDAFTARAN, PANJANG_PESAN_AUTENTIKASI, PANJANG_SIDIK_JARI, SidikJari,
    TokenServer, alamat_sah, pesan_autentikasi, rahasia_sah,
};
pub use pesan::{
    Arah, Autentikasi, CPU_TEST_SHORT_DETIK, Heksadesimal, INTERVAL_DETIK_MAKS, INTERVAL_DETIK_MIN,
    IdAgen, IdPesan, IsiPesan, Konfirmasi, KunciPublik, Nonce, Pendaftaran, Perintah, Pesan,
    StatusKonfirmasi, TandaTangan, Tantangan, TokenPendaftaran,
};

#[cfg(test)]
mod tests {
    #[test]
    fn modul_terbangun() {
        assert_eq!(env!("CARGO_PKG_NAME"), "cadiag-proto");
    }
}

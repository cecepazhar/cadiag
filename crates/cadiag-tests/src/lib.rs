//! Tes stres, RAM, kecepatan, dan audio.
//!
//! Tahap 3 (CD-020): uji RAM kosong yang dapat dipakai aplikasi (FR-14) di
//! modul [`ram`]. Tiga pola dijalankan berurutan pada satu penyangga yang
//! dialokasikan sendiri oleh proses ini: **tetap** (satu bita diulang),
//! **acak** (aliran SplitMix64 deterministik dari benih), dan **alamat**
//! (kata yang diturunkan dari alamat selnya). Jumlah GB/GiB yang diuji
//! dilaporkan di [`LaporanUjiRam`].
//!
//! Batas keselamatan (02-Arsitektur bagian 5): paling banyak 70% RAM kosong
//! dan sisakan minimal 1 GiB. Batas dihitung di [`batas_uji_ram`]; ukuran uji
//! sebenarnya selalu `min(permintaan, batas)`. Bila RAM kosong tidak lebih dari
//! 1 GiB, uji menolak berjalan dengan alasan dua bahasa.
//!
//! Aturan keamanan:
//!
//! - Hanya membaca RAM milik proses ini lewat `Vec<u8>`; tidak ada API yang
//!   membaca atau menulis memori proses lain. Satu-satunya `unsafe` adalah
//!   pembungkus `GlobalMemoryStatusEx` di Windows (baca status memori OS).
//! - Tidak ada hak administrator yang dibutuhkan.
//! - Tidak ada nilai karangan: RAM kosong yang tidak terbaca menjadi galat
//!   beralasan dalam Bahasa Indonesia dan Inggris.
//! - Tanpa dependensi luar (hanya `std`).
//!
//! ```
//! let laporan = cadiag_tests::uji_ram(1024 * 1024)?;
//! assert!(laporan.lulus());
//! assert!(laporan.bytes_diuji <= laporan.batas_bytes);
//! # Ok::<(), cadiag_tests::GalatUjiRam>(())
//! ```

#![cfg_attr(not(windows), deny(unsafe_code))]

mod batas;
mod memori;
mod pola;
mod ram;
mod teks;

pub use batas::{BatasUji, GIB, PERSEN_MAKS, SISA_MINIMAL_BYTES, batas_uji_ram};
pub use memori::{StatusMemori, status_memori};
pub use pola::{
    HasilPola, Kesalahan, MAKS_CONTOH, Pola, isi_pola, periksa_pola, suntik_kesalahan_bita,
};
pub use ram::{
    BENIH_BAKU, GalatUjiRam, HasilPolaUji, LaporanUjiRam, pola_baku, uji_ram,
    uji_ram_dengan_tersedia,
};
pub use teks::{Bahasa, TeksDua};

#[cfg(test)]
mod tests {
    #[test]
    fn modul_terbangun() {
        assert_eq!(env!("CARGO_PKG_NAME"), "cadiag-tests");
    }
}

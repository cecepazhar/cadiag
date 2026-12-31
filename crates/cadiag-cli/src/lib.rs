//! CLI CADiag: kerangka perintah, `--json`, pilihan bahasa, dan kode keluar.
//!
//! Crate ini menghasilkan binary `cadiag` (02-Arsitektur bagian 7). Tahap 1
//! (CD-006) menetapkan kerangka: pohon 25 perintah, `--json` untuk keluaran
//! mesin, `--lang id|en` untuk bahasa, kode keluar tetap, dan `cadiag doctor`
//! yang menampilkan bagian mana yang bisa dan tidak bisa dibaca. Tahap 3
//! (CD-023) melengkapi perintah Free: data, `storage`, `test cpu|audio`,
//! `inspect`, `license`, dan pesan jujur untuk `agent` yang runtime-nya belum
//! ada. Tahap 3 (CD-024) menghidupkan `tui` dengan CATUI (FR-52); CD-039
//! menyambungkan `agent enroll|status|run` ke crate `cadiag-agent` (FR-31).
//!
//! ```text
//! cadiag doctor            bagian terbaca atau tidak, dengan alasannya
//! cadiag doctor --json     hasil yang sama dalam JSON
//! cadiag --lang en doctor  keluaran Bahasa Inggris
//! ```
//!
//! Kode keluar (02-Arsitektur bagian 7): 0 sehat, 1 ada peringatan, 2 ada
//! masalah, 3 butuh hak lebih, 4 butuh lisensi, 10 kesalahan program. Rincian
//! ada di [`kode`] dan [`jalan`].

#![forbid(unsafe_code)]

pub mod agen;
pub mod bagian;
pub mod bahasa;
pub mod dokter;
pub mod identitas;
pub mod inspeksi;
pub mod jalan;
pub mod keluaran;
pub mod kode;
pub mod lain;
pub mod perintah;
pub mod tampilan;
pub mod tui;
pub mod uji;

pub use dokter::{BarisDokter, LaporanDokter, StatusBagian};
pub use jalan::jalankan;
pub use kode::{KodeKeluar, kode_dari_gagal, kode_dari_hasil, kode_dari_nilai};
pub use perintah::{Agen, Paket, Perintah, Tes};

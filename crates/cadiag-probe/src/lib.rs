//! Trait `Probe` serta backend Windows dan Linux.
//!
//! Tahap 1: kontrak [`Probe`], daftar [`Bagian`] dan [`DataBagian`], penjalan
//! serentak [`jalankan_semua`] dengan batas waktu per bagian dan isolasi
//! panic, serta deteksi hak administrator [`adalah_admin`]. Backend pembaca
//! nyata ditambahkan di tugas bagian data (CD-007 ke atas).
//!
//! Aturan yang dijaga crate ini:
//!
//! - Batas waktu baku tiap bagian [`BATAS_BAKU`] = 5 detik.
//! - Satu probe gagal, macet, atau panic tidak menggagalkan probe lain; bagian
//!   itu menjadi `unavailable` dengan alasan.
//! - Probe yang butuh hak administrator tidak dijalankan tanpa hak itu; alasannya
//!   menyebut hak administrator.
//! - Semua jalur baca saja: tidak ada tulis ke disk, MSR, SMBus, atau firmware.

#![deny(unsafe_code)]

mod hak;
#[cfg(unix)]
mod hak_unix;
#[cfg(windows)]
#[allow(unsafe_code)]
mod hak_windows;
mod jalankan;
mod probe;

pub use hak::adalah_admin;
pub use jalankan::{BATAS_BAKU, Gagal, HasilProbe, SebabGagal, jalankan_semua};
pub use probe::{Bagian, DataBagian, Konteks, Probe};

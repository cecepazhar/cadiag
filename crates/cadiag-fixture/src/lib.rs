//! Alat pengembang CADiag: menangkap data mentah SMBIOS, EDID, dan SMART dari
//! PC ini lalu menyamarkannya menjadi fixture.
//!
//! Alur:
//! 1. `cadiag-fixture capture <folder>` menulis berkas mentah ke folder kerja
//!    bersama `identifiers.txt` (pengenal tingkat sistem) dan `catatan.txt`.
//! 2. `cadiag-fixture scrub <folder-mentah> <folder-fixture>` menyamarkan:
//!    serial, UUID, MAC, IP, dan nama PC diganti dengan nilai sintetis yang
//!    sama panjang; checksum EDID dihitung ulang; sesudah itu diperiksa ulang
//!    dan gagal bila masih ada satu pun pengenal asli.
//! 3. `cadiag-fixture check <folder>` memeriksa folder fixture: struktur utuh,
//!    checksum sah, dan semua pengenal bertanda sintetis.
//!
//! Folder mentah dan `identifiers.txt` tidak boleh ikut di-commit.

#![deny(unsafe_code)]

pub mod anon;
pub mod bundle;
pub mod edid;
pub mod galat;
pub mod nvme;
pub mod smbios;

#[allow(unsafe_code)]
#[cfg(windows)]
pub mod capture;

/// Nama berkas daftar pengenal di folder mentah.
pub const NAMA_PENGENAL: &str = "identifiers.txt";
/// Nama berkas catatan di folder mentah.
pub const NAMA_CATATAN: &str = "catatan.txt";

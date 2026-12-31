//! Penilaian kesehatan dan perbandingan snapshot. Semua fungsi murni.
//!
//! Aturan kesehatan tahap 1 mengikuti 02-Arsitektur bagian 6. Setiap temuan
//! membawa ID aturan, nilai sumber (nilai, mutu, sumber), dan saran dalam
//! Bahasa Indonesia dan Inggris. Ambang di sini **usulan rancangan** dan belum
//! dikalibrasi dengan data lapangan.
//!
//! Data utama (baterai dan penyimpanan) yang tidak cukup untuk dinilai
//! menghasilkan `?`, bukan `A`.
//!
//! ```
//! use cadiag_model::{MachineId, Snapshot, Timestamp};
//! use cadiag_rules::{Nilai, nilai_snapshot};
//!
//! let snapshot = Snapshot::new(
//!     MachineId::new("0000000000000000000000000000000000000000000000000000000000000001")?,
//!     Timestamp::new("2026-12-30T08:00:00Z")?,
//!     "0.1.0",
//!     false,
//! )?;
//! let penilaian = nilai_snapshot(&snapshot);
//! assert_eq!(penilaian.nilai, Nilai::TidakCukup);
//! assert_eq!(penilaian.nilai.as_str(), "?");
//! # Ok::<(), cadiag_model::ModelError>(())
//! ```

#![forbid(unsafe_code)]

mod aturan;
mod banding;
mod penilaian;
mod teks;

pub use aturan::{ATURAN, Ambang, Aturan, Bacaan, cari, semua_aturan};
pub use banding::{JenisPerubahan, Perbandingan, Perubahan, bandingkan_snapshot, jenis_jalur};
pub use penilaian::{
    HasilUji, Kekosongan, Nilai, NilaiSumber, Penilaian, Temuan, nilai_kesehatan, nilai_snapshot,
};
pub use teks::{Bahasa, Teks};

/// Versi aturan penilaian.
pub const VERSI_ATURAN: u32 = 1;

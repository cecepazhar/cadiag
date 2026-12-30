//! Galat crate `ca-storage`.
//!
//! Alasan selalu menyebut apa yang gagal dan, bila ada, kode galat OS apa
//! adanya. Tidak ada jalur tulis di crate ini: semua galat berasal dari
//! pembacaan.

use std::fmt;

/// Galat pembacaan storage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Galat {
    /// Data mentah tidak sepanjang yang ditentukan spesifikasi.
    Panjang {
        /// Nama data yang diuraikan.
        nama: &'static str,
        /// Panjang yang diterima.
        dapat: usize,
        /// Panjang yang diminta.
        harus: usize,
    },
    /// Pembacaan tingkat sistem gagal total.
    Sistem(String),
}

impl fmt::Display for Galat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Galat::Panjang { nama, dapat, harus } => {
                write!(f, "{nama} panjangnya {dapat} bita, harus {harus} bita")
            }
            Galat::Sistem(pesan) => write!(f, "{pesan}"),
        }
    }
}

impl std::error::Error for Galat {}

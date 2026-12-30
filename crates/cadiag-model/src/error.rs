//! Kesalahan model data CADiag.

use std::error::Error;
use std::fmt;

/// Kesalahan yang bisa terjadi saat membentuk atau membaca model data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelError {
    /// Teks wajib kosong; menyebut nama medannya.
    TeksKosong(&'static str),
    /// Mutu nilai di luar `terukur`, `dilaporkan`, `perkiraan`.
    MutuTidakDikenal,
    /// Penanda skema bukan `cadiag.snapshot/1`.
    SkemaTidakDikenal,
    /// `machine_id` bukan 64 digit heksadesimal atau UUID.
    MachineIdTidakValid,
    /// `taken_at` bukan waktu RFC 3339.
    WaktuTidakValid,
    /// Status bagian di luar `ok` dan `unavailable`.
    StatusBagianTidakDikenal,
}

impl fmt::Display for ModelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ModelError::TeksKosong(medan) => write!(f, "{medan} tidak boleh kosong"),
            ModelError::MutuTidakDikenal => {
                f.write_str("mutu nilai harus terukur, dilaporkan, atau perkiraan")
            }
            ModelError::SkemaTidakDikenal => f.write_str("skema snapshot harus cadiag.snapshot/1"),
            ModelError::MachineIdTidakValid => {
                f.write_str("machine_id harus 64 digit heksadesimal atau UUID")
            }
            ModelError::WaktuTidakValid => {
                f.write_str("taken_at harus waktu RFC 3339, misalnya 2026-12-30T08:00:00Z")
            }
            ModelError::StatusBagianTidakDikenal => {
                f.write_str("status bagian harus ok atau unavailable")
            }
        }
    }
}

impl Error for ModelError {}

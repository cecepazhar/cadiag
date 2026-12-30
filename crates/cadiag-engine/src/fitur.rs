//! Titik sambung fitur tambahan untuk [`Engine`](crate::Engine).
//!
//! Crate publik ini hanya menetapkan kontraknya; implementasinya didaftarkan
//! oleh crate lain lewat [`Engine::dengan_fitur`](crate::Engine::dengan_fitur).
//! Engine tidak mengetahui isi fitur: ia memanggilnya sekali setelah snapshot
//! dan penilaian siap, lalu mencatat berhasil atau gagalnya.

use cadiag_model::{Reason, Snapshot};
use cadiag_rules::Penilaian;

/// Satu fitur tambahan yang dipanggil engine setelah penilaian siap.
///
/// Kegagalan fitur (`Err`) dicatat di [`HasilFitur`](crate::HasilFitur);
/// snapshot dan penilaian tetap sah dan fitur lain tetap dipanggil.
pub trait FiturTambahan: Send + Sync {
    /// Nama pendek fitur untuk laporan, misalnya `riwayat`.
    fn nama(&self) -> &'static str;

    /// Dipanggil sekali setelah snapshot terkumpul dan dinilai.
    ///
    /// `Ok(())` berarti fitur selesai tanpa galat. `Err` membawa alasan yang
    /// dicatat apa adanya.
    fn proses(&self, snapshot: &Snapshot, penilaian: &Penilaian) -> Result<(), Reason>;
}

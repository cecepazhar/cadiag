//! Pembantu kecil membentuk [`Reason`] dan [`Source`] dari teks yang disusun
//! sendiri oleh probe.
//!
//! [`Reason::new`] menolak teks kosong; teks yang dipakai di sini selalu
//! berisi, jadi kegagalan itu tidak perlu ditangani berulang kali.

use cadiag_model::{Reason, Source};

/// Alasan tidak tersedia.
pub fn alasan(teks: impl Into<String>) -> Reason {
    Reason::dari_teks(teks)
}

/// Sumber nilai.
pub fn sumber(teks: impl Into<String>) -> Source {
    Source::dari_teks(teks)
}

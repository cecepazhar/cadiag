//! Penilaian kesehatan dan perbandingan snapshot. Semua fungsi murni.

#![forbid(unsafe_code)]

/// Versi aturan penilaian.
pub const VERSI_ATURAN: u32 = 1;

#[cfg(test)]
mod tests {
    #[test]
    fn modul_terbangun() {
        assert_eq!(env!("CARGO_PKG_NAME"), "cadiag-rules");
    }
}

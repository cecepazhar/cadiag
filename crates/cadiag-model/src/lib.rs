//! Model data CADiag: nilai, mutu, sumber, alasan, dan semua bagian snapshot.
//!
//! Crate ini murni: tanpa OS, jam, atau I/O.

#![forbid(unsafe_code)]

/// Versi skema model data.
pub const VERSI_SKEMA: u32 = 1;

#[cfg(test)]
mod tests {
    #[test]
    fn modul_terbangun() {
        assert_eq!(env!("CARGO_PKG_NAME"), "cadiag-model");
    }
}

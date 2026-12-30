//! Pesan antara agen dan server.

/// Versi protokol pesan agen dan server.
pub const VERSI_PROTOKOL: u32 = 1;

#[cfg(test)]
mod tests {
    #[test]
    fn modul_terbangun() {
        assert_eq!(env!("CARGO_PKG_NAME"), "cadiag-proto");
    }
}

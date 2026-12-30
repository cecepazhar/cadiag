//! Pembacaan SMART NVMe/SATA dan USB bridge.
//!
//! Tidak bergantung pada crate CADiag lain agar dapat dipakai ulang oleh CADisk.

#[cfg(test)]
mod tests {
    #[test]
    fn modul_terbangun() {
        assert_eq!(env!("CARGO_PKG_NAME"), "ca-storage");
    }
}

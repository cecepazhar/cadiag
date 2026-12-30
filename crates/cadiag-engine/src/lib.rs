//! Merangkai probe, rules, dan tes; titik sambung fitur tambahan lewat trait umum.

#[cfg(test)]
mod tests {
    #[test]
    fn modul_terbangun() {
        assert_eq!(env!("CARGO_PKG_NAME"), "cadiag-engine");
    }
}

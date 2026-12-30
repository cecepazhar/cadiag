//! Trait `Probe` serta backend Windows dan Linux.

#[cfg(test)]
mod tests {
    #[test]
    fn modul_terbangun() {
        assert_eq!(env!("CARGO_PKG_NAME"), "cadiag-probe");
    }
}

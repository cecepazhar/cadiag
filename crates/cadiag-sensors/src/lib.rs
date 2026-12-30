//! Sensor hwmon Linux, API Windows, dan PawnIO opsional.

#[cfg(test)]
mod tests {
    #[test]
    fn modul_terbangun() {
        assert_eq!(env!("CARGO_PKG_NAME"), "cadiag-sensors");
    }
}

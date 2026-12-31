//! Jeda sambung ulang acak yang membesar, maksimal 5 menit (03 bagian 3).

/// Batas jeda sambung ulang, detik (5 menit).
pub const JEDA_MAKS_DETIK: u64 = 300;

/// Penghitung jeda sambung ulang agen.
#[derive(Debug, Clone)]
pub struct JedaSambung {
    percobaan: u32,
}

impl JedaSambung {
    /// Penghitung baru tanpa percobaan.
    pub fn baru() -> Self {
        Self { percobaan: 0 }
    }

    /// Hitung jeda berikutnya dari angka acak `acak` (0-255).
    ///
    /// Dasar jeda berlipat dua mulai 1 detik, ditambah jitter 0 sampai dasar,
    /// lalu dibatasi [`JEDA_MAKS_DETIK`].
    pub fn berikut(&mut self, acak: u8) -> u64 {
        let pangkat = self.percobaan.min(8);
        let dasar = 1_u64 << pangkat;
        let jitter = u64::from(acak) % dasar.saturating_add(1);
        let jeda = dasar.saturating_add(jitter).min(JEDA_MAKS_DETIK);
        self.percobaan = self.percobaan.saturating_add(1);
        jeda.max(1)
    }

    /// Menyetel ulang setelah sambungan berhasil.
    pub fn reset(&mut self) {
        self.percobaan = 0;
    }
}

/// Satu bita acak dari sumber acak sistem (untuk jitter jeda sambung).
pub fn acak_u8() -> u8 {
    let mut bita = [0_u8; 1];
    match getrandom::getrandom(&mut bita) {
        Ok(()) => bita.into_iter().next().unwrap_or(0),
        Err(_) => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jeda_membesar_dan_tidak_melewati_lima_menit() {
        let mut jeda = JedaSambung::baru();
        let mut sebelumnya = 0_u64;
        for _ in 0..40 {
            let nilai = jeda.berikut(255);
            assert!((1..=JEDA_MAKS_DETIK).contains(&nilai), "jeda {nilai}");
            if sebelumnya < 128 {
                assert!(
                    nilai >= sebelumnya,
                    "harus membesar: {nilai} < {sebelumnya}"
                );
            }
            sebelumnya = nilai.max(sebelumnya);
        }
        assert_eq!(jeda.berikut(255), JEDA_MAKS_DETIK);
        jeda.reset();
        assert_eq!(jeda.berikut(0), 1);
    }
}

//! Antrean pesan keluar saat agen terputus dari server (03 bagian 3).
//!
//! Data ditahan paling banyak 24 jam atau 50 MB. Bila batas ukuran terlampaui,
//! pesan tertua dibuang lebih dulu. Setiap pesan membawa [`IdPesan`] unik
//! sehingga pengiriman ulang setelah sambung tidak menggandakan data di server.

use cadiag_proto::IdPesan;

use crate::galat::GalatAgen;

/// Umur maksimum pesan dalam antrean, detik (24 jam).
pub const UMUR_MAKS_DETIK: u64 = 24 * 3600;

/// Batas total ukuran antrean, bita (50 MB).
pub const BATAS_BITA_MAKS: usize = 50 * 1024 * 1024;

/// Satu pesan yang menunggu dikirim.
#[derive(Debug, Clone)]
pub struct ItemAntrean {
    /// ID unik pesan untuk pencegahan kiriman ganda.
    pub id: IdPesan,
    /// Bingkai CDGP yang siap dikirim.
    pub bingkai: Vec<u8>,
    /// Waktu masuk antrean, detik epoch.
    pub dibuat_detik: u64,
}

/// Antrean pesan keluar berbatas umur dan ukuran.
#[derive(Debug)]
pub struct Antrean {
    item: Vec<ItemAntrean>,
    total_bita: usize,
    umur_maks_detik: u64,
    batas_bita: usize,
}

impl Antrean {
    /// Antrean dengan batas bawaan 03: 24 jam dan 50 MB.
    pub fn baru() -> Self {
        Self::dengan_batas(UMUR_MAKS_DETIK, BATAS_BITA_MAKS)
    }

    /// Antrean dengan batas tertentu (untuk uji).
    pub fn dengan_batas(umur_maks_detik: u64, batas_bita: usize) -> Self {
        Self {
            item: Vec::new(),
            total_bita: 0,
            umur_maks_detik,
            batas_bita,
        }
    }

    /// Memasukkan bingkai pesan. Mengembalikan `false` bila ID sudah ada di
    /// antrean. Pesan kadaluwarsa dibersihkan lebih dulu; pesan tertua dibuang
    /// bila batas ukuran terlampaui.
    pub fn masukkan(
        &mut self,
        id: IdPesan,
        bingkai: Vec<u8>,
        sekarang: u64,
    ) -> Result<bool, GalatAgen> {
        self.bersihkan(sekarang);
        if bingkai.is_empty() {
            return Err(GalatAgen::Data("bingkai antrean kosong".to_string()));
        }
        if bingkai.len() > self.batas_bita {
            return Err(GalatAgen::Data(format!(
                "bingkai {} bita melebihi batas antrean {} bita",
                bingkai.len(),
                self.batas_bita
            )));
        }
        if self.item.iter().any(|item| item.id == id) {
            return Ok(false);
        }
        self.total_bita = self.total_bita.saturating_add(bingkai.len());
        self.item.push(ItemAntrean {
            id,
            bingkai,
            dibuat_detik: sekarang,
        });
        while self.total_bita > self.batas_bita {
            if self.item.is_empty() {
                break;
            }
            let tertua = self.item.remove(0);
            self.total_bita = self.total_bita.saturating_sub(tertua.bingkai.len());
        }
        Ok(true)
    }

    /// Membuang pesan yang lebih tua dari batas umur.
    pub fn bersihkan(&mut self, sekarang: u64) {
        let batas = self.umur_maks_detik;
        self.item
            .retain(|item| sekarang.saturating_sub(item.dibuat_detik) <= batas);
        self.hitung_ulang();
    }

    /// Daftar ID yang siap dikirim pada waktu `sekarang`, terlama lebih dulu.
    pub fn untuk_dikirim(&mut self, sekarang: u64) -> Vec<IdPesan> {
        self.bersihkan(sekarang);
        self.item.iter().map(|item| item.id.clone()).collect()
    }

    /// Mengambil satu pesan berdasarkan ID.
    pub fn ambil(&self, id: &IdPesan) -> Option<&ItemAntrean> {
        self.item.iter().find(|item| &item.id == id)
    }

    /// Menghapus pesan setelah dikonfirmasi server. Mengembalikan benar bila
    /// pesan memang ada.
    pub fn hapus(&mut self, id: &IdPesan) -> bool {
        let sebelum = self.item.len();
        self.item.retain(|item| &item.id != id);
        let dihapus = self.item.len() != sebelum;
        self.hitung_ulang();
        dihapus
    }

    /// Jumlah pesan dalam antrean.
    pub fn jumlah(&self) -> usize {
        self.item.len()
    }

    /// Total ukuran bingkai dalam antrean, bita.
    pub fn total_bita(&self) -> usize {
        self.total_bita
    }

    fn hitung_ulang(&mut self) {
        self.total_bita = self.item.iter().fold(0_usize, |total, item| {
            total.saturating_add(item.bingkai.len())
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(teks: &str) -> Result<IdPesan, GalatAgen> {
        IdPesan::new(teks).map_err(GalatAgen::Protokol)
    }

    #[test]
    fn antrean_menolak_duplikat_dan_menghapus_setelah_ack() {
        let mut antrean = Antrean::baru();
        let id_a = match id("pesan-a") {
            Ok(v) => v,
            Err(e) => panic!("id gagal: {e}"),
        };
        assert!(matches!(
            antrean.masukkan(id_a.clone(), vec![1, 2, 3], 100),
            Ok(true)
        ));
        assert!(matches!(
            antrean.masukkan(id_a.clone(), vec![1, 2, 3], 100),
            Ok(false)
        ));
        assert_eq!(antrean.jumlah(), 1);
        assert_eq!(antrean.total_bita(), 3);
        assert!(antrean.hapus(&id_a));
        assert!(!antrean.hapus(&id_a));
        assert_eq!(antrean.jumlah(), 0);
        assert_eq!(antrean.total_bita(), 0);
    }

    #[test]
    fn antrean_membuang_pesan_kedaluwarsa_setelah_24_jam() {
        let mut antrean = Antrean::baru();
        let id_a = match id("pesan-a") {
            Ok(v) => v,
            Err(e) => panic!("id gagal: {e}"),
        };
        let id_b = match id("pesan-b") {
            Ok(v) => v,
            Err(e) => panic!("id gagal: {e}"),
        };
        if let Err(e) = antrean.masukkan(id_a.clone(), vec![1], 100) {
            panic!("masukkan gagal: {e}");
        }
        if let Err(e) = antrean.masukkan(id_b.clone(), vec![2], 100 + UMUR_MAKS_DETIK) {
            panic!("masukkan gagal: {e}");
        }
        let siap = antrean.untuk_dikirim(100 + UMUR_MAKS_DETIK + 1);
        assert_eq!(siap, vec![id_b]);
        assert!(antrean.ambil(&id_a).is_none());
    }

    #[test]
    fn antrean_menjaga_batas_50_mb_dengan_membuang_tertua() {
        let mut antrean = Antrean::dengan_batas(1000, 10);
        let id_a = match id("pesan-a") {
            Ok(v) => v,
            Err(e) => panic!("id gagal: {e}"),
        };
        let id_b = match id("pesan-b") {
            Ok(v) => v,
            Err(e) => panic!("id gagal: {e}"),
        };
        if let Err(e) = antrean.masukkan(id_a, vec![1; 6], 1) {
            panic!("masukkan gagal: {e}");
        }
        if let Err(e) = antrean.masukkan(id_b.clone(), vec![2; 6], 2) {
            panic!("masukkan gagal: {e}");
        }
        assert_eq!(antrean.jumlah(), 1);
        assert_eq!(antrean.total_bita(), 6);
        assert!(antrean.ambil(&id_b).is_some());
        assert!(antrean.masukkan(id_b, vec![3; 11], 3).is_err());
        assert_eq!(BATAS_BITA_MAKS, 50 * 1024 * 1024);
        assert_eq!(UMUR_MAKS_DETIK, 86_400);
    }
}

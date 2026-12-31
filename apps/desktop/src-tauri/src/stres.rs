//! Perintah stres CPU singkat untuk inspeksi terpandu (CD-029, FR-13/FR-17).
//!
//! Durasi tetap 10 detik; seluruh batas keselamatan tetap ditegakkan mesin
//! `cadiag_tests` (berhenti pada 95 °C atau 5 °C di bawah batas CPU, tanpa
//! bacaan suhu paling lama 60 detik). Hanya beban CPU aritmetika Rust: tidak
//! ada penulisan disk, MSR, register, atau firmware, dan tidak ada `unsafe`.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use cadiag_model::Value;
use cadiag_tests::{HasilStres, OpsiStres, Pembatalan, SumberSistem, jalankan_stres};
use serde::Serialize;

/// Durasi stres singkat untuk alur inspeksi terpandu, dalam detik.
pub const DURASI_DETIK: u64 = 10;

/// Jawaban perintah `stres_cpu` berisi nilai nyata dan alasan bila kosong.
#[derive(Debug, Serialize)]
pub struct HasilStresJs {
    /// Sebab tes berhenti (`waktu_habis`, `suhu_batas`, ...).
    pub sebab_berhenti: &'static str,
    /// Lama tes berjalan dalam milidetik.
    pub durasi_ms: u64,
    /// Batas suhu henti yang berlaku dalam derajat Celsius.
    pub suhu_henti_c: f64,
    /// Suhu tertinggi yang tercatat atau alasan tidak tersedia.
    pub suhu_tertinggi_c: Value<f64>,
    /// Frekuensi tertinggi yang tercatat atau alasan tidak tersedia.
    pub frekuensi_tertinggi_mhz: Value<f64>,
    /// Rata-rata frekuensi dari sampel yang terbaca.
    pub frekuensi_rata_mhz: Value<f64>,
    /// Throttling termal selama tes atau alasan tidak tersedia.
    pub throttling: Value<bool>,
    /// Jumlah thread beban yang dipakai.
    pub jumlah_thread: usize,
    /// Jumlah sampel yang tercatat.
    pub sampel: usize,
}

fn susun_hasil(hasil: HasilStres) -> HasilStresJs {
    HasilStresJs {
        sebab_berhenti: hasil.sebab_berhenti.as_str(),
        durasi_ms: hasil.durasi_ms,
        suhu_henti_c: hasil.suhu_henti_c,
        suhu_tertinggi_c: hasil.suhu_tertinggi_c,
        frekuensi_tertinggi_mhz: hasil.frekuensi_tertinggi_mhz,
        frekuensi_rata_mhz: hasil.frekuensi_rata_mhz,
        throttling: hasil.throttling,
        jumlah_thread: hasil.jumlah_thread,
        sampel: hasil.sampel.len(),
    }
}

/// Opsi stres singkat tetap (terpisah agar bisa diuji tanpa menunggu 10 detik).
pub fn opsi_stres_singkat() -> OpsiStres {
    OpsiStres::baru().dengan_durasi(Duration::from_secs(DURASI_DETIK))
}

/// Jalankan stres singkat dengan tanda batal milik UI (tombol batal).
pub fn jalankan_dengan_batal(pembatalan: Pembatalan) -> HasilStresJs {
    let opsi = opsi_stres_singkat().dengan_pembatalan(pembatalan);
    susun_hasil(jalankan_stres(SumberSistem::baru(), opsi))
}

/// Penerima tombol batal untuk perintah `stres_cpu` yang sedang berjalan.
///
/// Frontend memanggil `stres_batal` untuk menghentikan tes 10 detik sebelum
/// selesai; batas keselamatan suhu tetap ditegakkan mesin `cadiag-tests`.
#[derive(Debug, Clone, Default)]
pub struct StresAktif {
    batal: Arc<Mutex<Option<Pembatalan>>>,
}

impl StresAktif {
    /// Keadaan kosong tanpa tes yang sedang berjalan.
    pub fn baru() -> Self {
        Self::default()
    }

    /// Daftarkan tanda batal milik tes yang akan berjalan.
    fn pasang(&self, pembatalan: Pembatalan) -> Result<(), String> {
        let mut penjaga = self
            .batal
            .lock()
            .map_err(|_| "status tes stres tidak dapat dikunci".to_string())?;
        if penjaga.is_some() {
            return Err("tes stres CPU lain masih berjalan".to_string());
        }
        *penjaga = Some(pembatalan);
        Ok(())
    }

    /// Lepaskan tanda batal setelah tes selesai.
    fn lepas(&self) {
        if let Ok(mut penjaga) = self.batal.lock() {
            *penjaga = None;
        }
    }

    /// Minta tes yang sedang berjalan berhenti; `false` bila tidak ada tes.
    pub fn batalkan(&self) -> bool {
        match self.batal.lock() {
            Ok(penjaga) => match penjaga.as_ref() {
                Some(pembatalan) => {
                    pembatalan.batalkan();
                    true
                }
                None => false,
            },
            Err(_) => false,
        }
    }
}

/// Perintah Tauri: stres CPU singkat 10 detik dengan batas keselamatan mesin.
#[tauri::command]
pub async fn stres_cpu(state: tauri::State<'_, StresAktif>) -> Result<HasilStresJs, String> {
    let aktif = state.inner().clone();
    match tauri::async_runtime::spawn_blocking(move || {
        let pembatalan = Pembatalan::baru();
        aktif.pasang(pembatalan.clone())?;
        let hasil = jalankan_dengan_batal(pembatalan);
        aktif.lepas();
        Ok(hasil)
    })
    .await
    {
        Ok(hasil) => hasil,
        Err(e) => Err(format!("tugas stres CPU gagal: {e}")),
    }
}

/// Perintah Tauri: batalkan stres CPU singkat yang sedang berjalan.
///
/// Benar bila ada tes yang berjalan dan permintaan batal terkirim.
#[tauri::command]
pub fn stres_batal(state: tauri::State<'_, StresAktif>) -> bool {
    state.inner().batalkan()
}

#[cfg(test)]
mod tests {
    use super::*;
    use cadiag_model::Reason;
    use cadiag_tests::SebabBerhenti;

    #[test]
    fn durasi_singkat_di_dalam_batas_paket_free() {
        let opsi = opsi_stres_singkat();
        let batas_free = Duration::from_secs(60);
        assert!(opsi.durasi > Duration::ZERO);
        assert!(opsi.durasi <= batas_free);
        assert_eq!(opsi.durasi, Duration::from_secs(DURASI_DETIK));
    }

    #[test]
    fn tombol_batal_menghentikan_tes_yang_sedang_berjalan() {
        let aktif = StresAktif::baru();
        assert!(!aktif.batalkan());
        let pembatalan = Pembatalan::baru();
        assert!(aktif.pasang(pembatalan.clone()).is_ok());
        assert!(
            aktif.pasang(Pembatalan::baru()).is_err(),
            "dua tes bersamaan harus ditolak"
        );
        assert!(aktif.batalkan());
        assert!(pembatalan.dibatalkan());
        aktif.lepas();
        assert!(!aktif.batalkan());
    }

    #[test]
    fn stres_dengan_tanda_batal_awal_berhenti_cepat() {
        let pembatalan = Pembatalan::baru();
        pembatalan.batalkan();
        let mulai = std::time::Instant::now();
        let hasil = jalankan_dengan_batal(pembatalan);
        assert_eq!(hasil.sebab_berhenti, "dibatalkan");
        assert!(mulai.elapsed() < Duration::from_secs(2));
    }

    #[test]
    fn susun_hasil_membawa_nilai_dan_alasan_tanpa_nol_karangan() {
        let contoh = HasilStres {
            sebab_berhenti: SebabBerhenti::WaktuHabis,
            durasi_ms: 10_000,
            suhu_henti_c: 95.0,
            batas_cpu_c: Value::absent(Reason::dari_teks("batas CPU tidak terbaca")),
            suhu_tertinggi_c: Value::absent(Reason::dari_teks("sensor suhu tidak ada")),
            frekuensi_tertinggi_mhz: Value::measured(
                2400.0,
                cadiag_model::Source::dari_teks("CallNtPowerInformation"),
            ),
            frekuensi_rata_mhz: Value::estimated(
                2100.0,
                cadiag_model::Source::dari_teks("rata-rata 3 sampel"),
            ),
            throttling: Value::absent(Reason::dari_teks("throttling tidak tersedia")),
            jumlah_thread: 4,
            sampel: Vec::new(),
        };
        let hasil = susun_hasil(contoh);
        assert_eq!(hasil.sebab_berhenti, "waktu_habis");
        assert_eq!(hasil.durasi_ms, 10_000);
        assert_eq!(hasil.suhu_henti_c, 95.0);
        assert_eq!(hasil.sampel, 0);
        assert_eq!(hasil.jumlah_thread, 4);
        assert!(hasil.suhu_tertinggi_c.value().is_none());
        assert_eq!(
            hasil.suhu_tertinggi_c.reason().map(|r| r.as_str()),
            Some("sensor suhu tidak ada")
        );
        assert_eq!(hasil.frekuensi_tertinggi_mhz.value().copied(), Some(2400.0));
        assert_eq!(hasil.frekuensi_rata_mhz.value().copied(), Some(2100.0));
        assert!(hasil.throttling.value().is_none());
    }
}

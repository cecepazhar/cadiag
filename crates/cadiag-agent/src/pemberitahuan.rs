//! Pemberitahuan lokal di PC sebelum perintah server dijalankan (FR-37).
//!
//! Setiap perintah yang lolos pemeriksaan agen menghasilkan [`Pemberitahuan`]
//! dua bahasa. Sebelum perintah dijalankan, agen memanggil
//! [`PemberitahuanLokal::tampilkan`]; bila pemberitahuan gagal dikirim,
//! perintah tidak dijalankan. Permukaan notifikasi OS (service/desktop)
//! menyediakan implementasi trait ini; uji memakai [`PemberitahuanMemori`].

use std::fmt;

use cadiag_proto::{CPU_TEST_SHORT_DETIK, Perintah};

use crate::teks::TeksDua;

use crate::galat::GalatAgen;

/// Isi pemberitahuan lokal yang ditampilkan di PC sebelum perintah berjalan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pemberitahuan {
    /// Nama perintah tertutup yang akan dijalankan.
    pub perintah: String,
    /// Judul pemberitahuan (Indonesia dan Inggris).
    pub judul: TeksDua,
    /// Isi pemberitahuan (Indonesia dan Inggris).
    pub isi: TeksDua,
}

impl Pemberitahuan {
    /// Menyusun pemberitahuan untuk salah satu dari lima perintah tertutup.
    pub fn untuk_perintah(perintah: &Perintah) -> Self {
        let judul = TeksDua::baru(
            "CADiag: perintah dari server",
            "CADiag: command from server",
        );
        let isi = match perintah {
            Perintah::RescanAll => TeksDua::baru(
                "Pemindaian ulang semua komponen dimulai.",
                "Rescan of all components is starting.",
            ),
            Perintah::SmartRefresh => TeksDua::baru(
                "Penyegaran data SMART dimulai.",
                "SMART data refresh is starting.",
            ),
            Perintah::CpuTestShort => TeksDua::baru(
                format!(
                    "Tes CPU singkat {CPU_TEST_SHORT_DETIK} detik dimulai; berhenti otomatis pada 95 °C atau 5 °C di bawah batas CPU. Batalkan kapan saja."
                ),
                format!(
                    "Short {CPU_TEST_SHORT_DETIK}-second CPU test starting; stops automatically at 95 °C or 5 °C below the CPU limit. Cancel any time."
                ),
            ),
            Perintah::RamTestQuick => TeksDua::baru(
                "Uji RAM cepat dimulai dalam batas aman: maksimal 70% RAM kosong dan sisa minimal 1 GiB.",
                "Quick RAM test starting within safe limits: at most 70% of free RAM and keeping at least 1 GiB.",
            ),
            Perintah::SetInterval { detik } => TeksDua::baru(
                format!("Interval sampel diubah menjadi {detik} detik."),
                format!("Sample interval set to {detik} seconds."),
            ),
        };
        Self {
            perintah: perintah.nama().to_string(),
            judul,
            isi,
        }
    }

    /// Isi pemberitahuan dalam bahasa Indonesia.
    pub fn teks_id(&self) -> String {
        format!("{} — {}", self.judul.id, self.isi.id)
    }

    /// Isi pemberitahuan dalam bahasa Inggris.
    pub fn teks_en(&self) -> String {
        format!("{} — {}", self.judul.en, self.isi.en)
    }
}

impl fmt::Display for Pemberitahuan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.teks_id())
    }
}

/// Permukaan notifikasi lokal di PC (service/desktop/toast OS).
pub trait PemberitahuanLokal {
    /// Menampilkan pemberitahuan; galat membatalkan perintah.
    fn tampilkan(&mut self, pemberitahuan: &Pemberitahuan) -> Result<(), GalatAgen>;
}

/// Pemberitahuan yang disimpan di memori (untuk uji dan bukti).
#[derive(Debug, Default)]
pub struct PemberitahuanMemori {
    daftar: Vec<Pemberitahuan>,
}

impl PemberitahuanMemori {
    /// Penampung pemberitahuan baru yang kosong.
    pub fn baru() -> Self {
        Self::default()
    }

    /// Semua pemberitahuan yang sudah ditampilkan, urut waktu.
    pub fn daftar(&self) -> &[Pemberitahuan] {
        &self.daftar
    }

    /// Jumlah pemberitahuan yang ditampilkan.
    pub fn jumlah(&self) -> usize {
        self.daftar.len()
    }
}

impl PemberitahuanLokal for PemberitahuanMemori {
    fn tampilkan(&mut self, pemberitahuan: &Pemberitahuan) -> Result<(), GalatAgen> {
        self.daftar.push(pemberitahuan.clone());
        Ok(())
    }
}

/// Pemberitahuan yang sengaja gagal, dipakai uji untuk memastikan perintah
/// tidak dijalankan bila pemberitahuan tidak tampil.
#[derive(Debug, Default)]
pub struct PemberitahuanGagal {
    percobaan: usize,
}

impl PemberitahuanGagal {
    /// Penghitung percobaan yang gagal.
    pub fn percobaan(&self) -> usize {
        self.percobaan
    }
}

impl PemberitahuanLokal for PemberitahuanGagal {
    fn tampilkan(&mut self, _pemberitahuan: &Pemberitahuan) -> Result<(), GalatAgen> {
        self.percobaan = self.percobaan.saturating_add(1);
        Err(GalatAgen::Data(
            "pemberitahuan lokal gagal ditampilkan".to_string(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semua_perintah_punya_pemberitahuan_dua_bahasa() {
        for perintah in [
            Perintah::RescanAll,
            Perintah::SmartRefresh,
            Perintah::CpuTestShort,
            Perintah::RamTestQuick,
            Perintah::SetInterval { detik: 60 },
        ] {
            let pemberitahuan = Pemberitahuan::untuk_perintah(&perintah);
            assert_eq!(pemberitahuan.perintah, perintah.nama());
            assert!(!pemberitahuan.teks_id().trim().is_empty());
            assert!(!pemberitahuan.teks_en().trim().is_empty());
            assert!(pemberitahuan.judul.id.contains("perintah"));
            assert!(pemberitahuan.judul.en.contains("command"));
        }
        let cpu = Pemberitahuan::untuk_perintah(&Perintah::CpuTestShort);
        assert!(cpu.isi.id.contains("60"));
        assert!(cpu.isi.id.contains("95 °C"));
        assert!(cpu.isi.en.contains("95 °C"));
        let interval = Pemberitahuan::untuk_perintah(&Perintah::SetInterval { detik: 120 });
        assert!(interval.isi.id.contains("120"));
        assert!(interval.isi.en.contains("120"));
    }
}

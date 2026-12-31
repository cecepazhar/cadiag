//! Berkas sementara milik uji kecepatan disk.
//!
//! Aturan keselamatan (02-Arsitektur bagian 5):
//!
//! - Berkas hanya dibuat di folder sementara (bawaan `std::env::temp_dir()`)
//!   dengan nama berawalan `cadiag-speed-` dan mode `create_new` sehingga
//!   tidak pernah menimpa berkas pengguna.
//! - [`PenjagaBerkas`] menghapus berkas lewat `Drop`, termasuk saat uji
//!   dibatalkan, gagal di tengah penulisan, atau keluar karena galat.
//! - Tidak ada jalur yang menulis di luar berkas sementara milik uji ini.

use std::fs::{File, OpenOptions};
use std::io::{ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use cadiag_model::{Quality, Source};

use super::{HasilKecepatanBerkas, HasilUkur, StatusBerkas, UKURAN_CHUNK_BERKAS};
use crate::stres::Pembatalan;
use crate::teks::TeksDua;

/// Penghitung nama berkas agar dua uji yang berjalan bersamaan tidak bentrok.
static NOMOR_BERKAS: AtomicU64 = AtomicU64::new(0);

/// Folder sementara bawaan OS.
pub(crate) fn folder_baku() -> PathBuf {
    std::env::temp_dir()
}

/// Penjaga berkas sementara: menghapus berkas saat di-drop.
pub(crate) struct PenjagaBerkas {
    jalur: Option<PathBuf>,
}

impl PenjagaBerkas {
    /// Jalur berkas yang dijaga (hanya untuk uji di dalam crate).
    pub(crate) fn jalur(&self) -> Option<&Path> {
        self.jalur.as_deref()
    }
}

impl Drop for PenjagaBerkas {
    fn drop(&mut self) {
        let Some(jalur) = self.jalur.take() else {
            return;
        };
        for percobaan in 0..3 {
            if std::fs::remove_file(&jalur).is_ok() || !jalur.exists() {
                return;
            }
            if percobaan < 2 {
                std::thread::sleep(Duration::from_millis(10));
            }
        }
    }
}

/// Membuat berkas sementara baru dengan `create_new`.
fn buat_berkas(folder: &Path) -> Result<(PenjagaBerkas, File), TeksDua> {
    let proses = std::process::id();
    for _ in 0..16 {
        let nomor = NOMOR_BERKAS.fetch_add(1, Ordering::Relaxed);
        let nama = format!("cadiag-speed-{proses}-{nomor}.tmp");
        let jalur = folder.join(nama);
        match OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(&jalur)
        {
            Ok(berkas) => {
                return Ok((PenjagaBerkas { jalur: Some(jalur) }, berkas));
            }
            Err(galat) if galat.kind() == ErrorKind::AlreadyExists => {}
            Err(galat) => {
                return Err(TeksDua::baru(
                    format!("gagal membuat berkas sementara: {galat}"),
                    format!("failed to create temporary file: {galat}"),
                ));
            }
        }
    }
    Err(TeksDua::baru(
        "nama berkas sementara bentrok berulang di folder sementara",
        "temporary file name collided repeatedly in the temporary folder",
    ))
}

fn tidak_tersedia(id: impl Into<String>, en: impl Into<String>) -> HasilUkur {
    HasilUkur::TidakTersedia(TeksDua::baru(id, en))
}

/// Mengukur kecepatan tulis lalu baca satu berkas sementara milik uji.
///
/// Semua berkas dibuat di `folder` dan dihapus sebelum fungsi kembali, baik
/// pada jalur berhasil, galat, maupun pembatalan. `sesudah_chunk` hanya
/// dipakai uji internal untuk memicu pembatalan di tengah penulisan.
pub(crate) fn ukur_berkas_dengan<F>(
    folder: &Path,
    ukuran: u64,
    pembatalan: &Pembatalan,
    mut sesudah_chunk: F,
) -> HasilKecepatanBerkas
where
    F: FnMut(u64),
{
    let batal = |id: &str, en: &str| HasilKecepatanBerkas {
        tulis: tidak_tersedia(id, en),
        baca: tidak_tersedia(id, en),
        status: StatusBerkas::TidakDibuat,
    };

    if ukuran == 0 {
        return batal(
            "ukuran berkas sementara 0 bita",
            "temporary file size is 0 bytes",
        );
    }
    if pembatalan.dibatalkan() {
        return batal(
            "dibatalkan sebelum berkas sementara dibuat",
            "cancelled before the temporary file was created",
        );
    }

    let (penjaga, mut berkas) = match buat_berkas(folder) {
        Ok(pasangan) => pasangan,
        Err(teks) => {
            return HasilKecepatanBerkas {
                tulis: HasilUkur::TidakTersedia(teks.clone()),
                baca: HasilUkur::TidakTersedia(teks),
                status: StatusBerkas::TidakDibuat,
            };
        }
    };
    let jalur = penjaga.jalur().map(Path::to_path_buf);

    let ukuran_chunk = usize::try_from(ukuran.min(UKURAN_CHUNK_BERKAS as u64))
        .unwrap_or(UKURAN_CHUNK_BERKAS)
        .clamp(1, UKURAN_CHUNK_BERKAS);
    let chunk = vec![0xA5_u8; ukuran_chunk];

    // --- Tulis ---------------------------------------------------------
    let mulai_tulis = Instant::now();
    let mut sisa = ukuran;
    let mut indeks_chunk: u64 = 0;
    let mut batal_tulis = false;
    let mut galat_tulis: Option<TeksDua> = None;

    while sisa > 0 {
        if pembatalan.dibatalkan() {
            batal_tulis = true;
            break;
        }
        let n = usize::try_from(sisa.min(ukuran_chunk as u64)).unwrap_or(ukuran_chunk);
        let Some(sebagian) = chunk.get(..n) else {
            galat_tulis = Some(TeksDua::baru(
                "potongan tulis berkas sementara di luar batas",
                "temporary file write chunk out of bounds",
            ));
            break;
        };
        if let Err(galat) = berkas.write_all(sebagian) {
            galat_tulis = Some(TeksDua::baru(
                format!("gagal menulis berkas sementara: {galat}"),
                format!("failed to write temporary file: {galat}"),
            ));
            break;
        }
        sisa = sisa.saturating_sub(n as u64);
        indeks_chunk = indeks_chunk.saturating_add(1);
        sesudah_chunk(indeks_chunk);
    }

    let lama_tulis = mulai_tulis.elapsed().as_secs_f64();
    let tulis = if batal_tulis {
        tidak_tersedia(
            "dibatalkan saat menulis berkas sementara",
            "cancelled while writing the temporary file",
        )
    } else if let Some(teks) = galat_tulis.clone() {
        HasilUkur::TidakTersedia(teks)
    } else if lama_tulis <= 0.0 {
        tidak_tersedia(
            "waktu tulis berkas sementara 0 detik",
            "temporary file write time is 0 seconds",
        )
    } else {
        let mb_per_detik = (ukuran as f64) / lama_tulis / 1_000_000.0;
        HasilUkur::Terukur {
            nilai: mb_per_detik,
            mutu: Quality::Measured,
            sumber: Source::dari_teks(
                "cadiag-tests: tulis berurutan berkas sementara (sequential temp-file write)",
            ),
        }
    };

    // --- Baca ----------------------------------------------------------
    let baca = if batal_tulis || galat_tulis.is_some() || tulis.nilai().is_none() {
        tidak_tersedia(
            "tidak diukur karena penulisan berkas sementara gagal atau dibatalkan",
            "not measured because the temporary file write failed or was cancelled",
        )
    } else {
        ukur_baca(
            &mut berkas,
            ukuran,
            ukuran_chunk,
            pembatalan,
            &mut indeks_chunk,
            &mut sesudah_chunk,
        )
    };

    // Tutup handle dahulu, lalu penjaga menghapus berkas.
    drop(berkas);
    drop(penjaga);
    let status = match jalur {
        Some(p) if p.exists() => StatusBerkas::GagalDihapus,
        Some(_) => StatusBerkas::Dihapus,
        None => StatusBerkas::TidakDibuat,
    };

    HasilKecepatanBerkas {
        tulis,
        baca,
        status,
    }
}

fn ukur_baca<F>(
    berkas: &mut File,
    ukuran: u64,
    ukuran_chunk: usize,
    pembatalan: &Pembatalan,
    indeks_chunk: &mut u64,
    sesudah_chunk: &mut F,
) -> HasilUkur
where
    F: FnMut(u64),
{
    if let Err(galat) = berkas.seek(SeekFrom::Start(0)) {
        return tidak_tersedia(
            format!("gagal memutar berkas sementara ke awal: {galat}"),
            format!("failed to rewind temporary file: {galat}"),
        );
    }
    let ukuran_chunk = ukuran_chunk.max(1);
    let mut penyangga = vec![0_u8; ukuran_chunk];
    let mulai = Instant::now();
    let mut terbaca: u64 = 0;
    let mut batal = false;
    let mut galat_baca: Option<TeksDua> = None;

    while terbaca < ukuran {
        if pembatalan.dibatalkan() {
            batal = true;
            break;
        }
        let sisa = ukuran - terbaca;
        let minta = usize::try_from(sisa.min(penyangga.len() as u64)).unwrap_or(penyangga.len());
        let Some(tujuan) = penyangga.get_mut(..minta) else {
            galat_baca = Some(TeksDua::baru(
                "potongan baca berkas sementara di luar batas",
                "temporary file read chunk out of bounds",
            ));
            break;
        };
        match berkas.read(tujuan) {
            Ok(0) => {
                galat_baca = Some(TeksDua::baru(
                    "berkas sementara berakhir sebelum ukuran penuh terbaca",
                    "temporary file ended before the full size was read",
                ));
                break;
            }
            Ok(m) => {
                terbaca = terbaca.saturating_add(m as u64);
                *indeks_chunk = indeks_chunk.saturating_add(1);
                sesudah_chunk(*indeks_chunk);
            }
            Err(galat) => {
                galat_baca = Some(TeksDua::baru(
                    format!("gagal membaca berkas sementara: {galat}"),
                    format!("failed to read temporary file: {galat}"),
                ));
                break;
            }
        }
    }

    let lama = mulai.elapsed().as_secs_f64();
    if batal {
        return tidak_tersedia(
            "dibatalkan saat membaca berkas sementara",
            "cancelled while reading the temporary file",
        );
    }
    if let Some(teks) = galat_baca {
        return HasilUkur::TidakTersedia(teks);
    }
    if lama <= 0.0 {
        return tidak_tersedia(
            "waktu baca berkas sementara 0 detik",
            "temporary file read time is 0 seconds",
        );
    }
    let mb_per_detik = (terbaca as f64) / lama / 1_000_000.0;
    HasilUkur::Terukur {
        nilai: mb_per_detik,
        mutu: Quality::Measured,
        sumber: Source::dari_teks(
            "cadiag-tests: baca berurutan berkas sementara (sequential temp-file read)",
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicU64;

    static NOMOR_FOLDER: AtomicU64 = AtomicU64::new(0);

    struct FolderUji {
        jalur: PathBuf,
    }

    impl FolderUji {
        fn baru() -> Result<Self, Box<dyn std::error::Error>> {
            let nomor = NOMOR_FOLDER.fetch_add(1, Ordering::Relaxed);
            let jalur = std::env::temp_dir()
                .join(format!("cadiag-tests-uji-{}-{nomor}", std::process::id()));
            std::fs::create_dir_all(&jalur)?;
            Ok(Self { jalur })
        }

        fn kosong(&self) -> Result<bool, Box<dyn std::error::Error>> {
            Ok(std::fs::read_dir(&self.jalur)?.count() == 0)
        }
    }

    impl Drop for FolderUji {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.jalur);
        }
    }

    #[test]
    fn penjaga_menghapus_berkas_saat_drop() -> Result<(), Box<dyn std::error::Error>> {
        let folder = FolderUji::baru()?;
        let (penjaga, berkas) =
            buat_berkas(&folder.jalur).map_err(|teks| std::io::Error::other(teks.id))?;
        let jalur = penjaga
            .jalur()
            .map(Path::to_path_buf)
            .ok_or_else(|| std::io::Error::other("jalur penjaga hilang"))?;
        assert!(jalur.exists());
        drop(berkas);
        drop(penjaga);
        assert!(!jalur.exists(), "berkas sementara tetap ada setelah Drop");
        assert!(folder.kosong()?);
        Ok(())
    }

    #[test]
    fn ukur_berkas_kecil_menghasilkan_nilai_dan_menghapus() -> Result<(), Box<dyn std::error::Error>>
    {
        let folder = FolderUji::baru()?;
        let pembatalan = Pembatalan::baru();
        let hasil = ukur_berkas_dengan(&folder.jalur, 64 * 1024, &pembatalan, |_| {});
        assert_eq!(hasil.status, StatusBerkas::Dihapus);
        assert!(
            hasil
                .tulis
                .nilai()
                .is_some_and(|nilai| nilai.is_finite() && nilai > 0.0),
            "kecepatan tulis harus positif: {:?}",
            hasil.tulis
        );
        assert!(
            hasil
                .baca
                .nilai()
                .is_some_and(|nilai| nilai.is_finite() && nilai > 0.0),
            "kecepatan baca harus positif: {:?}",
            hasil.baca
        );
        assert!(
            folder.kosong()?,
            "folder sementara harus kosong setelah uji"
        );
        Ok(())
    }

    #[test]
    fn pembatalan_sebelum_mulai_tidak_membuat_berkas() -> Result<(), Box<dyn std::error::Error>> {
        let folder = FolderUji::baru()?;
        let pembatalan = Pembatalan::baru();
        pembatalan.batalkan();
        let hasil = ukur_berkas_dengan(&folder.jalur, 256 * 1024, &pembatalan, |_| {});
        assert_eq!(hasil.status, StatusBerkas::TidakDibuat);
        assert!(hasil.tulis.nilai().is_none());
        assert!(hasil.baca.nilai().is_none());
        assert!(folder.kosong()?);
        Ok(())
    }

    #[test]
    fn pembatalan_di_tengah_penulisan_tetap_menghapus_berkas()
    -> Result<(), Box<dyn std::error::Error>> {
        let folder = FolderUji::baru()?;
        let pembatalan = Pembatalan::baru();
        let hasil = ukur_berkas_dengan(&folder.jalur, 256 * 1024, &pembatalan, |chunk| {
            if chunk == 1 {
                pembatalan.batalkan();
            }
        });
        assert_eq!(hasil.status, StatusBerkas::Dihapus);
        assert!(
            hasil.tulis.nilai().is_none(),
            "hasil tulis harus tidak tersedia saat dibatalkan"
        );
        assert!(
            folder.kosong()?,
            "berkas sementara harus terhapus walau dibatalkan di tengah tulis"
        );
        Ok(())
    }

    #[test]
    fn pembatalan_di_tengah_pembacaan_tetap_menghapus_berkas()
    -> Result<(), Box<dyn std::error::Error>> {
        let folder = FolderUji::baru()?;
        let pembatalan = Pembatalan::baru();
        let hasil = ukur_berkas_dengan(&folder.jalur, 256 * 1024, &pembatalan, |chunk| {
            // Empat chunk tulis (64 KiB), lalu chunk baca kelima dibatalkan.
            if chunk == 5 {
                pembatalan.batalkan();
            }
        });
        assert_eq!(hasil.status, StatusBerkas::Dihapus);
        assert!(hasil.tulis.nilai().is_some());
        assert!(hasil.baca.nilai().is_none());
        assert!(folder.kosong()?);
        Ok(())
    }

    #[test]
    fn folder_tidak_ada_menjadi_tidak_tersedia() -> Result<(), Box<dyn std::error::Error>> {
        let unik = NOMOR_FOLDER.fetch_add(1, Ordering::Relaxed);
        let hilang =
            std::env::temp_dir().join(format!("cadiag-tests-hilang-{}-{unik}", std::process::id()));
        let pembatalan = Pembatalan::baru();
        let hasil = ukur_berkas_dengan(&hilang, 4096, &pembatalan, |_| {});
        assert_eq!(hasil.status, StatusBerkas::TidakDibuat);
        assert!(hasil.tulis.nilai().is_none());
        assert!(hasil.baca.nilai().is_none());
        Ok(())
    }

    #[test]
    fn ukuran_nol_menjadi_tidak_tersedia() -> Result<(), Box<dyn std::error::Error>> {
        let folder = FolderUji::baru()?;
        let pembatalan = Pembatalan::baru();
        let hasil = ukur_berkas_dengan(&folder.jalur, 0, &pembatalan, |_| {});
        assert_eq!(hasil.status, StatusBerkas::TidakDibuat);
        assert!(folder.kosong()?);
        Ok(())
    }
}

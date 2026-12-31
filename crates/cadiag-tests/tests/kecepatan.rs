//! Uji integrasi kewajaran kecepatan (CD-022, FR-15).
//!
//! Semua uji memakai durasi dan ukuran kecil sehingga selesai jauh di bawah
//! 1 detik, berjalan tanpa hardware khusus, dan tidak menyentuh berkas milik
//! pengguna: folder sementara uji dibuat di bawah folder temp OS lalu dihapus.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use cadiag_tests::{Kewajaran, OpsiKecepatan, Pembatalan, StatusBerkas, jalankan_uji_kecepatan};

type Galat = Box<dyn std::error::Error>;

static NOMOR_FOLDER: AtomicU64 = AtomicU64::new(0);

struct FolderUji {
    jalur: PathBuf,
}

impl FolderUji {
    fn baru() -> Result<Self, Galat> {
        let nomor = NOMOR_FOLDER.fetch_add(1, Ordering::Relaxed);
        let jalur = std::env::temp_dir().join(format!(
            "cadiag-tests-kecepatan-{}-{nomor}",
            std::process::id()
        ));
        std::fs::create_dir_all(&jalur)?;
        Ok(Self { jalur })
    }

    fn kosong(&self) -> Result<bool, Galat> {
        Ok(std::fs::read_dir(&self.jalur)?.count() == 0)
    }
}

impl Drop for FolderUji {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.jalur);
    }
}

fn opsi_kecil(folder: &FolderUji) -> OpsiKecepatan {
    OpsiKecepatan::baru()
        .dengan_durasi_cpu(Duration::from_millis(5))
        .dengan_durasi_ram(Duration::from_millis(5))
        .dengan_ukuran_ram(64 * 1024)
        .dengan_ukuran_berkas(128 * 1024)
        .dengan_folder_sementara(&folder.jalur)
}

fn tidak_ada_skor(teks: &str) {
    let kecil = teks.to_lowercase();
    for kata in ["skor", "peringkat", "score", "rank"] {
        assert!(!kecil.contains(kata), "teks memuat {kata:?}: {teks}");
    }
}

#[test]
fn cpu_dan_ram_terukur_tanpa_berkas_tanpa_persetujuan() -> Result<(), Galat> {
    let folder = FolderUji::baru()?;
    let laporan = jalankan_uji_kecepatan(opsi_kecil(&folder));

    assert!(
        laporan
            .cpu
            .hasil
            .nilai()
            .is_some_and(|nilai| nilai.is_finite() && nilai > 0.0),
        "CPU harus terukur positif: {:?}",
        laporan.cpu.hasil
    );
    assert!(
        laporan
            .ram
            .hasil
            .nilai()
            .is_some_and(|nilai| nilai.is_finite() && nilai > 0.0),
        "RAM harus terukur positif: {:?}",
        laporan.ram.hasil
    );
    assert_ne!(laporan.cpu.kewajaran(), Kewajaran::TidakTersedia);
    assert_ne!(laporan.ram.kewajaran(), Kewajaran::TidakTersedia);

    for medan in [&laporan.disk_tulis, &laporan.disk_baca] {
        assert!(medan.hasil.nilai().is_none());
        let alasan = medan
            .hasil
            .alasan()
            .map(|teks| (teks.id.clone(), teks.en.clone()))
            .unwrap_or_default();
        assert!(alasan.0.contains("persetujuan"), "{alasan:?}");
        assert!(alasan.1.contains("consent"), "{alasan:?}");
        assert_eq!(medan.kewajaran(), Kewajaran::TidakTersedia);
    }
    assert_eq!(laporan.status_berkas, StatusBerkas::TidakDibuat);
    assert!(folder.kosong()?, "tanpa persetujuan tidak boleh ada berkas");
    Ok(())
}

#[test]
fn berkas_sementara_diukur_lalu_dihapus_dan_teks_dua_bahasa() -> Result<(), Galat> {
    let folder = FolderUji::baru()?;
    let opsi = opsi_kecil(&folder).dengan_persetujuan_berkas_sementara();
    let laporan = jalankan_uji_kecepatan(opsi);

    for medan in [&laporan.disk_tulis, &laporan.disk_baca] {
        assert!(
            medan
                .hasil
                .nilai()
                .is_some_and(|nilai| nilai.is_finite() && nilai > 0.0),
            "kecepatan berkas harus positif: {:?}",
            medan.hasil
        );
    }
    assert_eq!(laporan.status_berkas, StatusBerkas::Dihapus);
    assert!(
        folder.kosong()?,
        "berkas sementara harus terhapus setelah uji"
    );

    let id = laporan.teks_ringkas(cadiag_tests::Bahasa::Indonesia);
    let en = laporan.teks_ringkas(cadiag_tests::Bahasa::Inggris);
    for baris in id
        .lines()
        .filter(|baris| !baris.starts_with("Berkas sementara:"))
    {
        assert!(baris.contains("wajar:"), "baris ID tanpa rentang: {baris}");
        assert!(
            baris.contains("sumber rentang:"),
            "baris ID tanpa sumber: {baris}"
        );
    }
    for baris in en
        .lines()
        .filter(|baris| !baris.starts_with("Temporary file:"))
    {
        assert!(
            baris.contains("expected:"),
            "baris EN tanpa rentang: {baris}"
        );
        assert!(
            baris.contains("range source:"),
            "baris EN tanpa sumber: {baris}"
        );
    }
    assert!(id.contains("Disk tulis"), "{id}");
    assert!(id.contains("Berkas sementara: dihapus"), "{id}");
    assert!(en.contains("Disk write"), "{en}");
    assert!(en.contains("Temporary file: removed"), "{en}");
    assert!(id.contains("sumber rentang: usulan rancangan"), "{id}");
    tidak_ada_skor(&id);
    tidak_ada_skor(&en);
    Ok(())
}

#[test]
fn pembatalan_sebelum_mulai_tidak_menyisakan_berkas() -> Result<(), Galat> {
    let folder = FolderUji::baru()?;
    let pembatalan = Pembatalan::baru();
    pembatalan.batalkan();
    let opsi = opsi_kecil(&folder)
        .dengan_persetujuan_berkas_sementara()
        .dengan_pembatalan(pembatalan);
    let laporan = jalankan_uji_kecepatan(opsi);

    for medan in [
        &laporan.cpu,
        &laporan.ram,
        &laporan.disk_tulis,
        &laporan.disk_baca,
    ] {
        assert!(medan.hasil.nilai().is_none(), "harus batal: {:?}", medan);
        assert_eq!(medan.kewajaran(), Kewajaran::TidakTersedia);
        let alasan = medan
            .hasil
            .alasan()
            .map(|teks| (teks.id.clone(), teks.en.clone()))
            .unwrap_or_default();
        assert!(alasan.0.contains("dibatalkan"), "{alasan:?}");
        assert!(alasan.1.contains("cancelled"), "{alasan:?}");
    }
    assert_eq!(laporan.status_berkas, StatusBerkas::TidakDibuat);
    assert!(folder.kosong()?, "pembatalan tidak boleh menyisakan berkas");
    Ok(())
}

#[test]
fn ukuran_berkas_nol_menjadi_tidak_tersedia_tanpa_membuat_berkas() -> Result<(), Galat> {
    let folder = FolderUji::baru()?;
    let opsi = opsi_kecil(&folder)
        .dengan_persetujuan_berkas_sementara()
        .dengan_ukuran_berkas(0);
    let laporan = jalankan_uji_kecepatan(opsi);
    for medan in [&laporan.disk_tulis, &laporan.disk_baca] {
        assert!(medan.hasil.nilai().is_none());
    }
    assert_eq!(laporan.status_berkas, StatusBerkas::TidakDibuat);
    assert!(folder.kosong()?);
    Ok(())
}

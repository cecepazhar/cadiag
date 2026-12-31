//! Uji kewajaran kecepatan CPU, RAM, dan berkas sementara milik sendiri
//! (FR-15, K12).
//!
//! Uji ini **bukan benchmark**: tidak ada skor, peringkat, atau lulus/gagal.
//! Setiap hasil berupa nilai ukur beserta [`RentangWajar`] dan sumber
//! rentangnya; nilai di luar rentang hanya ditandai di bawah atau di atas
//! rentang wajar. Nilai yang tidak terbaca selalu "tidak tersedia" dengan
//! alasan dua bahasa.
//!
//! Batas keselamatan (02-Arsitektur bagian 5): uji berkas hanya membuat
//! berkas sementara milik CADiag di folder temp OS, meminta persetujuan
//! pengguna lebih dulu, dan menghapusnya lewat penjaga `Drop` termasuk saat
//! dibatalkan atau gagal di tengah jalan. Semua pengukuran memeriksa
//! [`Pembatalan`] sehingga pembatalan menghentikan pekerjaan pada chunk
//! berikutnya.
//!
//! Rentang bawaan adalah usulan rancangan yang lebar ("kewajaran kasar"),
//! belum dikalibrasi dengan data lapangan; sumbernya selalu ikut ditampilkan
//! di teks pengguna. Teks pengguna tersedia dalam Bahasa Indonesia dan
//! Inggris.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use cadiag_model::{Quality, Source};

use crate::stres::Pembatalan;
use crate::teks::{Bahasa, TeksDua};

mod berkas;

/// Satuan nilai kecepatan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Satuan {
    /// Juta operasi aritmetika per detik (CPU).
    JutaOperasiPerDetik,
    /// Gigabyte per detik (10^9 bita/detik, RAM).
    GbPerDetik,
    /// Megabyte per detik (10^6 bita/detik, berkas sementara).
    MbPerDetik,
}

impl Satuan {
    /// Label satuan dalam bahasa yang dipilih.
    pub fn label(self, bahasa: Bahasa) -> &'static str {
        match (self, bahasa) {
            (Satuan::JutaOperasiPerDetik, Bahasa::Indonesia) => "juta operasi/detik",
            (Satuan::JutaOperasiPerDetik, Bahasa::Inggris) => "million ops/second",
            (Satuan::GbPerDetik, Bahasa::Indonesia) => "GB/detik",
            (Satuan::GbPerDetik, Bahasa::Inggris) => "GB/second",
            (Satuan::MbPerDetik, Bahasa::Indonesia) => "MB/detik",
            (Satuan::MbPerDetik, Bahasa::Inggris) => "MB/second",
        }
    }
}

/// Medan yang diukur.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Medan {
    /// Kecepatan aritmetika CPU satu utas.
    Cpu,
    /// Pita memori baca-tulis pada penyangga milik proses ini.
    Ram,
    /// Kecepatan tulis berurutan berkas sementara.
    DiskTulis,
    /// Kecepatan baca berurutan berkas sementara.
    DiskBaca,
}

impl Medan {
    /// Label medan dalam bahasa yang dipilih.
    pub fn label(self, bahasa: Bahasa) -> &'static str {
        match (self, bahasa) {
            (Medan::Cpu, _) => "CPU",
            (Medan::Ram, _) => "RAM",
            (Medan::DiskTulis, Bahasa::Indonesia) => "Disk tulis",
            (Medan::DiskTulis, Bahasa::Inggris) => "Disk write",
            (Medan::DiskBaca, Bahasa::Indonesia) => "Disk baca",
            (Medan::DiskBaca, Bahasa::Inggris) => "Disk read",
        }
    }
}

/// Rentang kewajaran beserta sumber dokumentasinya.
///
/// Rentang ini bukan skor dan bukan ambang lulus; ia hanya pembanding lebar
/// agar nilai yang mustahil (misalnya nol atau tak terhingga) terlihat.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RentangWajar {
    /// Batas bawah rentang wajar.
    pub min: f64,
    /// Batas atas rentang wajar.
    pub max: f64,
    /// Satuan nilai.
    pub satuan: Satuan,
    /// Sumber rentang dalam Bahasa Indonesia.
    pub sumber_id: &'static str,
    /// Sumber rentang dalam Bahasa Inggris.
    pub sumber_en: &'static str,
}

impl RentangWajar {
    /// Sumber rentang dalam bahasa yang dipilih.
    pub fn sumber(&self, bahasa: Bahasa) -> &'static str {
        match bahasa {
            Bahasa::Indonesia => self.sumber_id,
            Bahasa::Inggris => self.sumber_en,
        }
    }

    /// Teks rentang, misalnya `wajar: 2-6 detik`.
    pub fn teks(&self, bahasa: Bahasa) -> String {
        match bahasa {
            Bahasa::Indonesia => format!(
                "wajar: {}-{} {}",
                format_angka(self.min),
                format_angka(self.max),
                self.satuan.label(bahasa)
            ),
            Bahasa::Inggris => format!(
                "expected: {}-{} {}",
                format_angka(self.min),
                format_angka(self.max),
                self.satuan.label(bahasa)
            ),
        }
    }

    /// Benar bila nilai berada di dalam rentang (inklusif).
    pub fn memuat(&self, nilai: f64) -> bool {
        nilai.is_finite() && nilai >= self.min && nilai <= self.max
    }
}

const SUMBER_ACUAN_CPU_ID: &str =
    "usulan rancangan CADiag untuk kewajaran kasar CPU satu utas; belum dikalibrasi data lapangan";
const SUMBER_ACUAN_CPU_EN: &str =
    "CADiag design proposal for coarse single-thread CPU sanity; not calibrated against field data";
const SUMBER_ACUAN_RAM_ID: &str = "usulan rancangan CADiag untuk kewajaran kasar pita memori baca-tulis; belum dikalibrasi data lapangan";
const SUMBER_ACUAN_RAM_EN: &str = "CADiag design proposal for coarse read-write memory bandwidth sanity; not calibrated against field data";
const SUMBER_ACUAN_DISK_ID: &str = "usulan rancangan CADiag untuk kewajaran kasar berkas berurutan (kelas HDD sampai NVMe); belum dikalibrasi data lapangan";
const SUMBER_ACUAN_DISK_EN: &str = "CADiag design proposal for coarse sequential-file sanity (HDD to NVMe class); not calibrated against field data";

/// Rentang wajar bawaan CPU: 1 sampai 100.000 juta operasi aritmetika/detik.
pub const ACUAN_CPU: RentangWajar = RentangWajar {
    min: 1.0,
    max: 100_000.0,
    satuan: Satuan::JutaOperasiPerDetik,
    sumber_id: SUMBER_ACUAN_CPU_ID,
    sumber_en: SUMBER_ACUAN_CPU_EN,
};

/// Rentang wajar bawaan RAM: 0,1 sampai 1.000 GB/detik (baca-tulis penyangga).
pub const ACUAN_RAM: RentangWajar = RentangWajar {
    min: 0.1,
    max: 1_000.0,
    satuan: Satuan::GbPerDetik,
    sumber_id: SUMBER_ACUAN_RAM_ID,
    sumber_en: SUMBER_ACUAN_RAM_EN,
};

/// Rentang wajar bawaan tulis berkas sementara: 0,1 sampai 100.000 MB/detik.
pub const ACUAN_DISK_TULIS: RentangWajar = RentangWajar {
    min: 0.1,
    max: 100_000.0,
    satuan: Satuan::MbPerDetik,
    sumber_id: SUMBER_ACUAN_DISK_ID,
    sumber_en: SUMBER_ACUAN_DISK_EN,
};

/// Rentang wajar bawaan baca berkas sementara: 0,1 sampai 100.000 MB/detik.
pub const ACUAN_DISK_BACA: RentangWajar = RentangWajar {
    min: 0.1,
    max: 100_000.0,
    satuan: Satuan::MbPerDetik,
    sumber_id: SUMBER_ACUAN_DISK_ID,
    sumber_en: SUMBER_ACUAN_DISK_EN,
};

/// Durasi bawaan pengukuran CPU.
pub const DURASI_CPU_BAKU: Duration = Duration::from_millis(250);
/// Durasi bawaan pengukuran RAM.
pub const DURASI_RAM_BAKU: Duration = Duration::from_millis(250);
/// Ukuran penyangga RAM bawaan (8 MiB).
pub const UKURAN_RAM_BAKU_BYTES: usize = 8 * 1024 * 1024;
/// Ukuran penyangga RAM maksimum (64 MiB) agar uji tidak melahap memori.
pub const UKURAN_RAM_MAKS_BYTES: usize = 64 * 1024 * 1024;
/// Ukuran berkas sementara bawaan (4 MiB).
pub const UKURAN_BERKAS_BAKU_BYTES: u64 = 4 * 1024 * 1024;
/// Ukuran berkas sementara maksimum (64 MiB).
pub const UKURAN_BERKAS_MAKS_BYTES: u64 = 64 * 1024 * 1024;
/// Ukuran potongan tulis/baca berkas sementara.
pub(crate) const UKURAN_CHUNK_BERKAS: usize = 64 * 1024;

/// Nilai hasil satu pengukuran: terukur atau tidak tersedia beralasan.
#[derive(Debug, Clone, PartialEq)]
pub enum HasilUkur {
    /// Nilai terukur beserta mutu dan sumbernya.
    Terukur {
        /// Nilai dalam satuan [`RentangWajar::satuan`].
        nilai: f64,
        /// Mutu nilai.
        mutu: Quality,
        /// Sumber nilai.
        sumber: Source,
    },
    /// Nilai tidak tersedia dengan alasan dua bahasa.
    TidakTersedia(TeksDua),
}

impl HasilUkur {
    /// Nilai terukur bila ada.
    pub fn nilai(&self) -> Option<f64> {
        match self {
            HasilUkur::Terukur { nilai, .. } => Some(*nilai),
            HasilUkur::TidakTersedia(_) => None,
        }
    }

    /// Alasan dua bahasa bila tidak tersedia.
    pub fn alasan(&self) -> Option<&TeksDua> {
        match self {
            HasilUkur::Terukur { .. } => None,
            HasilUkur::TidakTersedia(teks) => Some(teks),
        }
    }
}

/// Posisi nilai terhadap rentang wajar (bukan skor atau peringkat).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kewajaran {
    /// Nilai berada di dalam rentang wajar.
    Wajar,
    /// Nilai di bawah rentang wajar.
    DiBawahRentang,
    /// Nilai di atas rentang wajar.
    DiAtasRentang,
    /// Nilai tidak tersedia sehingga tidak bisa dibandingkan.
    TidakTersedia,
}

impl Kewajaran {
    /// Teks status kewajaran dua bahasa.
    pub fn teks(self, bahasa: Bahasa) -> &'static str {
        match (self, bahasa) {
            (Kewajaran::Wajar, Bahasa::Indonesia) => "di dalam rentang wajar",
            (Kewajaran::Wajar, Bahasa::Inggris) => "within the reasonable range",
            (Kewajaran::DiBawahRentang, Bahasa::Indonesia) => "di bawah rentang wajar",
            (Kewajaran::DiBawahRentang, Bahasa::Inggris) => "below the reasonable range",
            (Kewajaran::DiAtasRentang, Bahasa::Indonesia) => "di atas rentang wajar",
            (Kewajaran::DiAtasRentang, Bahasa::Inggris) => "above the reasonable range",
            (Kewajaran::TidakTersedia, Bahasa::Indonesia) => "tidak tersedia",
            (Kewajaran::TidakTersedia, Bahasa::Inggris) => "unavailable",
        }
    }
}

/// Satu hasil pengukuran kecepatan beserta pembandingnya.
#[derive(Debug, Clone, PartialEq)]
pub struct NilaiKecepatan {
    /// Medan yang diukur.
    pub medan: Medan,
    /// Hasil pengukuran.
    pub hasil: HasilUkur,
    /// Rentang pembanding dan sumbernya.
    pub acuan: RentangWajar,
}

impl NilaiKecepatan {
    /// Posisi nilai terhadap rentang wajar.
    pub fn kewajaran(&self) -> Kewajaran {
        match &self.hasil {
            HasilUkur::Terukur { nilai, .. } => {
                if !nilai.is_finite() {
                    Kewajaran::TidakTersedia
                } else if *nilai < self.acuan.min {
                    Kewajaran::DiBawahRentang
                } else if *nilai > self.acuan.max {
                    Kewajaran::DiAtasRentang
                } else {
                    Kewajaran::Wajar
                }
            }
            HasilUkur::TidakTersedia(_) => Kewajaran::TidakTersedia,
        }
    }

    /// Teks satu baris untuk pengguna, selalu menyebut rentang dan sumbernya.
    pub fn teks(&self, bahasa: Bahasa) -> String {
        let label = self.medan.label(bahasa);
        let rentang = self.acuan.teks(bahasa);
        let sumber = self.acuan.sumber(bahasa);
        match &self.hasil {
            HasilUkur::Terukur { nilai, .. } => {
                let satuan = self.acuan.satuan.label(bahasa);
                let status = self.kewajaran().teks(bahasa);
                match bahasa {
                    Bahasa::Indonesia => format!(
                        "{label}: {} {satuan}; {rentang}; {status}; sumber rentang: {sumber}",
                        format_angka(*nilai)
                    ),
                    Bahasa::Inggris => format!(
                        "{label}: {} {satuan}; {rentang}; {status}; range source: {sumber}",
                        format_angka(*nilai)
                    ),
                }
            }
            HasilUkur::TidakTersedia(alasan) => match bahasa {
                Bahasa::Indonesia => format!(
                    "{label}: tidak tersedia: {}; {rentang}; sumber rentang: {sumber}",
                    alasan.id
                ),
                Bahasa::Inggris => format!(
                    "{label}: unavailable: {}; {rentang}; range source: {sumber}",
                    alasan.en
                ),
            },
        }
    }
}

/// Status berkas sementara setelah uji.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusBerkas {
    /// Tidak ada berkas sementara yang dibuat.
    TidakDibuat,
    /// Berkas sementara sudah dihapus.
    Dihapus,
    /// Berkas sementara gagal dihapus.
    GagalDihapus,
}

impl StatusBerkas {
    /// Teks status berkas sementara dua bahasa.
    pub fn teks(self, bahasa: Bahasa) -> &'static str {
        match (self, bahasa) {
            (StatusBerkas::TidakDibuat, Bahasa::Indonesia) => "tidak dibuat",
            (StatusBerkas::TidakDibuat, Bahasa::Inggris) => "not created",
            (StatusBerkas::Dihapus, Bahasa::Indonesia) => "dihapus",
            (StatusBerkas::Dihapus, Bahasa::Inggris) => "removed",
            (StatusBerkas::GagalDihapus, Bahasa::Indonesia) => "GAGAL dihapus",
            (StatusBerkas::GagalDihapus, Bahasa::Inggris) => "FAILED to remove",
        }
    }
}

/// Hasil internal pengukuran berkas sementara.
pub(crate) struct HasilKecepatanBerkas {
    pub(crate) tulis: HasilUkur,
    pub(crate) baca: HasilUkur,
    pub(crate) status: StatusBerkas,
}

/// Laporan lengkap uji kewajaran kecepatan.
#[derive(Debug, Clone, PartialEq)]
pub struct LaporanKecepatan {
    /// Hasil CPU.
    pub cpu: NilaiKecepatan,
    /// Hasil RAM.
    pub ram: NilaiKecepatan,
    /// Hasil tulis berkas sementara.
    pub disk_tulis: NilaiKecepatan,
    /// Hasil baca berkas sementara.
    pub disk_baca: NilaiKecepatan,
    /// Status berkas sementara.
    pub status_berkas: StatusBerkas,
}

impl LaporanKecepatan {
    /// Ringkasan teks dua bahasa, satu baris per medan.
    pub fn teks_ringkas(&self, bahasa: Bahasa) -> String {
        let garis = [
            self.cpu.teks(bahasa),
            self.ram.teks(bahasa),
            self.disk_tulis.teks(bahasa),
            self.disk_baca.teks(bahasa),
            berkas_teks(self.status_berkas, bahasa),
        ];
        garis.join("\n")
    }
}

fn berkas_teks(status: StatusBerkas, bahasa: Bahasa) -> String {
    match bahasa {
        Bahasa::Indonesia => format!("Berkas sementara: {}", status.teks(bahasa)),
        Bahasa::Inggris => format!("Temporary file: {}", status.teks(bahasa)),
    }
}

/// Pilihan uji kecepatan.
#[derive(Debug, Clone)]
pub struct OpsiKecepatan {
    /// Durasi pengukuran CPU (bawaan 250 ms).
    pub durasi_cpu: Duration,
    /// Durasi pengukuran RAM (bawaan 250 ms).
    pub durasi_ram: Duration,
    /// Ukuran penyangga RAM dalam bita (dibatasi [`UKURAN_RAM_MAKS_BYTES`]).
    pub ukuran_ram_bytes: usize,
    /// Ukuran berkas sementara dalam bita (dibatasi [`UKURAN_BERKAS_MAKS_BYTES`]).
    pub ukuran_berkas_bytes: u64,
    /// Persetujuan pengguna untuk membuat berkas sementara; bawaan `false`.
    pub izinkan_berkas_sementara: bool,
    /// Folder berkas sementara; `None` memakai folder temp OS.
    pub folder_sementara: Option<PathBuf>,
    /// Tanda batal.
    pub pembatalan: Pembatalan,
}

impl Default for OpsiKecepatan {
    fn default() -> Self {
        Self {
            durasi_cpu: DURASI_CPU_BAKU,
            durasi_ram: DURASI_RAM_BAKU,
            ukuran_ram_bytes: UKURAN_RAM_BAKU_BYTES,
            ukuran_berkas_bytes: UKURAN_BERKAS_BAKU_BYTES,
            izinkan_berkas_sementara: false,
            folder_sementara: None,
            pembatalan: Pembatalan::baru(),
        }
    }
}

impl OpsiKecepatan {
    /// Pilihan bawaan: 250 ms CPU, 250 ms RAM 8 MiB, berkas 4 MiB tanpa izin.
    pub fn baru() -> Self {
        Self::default()
    }

    /// Mengganti durasi pengukuran CPU.
    pub fn dengan_durasi_cpu(mut self, durasi: Duration) -> Self {
        self.durasi_cpu = durasi;
        self
    }

    /// Mengganti durasi pengukuran RAM.
    pub fn dengan_durasi_ram(mut self, durasi: Duration) -> Self {
        self.durasi_ram = durasi;
        self
    }

    /// Mengganti ukuran penyangga RAM dalam bita.
    pub fn dengan_ukuran_ram(mut self, bita: usize) -> Self {
        self.ukuran_ram_bytes = bita;
        self
    }

    /// Mengganti ukuran berkas sementara dalam bita.
    pub fn dengan_ukuran_berkas(mut self, bita: u64) -> Self {
        self.ukuran_berkas_bytes = bita;
        self
    }

    /// Memberi persetujuan pengguna untuk membuat berkas sementara.
    ///
    /// Tanpa memanggil ini, pengukuran disk tidak berjalan dan tidak ada
    /// berkas yang dibuat.
    pub fn dengan_persetujuan_berkas_sementara(mut self) -> Self {
        self.izinkan_berkas_sementara = true;
        self
    }

    /// Memakai folder sementara tertentu (misalnya folder milik uji).
    pub fn dengan_folder_sementara(mut self, folder: impl Into<PathBuf>) -> Self {
        self.folder_sementara = Some(folder.into());
        self
    }

    /// Memakai tanda batal tertentu.
    pub fn dengan_pembatalan(mut self, pembatalan: Pembatalan) -> Self {
        self.pembatalan = pembatalan;
        self
    }
}

/// Menjalankan uji kewajaran kecepatan CPU, RAM, dan berkas sementara.
///
/// Tanpa `izinkan_berkas_sementara`, bagian disk tidak dijalankan dan tidak
/// ada berkas yang dibuat. Semua hasil selalu menyertakan rentang dan sumber
/// rentangnya; tidak ada skor atau peringkat.
pub fn jalankan_uji_kecepatan(opsi: OpsiKecepatan) -> LaporanKecepatan {
    let pembatalan = opsi.pembatalan.clone();

    let cpu = NilaiKecepatan {
        medan: Medan::Cpu,
        hasil: ukur_cpu_dalam(opsi.durasi_cpu, &pembatalan),
        acuan: ACUAN_CPU,
    };

    let ukuran_ram = opsi.ukuran_ram_bytes.clamp(1, UKURAN_RAM_MAKS_BYTES);
    let ram = NilaiKecepatan {
        medan: Medan::Ram,
        hasil: ukur_ram_dalam(ukuran_ram, opsi.durasi_ram, &pembatalan),
        acuan: ACUAN_RAM,
    };

    let (disk_tulis_hasil, disk_baca_hasil, status_berkas) = if !opsi.izinkan_berkas_sementara {
        let teks = TeksDua::baru(
            "uji berkas sementara butuh persetujuan pengguna; tidak ada berkas dibuat",
            "temporary file test requires user consent; no file was created",
        );
        (
            HasilUkur::TidakTersedia(teks.clone()),
            HasilUkur::TidakTersedia(teks),
            StatusBerkas::TidakDibuat,
        )
    } else if opsi.ukuran_berkas_bytes == 0 {
        let teks = TeksDua::baru(
            "ukuran berkas sementara 0 bita",
            "temporary file size is 0 bytes",
        );
        (
            HasilUkur::TidakTersedia(teks.clone()),
            HasilUkur::TidakTersedia(teks),
            StatusBerkas::TidakDibuat,
        )
    } else {
        let ukuran = opsi.ukuran_berkas_bytes.min(UKURAN_BERKAS_MAKS_BYTES);
        let folder = opsi
            .folder_sementara
            .clone()
            .unwrap_or_else(berkas::folder_baku);
        let hasil = berkas::ukur_berkas_dengan(&folder, ukuran, &pembatalan, |_| {});
        (hasil.tulis, hasil.baca, hasil.status)
    };

    LaporanKecepatan {
        cpu,
        ram,
        disk_tulis: NilaiKecepatan {
            medan: Medan::DiskTulis,
            hasil: disk_tulis_hasil,
            acuan: ACUAN_DISK_TULIS,
        },
        disk_baca: NilaiKecepatan {
            medan: Medan::DiskBaca,
            hasil: disk_baca_hasil,
            acuan: ACUAN_DISK_BACA,
        },
        status_berkas,
    }
}

/// Mengukur kecepatan aritmetika CPU satu utas selama `durasi`.
fn ukur_cpu_dalam(durasi: Duration, pembatalan: &Pembatalan) -> HasilUkur {
    if durasi.is_zero() {
        return HasilUkur::TidakTersedia(TeksDua::baru(
            "durasi ukur CPU 0 detik",
            "CPU measurement duration is 0 seconds",
        ));
    }
    if pembatalan.dibatalkan() {
        return dibatalkan();
    }
    let mulai = Instant::now();
    let mut x = 0x9E37_79B9_7F4A_7C15_u64 | 1;
    let mut operasi: u64 = 0;
    loop {
        for _ in 0..1024_u32 {
            x = x
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            x ^= x >> 33;
        }
        std::hint::black_box(x);
        operasi = operasi.saturating_add(1024);
        if pembatalan.dibatalkan() {
            return dibatalkan();
        }
        if mulai.elapsed() >= durasi {
            break;
        }
    }
    let lama = mulai.elapsed().as_secs_f64();
    if lama <= 0.0 {
        return HasilUkur::TidakTersedia(TeksDua::baru(
            "waktu ukur CPU 0 detik",
            "CPU measurement time is 0 seconds",
        ));
    }
    let juta_ops = (operasi as f64) / lama / 1_000_000.0;
    if !juta_ops.is_finite() {
        return HasilUkur::TidakTersedia(TeksDua::baru(
            "hasil ukur CPU tidak hingga",
            "CPU measurement result is not finite",
        ));
    }
    HasilUkur::Terukur {
        nilai: juta_ops,
        mutu: Quality::Measured,
        sumber: Source::dari_teks("cadiag-tests: aritmetika satu utas (single-thread arithmetic)"),
    }
}

/// Mengukur pita memori baca-tulis pada penyangga milik proses ini.
fn ukur_ram_dalam(ukuran_bytes: usize, durasi: Duration, pembatalan: &Pembatalan) -> HasilUkur {
    let jumlah = ukuran_bytes / std::mem::size_of::<u64>();
    if jumlah == 0 {
        return HasilUkur::TidakTersedia(TeksDua::baru(
            format!("ukuran penyangga RAM {ukuran_bytes} bita kurang dari 8 bita"),
            format!("RAM buffer size {ukuran_bytes} bytes is less than 8 bytes"),
        ));
    }
    if durasi.is_zero() {
        return HasilUkur::TidakTersedia(TeksDua::baru(
            "durasi ukur RAM 0 detik",
            "RAM measurement duration is 0 seconds",
        ));
    }
    if pembatalan.dibatalkan() {
        return dibatalkan();
    }
    let mut data: Vec<u64> = Vec::new();
    if let Err(galat) = data.try_reserve_exact(jumlah) {
        return HasilUkur::TidakTersedia(TeksDua::baru(
            format!("alokasi penyangga RAM {} bita gagal: {galat}", ukuran_bytes),
            format!("RAM buffer allocation of {ukuran_bytes} bytes failed: {galat}"),
        ));
    }
    data.resize(jumlah, 0);

    let bytes_per_pass = (jumlah as u64)
        .saturating_mul(std::mem::size_of::<u64>() as u64)
        .saturating_mul(2); // baca + tulis
    let mulai = Instant::now();
    let mut diproses: u64 = 0;
    let mut a: u64 = 0x2545_F491_4F6C_DD1D;
    loop {
        if pembatalan.dibatalkan() {
            return dibatalkan();
        }
        let mut acc: u64 = 0;
        for kata in &mut data {
            let lama = *kata;
            let baru = lama
                .rotate_left(7)
                .wrapping_mul(0x9E37_79B9_7F4A_7C15)
                .wrapping_add(a);
            *kata = baru;
            a = a.wrapping_add(1);
            acc ^= lama ^ baru;
        }
        std::hint::black_box(acc);
        diproses = diproses.saturating_add(bytes_per_pass);
        if mulai.elapsed() >= durasi {
            break;
        }
    }
    let lama = mulai.elapsed().as_secs_f64();
    if lama <= 0.0 {
        return HasilUkur::TidakTersedia(TeksDua::baru(
            "waktu ukur RAM 0 detik",
            "RAM measurement time is 0 seconds",
        ));
    }
    let gb_per_detik = (diproses as f64) / lama / 1_000_000_000.0;
    if !gb_per_detik.is_finite() {
        return HasilUkur::TidakTersedia(TeksDua::baru(
            "hasil ukur RAM tidak hingga",
            "RAM measurement result is not finite",
        ));
    }
    HasilUkur::Terukur {
        nilai: gb_per_detik,
        mutu: Quality::Measured,
        sumber: Source::dari_teks(
            "cadiag-tests: pita memori baca-tulis penyangga milik proses (own buffer read-write bandwidth)",
        ),
    }
}

fn dibatalkan() -> HasilUkur {
    HasilUkur::TidakTersedia(TeksDua::baru(
        "dibatalkan sebelum pengukuran selesai",
        "cancelled before measurement finished",
    ))
}

fn format_angka(nilai: f64) -> String {
    if !nilai.is_finite() {
        return "tidak tersedia".to_string();
    }
    let teks = format!("{nilai:.2}");
    let dipangkas = teks.trim_end_matches('0').trim_end_matches('.');
    if dipangkas.is_empty() || dipangkas == "-" {
        "0".to_string()
    } else {
        dipangkas.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn terukur(nilai: f64, acuan: RentangWajar, medan: Medan) -> NilaiKecepatan {
        NilaiKecepatan {
            medan,
            hasil: HasilUkur::Terukur {
                nilai,
                mutu: Quality::Measured,
                sumber: Source::dari_teks("uji"),
            },
            acuan,
        }
    }

    #[test]
    fn kewajaran_membandingkan_rentang_tanpa_skor() {
        let wajar = terukur(100.0, ACUAN_CPU, Medan::Cpu);
        assert_eq!(wajar.kewajaran(), Kewajaran::Wajar);
        let bawah = terukur(0.5, ACUAN_CPU, Medan::Cpu);
        assert_eq!(bawah.kewajaran(), Kewajaran::DiBawahRentang);
        let atas = terukur(200_000.0, ACUAN_CPU, Medan::Cpu);
        assert_eq!(atas.kewajaran(), Kewajaran::DiAtasRentang);
        let batas_bawah = terukur(ACUAN_CPU.min, ACUAN_CPU, Medan::Cpu);
        assert_eq!(batas_bawah.kewajaran(), Kewajaran::Wajar);
        let batas_atas = terukur(ACUAN_CPU.max, ACUAN_CPU, Medan::Cpu);
        assert_eq!(batas_atas.kewajaran(), Kewajaran::Wajar);
    }

    #[test]
    fn teks_menyebut_rentang_dan_sumber_dua_bahasa() {
        let hasil = terukur(123.45, ACUAN_CPU, Medan::Cpu);
        let id = hasil.teks(Bahasa::Indonesia);
        let en = hasil.teks(Bahasa::Inggris);
        assert!(id.contains("wajar: 1-100000"), "{id}");
        assert!(id.contains("sumber rentang:"), "{id}");
        assert!(id.contains("juta operasi/detik"), "{id}");
        assert!(en.contains("expected: 1-100000"), "{en}");
        assert!(en.contains("range source:"), "{en}");
        assert!(en.contains("million ops/second"), "{en}");
        for teks in [id.to_lowercase(), en.to_lowercase()] {
            assert!(!teks.contains("skor"), "{teks}");
            assert!(!teks.contains("peringkat"), "{teks}");
            assert!(!teks.contains("score"), "{teks}");
            assert!(!teks.contains("rank"), "{teks}");
        }
    }

    #[test]
    fn hasil_tidak_tersedia_menyebut_alasan_dua_bahasa() {
        let hasil = NilaiKecepatan {
            medan: Medan::Ram,
            hasil: HasilUkur::TidakTersedia(TeksDua::baru(
                "dibatalkan pengguna",
                "cancelled by user",
            )),
            acuan: ACUAN_RAM,
        };
        assert_eq!(hasil.kewajaran(), Kewajaran::TidakTersedia);
        let id = hasil.teks(Bahasa::Indonesia);
        let en = hasil.teks(Bahasa::Inggris);
        assert!(id.contains("tidak tersedia"), "{id}");
        assert!(id.contains("dibatalkan pengguna"), "{id}");
        assert!(en.contains("unavailable"), "{en}");
        assert!(en.contains("cancelled by user"), "{en}");
        assert!(id.contains("sumber rentang:"), "{id}");
        assert!(en.contains("range source:"), "{en}");
    }

    #[test]
    fn cpu_kecil_terukur_positif() {
        let pembatalan = Pembatalan::baru();
        let hasil = ukur_cpu_dalam(Duration::from_millis(5), &pembatalan);
        match hasil {
            HasilUkur::Terukur { nilai, mutu, .. } => {
                assert_eq!(mutu, Quality::Measured);
                assert!(nilai.is_finite() && nilai > 0.0, "nilai cpu {nilai}");
            }
            HasilUkur::TidakTersedia(teks) => panic!("cpu tidak tersedia: {}", teks.id),
        }
    }

    #[test]
    fn cpu_dibatalkan_sebelum_mulai_tidak_tersedia() {
        let pembatalan = Pembatalan::baru();
        pembatalan.batalkan();
        let hasil = ukur_cpu_dalam(Duration::from_millis(5), &pembatalan);
        let teks = hasil
            .alasan()
            .map(|t| (t.id.clone(), t.en.clone()))
            .unwrap_or_default();
        assert!(teks.0.contains("dibatalkan"), "{teks:?}");
        assert!(teks.1.contains("cancelled"), "{teks:?}");
        assert!(hasil.nilai().is_none());
    }

    #[test]
    fn ram_kecil_terukur_positif() {
        let pembatalan = Pembatalan::baru();
        let hasil = ukur_ram_dalam(64 * 1024, Duration::from_millis(5), &pembatalan);
        match hasil {
            HasilUkur::Terukur { nilai, mutu, .. } => {
                assert_eq!(mutu, Quality::Measured);
                assert!(nilai.is_finite() && nilai > 0.0, "nilai ram {nilai}");
            }
            HasilUkur::TidakTersedia(teks) => panic!("ram tidak tersedia: {}", teks.id),
        }
    }

    #[test]
    fn ram_ukuran_nol_dan_dibatalkan_tidak_tersedia() {
        let pembatalan = Pembatalan::baru();
        let nol = ukur_ram_dalam(0, Duration::from_millis(5), &pembatalan);
        assert!(nol.nilai().is_none());
        assert!(nol.alasan().is_some());

        pembatalan.batalkan();
        let batal = ukur_ram_dalam(64 * 1024, Duration::from_millis(5), &pembatalan);
        assert!(batal.nilai().is_none());
        let alasan = batal
            .alasan()
            .map(|t| (t.id.clone(), t.en.clone()))
            .unwrap_or_default();
        assert!(alasan.0.contains("dibatalkan"), "{alasan:?}");
        assert!(alasan.1.contains("cancelled"), "{alasan:?}");
    }

    #[test]
    fn rentang_bawaan_lebih_dari_nol_dan_punya_sumber() {
        for acuan in [ACUAN_CPU, ACUAN_RAM, ACUAN_DISK_TULIS, ACUAN_DISK_BACA] {
            assert!(acuan.min > 0.0);
            assert!(acuan.max > acuan.min);
            assert!(!acuan.sumber_id.is_empty());
            assert!(!acuan.sumber_en.is_empty());
            assert!(acuan.teks(Bahasa::Indonesia).contains("wajar:"));
            assert!(acuan.teks(Bahasa::Inggris).contains("expected:"));
        }
    }

    #[test]
    fn status_berkas_teks_dua_bahasa() {
        for status in [
            StatusBerkas::TidakDibuat,
            StatusBerkas::Dihapus,
            StatusBerkas::GagalDihapus,
        ] {
            assert!(!status.teks(Bahasa::Indonesia).is_empty());
            assert!(!status.teks(Bahasa::Inggris).is_empty());
        }
    }
}

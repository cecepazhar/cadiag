//! Penilaian kesehatan snapshot dengan aturan tetap tahap 1.
//!
//! Fungsi di sini murni: tanpa OS, jam, atau I/O. Data yang tidak cukup untuk
//! menilai baterai atau penyimpanan menghasilkan `?`, bukan `A`.

use std::fmt;

use cadiag_model::{Battery, Disk, Quality, Section, Snapshot, Source, Storage, Value};
use serde::Serialize;

use crate::aturan::{Aturan, Bacaan, semua_aturan};
use crate::teks::Teks;

/// Nilai kesehatan sebuah mesin (02-Arsitektur bagian 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-rules.ts"))]
pub enum Nilai {
    /// Tidak ada temuan pada bagian yang terbaca.
    #[serde(rename = "A")]
    A,
    /// Ada yang perlu diperhatikan.
    #[serde(rename = "B")]
    B,
    /// Ada masalah yang perlu diperbaiki.
    #[serde(rename = "C")]
    C,
    /// Risiko kehilangan data atau kerusakan.
    #[serde(rename = "D")]
    D,
    /// Data utama tidak cukup untuk menilai.
    #[serde(rename = "?")]
    TidakCukup,
}

impl Nilai {
    /// Huruf nilai: `A`, `B`, `C`, `D`, atau `?`.
    pub fn as_str(self) -> &'static str {
        match self {
            Nilai::A => "A",
            Nilai::B => "B",
            Nilai::C => "C",
            Nilai::D => "D",
            Nilai::TidakCukup => "?",
        }
    }

    /// Urutan keparahan temuan: `B` = 1, `C` = 2, `D` = 3; `A` dan `?` = 0.
    fn keparahan(self) -> u8 {
        match self {
            Nilai::A | Nilai::TidakCukup => 0,
            Nilai::B => 1,
            Nilai::C => 2,
            Nilai::D => 3,
        }
    }
}

impl fmt::Display for Nilai {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Nilai sumber yang memicu temuan: nilai, mutu, dan sumbernya.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-rules.ts"))]
pub struct NilaiSumber {
    /// Jalur data pada snapshot, misalnya `battery.wear_percent`.
    pub jalur: String,
    /// Nilai sebagai angka untuk perbandingan ambang.
    pub nilai: f64,
    /// Nilai siap baca, misalnya `40.5%`.
    pub tampil: String,
    /// Mutu nilai menurut model.
    pub mutu: Quality,
    /// Sumber nilai menurut model.
    pub sumber: Source,
}

/// Satu temuan: aturan yang terpicu, nilai sumber, dan saran.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-rules.ts"))]
pub struct Temuan {
    /// ID aturan yang terpicu.
    pub aturan: &'static str,
    /// Nilai yang diberikan aturan ini.
    pub nilai: Nilai,
    /// Judul temuan dua bahasa.
    pub judul: Teks,
    /// Saran perbaikan dua bahasa.
    pub saran: Teks,
    /// Subjek yang terkena, misalnya `disk 0: NVMe Uji`.
    pub subjek: Option<String>,
    /// Nilai sumber yang memicu aturan.
    pub nilai_sumber: NilaiSumber,
}

/// Data yang tidak bisa dinilai, beserta alasannya.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-rules.ts"))]
pub struct Kekosongan {
    /// Jalur data yang kosong.
    pub jalur: String,
    /// Alasan dari model atau dari mesin aturan.
    pub alasan: String,
    /// Benar bila data ini termasuk data utama; data utama kosong memaksa `?`.
    pub utama: bool,
}

/// Hasil penilaian kesehatan.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-rules.ts"))]
pub struct Penilaian {
    /// Versi aturan yang dipakai.
    pub versi_aturan: u32,
    /// Nilai kesehatan akhir.
    pub nilai: Nilai,
    /// Temuan yang terpicu, urut dari yang terberat.
    pub temuan: Vec<Temuan>,
    /// Data yang tidak bisa dinilai.
    pub kekosongan: Vec<Kekosongan>,
}

impl Penilaian {
    /// Benar bila ada data utama yang tidak bisa dinilai.
    pub fn data_utama_kurang(&self) -> bool {
        self.kekosongan.iter().any(|k| k.utama)
    }

    /// Temuan untuk aturan dengan ID tertentu, bila terpicu.
    pub fn temuan_aturan(&self, id: &str) -> Option<&Temuan> {
        self.temuan.iter().find(|t| t.aturan == id)
    }
}

/// Hasil uji yang tidak dibawa snapshot.
///
/// `None` berarti uji belum dijalankan, sehingga aturannya dilewati tanpa
/// dianggap data utama yang kurang. `Some(Value::Absent)` berarti uji dicoba
/// tetapi hasilnya tidak terbaca; itu dicatat sebagai kekosongan biasa.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct HasilUji {
    /// `true` bila uji RAM menemukan kesalahan.
    pub ram_salah: Option<Value<bool>>,
    /// `true` bila uji stres mencatat throttling termal.
    pub throttling_stres: Option<Value<bool>>,
}

/// Menilai kesehatan snapshot dengan aturan tahap 1, tanpa hasil uji.
pub fn nilai_snapshot(snapshot: &Snapshot) -> Penilaian {
    nilai_kesehatan(snapshot, &HasilUji::default())
}

/// Menilai kesehatan snapshot dengan aturan tahap 1.
pub fn nilai_kesehatan(snapshot: &Snapshot, hasil_uji: &HasilUji) -> Penilaian {
    let mut kumpulan = Pengumpul::default();
    periksa_baterai(snapshot.sections.battery.as_ref(), &mut kumpulan);
    periksa_storage(snapshot.sections.storage.as_ref(), &mut kumpulan);
    periksa_uji(hasil_uji, &mut kumpulan);
    kumpulan.selesaikan()
}

/// Pengumpul temuan dan kekosongan selama penilaian.
#[derive(Debug, Default)]
struct Pengumpul {
    temuan: Vec<Temuan>,
    kekosongan: Vec<Kekosongan>,
}

impl Pengumpul {
    fn tidak_dinilai(&mut self, jalur: String, alasan: String, utama: bool) {
        self.kekosongan.push(Kekosongan {
            jalur,
            alasan,
            utama,
        });
    }

    fn terapkan(&mut self, bacaan: Bacaan, subjek: Option<&str>, nilai_sumber: NilaiSumber) {
        for aturan in aturan_bacaan(bacaan) {
            if !aturan.ambang.terpicu(nilai_sumber.nilai) {
                continue;
            }
            self.temuan.push(Temuan {
                aturan: aturan.id,
                nilai: aturan.nilai,
                judul: aturan.judul,
                saran: aturan.saran,
                subjek: subjek.map(str::to_string),
                nilai_sumber: nilai_sumber.clone(),
            });
        }
    }

    fn selesaikan(mut self) -> Penilaian {
        self.temuan.sort_by(|a, b| {
            b.nilai
                .keparahan()
                .cmp(&a.nilai.keparahan())
                .then_with(|| a.aturan.cmp(b.aturan))
        });
        let nilai = tentukan_nilai(&self.temuan, &self.kekosongan);
        Penilaian {
            versi_aturan: crate::VERSI_ATURAN,
            nilai,
            temuan: self.temuan,
            kekosongan: self.kekosongan,
        }
    }
}

/// Temuan terberat menang; tanpa temuan, data utama yang kosong menjadi `?`.
fn tentukan_nilai(temuan: &[Temuan], kekosongan: &[Kekosongan]) -> Nilai {
    let terberat = temuan.iter().map(|t| t.nilai).max_by_key(|n| n.keparahan());
    match terberat {
        Some(nilai) => nilai,
        None if kekosongan.iter().any(|k| k.utama) => Nilai::TidakCukup,
        None => Nilai::A,
    }
}

fn aturan_bacaan(bacaan: Bacaan) -> impl Iterator<Item = &'static Aturan> {
    semua_aturan()
        .iter()
        .filter(move |aturan| aturan.bacaan == bacaan)
}

/// Angka yang bisa dibandingkan dengan ambang.
trait Angka: Copy {
    fn ke_f64(self) -> f64;
}

impl Angka for u8 {
    fn ke_f64(self) -> f64 {
        f64::from(self)
    }
}

impl Angka for u64 {
    #[allow(clippy::cast_precision_loss)]
    fn ke_f64(self) -> f64 {
        self as f64
    }
}

impl Angka for f64 {
    fn ke_f64(self) -> f64 {
        self
    }
}

fn tampil_angka(nilai: f64, satuan: &str) -> String {
    if nilai.fract() == 0.0 && nilai.abs() < 1e15 {
        format!("{nilai:.0}{satuan}")
    } else {
        format!("{nilai}{satuan}")
    }
}

/// Tempat dan cara membaca satu medan angka.
struct Medan<'a> {
    jalur: String,
    satuan: &'static str,
    utama: bool,
    bacaan: Bacaan,
    subjek: Option<&'a str>,
}

impl<'a> Medan<'a> {
    fn disk(
        indeks: usize,
        subjek: &'a str,
        nama: &str,
        satuan: &'static str,
        bacaan: Bacaan,
    ) -> Self {
        Medan {
            jalur: format!("storage.disks[{indeks}].{nama}"),
            satuan,
            utama: true,
            bacaan,
            subjek: Some(subjek),
        }
    }
}

fn periksa_medan<T: Angka>(nilai: &Value<T>, medan: &Medan<'_>, kumpulan: &mut Pengumpul) {
    let (angka, mutu, sumber) = match nilai {
        Value::Present {
            value,
            quality,
            source,
        } => (value.ke_f64(), *quality, source.clone()),
        Value::Absent { reason } => {
            kumpulan.tidak_dinilai(
                medan.jalur.clone(),
                reason.as_str().to_string(),
                medan.utama,
            );
            return;
        }
    };
    let nilai_sumber = NilaiSumber {
        jalur: medan.jalur.clone(),
        nilai: angka,
        tampil: tampil_angka(angka, medan.satuan),
        mutu,
        sumber,
    };
    kumpulan.terapkan(medan.bacaan, medan.subjek, nilai_sumber);
}

fn periksa_baterai(bagian: Option<&Section<Battery>>, kumpulan: &mut Pengumpul) {
    let data = match bagian {
        None => {
            kumpulan.tidak_dinilai(
                "battery".to_string(),
                "bagian baterai tidak ada di snapshot".to_string(),
                true,
            );
            return;
        }
        Some(Section::Unavailable { reason }) => {
            kumpulan.tidak_dinilai("battery".to_string(), reason.as_str().to_string(), true);
            return;
        }
        Some(Section::Ready { data }) => data,
    };
    let medan = Medan {
        jalur: "battery.wear_percent".to_string(),
        satuan: "%",
        utama: true,
        bacaan: Bacaan::KeausanBaterai,
        subjek: None,
    };
    periksa_medan(&data.wear_percent, &medan, kumpulan);
}

fn periksa_storage(bagian: Option<&Section<Storage>>, kumpulan: &mut Pengumpul) {
    let data = match bagian {
        None => {
            kumpulan.tidak_dinilai(
                "storage".to_string(),
                "bagian storage tidak ada di snapshot".to_string(),
                true,
            );
            return;
        }
        Some(Section::Unavailable { reason }) => {
            kumpulan.tidak_dinilai("storage".to_string(), reason.as_str().to_string(), true);
            return;
        }
        Some(Section::Ready { data }) => data,
    };
    match &data.disks {
        Value::Absent { reason } => kumpulan.tidak_dinilai(
            "storage.disks".to_string(),
            reason.as_str().to_string(),
            true,
        ),
        Value::Present { value, .. } => {
            if value.is_empty() {
                kumpulan.tidak_dinilai(
                    "storage.disks".to_string(),
                    "daftar disk kosong".to_string(),
                    true,
                );
                return;
            }
            for (indeks, disk) in value.iter().enumerate() {
                periksa_disk(indeks, disk, kumpulan);
            }
        }
    }
}

fn periksa_disk(indeks: usize, disk: &Disk, kumpulan: &mut Pengumpul) {
    let subjek = nama_disk(indeks, &disk.model);
    let bus = match &disk.bus {
        Value::Present { value, .. } => value.to_ascii_lowercase(),
        Value::Absent { reason } => {
            kumpulan.tidak_dinilai(
                format!("storage.disks[{indeks}].bus"),
                reason.as_str().to_string(),
                true,
            );
            return;
        }
    };
    match bus.as_str() {
        "nvme" => {
            let kritis = Medan::disk(
                indeks,
                &subjek,
                "critical_warning",
                "",
                Bacaan::PeringatanKritisNvme,
            );
            periksa_medan(&disk.critical_warning, &kritis, kumpulan);
            let terpakai = Medan::disk(
                indeks,
                &subjek,
                "percentage_used",
                "%",
                Bacaan::TerpakaiNvme,
            );
            periksa_medan(&disk.percentage_used, &terpakai, kumpulan);
        }
        "sata" => {
            let dialokasikan = Medan::disk(
                indeks,
                &subjek,
                "reallocated_sectors",
                "",
                Bacaan::SektorDialokasikanUlang,
            );
            periksa_medan(&disk.reallocated_sectors, &dialokasikan, kumpulan);
            let menunggu = Medan::disk(
                indeks,
                &subjek,
                "pending_sectors",
                "",
                Bacaan::SektorMenunggu,
            );
            periksa_medan(&disk.pending_sectors, &menunggu, kumpulan);
            let tak_terkoreksi = Medan::disk(
                indeks,
                &subjek,
                "uncorrectable_sectors",
                "",
                Bacaan::SektorTidakTerkoreksi,
            );
            periksa_medan(&disk.uncorrectable_sectors, &tak_terkoreksi, kumpulan);
        }
        lain => kumpulan.tidak_dinilai(
            format!("storage.disks[{indeks}].bus"),
            format!("bus '{lain}' belum punya aturan kesehatan"),
            true,
        ),
    }
}

fn nama_disk(indeks: usize, model: &Value<String>) -> String {
    match model.value() {
        Some(nama) => format!("disk {indeks}: {nama}"),
        None => format!("disk {indeks}"),
    }
}

fn periksa_uji(hasil: &HasilUji, kumpulan: &mut Pengumpul) {
    if let Some(nilai) = &hasil.ram_salah {
        periksa_boolean(nilai, "tests.ram_error", Bacaan::KesalahanRam, kumpulan);
    }
    if let Some(nilai) = &hasil.throttling_stres {
        periksa_boolean(
            nilai,
            "tests.thermal_throttling_stress",
            Bacaan::ThrottlingTermal,
            kumpulan,
        );
    }
}

fn periksa_boolean(nilai: &Value<bool>, jalur: &str, bacaan: Bacaan, kumpulan: &mut Pengumpul) {
    match nilai {
        Value::Present {
            value,
            quality,
            source,
        } => {
            let angka = if *value { 1.0 } else { 0.0 };
            let tampil = if *value { "ya" } else { "tidak" };
            let nilai_sumber = NilaiSumber {
                jalur: jalur.to_string(),
                nilai: angka,
                tampil: tampil.to_string(),
                mutu: *quality,
                sumber: source.clone(),
            };
            kumpulan.terapkan(bacaan, None, nilai_sumber);
        }
        Value::Absent { reason } => {
            kumpulan.tidak_dinilai(jalur.to_string(), reason.as_str().to_string(), false)
        }
    }
}

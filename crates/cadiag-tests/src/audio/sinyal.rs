//! Generator sinyal audio murni dan pengukuran level di memori.
//!
//! Tidak ada panggilan sistem, jam, atau perangkat keras di modul ini. Semua
//! fungsi dapat diuji di CI tanpa kartu suara.

use std::f64::consts::TAU;

use super::GalatAudio;
use super::teks::{
    AMPLITUDO_TIDAK_VALID, DATA_KOSONG, DURASI_TIDAK_VALID, FREKUENSI_TIDAK_VALID,
    LAJU_SAMPEL_TIDAK_VALID, SAMPEL_TIDAK_VALID, SAPUAN_TIDAK_VALID, Teks, VOLUME_TIDAK_VALID,
};

/// Amplitudo penuh sinyal digital.
pub const AMPLITUDO_PENUH: f32 = 1.0;

/// Kanal audio yang diuji.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kanal {
    /// Hanya kanal kiri.
    Kiri,
    /// Hanya kanal kanan.
    Kanan,
    /// Kedua kanal dengan sinyal yang sama.
    Keduanya,
}

/// Satu bingkai audio stereo dalam memori.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BingkaiStereo {
    /// Sampel kanal kiri.
    pub kiri: f32,
    /// Sampel kanal kanan.
    pub kanan: f32,
}

impl BingkaiStereo {
    /// Bingkai hening.
    pub const DIAM: Self = BingkaiStereo {
        kiri: 0.0,
        kanan: 0.0,
    };

    /// Membentuk bingkai stereo.
    pub const fn new(kiri: f32, kanan: f32) -> Self {
        BingkaiStereo { kiri, kanan }
    }
}

/// Mengubah persentase volume 0..=100 menjadi faktor amplitudo 0.0..=1.0.
pub fn faktor_volume(persen: u8) -> Result<f32, GalatAudio> {
    if persen > 100 {
        return Err(GalatAudio::new(VOLUME_TIDAK_VALID));
    }
    Ok(f32::from(persen) / 100.0)
}

fn validasi_laju(sample_rate: u32) -> Result<(), GalatAudio> {
    if sample_rate == 0 {
        return Err(GalatAudio::new(LAJU_SAMPEL_TIDAK_VALID));
    }
    Ok(())
}

fn validasi_frekuensi(frekuensi_hz: f32, sample_rate: u32, pesan: Teks) -> Result<(), GalatAudio> {
    let nyquist = sample_rate as f32 / 2.0;
    if !frekuensi_hz.is_finite() || frekuensi_hz <= 0.0 || frekuensi_hz >= nyquist {
        return Err(GalatAudio::new(pesan));
    }
    Ok(())
}

fn validasi_amplitudo(amplitudo: f32) -> Result<(), GalatAudio> {
    if !amplitudo.is_finite() || !(0.0..=AMPLITUDO_PENUH).contains(&amplitudo) {
        return Err(GalatAudio::new(AMPLITUDO_TIDAK_VALID));
    }
    Ok(())
}

/// Generator nada sinus murni tanpa perangkat keras.
///
/// Iterator tidak pernah berhenti; pemutar memilih jumlah bingkai dengan
/// `.take(n)` atau dengan mematikan callback.
#[derive(Debug, Clone)]
pub struct GeneratorNada {
    sample_rate: u32,
    frekuensi_hz: f32,
    amplitudo: f32,
    kanal: Kanal,
    indeks: u64,
    bingkai: fn(Kanal, f32) -> BingkaiStereo,
}

fn bingkai_for(kanal: Kanal, nilai: f32) -> BingkaiStereo {
    match kanal {
        Kanal::Kiri => BingkaiStereo::new(nilai, 0.0),
        Kanal::Kanan => BingkaiStereo::new(0.0, nilai),
        Kanal::Keduanya => BingkaiStereo::new(nilai, nilai),
    }
}

impl GeneratorNada {
    /// Membuat generator nada dengan amplitudo linear 0.0..=1.0.
    pub fn baru(
        sample_rate: u32,
        frekuensi_hz: f32,
        kanal: Kanal,
        amplitudo: f32,
    ) -> Result<Self, GalatAudio> {
        validasi_laju(sample_rate)?;
        validasi_frekuensi(frekuensi_hz, sample_rate, FREKUENSI_TIDAK_VALID)?;
        validasi_amplitudo(amplitudo)?;
        Ok(GeneratorNada {
            sample_rate,
            frekuensi_hz,
            amplitudo,
            kanal,
            indeks: 0,
            bingkai: bingkai_for,
        })
    }

    /// Membuat generator nada dengan volume persen sebagai amplitudo.
    pub fn dengan_volume(
        sample_rate: u32,
        frekuensi_hz: f32,
        kanal: Kanal,
        volume_persen: u8,
    ) -> Result<Self, GalatAudio> {
        Self::baru(
            sample_rate,
            frekuensi_hz,
            kanal,
            faktor_volume(volume_persen)?,
        )
    }

    /// Laju sampel dalam Hz.
    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    /// Frekuensi nada dalam Hz.
    pub fn frekuensi_hz(&self) -> f32 {
        self.frekuensi_hz
    }

    /// Amplitudo linear yang dipakai.
    pub fn amplitudo(&self) -> f32 {
        self.amplitudo
    }

    /// Kanal yang berbunyi.
    pub fn kanal(&self) -> Kanal {
        self.kanal
    }
}

impl Iterator for GeneratorNada {
    type Item = BingkaiStereo;

    fn next(&mut self) -> Option<Self::Item> {
        let waktu = self.indeks as f64 / f64::from(self.sample_rate);
        let fase = TAU * f64::from(self.frekuensi_hz) * waktu;
        let nilai = (fase.sin() as f32) * self.amplitudo;
        self.indeks = self.indeks.saturating_add(1);
        Some((self.bingkai)(self.kanal, nilai))
    }
}

/// Generator sapuan nada linear dari `awal_hz` ke `akhir_hz`.
///
/// Iterator berhenti tepat setelah `durasi_ms` milidetik sampel.
#[derive(Debug, Clone)]
pub struct GeneratorSapuan {
    sample_rate: u32,
    awal_hz: f32,
    akhir_hz: f32,
    amplitudo: f32,
    kanal: Kanal,
    durasi_sampel: u64,
    indeks: u64,
    bingkai: fn(Kanal, f32) -> BingkaiStereo,
}

impl GeneratorSapuan {
    /// Membuat generator sapuan dengan amplitudo linear 0.0..=1.0.
    pub fn baru(
        sample_rate: u32,
        awal_hz: f32,
        akhir_hz: f32,
        durasi_ms: u32,
        kanal: Kanal,
        amplitudo: f32,
    ) -> Result<Self, GalatAudio> {
        validasi_laju(sample_rate)?;
        validasi_frekuensi(awal_hz, sample_rate, SAPUAN_TIDAK_VALID)?;
        validasi_frekuensi(akhir_hz, sample_rate, SAPUAN_TIDAK_VALID)?;
        validasi_amplitudo(amplitudo)?;
        if durasi_ms == 0 {
            return Err(GalatAudio::new(DURASI_TIDAK_VALID));
        }
        let durasi_sampel = (f64::from(sample_rate) * f64::from(durasi_ms) / 1000.0).round() as u64;
        if durasi_sampel == 0 {
            return Err(GalatAudio::new(DURASI_TIDAK_VALID));
        }
        Ok(GeneratorSapuan {
            sample_rate,
            awal_hz,
            akhir_hz,
            amplitudo,
            kanal,
            durasi_sampel,
            indeks: 0,
            bingkai: bingkai_for,
        })
    }

    /// Membuat generator sapuan dengan volume persen sebagai amplitudo.
    pub fn dengan_volume(
        sample_rate: u32,
        awal_hz: f32,
        akhir_hz: f32,
        durasi_ms: u32,
        kanal: Kanal,
        volume_persen: u8,
    ) -> Result<Self, GalatAudio> {
        Self::baru(
            sample_rate,
            awal_hz,
            akhir_hz,
            durasi_ms,
            kanal,
            faktor_volume(volume_persen)?,
        )
    }

    /// Jumlah bingkai dalam satu sapuan.
    pub fn durasi_sampel(&self) -> u64 {
        self.durasi_sampel
    }
}

impl Iterator for GeneratorSapuan {
    type Item = BingkaiStereo;

    fn next(&mut self) -> Option<Self::Item> {
        if self.indeks >= self.durasi_sampel {
            return None;
        }
        let waktu = self.indeks as f64 / f64::from(self.sample_rate);
        let total = self.durasi_sampel as f64 / f64::from(self.sample_rate);
        let awal = f64::from(self.awal_hz);
        let selisih = f64::from(self.akhir_hz) - awal;
        let fase = TAU * (awal * waktu + selisih * waktu * waktu / (2.0 * total));
        let nilai = (fase.sin() as f32) * self.amplitudo;
        self.indeks = self.indeks.saturating_add(1);
        Some((self.bingkai)(self.kanal, nilai))
    }
}

fn tambah_sampel(nilai: f32, jumlah: &mut u64, jumlah_kuadrat: &mut f64) -> Option<()> {
    if !nilai.is_finite() {
        return None;
    }
    let nilai_f64 = f64::from(nilai);
    *jumlah_kuadrat += nilai_f64 * nilai_f64;
    *jumlah = jumlah.saturating_add(1);
    Some(())
}

/// Menghitung RMS satu kanal atau kedua kanal dari bingkai di memori.
///
/// Mengembalikan `None` bila tidak ada sampel atau ada nilai tidak hingga.
pub fn ukur_rms(bingkai: &[BingkaiStereo], kanal: Kanal) -> Option<f32> {
    let mut jumlah = 0u64;
    let mut jumlah_kuadrat = 0.0f64;
    for b in bingkai {
        match kanal {
            Kanal::Kiri => {
                tambah_sampel(b.kiri, &mut jumlah, &mut jumlah_kuadrat)?;
            }
            Kanal::Kanan => {
                tambah_sampel(b.kanan, &mut jumlah, &mut jumlah_kuadrat)?;
            }
            Kanal::Keduanya => {
                tambah_sampel(b.kiri, &mut jumlah, &mut jumlah_kuadrat)?;
                tambah_sampel(b.kanan, &mut jumlah, &mut jumlah_kuadrat)?;
            }
        }
    }
    if jumlah == 0 {
        return None;
    }
    let rata = jumlah_kuadrat / jumlah as f64;
    Some(rata.sqrt() as f32)
}

fn tambah_puncak(nilai: f32, puncak: &mut f32, jumlah: &mut u64) -> Option<()> {
    if !nilai.is_finite() {
        return None;
    }
    let abs = nilai.abs();
    if abs > *puncak {
        *puncak = abs;
    }
    *jumlah = jumlah.saturating_add(1);
    Some(())
}

/// Menghitung puncak absolut satu kanal atau kedua kanal.
pub fn ukur_puncak(bingkai: &[BingkaiStereo], kanal: Kanal) -> Option<f32> {
    let mut puncak = 0.0f32;
    let mut jumlah = 0u64;
    for b in bingkai {
        match kanal {
            Kanal::Kiri => tambah_puncak(b.kiri, &mut puncak, &mut jumlah)?,
            Kanal::Kanan => tambah_puncak(b.kanan, &mut puncak, &mut jumlah)?,
            Kanal::Keduanya => {
                tambah_puncak(b.kiri, &mut puncak, &mut jumlah)?;
                tambah_puncak(b.kanan, &mut puncak, &mut jumlah)?;
            }
        }
    }
    if jumlah == 0 { None } else { Some(puncak) }
}

/// Mengukur frekuensi satu kanal lewat persilangan nol naik dengan interpolasi.
///
/// Mengembalikan `None` bila tidak ada minimal dua persilangan, kanal
/// `Keduanya` dipakai, atau ada nilai tidak hingga.
pub fn ukur_frekuensi(bingkai: &[BingkaiStereo], kanal: Kanal, sample_rate: u32) -> Option<f32> {
    if sample_rate == 0 || bingkai.is_empty() {
        return None;
    }
    let sampel: Box<dyn Iterator<Item = f32> + '_> = match kanal {
        Kanal::Kiri => Box::new(bingkai.iter().map(|b| b.kiri)),
        Kanal::Kanan => Box::new(bingkai.iter().map(|b| b.kanan)),
        Kanal::Keduanya => return None,
    };
    let mut sebelumnya: Option<(f64, f32)> = None;
    let mut pertama: Option<f64> = None;
    let mut terakhir: Option<f64> = None;
    let mut jumlah: u32 = 0;
    for (i, nilai) in sampel.enumerate() {
        if !nilai.is_finite() {
            return None;
        }
        if let Some((posisi_lalu, nilai_lalu)) = sebelumnya
            && nilai_lalu <= 0.0
            && nilai > 0.0
        {
            let selisih = nilai - nilai_lalu;
            if selisih > 0.0 {
                let pecahan = f64::from(-nilai_lalu) / f64::from(selisih);
                let posisi = posisi_lalu + pecahan;
                if pertama.is_none() {
                    pertama = Some(posisi);
                }
                terakhir = Some(posisi);
                jumlah = jumlah.saturating_add(1);
            }
        }
        sebelumnya = Some((i as f64, nilai));
    }
    if jumlah < 2 {
        return None;
    }
    let awal = pertama?;
    let akhir = terakhir?;
    let jarak = akhir - awal;
    if jarak <= 0.0 {
        return None;
    }
    let frekuensi = f64::from(jumlah - 1) * f64::from(sample_rate) / jarak;
    Some(frekuensi as f32)
}

/// Level mikrofon yang sudah dihitung di memori.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LevelMikrofon {
    /// Nilai RMS linear.
    pub rms: f32,
    /// Puncak absolut linear.
    pub puncak: f32,
    /// Level RMS dalam dBFS; `None` untuk sinyal hening.
    pub rms_dbfs: Option<f32>,
    /// Level puncak dalam dBFS; `None` untuk sinyal hening.
    pub puncak_dbfs: Option<f32>,
}

/// Hasil pengukuran level mikrofon.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BacaanLevel {
    /// Level berhasil diukur.
    Ada(LevelMikrofon),
    /// Level tidak tersedia dengan alasan dua bahasa.
    TidakTersedia {
        /// Alasan tidak tersedia.
        alasan: Teks,
    },
}

/// Akumulator level streaming; hanya menyimpan jumlah, jumlah kuadrat, dan
/// puncak, bukan sampelnya.
#[derive(Debug, Clone)]
pub struct AkumulatorLevel {
    jumlah: u64,
    jumlah_kuadrat: f64,
    puncak: f32,
    valid: bool,
}

impl Default for AkumulatorLevel {
    fn default() -> Self {
        Self::baru()
    }
}

impl AkumulatorLevel {
    /// Akumulator kosong.
    pub const fn baru() -> Self {
        AkumulatorLevel {
            jumlah: 0,
            jumlah_kuadrat: 0.0,
            puncak: 0.0,
            valid: true,
        }
    }

    /// Menambah satu sampel ke akumulasi.
    pub fn tambah(&mut self, nilai: f32) {
        if !self.valid {
            return;
        }
        if !nilai.is_finite() {
            self.valid = false;
            return;
        }
        let abs = nilai.abs();
        if abs > self.puncak {
            self.puncak = abs;
        }
        let nilai_f64 = f64::from(nilai);
        self.jumlah_kuadrat += nilai_f64 * nilai_f64;
        self.jumlah = self.jumlah.saturating_add(1);
    }

    /// Menutup akumulasi menjadi bacaan level.
    pub fn selesai(&self) -> BacaanLevel {
        if !self.valid {
            return BacaanLevel::TidakTersedia {
                alasan: SAMPEL_TIDAK_VALID,
            };
        }
        if self.jumlah == 0 {
            return BacaanLevel::TidakTersedia {
                alasan: DATA_KOSONG,
            };
        }
        let rms = (self.jumlah_kuadrat / self.jumlah as f64).sqrt() as f32;
        let puncak = self.puncak;
        BacaanLevel::Ada(LevelMikrofon {
            rms,
            puncak,
            rms_dbfs: ke_dbfs(rms),
            puncak_dbfs: ke_dbfs(puncak),
        })
    }
}

fn ke_dbfs(linear: f32) -> Option<f32> {
    if !linear.is_finite() || linear <= 0.0 {
        None
    } else {
        Some(20.0 * linear.log10())
    }
}

/// Menghitung level mikrofon dari sampel di memori tanpa menyimpan apa pun.
pub fn hitung_level_mikrofon(sampel: &[f32]) -> BacaanLevel {
    let mut akumulator = AkumulatorLevel::baru();
    for &nilai in sampel {
        akumulator.tambah(nilai);
    }
    akumulator.selesai()
}

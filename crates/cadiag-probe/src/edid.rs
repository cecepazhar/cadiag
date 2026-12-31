//! Parser EDID: blok dasar 128 bita dan blok ekstensi CEA-861.
//!
//! EDID tersusun dari blok 128 bita. Blok dasar memuat pabrikan, versi, ukuran
//! tampak, koordinat kromatisitas, dan empat deskriptor 18 bita (timing
//! terperinci atau deskriptor tampilan, termasuk nama `0xFC`). Bita 126
//! menyatakan jumlah blok ekstensi; bita pertama tiap blok ekstensi adalah
//! tag-nya (`0x02` = CEA-861, `0x70` = DisplayID, lainnya dihitung saja).
//! Blok CEA-861 memuat blok data (video, audio, vendor, tag lanjutan termasuk
//! Colorimetry Data Block) lalu timing terperinci tambahan.
//!
//! Parser ini tidak menyimpan nomor seri (32 bit maupun string `0xFF`):
//! keduanya pengenal, bukan data yang dibutuhkan bagian GPU.
//!
//! Semua bacaan memakai `get` dengan batas eksplisit: masukan rusak, terpotong,
//! atau acak menghasilkan galat atau catatan, tidak pernah panic.

use std::fmt;

/// Panjang satu blok EDID dalam bita.
pub const BLOK: usize = 128;
/// Delapan bita kepala blok dasar EDID.
pub const KEPALA: [u8; 8] = [0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x00];
/// Toleransi pencocokan koordinat kromatisitas, skala 1/1024.
pub const TOLERANSI: u16 = 20;

/// Galat yang membuat blok dasar EDID tidak bisa dipakai.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GalatEdid {
    /// Berkas lebih pendek dari satu blok (128 bita).
    TerlaluPendek(usize),
    /// Delapan bita kepala bukan tanda EDID.
    KepalaTidakDikenal,
    /// Jumlah bita blok (indeks 0 = blok dasar) tidak habis dibagi 256.
    ChecksumTidakSah(usize),
}

impl fmt::Display for GalatEdid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GalatEdid::TerlaluPendek(n) => write!(f, "EDID hanya {n} bita, kurang dari {BLOK}"),
            GalatEdid::KepalaTidakDikenal => f.write_str("kepala EDID tidak dikenali"),
            GalatEdid::ChecksumTidakSah(i) => {
                write!(f, "checksum blok EDID ke-{i} tidak sah")
            }
        }
    }
}

impl std::error::Error for GalatEdid {}

/// Koordinat kromatisitas EDID dalam skala 1/1024 (0..=1023).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Kromatisitas {
    /// Merah x.
    pub rx: u16,
    /// Merah y.
    pub ry: u16,
    /// Hijau x.
    pub gx: u16,
    /// Hijau y.
    pub gy: u16,
    /// Biru x.
    pub bx: u16,
    /// Biru y.
    pub by: u16,
    /// Titik putih x.
    pub wx: u16,
    /// Titik putih y.
    pub wy: u16,
}

impl Kromatisitas {
    fn kosong(&self) -> bool {
        *self == Kromatisitas::default()
    }

    /// Koordinat RX sebagai pecahan 0..1.
    pub fn rx_f(self) -> f64 {
        f64::from(self.rx) / 1024.0
    }
    /// Koordinat RY sebagai pecahan 0..1.
    pub fn ry_f(self) -> f64 {
        f64::from(self.ry) / 1024.0
    }
    /// Koordinat GX sebagai pecahan 0..1.
    pub fn gx_f(self) -> f64 {
        f64::from(self.gx) / 1024.0
    }
    /// Koordinat GY sebagai pecahan 0..1.
    pub fn gy_f(self) -> f64 {
        f64::from(self.gy) / 1024.0
    }
    /// Koordinat BX sebagai pecahan 0..1.
    pub fn bx_f(self) -> f64 {
        f64::from(self.bx) / 1024.0
    }
    /// Koordinat BY sebagai pecahan 0..1.
    pub fn by_f(self) -> f64 {
        f64::from(self.by) / 1024.0
    }
    /// Koordinat WX sebagai pecahan 0..1.
    pub fn wx_f(self) -> f64 {
        f64::from(self.wx) / 1024.0
    }
    /// Koordinat WY sebagai pecahan 0..1.
    pub fn wy_f(self) -> f64 {
        f64::from(self.wy) / 1024.0
    }

    /// Benar bila semua koordinat berada dalam [`TOLERANSI`] dari `acuan`.
    fn mendekati(&self, acuan: &Kromatisitas) -> bool {
        let dekat = |a: u16, b: u16| a.abs_diff(b) <= TOLERANSI;
        dekat(self.rx, acuan.rx)
            && dekat(self.ry, acuan.ry)
            && dekat(self.gx, acuan.gx)
            && dekat(self.gy, acuan.gy)
            && dekat(self.bx, acuan.bx)
            && dekat(self.by, acuan.by)
            && dekat(self.wx, acuan.wx)
            && dekat(self.wy, acuan.wy)
    }
}

/// Klaim gamut yang dinyatakan eksplisit di Colorimetry Data Block CTA-861.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct KlaimWarna {
    /// xvYCC 601.
    pub xvycc601: bool,
    /// xvYCC 709.
    pub xvycc709: bool,
    /// sYCC 601.
    pub sycc601: bool,
    /// opYCC 601.
    pub opycc601: bool,
    /// opRGB (Adobe RGB).
    pub oprgb: bool,
    /// BT.2020 cYCC.
    pub bt2020cycc: bool,
    /// BT.2020 YCbCr.
    pub bt2020ycc: bool,
    /// BT.2020 RGB.
    pub bt2020rgb: bool,
}

/// Satu timing terperinci (Detailed Timing Descriptor).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timing {
    /// Lebar aktif dalam piksel.
    pub lebar: u32,
    /// Tinggi aktif dalam piksel.
    pub tinggi: u32,
    /// Jam piksel dalam kHz.
    pub jam_piksel_khz: u32,
    /// Benar bila interlaced (bita 17 bit 7).
    pub interlaced: bool,
}

/// Satu blok ekstensi yang terbaca.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ekstensi {
    /// Bita tag blok ekstensi (`0x02` = CEA-861, `0x70` = DisplayID).
    pub tag: u8,
    /// Bita revisi/versi blok (bita 1).
    pub revisi: u8,
    /// Jumlah blok data CTA-861 yang terbaca (0 untuk tag lain).
    pub jumlah_blok_data: usize,
    /// Timing terperinci tambahan di blok ekstensi.
    pub timing: Vec<Timing>,
    /// Klaim gamut eksplisit dari Colorimetry Data Block CTA-861.
    pub warna: KlaimWarna,
}

/// Isi EDID yang terbaca.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edid {
    /// Kode pabrikan tiga huruf (PNP ID), misalnya `LEN`.
    pub pabrikan: Option<String>,
    /// Kode produk 16 bit.
    pub kode_produk: u16,
    /// Versi EDID (mayor, minor).
    pub versi: (u8, u8),
    /// Lebar bidang tampak dalam sentimeter; 0 berarti tidak dilaporkan.
    pub lebar_cm: u8,
    /// Tinggi bidang tampak dalam sentimeter; 0 berarti tidak dilaporkan.
    pub tinggi_cm: u8,
    /// Nama tampilan dari deskriptor `0xFC`.
    pub nama: Option<String>,
    /// Timing terperinci di blok dasar, urut seperti di EDID.
    pub timing_dasar: Vec<Timing>,
    /// Koordinat kromatisitas primer dan titik putih.
    pub kromatisitas: Option<Kromatisitas>,
    /// Blok ekstensi yang benar-benar ada dan checksum-nya sah.
    pub ekstensi: Vec<Ekstensi>,
    /// Jumlah blok ekstensi yang dinyatakan bita 126.
    pub ekstensi_dinyatakan: u8,
    /// Catatan masalah struktur; tidak menggagalkan blok dasar.
    pub catatan: Vec<String>,
}

/// Checksum EDID: jumlah semua bita satu blok modulo 256 harus nol.
fn checksum_sah(blok: &[u8]) -> bool {
    blok.len() == BLOK && blok.iter().fold(0u8, |a, b| a.wrapping_add(*b)) == 0
}

/// Tiga huruf PNP ID dari dua bita pabrikan.
fn pabrikan_dari(bita: &[u8]) -> Option<String> {
    let a = *bita.first()?;
    let b = *bita.get(1)?;
    let nilai = (u16::from(a) << 8) | u16::from(b);
    // Bit 15 harus nol; tiga medan 5 bit masing-masing 1..=26.
    if nilai & 0x8000 != 0 {
        return None;
    }
    let mut teks = String::with_capacity(3);
    for geser in [10u16, 5, 0] {
        let kode = (nilai >> geser) & 0x1F;
        if !(1..=26).contains(&kode) {
            return None;
        }
        let huruf = u8::try_from(kode + 64).ok()?;
        teks.push(char::from(huruf));
    }
    Some(teks)
}

/// Koordinat kromatisitas dari bita 25..35 blok dasar.
fn kromatisitas_dari(bita: &[u8]) -> Option<Kromatisitas> {
    // `bita` adalah potongan 10 bita: [0] dan [1] memuat bit rendah tiap
    // koordinat, [2..10] memuat delapan bit atasnya.
    let nilai = |indeks: usize| bita.get(indeks).copied();
    let rendah = |indeks: usize| u16::from(nilai(indeks).unwrap_or(0));
    let tinggi =
        |bita_ke: usize, geser: u32| u16::from((nilai(bita_ke).unwrap_or(0) >> geser) & 0x03);
    let k = Kromatisitas {
        rx: (rendah(2) << 2) | tinggi(0, 6),
        ry: (rendah(3) << 2) | tinggi(0, 4),
        gx: (rendah(4) << 2) | tinggi(0, 2),
        gy: (rendah(5) << 2) | tinggi(0, 0),
        bx: (rendah(6) << 2) | tinggi(1, 6),
        by: (rendah(7) << 2) | tinggi(1, 4),
        wx: (rendah(8) << 2) | tinggi(1, 2),
        wy: (rendah(9) << 2) | tinggi(1, 0),
    };
    (!k.kosong()).then_some(k)
}

/// Timing terperinci dari satu deskriptor 18 bita; `None` bila bukan timing.
fn timing_dari(desc: &[u8]) -> Option<Timing> {
    let jam = u16::from_le_bytes([*desc.first()?, *desc.get(1)?]);
    if jam == 0 {
        return None;
    }
    let lebar = u32::from(*desc.get(2)?) | (u32::from(*desc.get(4)? & 0xF0) << 4);
    let tinggi = u32::from(*desc.get(5)?) | (u32::from(*desc.get(7)? & 0xF0) << 4);
    if lebar == 0 || tinggi == 0 {
        return None;
    }
    let interlaced = desc.get(17).is_some_and(|b| b & 0x80 != 0);
    Some(Timing {
        lebar,
        tinggi,
        jam_piksel_khz: u32::from(jam) * 10,
        interlaced,
    })
}

/// Teks deskriptor tampilan `0xFC`: 13 bita diisi, dipotong di `0x0A`/`0x00`.
fn teks_deskriptor(desc: &[u8]) -> Option<String> {
    let isi = desc.get(5..18)?;
    let akhir = isi
        .iter()
        .position(|b| *b == 0x0A || *b == 0x00)
        .unwrap_or(isi.len());
    let teks = String::from_utf8_lossy(isi.get(..akhir)?)
        .trim()
        .to_string();
    (!teks.is_empty()).then_some(teks)
}

/// Nama gamut baku yang cocok dengan koordinat kromatisitas, bila ada.
fn nama_gamut(k: &Kromatisitas) -> Option<&'static str> {
    const BAKU: [(&str, Kromatisitas); 4] = [
        (
            "sRGB",
            Kromatisitas {
                rx: 655,
                ry: 338,
                gx: 307,
                gy: 614,
                bx: 154,
                by: 61,
                wx: 320,
                wy: 337,
            },
        ),
        (
            "Adobe RGB (1998)",
            Kromatisitas {
                rx: 655,
                ry: 338,
                gx: 215,
                gy: 727,
                bx: 154,
                by: 61,
                wx: 320,
                wy: 337,
            },
        ),
        (
            "DCI-P3 (D65)",
            Kromatisitas {
                rx: 696,
                ry: 328,
                gx: 271,
                gy: 707,
                bx: 154,
                by: 61,
                wx: 320,
                wy: 337,
            },
        ),
        (
            "BT.2020",
            Kromatisitas {
                rx: 725,
                ry: 299,
                gx: 174,
                gy: 816,
                bx: 134,
                by: 47,
                wx: 320,
                wy: 337,
            },
        ),
    ];
    BAKU.iter()
        .find(|(_, acuan)| k.mendekati(acuan))
        .map(|(nama, _)| *nama)
}

/// Klaim gamut dari EDID: klaim eksplisit Colorimetry CTA-861 bila ada,
/// selain itu dari koordinat kromatisitas primer (dicocokkan ke gamut baku).
///
/// Selalu klaim pabrik, bukan hasil ukur.
pub fn klaim_gamut(edid: &Edid) -> Option<String> {
    let mut eksplisit: Vec<&'static str> = Vec::new();
    let mut cek = |ada: bool, nama: &'static str| {
        if ada && !eksplisit.contains(&nama) {
            eksplisit.push(nama);
        }
    };
    for e in &edid.ekstensi {
        cek(e.warna.oprgb, "opRGB (Adobe RGB)");
        cek(e.warna.bt2020rgb, "BT.2020 RGB");
        cek(e.warna.sycc601, "sYCC601");
        cek(e.warna.opycc601, "opYCC601");
        cek(e.warna.xvycc601, "xvYCC601");
        cek(e.warna.xvycc709, "xvYCC709");
        cek(e.warna.bt2020ycc, "BT.2020 YCbCr");
        cek(e.warna.bt2020cycc, "BT.2020 cYCC");
    }
    if !eksplisit.is_empty() {
        return Some(eksplisit.join(", "));
    }
    let k = edid.kromatisitas?;
    if let Some(nama) = nama_gamut(&k) {
        return Some(nama.to_string());
    }
    Some(format!(
        "primer kustom R {:.3},{:.3}; G {:.3},{:.3}; B {:.3},{:.3}; W {:.3},{:.3}",
        k.rx_f(),
        k.ry_f(),
        k.gx_f(),
        k.gy_f(),
        k.bx_f(),
        k.by_f(),
        k.wx_f(),
        k.wy_f()
    ))
}

/// Mengurai EDID: blok dasar wajib sah; blok ekstensi rusak dilewati dengan
/// catatan.
pub fn urai(data: &[u8]) -> Result<Edid, GalatEdid> {
    let dasar = data
        .get(..BLOK)
        .ok_or(GalatEdid::TerlaluPendek(data.len()))?;
    if dasar.get(..8) != Some(KEPALA.as_slice()) {
        return Err(GalatEdid::KepalaTidakDikenal);
    }
    if !checksum_sah(dasar) {
        return Err(GalatEdid::ChecksumTidakSah(0));
    }

    let kode_produk = dasar
        .get(10..12)
        .and_then(|b| <[u8; 2]>::try_from(b).ok())
        .map(u16::from_le_bytes)
        .unwrap_or(0);

    let mut nama = None;
    let mut timing_dasar = Vec::new();
    for i in 0..4 {
        let awal = 54 + i * 18;
        let Some(desc) = dasar.get(awal..awal + 18) else {
            break;
        };
        if desc.get(..2) == Some(&[0, 0]) {
            // Deskriptor tampilan: bita 3 adalah tag, bita 5..18 isinya.
            if desc.get(3).copied() == Some(0xFC) && nama.is_none() {
                nama = teks_deskriptor(desc);
            }
            continue;
        }
        if let Some(t) = timing_dari(desc) {
            timing_dasar.push(t);
        }
    }

    let dinyatakan = dasar.get(126).copied().unwrap_or(0);
    let panjang_tersedia = data.len();
    let blok_tersedia = (panjang_tersedia - BLOK) / BLOK;
    let mut catatan = Vec::new();
    if !panjang_tersedia.is_multiple_of(BLOK) {
        catatan.push(format!(
            "panjang EDID {panjang_tersedia} bita bukan kelipatan {BLOK}; sisa bita diabaikan"
        ));
    }
    let akan_dibaca = usize::from(dinyatakan).min(blok_tersedia);
    if usize::from(dinyatakan) > blok_tersedia {
        catatan.push(format!(
            "EDID menyatakan {dinyatakan} blok ekstensi tetapi hanya {blok_tersedia} yang ada"
        ));
    } else if blok_tersedia > usize::from(dinyatakan) {
        catatan.push(format!(
            "ada {blok_tersedia} blok ekstensi di data, lebih dari {dinyatakan} yang dinyatakan"
        ));
    }

    let mut ekstensi = Vec::new();
    for i in 0..akan_dibaca {
        let awal = BLOK + i * BLOK;
        let Some(blok) = data.get(awal..awal + BLOK) else {
            break;
        };
        if !checksum_sah(blok) {
            catatan.push(format!(
                "checksum blok ekstensi ke-{} tidak sah; blok dilewati",
                i + 1
            ));
            continue;
        }
        match urai_ekstensi(blok, &mut catatan) {
            Some(e) => ekstensi.push(e),
            None => catatan.push(format!("blok ekstensi ke-{} kosong", i + 1)),
        }
    }

    Ok(Edid {
        pabrikan: dasar.get(8..10).and_then(pabrikan_dari),
        kode_produk,
        versi: (
            dasar.get(18).copied().unwrap_or(0),
            dasar.get(19).copied().unwrap_or(0),
        ),
        lebar_cm: dasar.get(21).copied().unwrap_or(0),
        tinggi_cm: dasar.get(22).copied().unwrap_or(0),
        nama,
        timing_dasar,
        kromatisitas: dasar.get(25..35).and_then(kromatisitas_dari),
        ekstensi,
        ekstensi_dinyatakan: dinyatakan,
        catatan,
    })
}

/// Mengurai satu blok ekstensi 128 bita yang checksum-nya sudah sah.
fn urai_ekstensi(blok: &[u8], catatan: &mut Vec<String>) -> Option<Ekstensi> {
    let tag = *blok.first()?;
    let revisi = *blok.get(1)?;
    let mut hasil = Ekstensi {
        tag,
        revisi,
        jumlah_blok_data: 0,
        timing: Vec::new(),
        warna: KlaimWarna::default(),
    };
    if tag != 0x02 {
        // DisplayID (0x70), VTB-EXT (0x10), dan tag lain dihitung saja.
        return Some(hasil);
    }

    // Blok CEA-861: bita 2 = awal area DTD (d). d = 0 berarti tanpa DTD.
    let d = usize::from(*blok.get(2)?);
    let (batas_data, awal_dtd) = if (4..=127).contains(&d) {
        (d, d)
    } else if d == 0 {
        (BLOK - 1, BLOK - 1)
    } else {
        catatan.push(format!(
            "blok CEA-861 menyatakan awal DTD {d} di luar 4..127; blok data dilewati"
        ));
        (4, BLOK - 1)
    };

    let mut pos = 4usize;
    while pos < batas_data {
        let Some(&kepala) = blok.get(pos) else {
            break;
        };
        let tag_data = kepala >> 5;
        let panjang = usize::from(kepala & 0x1F);
        if tag_data == 0 && panjang == 0 {
            break;
        }
        let mulai = pos + 1;
        let akhir = mulai + panjang;
        if akhir > batas_data {
            catatan.push(format!(
                "blok data CTA-861 di posisi {pos} melewati batas area data; sisa blok dilewati"
            ));
            break;
        }
        let Some(isi) = blok.get(mulai..akhir) else {
            catatan.push(format!(
                "blok data CTA-861 di posisi {pos} melewati ujung blok; sisa blok dilewati"
            ));
            break;
        };
        hasil.jumlah_blok_data += 1;
        if tag_data == 7 && isi.first().copied() == Some(0x05) {
            isi_kolom_warna(isi.get(1).copied().unwrap_or(0), &mut hasil.warna);
        }
        pos = mulai + panjang;
    }

    let mut pos = awal_dtd;
    while pos + 18 <= BLOK {
        let Some(desc) = blok.get(pos..pos + 18) else {
            break;
        };
        let Some(t) = timing_dari(desc) else {
            break;
        };
        hasil.timing.push(t);
        pos += 18;
    }
    Some(hasil)
}

/// Mengisi [`KlaimWarna`] dari bita Colorimetry Data Block CTA-861.
fn isi_kolom_warna(bita: u8, warna: &mut KlaimWarna) {
    warna.xvycc601 = bita & 0x01 != 0;
    warna.xvycc709 = bita & 0x02 != 0;
    warna.sycc601 = bita & 0x04 != 0;
    warna.opycc601 = bita & 0x08 != 0;
    warna.oprgb = bita & 0x10 != 0;
    warna.bt2020cycc = bita & 0x20 != 0;
    warna.bt2020ycc = bita & 0x40 != 0;
    warna.bt2020rgb = bita & 0x80 != 0;
}

impl Edid {
    /// Timing pilihan: DTD pertama blok dasar, lalu DTD blok ekstensi.
    pub fn resolusi(&self) -> Option<(Timing, &'static str)> {
        if let Some(t) = self.timing_dasar.first() {
            return Some((*t, "EDID DTD blok dasar"));
        }
        for e in &self.ekstensi {
            if let Some(t) = e.timing.first() {
                return Some((*t, "EDID DTD blok ekstensi"));
            }
        }
        None
    }

    /// Diagonal bidang tampak dalam milimeter dari ukuran cm, dibulatkan.
    pub fn diagonal_mm(&self) -> Option<u32> {
        if self.lebar_cm == 0 || self.tinggi_cm == 0 {
            return None;
        }
        let lebar = f64::from(self.lebar_cm);
        let tinggi = f64::from(self.tinggi_cm);
        Some((lebar.hypot(tinggi) * 10.0).round() as u32)
    }

    /// Klaim gamut dari EDID, bila ada.
    pub fn klaim_gamut(&self) -> Option<String> {
        klaim_gamut(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Menyusun kromatisitas mentah sRGB (rx=655 ry=338 gx=307 gy=614 bx=154
    /// by=61 wx=320 wy=337, skala 1/1024) untuk blok tiruan.
    fn kroma_srgb() -> [u8; 10] {
        [0xEE, 0x91, 0xA3, 0x54, 0x4C, 0x99, 0x26, 0x0F, 0x50, 0x54]
    }

    #[test]
    fn kromatisitas_srgb_terbaca_dan_dikenali() {
        let b = kroma_srgb();
        let k = kromatisitas_dari(&b).unwrap_or_default();
        assert!((k.rx_f() - 0.640).abs() < 0.001);
        assert!((k.ry_f() - 0.330).abs() < 0.001);
        assert!((k.gx_f() - 0.300).abs() < 0.001);
        assert!((k.gy_f() - 0.600).abs() < 0.001);
        assert_eq!(nama_gamut(&k), Some("sRGB"));
        assert!(kromatisitas_dari(&[0u8; 10]).is_none());
    }

    /// Melengkapi bita checksum satu blok 128 bita agar jumlahnya nol.
    fn perbaiki_checksum(blok: &mut [u8]) {
        let mut jumlah: u8 = 0;
        for b in blok.get(..BLOK - 1).unwrap_or(&[]).iter() {
            jumlah = jumlah.wrapping_add(*b);
        }
        if let Some(last) = blok.get_mut(BLOK - 1) {
            *last = jumlah.wrapping_neg();
        }
    }

    #[test]
    fn dtd_terakhir_di_ujung_blok_cea_terbaca() {
        let mut data = vec![0u8; 2 * BLOK];
        if let Some(dasar) = data.get_mut(..BLOK) {
            if let Some(kepala) = dasar.get_mut(..8) {
                kepala.copy_from_slice(&KEPALA);
            }
            if let Some(byte) = dasar.get_mut(126) {
                *byte = 1; // satu blok ekstensi
            }
            perbaiki_checksum(dasar);
        }
        let mut dtd = [0u8; 18];
        let jam: u16 = 14_850; // 148.5 MHz dalam satuan 10 kHz
        if let Some(b) = dtd.get_mut(..2) {
            b.copy_from_slice(&jam.to_le_bytes());
        }
        if let Some(byte) = dtd.get_mut(2) {
            *byte = 0x80; // lebar aktif 1920 = 0x780
        }
        if let Some(byte) = dtd.get_mut(4) {
            *byte = 0x70; // nibble atas lebar 0x7
        }
        if let Some(byte) = dtd.get_mut(5) {
            *byte = 0x38; // tinggi aktif 1080 = 0x438
        }
        if let Some(byte) = dtd.get_mut(7) {
            *byte = 0x40; // nibble atas tinggi 0x4
        }
        if let Some(blok) = data.get_mut(BLOK..2 * BLOK) {
            if let Some(byte) = blok.get_mut(0) {
                *byte = 0x02; // CEA-861
            }
            if let Some(byte) = blok.get_mut(1) {
                *byte = 0x03;
            }
            if let Some(byte) = blok.get_mut(2) {
                *byte = 110; // awal area DTD: tepat 18 bita terakhir
            }
            if let Some(tujuan) = blok.get_mut(110..128) {
                tujuan.copy_from_slice(&dtd);
            }
            perbaiki_checksum(blok);
        }
        let edid = urai(&data).unwrap_or_else(|e| panic!("EDID harus terurai: {e}"));
        let e = edid
            .ekstensi
            .first()
            .unwrap_or_else(|| panic!("ekstensi harus ada"));
        let t = e
            .timing
            .first()
            .unwrap_or_else(|| panic!("DTD di ujung blok CEA tidak boleh hilang"));
        assert_eq!((t.lebar, t.tinggi, t.jam_piksel_khz), (1920, 1080, 148_500));
    }

    #[test]
    fn pabrikan_pnp_terbaca_atau_tidak() {
        // "LEN" = 12, 5, 14 → 0x30AE; "DEL" = 4, 5, 12 → 0x10AC.
        assert_eq!(pabrikan_dari(&[0x30, 0xAE]).as_deref(), Some("LEN"));
        assert_eq!(pabrikan_dari(&[0x10, 0xAC]).as_deref(), Some("DEL"));
        assert_eq!(pabrikan_dari(&[0x00, 0x00]), None);
        assert_eq!(pabrikan_dari(&[0x80, 0x00]), None);
        assert_eq!(pabrikan_dari(&[0x4C]), None);
    }
}

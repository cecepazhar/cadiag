//! Pembaca basis data paket RPM berformat SQLite (`rpmdb.sqlite`) tanpa
//! dependensi pihak ketiga.
//!
//! Fedora 33 ke atas menyimpan basis data RPM di `rpmdb.sqlite` (SQLite) dan
//! beberapa versi memakai `rpmdb.sqlite` di `/var/lib/rpm`. Modul ini hanya
//! membaca berkas itu: tabel `Packages` berisi satu blob per paket, yaitu
//! kepala RPM yang memuat `NAME`, `VERSION`, `RELEASE`, dan `VENDOR`.
//!
//! Yang dibaca hanya halaman tabel b-tree SQLite dan kepala RPM; tidak ada
//! penulisan, tidak ada program luar, dan tidak ada dependensi baru. Format
//! SQLite mengikuti dokumentasi resmi "Database File Format" (halaman 1
//! menyimpan 100 bita kepala berkas, sel tabel daun 0x0D, sel tabel dalam
//! 0x05, halaman luapan 4 bita penunjuk + isi).

use cadiag_model::Reason;

use crate::nilai::alasan;
use crate::software::MentahEntri;

/// Tanda kepala berkas SQLite.
const TANDA_SQLITE: &[u8; 16] = b"SQLite format 3\0";
/// Halaman tabel b-tree daun.
const HALAMAN_DAUN_TABEL: u8 = 0x0D;
/// Halaman tabel b-tree dalam.
const HALAMAN_DALAM_TABEL: u8 = 0x05;
/// Ukuran kepala berkas SQLite dan awal halaman 1.
const KEPALA_BERKAS: usize = 100;
/// Tanda kepala RPM (`\x8e\xad\xe8\x01`).
const TANDA_RPM: [u8; 4] = [0x8E, 0xAD, 0xE8, 0x01];
/// Tag kepala RPM: nama paket.
const TAG_NAMA: u32 = 1000;
/// Tag kepala RPM: versi paket.
const TAG_VERSI: u32 = 1001;
/// Tag kepala RPM: rilis paket.
const TAG_RILIS: u32 = 1002;
/// Tag kepala RPM: vendor paket.
const TAG_VENDOR: u32 = 1011;

/// Satu kolom rekaman SQLite.
#[derive(Debug, Clone, PartialEq)]
enum Kolom {
    /// `NULL`.
    Null,
    /// Bilangan bulat bertanda.
    Bilangan(i64),
    /// Teks UTF-8 (kerugian diganti pengganti).
    Teks(String),
    /// Blob atau bilangan pecahan apa adanya.
    Bit(Vec<u8>),
}

fn u16_be(bit: &[u8], posisi: usize) -> Option<u16> {
    let potong = bit.get(posisi..posisi.checked_add(2)?)?;
    Some(u16::from_be_bytes(<[u8; 2]>::try_from(potong).ok()?))
}

fn u32_be(bit: &[u8], posisi: usize) -> Option<u32> {
    let potong = bit.get(posisi..posisi.checked_add(4)?)?;
    Some(u32::from_be_bytes(<[u8; 4]>::try_from(potong).ok()?))
}

/// Bilangan variabel SQLite: 1–8 bita 7 bit, bita kesembilan 8 bit penuh.
fn varint(bit: &[u8], mulai: usize) -> Option<(u64, usize)> {
    let mut nilai: u64 = 0;
    for i in 0..8usize {
        let bita = *bit.get(mulai.checked_add(i)?)?;
        nilai = (nilai << 7) | u64::from(bita & 0x7F);
        if bita & 0x80 == 0 {
            return Some((nilai, i + 1));
        }
    }
    let bita = *bit.get(mulai.checked_add(8)?)?;
    Some(((nilai << 8) | u64::from(bita), 9))
}

/// Bilangan bulat big-endian bertanda dari 1 sampai 8 bita.
fn bilangan_be(bit: &[u8]) -> i64 {
    let negatif = bit.first().is_some_and(|b| b & 0x80 != 0);
    let mut nilai: i64 = if negatif { -1 } else { 0 };
    for b in bit {
        nilai = (nilai << 8) | i64::from(*b);
    }
    nilai
}

/// Berkas SQLite yang dilihat sebagai halaman-halaman.
struct Berkas<'a> {
    isi: &'a [u8],
    ukuran: usize,
    guna: usize,
}

impl<'a> Berkas<'a> {
    fn baru(isi: &'a [u8]) -> Result<Self, Reason> {
        if isi.len() < KEPALA_BERKAS {
            return Err(alasan("berkas SQLite terlalu pendek"));
        }
        if isi.get(..16) != Some(TANDA_SQLITE.as_slice()) {
            return Err(alasan(
                "berkas bukan basis data SQLite (tanda kepala tidak cocok)",
            ));
        }
        let mentah =
            u16_be(isi, 16).ok_or_else(|| alasan("ukuran halaman SQLite tidak terbaca"))?;
        let ukuran = if mentah == 1 {
            65_536usize
        } else {
            usize::from(mentah)
        };
        if ukuran < 512 || !ukuran.is_power_of_two() {
            return Err(alasan(format!("ukuran halaman SQLite {ukuran} tidak sah")));
        }
        let cadangan = usize::from(*isi.get(20).unwrap_or(&0));
        let guna = ukuran
            .checked_sub(cadangan)
            .filter(|g| *g > 35)
            .ok_or_else(|| alasan("ruang halaman SQLite tidak cukup"))?;
        Ok(Berkas { isi, ukuran, guna })
    }

    /// Potongan satu halaman; nomor halaman mulai 1.
    fn halaman(&self, nomor: u64) -> Option<&'a [u8]> {
        let nomor = usize::try_from(nomor).ok()?;
        let mulai = nomor.checked_sub(1)?.checked_mul(self.ukuran)?;
        self.isi.get(mulai..mulai.checked_add(self.ukuran)?)
    }

    /// Panjang muatan sel tabel daun yang lengkap, termasuk halaman luapan.
    fn muatan(&self, halaman: &[u8], posisi: usize) -> Option<Vec<u8>> {
        let (ukuran_muatan, lebar1) = varint(halaman, posisi)?;
        let (_, lebar2) = varint(halaman, posisi.checked_add(lebar1)?)?;
        let mulai_data = posisi.checked_add(lebar1)?.checked_add(lebar2)?;
        let total = usize::try_from(ukuran_muatan).ok()?;
        if total > 64 * 1024 * 1024 {
            return None;
        }
        let maks_lokal = self.guna.checked_sub(35)?;
        let (lokal, sisa) = if total <= maks_lokal {
            (total, 0usize)
        } else {
            let m = self
                .guna
                .checked_sub(12)?
                .checked_mul(32)?
                .checked_div(255)?
                .checked_sub(23)?;
            let sisa_bagi = self.guna.checked_sub(4)?;
            let k = m + total.checked_sub(m)? % sisa_bagi;
            let lokal = if k <= maks_lokal { k } else { m };
            (lokal, total.checked_sub(lokal)?)
        };
        let mut hasil = Vec::with_capacity(total);
        hasil.extend_from_slice(halaman.get(mulai_data..mulai_data.checked_add(lokal)?)?);
        if sisa > 0 {
            let posisi_luapan = mulai_data.checked_add(lokal)?;
            let mut nomor = u32_be(halaman, posisi_luapan)?;
            let mut kurang = sisa;
            while kurang > 0 && nomor != 0 {
                let hal = self.halaman(u64::from(nomor))?;
                nomor = u32_be(hal, 0)?;
                let ambil = kurang.min(self.guna.checked_sub(4)?);
                hasil.extend_from_slice(hal.get(4..4usize.checked_add(ambil)?)?);
                kurang -= ambil;
            }
            if kurang != 0 {
                return None;
            }
        }
        Some(hasil)
    }

    /// Semua baris tabel yang dicapai dari halaman akar `nomor`.
    fn baris(&self, nomor: u64, keluar: &mut Vec<Vec<Kolom>>, dalam: usize) -> Option<()> {
        if dalam > 32 {
            return None;
        }
        let hal = self.halaman(nomor)?;
        let awal = if nomor == 1 { KEPALA_BERKAS } else { 0 };
        let jenis = *hal.get(awal)?;
        let jumlah_sel = usize::from(u16_be(hal, awal.checked_add(3)?)?);
        match jenis {
            HALAMAN_DAUN_TABEL => {
                for i in 0..jumlah_sel {
                    let penunjuk = usize::from(u16_be(
                        hal,
                        awal.checked_add(8)?.checked_add(i.checked_mul(2)?)?,
                    )?);
                    let muatan = self.muatan(hal, penunjuk)?;
                    keluar.push(uraikan_rekaman(&muatan)?);
                }
            }
            HALAMAN_DALAM_TABEL => {
                for i in 0..jumlah_sel {
                    let penunjuk = usize::from(u16_be(
                        hal,
                        awal.checked_add(12)?.checked_add(i.checked_mul(2)?)?,
                    )?);
                    let anak = u32_be(hal, penunjuk)?;
                    self.baris(u64::from(anak), keluar, dalam + 1)?;
                }
                let kanan = u32_be(hal, awal.checked_add(8)?)?;
                self.baris(u64::from(kanan), keluar, dalam + 1)?;
            }
            _ => return None,
        }
        Some(())
    }
}

/// Uraian satu rekaman SQLite: daftar jenis serial lalu isi kolom.
fn uraikan_rekaman(muatan: &[u8]) -> Option<Vec<Kolom>> {
    let (kepala, lebar0) = varint(muatan, 0)?;
    let kepala = usize::try_from(kepala).ok()?;
    if kepala < lebar0 || kepala > muatan.len() {
        return None;
    }
    let mut jenis: Vec<u64> = Vec::new();
    let mut posisi = lebar0;
    while posisi < kepala {
        let (t, w) = varint(muatan, posisi)?;
        jenis.push(t);
        posisi = posisi.checked_add(w)?;
    }
    if posisi != kepala {
        return None;
    }
    let mut data = kepala;
    let mut hasil = Vec::with_capacity(jenis.len());
    for t in jenis {
        let (panjang, kolom) = match t {
            0 => (0usize, Kolom::Null),
            1..=6 => {
                let panjang = match t {
                    1 => 1usize,
                    2 => 2,
                    3 => 3,
                    4 => 4,
                    5 => 6,
                    _ => 8,
                };
                let bit = muatan.get(data..data.checked_add(panjang)?)?;
                (panjang, Kolom::Bilangan(bilangan_be(bit)))
            }
            7 => {
                let bit = muatan.get(data..data.checked_add(8)?)?;
                (8, Kolom::Bit(bit.to_vec()))
            }
            8 => (0, Kolom::Bilangan(0)),
            9 => (0, Kolom::Bilangan(1)),
            t if t >= 12 && t % 2 == 0 => {
                let panjang = usize::try_from((t - 12) / 2).ok()?;
                let bit = muatan.get(data..data.checked_add(panjang)?)?;
                (panjang, Kolom::Bit(bit.to_vec()))
            }
            t if t >= 13 => {
                let panjang = usize::try_from((t - 13) / 2).ok()?;
                let bit = muatan.get(data..data.checked_add(panjang)?)?;
                (
                    panjang,
                    Kolom::Teks(String::from_utf8_lossy(bit).into_owned()),
                )
            }
            _ => return None,
        };
        data = data.checked_add(panjang)?;
        hasil.push(kolom);
    }
    Some(hasil)
}

/// Teks kolom bila kolom itu teks.
fn teks_kolom(kolom: &Kolom) -> Option<&str> {
    match kolom {
        Kolom::Teks(t) => Some(t),
        _ => None,
    }
}

/// Nomor halaman akar tabel `nama` menurut `sqlite_master`.
fn akar_tabel(berkas: &Berkas<'_>, nama: &str) -> Option<u64> {
    let mut baris = Vec::new();
    berkas.baris(1, &mut baris, 0)?;
    for r in baris {
        let tipe = teks_kolom(r.first()?)?;
        let nama_baris = teks_kolom(r.get(1)?)?;
        if tipe == "table"
            && nama_baris.eq_ignore_ascii_case(nama)
            && let Some(Kolom::Bilangan(akar)) = r.get(3)
        {
            return u64::try_from(*akar).ok();
        }
    }
    None
}

/// Teks berakhiran nol ke-`indeks` di `store` mulai `offset`.
fn teks_ke(store: &[u8], offset: usize, indeks: usize) -> Option<String> {
    let mut sisa = store.get(offset..)?;
    for i in 0..=indeks {
        let akhir = sisa.iter().position(|b| *b == 0)?;
        if i == indeks {
            let teks = String::from_utf8_lossy(sisa.get(..akhir)?)
                .trim()
                .to_string();
            return (!teks.is_empty()).then_some(teks);
        }
        sisa = sisa.get(akhir.checked_add(1)?..)?;
    }
    None
}

/// Uraian satu kepala RPM (blob tabel `Packages`): nama, versi-rilis, vendor.
pub fn urai_kepala_rpm(blob: &[u8]) -> Option<MentahEntri> {
    if blob.get(..4) != Some(TANDA_RPM.as_slice()) {
        return None;
    }
    let nindex = usize::try_from(u32_be(blob, 8)?).ok()?;
    let hsize = usize::try_from(u32_be(blob, 12)?).ok()?;
    if nindex == 0 || nindex > 100_000 || hsize > 64 * 1024 * 1024 {
        return None;
    }
    let awal_store = 16usize.checked_add(nindex.checked_mul(16)?)?;
    let store = blob.get(awal_store..awal_store.checked_add(hsize)?)?;
    let mut nama: Option<String> = None;
    let mut versi: Option<String> = None;
    let mut rilis: Option<String> = None;
    let mut vendor: Option<String> = None;
    for i in 0..nindex {
        let posisi = 16usize.checked_add(i.checked_mul(16)?)?;
        let tag = u32_be(blob, posisi)?;
        let jenis = u32_be(blob, posisi.checked_add(4)?)?;
        let offset = usize::try_from(u32_be(blob, posisi.checked_add(8)?)?).ok()?;
        let jumlah = u32_be(blob, posisi.checked_add(12)?)?;
        if jumlah == 0 || !matches!(jenis, 6 | 8 | 9) {
            continue;
        }
        // I18NSTRING: string pertama nama lokal, terjemahan menyusul.
        let indeks = if jenis == 9 && jumlah >= 2 { 1 } else { 0 };
        let Some(teks) = teks_ke(store, offset, indeks) else {
            continue;
        };
        match tag {
            TAG_NAMA => nama = Some(teks),
            TAG_VERSI => versi = Some(teks),
            TAG_RILIS => rilis = Some(teks),
            TAG_VENDOR => vendor = Some(teks),
            _ => {}
        }
    }
    let nama = nama?;
    let versi = match (versi, rilis) {
        (Some(v), Some(r)) => Some(format!("{v}-{r}")),
        (Some(v), None) => Some(v),
        (None, _) => None,
    };
    Some(MentahEntri {
        nama: Some(nama),
        versi,
        pembuat: vendor,
    })
}

/// Semua paket dari isi berkas `rpmdb.sqlite`: nama, versi-rilis, dan vendor.
pub fn paket_dari_rpmdb(isi: &[u8]) -> Result<Vec<MentahEntri>, Reason> {
    let berkas = Berkas::baru(isi)?;
    let akar = akar_tabel(&berkas, "Packages")
        .ok_or_else(|| alasan("tabel Packages tidak ada di rpmdb.sqlite"))?;
    let mut baris = Vec::new();
    if berkas.baris(akar, &mut baris, 0).is_none() {
        return Err(alasan("tabel Packages rpmdb.sqlite rusak"));
    }
    let mut hasil = Vec::new();
    for r in baris {
        let Some(Kolom::Bit(blob)) = r.get(1) else {
            continue;
        };
        if let Some(entri) = urai_kepala_rpm(blob) {
            hasil.push(entri);
        }
    }
    if hasil.is_empty() {
        return Err(alasan(
            "tabel Packages rpmdb.sqlite tidak memuat paket yang terbaca",
        ));
    }
    Ok(hasil)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Kepala RPM buatan: daftar (tag, jenis, jumlah, isi) ditulis berurutan.
    fn kepala_uji(entri: &[(u32, u32, u32, Vec<u8>)]) -> Vec<u8> {
        let mut store: Vec<u8> = Vec::new();
        let mut indeks: Vec<u8> = Vec::new();
        for (tag, jenis, jumlah, isi) in entri {
            let offset = store.len() as u32;
            store.extend_from_slice(isi);
            indeks.extend_from_slice(&tag.to_be_bytes());
            indeks.extend_from_slice(&jenis.to_be_bytes());
            indeks.extend_from_slice(&offset.to_be_bytes());
            indeks.extend_from_slice(&jumlah.to_be_bytes());
        }
        let mut blob = Vec::new();
        blob.extend_from_slice(&TANDA_RPM);
        blob.extend_from_slice(&0u32.to_be_bytes());
        blob.extend_from_slice(&(entri.len() as u32).to_be_bytes());
        blob.extend_from_slice(&(store.len() as u32).to_be_bytes());
        blob.extend_from_slice(&indeks);
        blob.extend_from_slice(&store);
        blob
    }

    fn teks(t: &str) -> Vec<u8> {
        let mut v = t.as_bytes().to_vec();
        v.push(0);
        v
    }

    #[test]
    fn kepala_rpm_sederhana_terurai() {
        let blob = kepala_uji(&[
            (TAG_NAMA, 6, 1, teks("cadiag-uji")),
            (TAG_VERSI, 6, 1, teks("1.2.3")),
            (TAG_RILIS, 6, 1, teks("4.fc41")),
            (TAG_VENDOR, 6, 1, teks("Fathforce")),
        ]);
        let entri = urai_kepala_rpm(&blob).unwrap_or_default();
        assert_eq!(entri.nama.as_deref(), Some("cadiag-uji"));
        assert_eq!(entri.versi.as_deref(), Some("1.2.3-4.fc41"));
        assert_eq!(entri.pembuat.as_deref(), Some("Fathforce"));
    }

    #[test]
    fn kepala_rpm_tanpa_vendor_dan_i18n_memakai_terjemahan() {
        let mut i18n = teks("C");
        i18n.extend_from_slice(&teks("cadiag-i18n"));
        let blob = kepala_uji(&[
            (TAG_NAMA, 9, 2, i18n),
            (TAG_VERSI, 6, 1, teks("0.9")),
            (TAG_RILIS, 6, 1, teks("1")),
        ]);
        let entri = urai_kepala_rpm(&blob).unwrap_or_default();
        assert_eq!(entri.nama.as_deref(), Some("cadiag-i18n"));
        assert_eq!(entri.versi.as_deref(), Some("0.9-1"));
        assert!(entri.pembuat.is_none());
    }

    #[test]
    fn kepala_rpm_rusak_tidak_panik() {
        assert!(urai_kepala_rpm(&[]).is_none());
        assert!(urai_kepala_rpm(b"bukan rpm").is_none());
        let blob = kepala_uji(&[(TAG_NAMA, 6, 1, teks("x"))]);
        // Setiap pemotongan tidak boleh panic.
        for potong in 0..blob.len() {
            let _ = urai_kepala_rpm(blob.get(..potong).unwrap_or(&[]));
        }
        // Indeks yang menunjuk ke luar store ditolak, bukan panic.
        let mut rusak = kepala_uji(&[(TAG_NAMA, 6, 1, teks("x"))]);
        if let Some(slot) = rusak.get_mut(16 + 8..16 + 12) {
            slot.copy_from_slice(&999u32.to_be_bytes());
        }
        assert!(urai_kepala_rpm(&rusak).is_none());
    }

    #[test]
    fn berkas_bukan_sqlite_menjadi_alasan() {
        assert!(paket_dari_rpmdb(b"").is_err());
        assert!(paket_dari_rpmdb(b"bukan basis data").is_err());
        let mut palsu = vec![0u8; 200];
        if let Some(awal) = palsu.get_mut(..16) {
            awal.copy_from_slice(TANDA_SQLITE);
        }
        if let Some(hal) = palsu.get_mut(16..18) {
            hal.copy_from_slice(&4096u16.to_be_bytes());
        }
        assert!(
            paket_dari_rpmdb(&palsu).is_err(),
            "halaman hilang harus galat"
        );
        // Pemotongan tidak boleh panic.
        for potong in [0usize, 16, 99, 100, 150, 199] {
            let _ = paket_dari_rpmdb(palsu.get(..potong).unwrap_or(&[]));
        }
    }

    #[test]
    fn rpmdb_tiruan_terbaca_lengkap() -> std::result::Result<(), Box<dyn std::error::Error>> {
        let isi: &[u8] = include_bytes!("../../../fixtures/rpm-tiruan/rpmdb.sqlite");
        let paket = paket_dari_rpmdb(isi).unwrap_or_else(|e| panic!("fixture harus terbaca: {e}"));
        assert_eq!(paket.len(), 12, "fixture berisi dua belas paket");
        let uji = paket
            .iter()
            .find(|p| p.nama.as_deref() == Some("cadiag-uji"))
            .ok_or("paket cadiag-uji harus ada")?;
        assert_eq!(uji.versi.as_deref(), Some("1.2.3-4.fc41"));
        assert_eq!(uji.pembuat.as_deref(), Some("Fathforce"));
        let tanpa = paket
            .iter()
            .find(|p| p.nama.as_deref() == Some("paket-tanpa-vendor"))
            .ok_or("paket tanpa vendor harus ada")?;
        assert!(tanpa.pembuat.is_none());
        // Nama paket harus unik di fixture.
        let mut nama: Vec<&str> = paket.iter().filter_map(|p| p.nama.as_deref()).collect();
        nama.sort_unstable();
        nama.dedup();
        assert_eq!(nama.len(), 12);
        Ok(())
    }
}

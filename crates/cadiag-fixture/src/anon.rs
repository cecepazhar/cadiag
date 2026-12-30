//! Penyamaran pengenal PC: serial, UUID, MAC, IP, dan nama PC.
//!
//! Setiap pengenal diganti dengan nilai sintetis yang **sama panjang**, sehingga
//! offset di sekitarnya tidak bergeser dan checksum dapat dihitung ulang dengan
//! rumus yang sama. Nilai sintetis ditentukan oleh nilai aslinya (FNV-1a), jadi
//! pengenal yang sama selalu menjadi nilai sintetis yang sama di semua berkas.
//!
//! Tanda nilai sintetis: serial berawalan [`AWALAN_SERIAL`], nama PC berawalan
//! [`AWALAN_NAMA_PC`], bita pertama UUID [`UUID_TANDA`], bita pertama MAC
//! [`MAC_TANDA`]. Tanda ini dipakai uji untuk memastikan fixture sudah bersih.

use std::fmt;

/// Awalan teks sintetis untuk serial.
pub const AWALAN_SERIAL: &str = "CADX";
/// Awalan teks sintetis untuk nama PC.
pub const AWALAN_NAMA_PC: &str = "pc-";
/// Dua bita pertama UUID sintetis (urutan bita mentah seperti di SMBIOS).
pub const UUID_TANDA: [u8; 2] = [0xCA, 0xDA];
/// Bita pertama MAC sintetis: MAC lokal (bukan milik pabrik mana pun).
pub const MAC_TANDA: u8 = 0x02;

const ALNUM_BESAR: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const ALNUM_KECIL: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789";
const HEKSADESIMAL_KECIL: &[u8] = b"0123456789abcdef";
const ANGKA: &[u8] = b"0123456789";

/// Jenis pengenal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Jenis {
    /// Serial perangkat, board, atau memori.
    Serial,
    /// UUID mesin.
    Uuid,
    /// Alamat MAC.
    Mac,
    /// Alamat IP.
    Ip,
    /// Nama PC.
    NamaPc,
}

impl Jenis {
    /// Nama jenis seperti tertulis di `identifiers.txt`.
    pub fn as_str(self) -> &'static str {
        match self {
            Jenis::Serial => "serial",
            Jenis::Uuid => "uuid",
            Jenis::Mac => "mac",
            Jenis::Ip => "ip",
            Jenis::NamaPc => "nama-pc",
        }
    }

    /// Membaca nama jenis dari `identifiers.txt`.
    pub fn dari_str(teks: &str) -> Option<Self> {
        match teks {
            "serial" => Some(Jenis::Serial),
            "uuid" => Some(Jenis::Uuid),
            "mac" => Some(Jenis::Mac),
            "ip" => Some(Jenis::Ip),
            "nama-pc" => Some(Jenis::NamaPc),
            _ => None,
        }
    }
}

impl fmt::Display for Jenis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Satu pengenal asli yang harus hilang dari fixture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pengenal {
    /// Jenis pengenal.
    pub jenis: Jenis,
    /// Nilai asli, sudah dipangkas spasi di ujungnya.
    pub nilai: String,
}

/// Bentuk pengenal yang dicari di dalam bita: teks, heksadesimal, atau bita
/// mentah. Satu pengenal bisa punya beberapa bentuk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pola {
    /// Jenis pengenal asal.
    pub jenis: Jenis,
    /// Bita yang dicari.
    pub bita: Vec<u8>,
}

/// Apakah nilai ini umum dipakai firmware untuk "tidak ada" atau bawaan pabrik.
///
/// Nilai seperti ini tidak dianggap pengenal: tidak disamarkan dan tidak
/// dihitung. Daftar mengikuti nilai umum SMBIOS dan EDID.
pub fn umum(nilai: &str) -> bool {
    let kecil = nilai.trim().to_lowercase();
    if kecil.is_empty() {
        return true;
    }
    if kecil.chars().count() < 5 {
        return true;
    }
    let mut semua_sama = true;
    let mut pertama: Option<char> = None;
    let mut hanya_heks_nol = true;
    for c in kecil.chars() {
        match pertama {
            None => pertama = Some(c),
            Some(p) => {
                if p != c {
                    semua_sama = false;
                }
            }
        }
        if c != '0' && c != 'f' && c != '-' {
            hanya_heks_nol = false;
        }
    }
    if semua_sama || hanya_heks_nol {
        return true;
    }
    const PERSIS: &[&str] = &["none", "unknown", "invalid", "n/a", "oem", "01010101"];
    if PERSIS.contains(&kecil.as_str()) {
        return true;
    }
    const SEBAGIAN: &[&str] = &[
        "default string",
        "to be filled",
        "system serial",
        "not available",
        "not specified",
        "not applicable",
        "no asset information",
        "chassis serial",
        "base board serial",
        "0123456789",
        "03000200-0400-0500",
    ];
    SEBAGIAN.iter().any(|x| kecil.contains(x))
}

/// Kumpulan pengenal yang harus hilang dari fixture.
#[derive(Debug, Clone, Default)]
pub struct PengenalSet {
    items: Vec<Pengenal>,
}

impl PengenalSet {
    /// Kumpulan kosong.
    pub fn new() -> Self {
        PengenalSet { items: Vec::new() }
    }

    /// Menambah pengenal; nilai umum, kosong, atau ganda ditolak.
    ///
    /// Mengembalikan `true` bila pengenal baru benar-benar ditambahkan.
    pub fn tambah(&mut self, jenis: Jenis, nilai: &str) -> bool {
        let bersih = nilai.trim_matches(|c: char| c.is_whitespace() || c == '\0');
        if umum(bersih) {
            return false;
        }
        let kunci = bersih.to_lowercase();
        if self
            .items
            .iter()
            .any(|x| x.nilai.to_lowercase() == kunci && x.jenis == jenis)
        {
            return false;
        }
        self.items.push(Pengenal {
            jenis,
            nilai: bersih.to_string(),
        });
        true
    }

    /// Semua pengenal yang terkumpul.
    pub fn items(&self) -> &[Pengenal] {
        &self.items
    }

    /// Jumlah pengenal.
    pub fn jumlah(&self) -> usize {
        self.items.len()
    }

    /// Jumlah pengenal untuk satu jenis.
    pub fn hitung(&self, jenis: Jenis) -> usize {
        self.items.iter().filter(|x| x.jenis == jenis).count()
    }

    /// Menulis daftar pengenal untuk `identifiers.txt` (satu per baris).
    pub fn ke_teks(&self) -> String {
        let mut keluar = String::from(
            "# Pengenal asli PC ini. Jangan di-commit. Satu baris: jenis<TAB>nilai.\n",
        );
        for x in &self.items {
            keluar.push_str(x.jenis.as_str());
            keluar.push('\t');
            keluar.push_str(&x.nilai);
            keluar.push('\n');
        }
        keluar
    }

    /// Membaca kembali daftar pengenal dari `identifiers.txt`.
    pub fn dari_teks(teks: &str) -> Self {
        let mut set = PengenalSet::new();
        for baris in teks.lines() {
            let baris = baris.trim();
            if baris.is_empty() || baris.starts_with('#') {
                continue;
            }
            let mut bagian = baris.splitn(2, '\t');
            let jenis = bagian.next().unwrap_or("");
            let nilai = bagian.next().unwrap_or("");
            match Jenis::dari_str(jenis) {
                Some(j) if !nilai.is_empty() => {
                    set.tambah(j, nilai);
                }
                _ => {}
            }
        }
        set
    }

    /// Semua bentuk pencarian dari semua pengenal, terpanjang lebih dulu.
    pub fn pola(&self) -> Vec<Pola> {
        let mut semua: Vec<Pola> = Vec::new();
        let mut tambah = |jenis: Jenis, bita: Vec<u8>| {
            if bita.len() < 4 {
                return;
            }
            if semua.iter().any(|x| x.bita == bita) {
                return;
            }
            semua.push(Pola { jenis, bita });
        };
        for x in &self.items {
            for p in pola_teks(&x.nilai) {
                tambah(x.jenis, p);
            }
            match x.jenis {
                Jenis::Uuid => {
                    if let Some(mentah) = heks_ke_bita(&x.nilai, 16) {
                        for p in uuid_bita(&mentah) {
                            tambah(Jenis::Uuid, p);
                        }
                    }
                }
                Jenis::Mac => {
                    if let Some(mentah) = heks_ke_bita(&x.nilai, 6) {
                        tambah(Jenis::Mac, mentah);
                    }
                }
                Jenis::Serial => {
                    let bita = x.nilai.as_bytes();
                    if bita.len() >= 4 && bita.len().is_multiple_of(2) {
                        // IDENTIFY DEVICE ATA menyimpan teks berpasangan bita terbalik.
                        let mut balik = Vec::with_capacity(bita.len());
                        let mut i = 0;
                        while let (Some(a), Some(b)) = (bita.get(i), bita.get(i + 1)) {
                            balik.push(*b);
                            balik.push(*a);
                            i += 2;
                        }
                        tambah(Jenis::Serial, balik);
                    }
                }
                Jenis::Ip | Jenis::NamaPc => {}
            }
        }
        semua.sort_by_key(|p| std::cmp::Reverse(p.bita.len()));
        semua
    }

    /// Jumlah kejadian pengenal asli yang masih ada di kumpulan bita.
    pub fn residu(&self, kumpulan: &[&[u8]]) -> usize {
        let pola = self.pola();
        let mut total = 0;
        for isi in kumpulan {
            for p in &pola {
                total += hitung_kemunculan(isi, &p.bita);
            }
        }
        total
    }
}

/// Bentuk teks sebuah pengenal: apa adanya, besar, kecil, dan tanpa pemisah.
fn pola_teks(nilai: &str) -> Vec<Vec<u8>> {
    let mut keluar: Vec<Vec<u8>> = Vec::new();
    let mut masukkan = |s: String| {
        let bita = s.into_bytes();
        if !keluar.contains(&bita) {
            keluar.push(bita);
        }
    };
    masukkan(nilai.to_string());
    masukkan(nilai.to_uppercase());
    masukkan(nilai.to_lowercase());
    if nilai.contains(['-', ':', ' ']) {
        let polos: String = nilai
            .chars()
            .filter(|c| *c != '-' && *c != ':' && *c != ' ')
            .collect();
        masukkan(polos.to_uppercase());
        masukkan(polos.to_lowercase());
    }
    for (dari, ke) in [(':', '-'), ('-', ':')] {
        if nilai.contains(dari) {
            let ubah = nilai.replace(dari, &ke.to_string());
            masukkan(ubah.to_uppercase());
            masukkan(ubah.to_lowercase());
        }
    }
    keluar
}

/// Bita UUID dalam dua urutan: apa adanya dan urutan SMBIOS (tiga medan awal
/// dibalik).
fn uuid_bita(mentah: &[u8]) -> Vec<Vec<u8>> {
    let mut keluar = vec![mentah.to_vec()];
    if mentah.len() == 16 {
        let mut campur = vec![0u8; 16];
        for (i, b) in campur.iter_mut().enumerate() {
            let sumber = match i {
                0 => 3,
                1 => 2,
                2 => 1,
                3 => 0,
                4 => 5,
                5 => 4,
                6 => 7,
                7 => 6,
                lain => lain,
            };
            if let Some(x) = mentah.get(sumber) {
                *b = *x;
            }
        }
        keluar.push(campur);
    }
    keluar
}

/// Ubah teks heksadesimal (boleh berisi tanda hubung) menjadi bita sejumlah
/// `panjang` bita; `None` bila panjang atau isinya tidak cocok.
fn heks_ke_bita(teks: &str, panjang: usize) -> Option<Vec<u8>> {
    let polos: String = teks.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    if polos.len() != panjang * 2 {
        return None;
    }
    let mut keluar = Vec::with_capacity(panjang);
    let bita = polos.as_bytes();
    for i in 0..panjang {
        let a = bita.get(i * 2).copied().and_then(nilai_heks)?;
        let b = bita.get(i * 2 + 1).copied().and_then(nilai_heks)?;
        keluar.push((a << 4) | b);
    }
    Some(keluar)
}

fn nilai_heks(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    }
}

/// Penghasil angka semu berbenih: xorshift64 dengan pengali akhir.
struct Rng(u64);

impl Rng {
    fn baru(seed: u64) -> Self {
        Rng(if seed == 0 { 1 } else { seed })
    }

    fn berikut(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn pilih(&mut self, himpunan: &[u8]) -> u8 {
        if himpunan.is_empty() {
            return b'0';
        }
        let i = (self.berikut() % himpunan.len() as u64) as usize;
        himpunan.get(i).copied().unwrap_or(b'0')
    }
}

fn fnv1a(bita: &[u8]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for b in bita {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// Teks sintetis dengan panjang sama untuk sebuah pengenal teks.
pub fn teks_sintetis(jenis: Jenis, asli: &str) -> String {
    let mut rng = Rng::baru(fnv1a(asli.as_bytes()));
    let panjang = asli.chars().count();
    match jenis {
        Jenis::Serial => {
            let mut keluar = String::with_capacity(panjang);
            for i in 0..panjang {
                match AWALAN_SERIAL.chars().nth(i) {
                    Some(p) => keluar.push(p),
                    None => keluar.push(rng.pilih(ALNUM_BESAR) as char),
                }
            }
            keluar
        }
        Jenis::NamaPc => {
            let mut keluar = String::with_capacity(panjang);
            for i in 0..panjang {
                match AWALAN_NAMA_PC.chars().nth(i) {
                    Some(p) => keluar.push(p),
                    None => keluar.push(rng.pilih(ALNUM_KECIL) as char),
                }
            }
            keluar
        }
        Jenis::Uuid | Jenis::Mac => {
            let mut keluar = String::with_capacity(panjang);
            let mut ke = 0usize;
            for c in asli.chars() {
                if c.is_ascii_hexdigit() {
                    let pilihan = if c.is_ascii_uppercase() {
                        b"0123456789ABCDEF"
                    } else {
                        HEKSADESIMAL_KECIL
                    };
                    let ganti = rng.pilih(pilihan) as char;
                    if jenis == Jenis::Mac && ke < 2 {
                        keluar.push(if ke == 0 { '0' } else { '2' });
                    } else {
                        keluar.push(ganti);
                    }
                    ke += 1;
                } else {
                    keluar.push(c);
                }
            }
            keluar
        }
        Jenis::Ip => {
            let mut bagian: Vec<String> = Vec::new();
            for seg in asli.split('.') {
                if !seg.is_empty() && seg.chars().all(|c| c.is_ascii_digit()) {
                    let mut baru = String::with_capacity(seg.len());
                    for (i, _) in seg.chars().enumerate() {
                        if i == 0 {
                            baru.push(rng.pilih(b"123456789") as char);
                        } else {
                            baru.push(rng.pilih(ANGKA) as char);
                        }
                    }
                    bagian.push(baru);
                } else {
                    bagian.push(seg.to_string());
                }
            }
            bagian.join(".")
        }
    }
}

/// Bita sintetis dengan panjang sama untuk sebuah pengenal biner.
pub fn bita_sintetis(jenis: Jenis, asli: &[u8]) -> Vec<u8> {
    match jenis {
        Jenis::Uuid if asli.len() == 16 => {
            let mut rng = Rng::baru(fnv1a(asli));
            let mut keluar = vec![0u8; 16];
            for (i, b) in keluar.iter_mut().enumerate() {
                *b = (rng.berikut() & 0xff) as u8;
                if i >= UUID_TANDA.len() {
                    continue;
                }
                if let Some(t) = UUID_TANDA.get(i) {
                    *b = *t;
                }
            }
            if let Some(b) = keluar.get_mut(6) {
                *b = (*b & 0x0f) | 0x40;
            }
            if let Some(b) = keluar.get_mut(8) {
                *b = (*b & 0x3f) | 0x80;
            }
            keluar
        }
        Jenis::Mac if asli.len() == 6 => {
            let mut rng = Rng::baru(fnv1a(asli));
            let mut keluar = vec![0u8; 6];
            for (i, b) in keluar.iter_mut().enumerate() {
                *b = if i == 0 {
                    MAC_TANDA
                } else {
                    (rng.berikut() & 0xff) as u8
                };
            }
            keluar
        }
        _ => {
            if let Ok(teks) = std::str::from_utf8(asli)
                && teks.chars().all(|c| c.is_ascii_graphic() || c == ' ')
            {
                return teks_sintetis(jenis, teks).into_bytes();
            }
            let mut rng = Rng::baru(fnv1a(asli));
            asli.iter().map(|_| (rng.berikut() & 0xff) as u8).collect()
        }
    }
}

/// Jumlah kemunculan `jarum` di `tumpukan`, saling menimpa dihitung semua.
pub fn hitung_kemunculan(tumpukan: &[u8], jarum: &[u8]) -> usize {
    if jarum.is_empty() || jarum.len() > tumpukan.len() {
        return 0;
    }
    let mut jumlah = 0;
    let mut i = 0;
    while i + jarum.len() <= tumpukan.len() {
        match tumpukan.get(i..i + jarum.len()) {
            Some(x) if x == jarum => {
                jumlah += 1;
                i += 1;
            }
            _ => i += 1,
        }
    }
    jumlah
}

/// Ganti semua kemunculan setiap pola di `buf` dengan nilai sintetis sama
/// panjang. Mengembalikan jumlah kejadian yang diganti.
pub fn ganti_semua(buf: &mut [u8], pola: &[Pola]) -> usize {
    let mut total = 0;
    for p in pola {
        let n = p.bita.len();
        if n == 0 || n > buf.len() {
            continue;
        }
        let mut i = 0;
        while i + n <= buf.len() {
            let cocok = match buf.get(i..i + n) {
                Some(x) => x == p.bita.as_slice(),
                None => false,
            };
            if cocok {
                let ganti = bita_sintetis(p.jenis, &p.bita);
                if let Some(tujuan) = buf.get_mut(i..i + n) {
                    for (t, g) in tujuan.iter_mut().zip(ganti.iter()) {
                        *t = *g;
                    }
                }
                total += 1;
                i += n;
            } else {
                i += 1;
            }
        }
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nilai_umum_ditolak_tapi_serial_asli_diterima() {
        assert!(umum("None"));
        assert!(umum("Not Available"));
        assert!(umum("00000000"));
        assert!(umum("To be filled by O.E.M."));
        assert!(umum("01010101"));
        assert!(!umum("1S20FAKE0000R90VR9FQ"));
        assert!(!umum("FAKE97P10GD"));
    }

    #[test]
    fn teks_sintetis_sama_panjang_dan_berawalan() {
        for asli in ["1S20FAKE0000R90VR9FQ", "FAKE97P10GD", "55000099"] {
            let baru = teks_sintetis(Jenis::Serial, asli);
            assert_eq!(baru.len(), asli.len());
            assert!(baru.starts_with(AWALAN_SERIAL));
            assert_ne!(baru, asli);
        }
    }

    #[test]
    fn sintetis_deterministik() {
        let a = teks_sintetis(Jenis::Serial, "FAKE97P10GD");
        let b = teks_sintetis(Jenis::Serial, "FAKE97P10GD");
        assert_eq!(a, b);
    }

    #[test]
    fn ip_sama_panjang_dan_jumlah_digit() {
        let baru = teks_sintetis(Jenis::Ip, "192.168.100.24");
        assert_eq!(baru.len(), "192.168.100.24".len());
        for (lama, umum) in "192.168.100.24".split('.').zip(baru.split('.')) {
            assert_eq!(lama.len(), umum.len());
            assert!(umum.chars().all(|c| c.is_ascii_digit()));
        }
        assert_ne!(baru, "192.168.100.24");
    }

    #[test]
    fn mac_sintetis_lokal_dan_sama_panjang() {
        let asli = [0x54u8, 0xe1, 0xad, 0x39, 0x10, 0x7b];
        let baru = bita_sintetis(Jenis::Mac, &asli);
        assert_eq!(baru.len(), 6);
        assert_eq!(baru.first().copied(), Some(MAC_TANDA));
        assert_ne!(baru, asli);
        let teks = teks_sintetis(Jenis::Mac, "54:E1:AD:39:10:7B");
        assert_eq!(teks.len(), "54:E1:AD:39:10:7B".len());
        assert!(teks.to_uppercase().starts_with("02"));
    }

    #[test]
    fn uuid_sintetis_bertanda_dan_versi_empat() {
        let asli: Vec<u8> = (0u8..16).collect();
        let baru = bita_sintetis(Jenis::Uuid, &asli);
        assert_eq!(baru.len(), 16);
        assert_eq!(baru.get(0..2), Some(UUID_TANDA.as_slice()));
        assert_eq!(baru.get(6).map(|b| b >> 4), Some(4));
        assert_eq!(baru.get(8).map(|b| b >> 6), Some(2));
        assert_ne!(baru, asli);
    }

    #[test]
    fn pola_mencakup_banyak_bentuk() {
        let mut set = PengenalSet::new();
        set.tambah(Jenis::Mac, "54:E1:AD:39:10:7B");
        set.tambah(Jenis::Uuid, "10213243-5465-7687-98a9-bacbdcedfe0f");
        let pola = set.pola();
        let bita: Vec<Vec<u8>> = pola.iter().map(|p| p.bita.clone()).collect();
        assert!(bita.contains(&b"54:E1:AD:39:10:7B".to_vec()));
        assert!(bita.contains(&b"54-E1-AD-39-10-7B".to_vec()));
        assert!(bita.contains(&b"54e1ad39107b".to_vec()));
        assert!(bita.contains(&vec![0x54u8, 0xe1, 0xad, 0x39, 0x10, 0x7b]));
        assert!(bita.contains(&b"102132435465768798a9bacbdcedfe0f".to_vec()));
        assert!(bita.contains(&vec![
            0x43u8, 0x32, 0x21, 0x10, 0x65, 0x54, 0x87, 0x76, 0x98, 0xa9, 0xba, 0xcb, 0xdc, 0xed,
            0xfe, 0x0f
        ]));
    }

    #[test]
    fn ganti_semua_menghapus_semua_bentuk() {
        let mut set = PengenalSet::new();
        set.tambah(Jenis::Mac, "54:E1:AD:39:10:7B");
        let mut buf = b"mac=54:E1:AD:39:10:7B dan 54-E1-AD-39-10-7B serta 54e1ad39107b".to_vec();
        let n = ganti_semua(&mut buf, &set.pola());
        assert_eq!(n, 3);
        assert_eq!(set.residu(&[buf.as_slice()]), 0);
        assert_eq!(
            buf.len(),
            b"mac=54:E1:AD:39:10:7B dan 54-E1-AD-39-10-7B serta 54e1ad39107b".len()
        );
    }
}

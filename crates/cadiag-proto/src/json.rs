//! Pengurai JSON ketat untuk amplop protokol.
//!
//! Pengurai ini sengaja kecil dan ketat: hanya tata bahasa JSON (RFC 8259)
//! tanpa komentar, tanpa koma di ujung, tanpa angka dengan nol di depan, tanpa
//! kunci ganda, dengan batas kedalaman dan tanpa spasi selain empat karakter
//! JSON. Hasilnya pohon [`Nilai`] yang membawa rentang bita setiap nilai agar
//! badan `snapshot` bisa diserahkan apa adanya ke skema `cadiag-model`.

use std::collections::BTreeMap;

use crate::galat::Galat;

/// Batas kedalaman sarang objek dan larik JSON.
pub(crate) const KEDALAMAN_MAKS: usize = 64;

/// Nilai JSON yang sudah diurai.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Nilai {
    Null,
    Bool(bool),
    /// Angka disimpan sebagai teks aslinya agar penerapan batas bulat ketat.
    Angka(String),
    Teks(String),
    Larik(Vec<Simpul>),
    Objek(BTreeMap<String, Simpul>),
}

/// Nilai beserta rentang bitanya di sumber.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Simpul {
    nilai: Nilai,
    mulai: usize,
    akhir: usize,
}

impl Simpul {
    pub(crate) fn nilai(&self) -> &Nilai {
        &self.nilai
    }

    pub(crate) fn rentang(&self) -> (usize, usize) {
        (self.mulai, self.akhir)
    }
}

/// Mengurai tepat satu nilai JSON tanpa sisa data.
pub(crate) fn urai(teks: &str) -> Result<Simpul, Galat> {
    if teks.is_empty() {
        return Err(Galat::JsonKosong);
    }
    let bita = teks.as_bytes();
    if bita.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return Err(Galat::JsonSintaks {
            posisi: 0,
            alasan: "BOM tidak diizinkan",
        });
    }
    let mut pengurai = Pengurai {
        bita,
        posisi: 0,
        kedalaman: 0,
    };
    pengurai.lewati_spasi();
    let akar = pengurai.nilai()?;
    pengurai.lewati_spasi();
    if pengurai.posisi != bita.len() {
        return Err(Galat::JsonSisa {
            posisi: pengurai.posisi,
        });
    }
    Ok(akar)
}

struct Pengurai<'a> {
    bita: &'a [u8],
    posisi: usize,
    kedalaman: usize,
}

impl<'a> Pengurai<'a> {
    fn ikuti(&self) -> Option<u8> {
        self.bita.get(self.posisi).copied()
    }

    fn lewati_spasi(&mut self) {
        while matches!(self.ikuti(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.posisi += 1;
        }
    }

    fn sintaks(&self, alasan: &'static str) -> Galat {
        Galat::JsonSintaks {
            posisi: self.posisi,
            alasan,
        }
    }

    fn masuk(&mut self) -> Result<(), Galat> {
        if self.kedalaman >= KEDALAMAN_MAKS {
            return Err(Galat::JsonTerlaluDalam {
                batas: KEDALAMAN_MAKS,
            });
        }
        self.kedalaman += 1;
        Ok(())
    }

    fn keluar(&mut self) {
        self.kedalaman = self.kedalaman.saturating_sub(1);
    }

    fn nilai(&mut self) -> Result<Simpul, Galat> {
        self.lewati_spasi();
        let mulai = self.posisi;
        let nilai = match self.ikuti() {
            Some(b'{') => self.objek()?,
            Some(b'[') => self.larik()?,
            Some(b'"') => Nilai::Teks(self.teks()?),
            Some(b't') => {
                self.literal(b"true")?;
                Nilai::Bool(true)
            }
            Some(b'f') => {
                self.literal(b"false")?;
                Nilai::Bool(false)
            }
            Some(b'n') => {
                self.literal(b"null")?;
                Nilai::Null
            }
            Some(b'-' | b'0'..=b'9') => Nilai::Angka(self.angka()?),
            Some(_) => return Err(self.sintaks("karakter tidak dikenal")),
            None => return Err(self.sintaks("nilai diharapkan")),
        };
        Ok(Simpul {
            nilai,
            mulai,
            akhir: self.posisi,
        })
    }

    fn literal(&mut self, harapan: &[u8]) -> Result<(), Galat> {
        match self.bita.get(self.posisi..) {
            Some(sisa) if sisa.starts_with(harapan) => {
                self.posisi += harapan.len();
                Ok(())
            }
            _ => Err(self.sintaks("literal tidak dikenal")),
        }
    }

    fn objek(&mut self) -> Result<Nilai, Galat> {
        self.masuk()?;
        self.posisi += 1;
        let mut peta = BTreeMap::new();
        self.lewati_spasi();
        if self.ikuti() == Some(b'}') {
            self.posisi += 1;
            self.keluar();
            return Ok(Nilai::Objek(peta));
        }
        loop {
            self.lewati_spasi();
            if self.ikuti() != Some(b'"') {
                return Err(self.sintaks("kunci objek harus teks"));
            }
            let kunci = self.teks()?;
            self.lewati_spasi();
            if self.ikuti() != Some(b':') {
                return Err(self.sintaks("titik dua diharapkan"));
            }
            self.posisi += 1;
            let isi = self.nilai()?;
            if peta.insert(kunci.clone(), isi).is_some() {
                return Err(Galat::JsonKunciDuplikat { kunci });
            }
            self.lewati_spasi();
            match self.ikuti() {
                Some(b',') => {
                    self.posisi += 1;
                }
                Some(b'}') => {
                    self.posisi += 1;
                    break;
                }
                _ => return Err(self.sintaks("koma atau kurung tutup diharapkan")),
            }
        }
        self.keluar();
        Ok(Nilai::Objek(peta))
    }

    fn larik(&mut self) -> Result<Nilai, Galat> {
        self.masuk()?;
        self.posisi += 1;
        let mut isi = Vec::new();
        self.lewati_spasi();
        if self.ikuti() == Some(b']') {
            self.posisi += 1;
            self.keluar();
            return Ok(Nilai::Larik(isi));
        }
        loop {
            let butir = self.nilai()?;
            isi.push(butir);
            self.lewati_spasi();
            match self.ikuti() {
                Some(b',') => {
                    self.posisi += 1;
                }
                Some(b']') => {
                    self.posisi += 1;
                    break;
                }
                _ => return Err(self.sintaks("koma atau kurung siku diharapkan")),
            }
        }
        self.keluar();
        Ok(Nilai::Larik(isi))
    }

    fn teks(&mut self) -> Result<String, Galat> {
        if self.ikuti() != Some(b'"') {
            return Err(self.sintaks("teks diharapkan"));
        }
        self.posisi += 1;
        let mut hasil: Vec<u8> = Vec::new();
        loop {
            let c = match self.ikuti() {
                Some(c) => c,
                None => return Err(self.sintaks("teks tidak ditutup")),
            };
            match c {
                b'"' => {
                    self.posisi += 1;
                    return String::from_utf8(hasil).map_err(|_| Galat::Utf8TidakValid);
                }
                b'\\' => {
                    self.posisi += 1;
                    let escape = match self.ikuti() {
                        Some(e) => e,
                        None => return Err(self.sintaks("escape tidak lengkap")),
                    };
                    self.posisi += 1;
                    match escape {
                        b'"' => hasil.push(b'"'),
                        b'\\' => hasil.push(b'\\'),
                        b'/' => hasil.push(b'/'),
                        b'b' => hasil.push(0x08),
                        b'f' => hasil.push(0x0C),
                        b'n' => hasil.push(b'\n'),
                        b'r' => hasil.push(b'\r'),
                        b't' => hasil.push(b'\t'),
                        b'u' => {
                            let karakter = self.escape_unicode()?;
                            let mut buffer = [0_u8; 4];
                            hasil.extend_from_slice(karakter.encode_utf8(&mut buffer).as_bytes());
                        }
                        _ => return Err(self.sintaks("escape tidak dikenal")),
                    }
                }
                0x00..=0x1F => return Err(self.sintaks("karakter kontrol dalam teks")),
                _ => {
                    hasil.push(c);
                    self.posisi += 1;
                }
            }
        }
    }

    /// Membaca satu `\uXXXX` beserta pasangan surrogate bila ada.
    fn escape_unicode(&mut self) -> Result<char, Galat> {
        let tinggi = self.empat_hex()?;
        if (0xD800..=0xDBFF).contains(&tinggi) {
            if self.bita.get(self.posisi) != Some(&b'\\')
                || self.bita.get(self.posisi.saturating_add(1)) != Some(&b'u')
            {
                return Err(self.sintaks("pasangan surrogate tidak lengkap"));
            }
            self.posisi = self.posisi.saturating_add(2);
            let rendah = self.empat_hex()?;
            if !(0xDC00..=0xDFFF).contains(&rendah) {
                return Err(self.sintaks("surrogate rendah tidak sah"));
            }
            let kode = 0x1_0000_u32
                .saturating_add((tinggi - 0xD800) << 10)
                .saturating_add(rendah - 0xDC00);
            return char::from_u32(kode).ok_or_else(|| self.sintaks("kode unicode tidak sah"));
        }
        if (0xDC00..=0xDFFF).contains(&tinggi) {
            return Err(self.sintaks("surrogate rendah tanpa pasangan"));
        }
        char::from_u32(tinggi).ok_or_else(|| self.sintaks("kode unicode tidak sah"))
    }

    fn empat_hex(&mut self) -> Result<u32, Galat> {
        let akhir = match self.posisi.checked_add(4) {
            Some(akhir) => akhir,
            None => return Err(self.sintaks("digit unicode tidak lengkap")),
        };
        let potongan = match self.bita.get(self.posisi..akhir) {
            Some(potongan) => potongan,
            None => return Err(self.sintaks("digit unicode tidak lengkap")),
        };
        let mut nilai = 0_u32;
        for digit in potongan {
            let angka = match digit {
                b'0'..=b'9' => u32::from(*digit - b'0'),
                b'a'..=b'f' => u32::from(*digit - b'a') + 10,
                b'A'..=b'F' => u32::from(*digit - b'A') + 10,
                _ => return Err(self.sintaks("digit unicode tidak sah")),
            };
            nilai = (nilai << 4) | angka;
        }
        self.posisi = akhir;
        Ok(nilai)
    }

    fn angka(&mut self) -> Result<String, Galat> {
        let mulai = self.posisi;
        if self.ikuti() == Some(b'-') {
            self.posisi += 1;
        }
        match self.ikuti() {
            Some(b'0') => {
                self.posisi += 1;
            }
            Some(b'1'..=b'9') => {
                self.posisi += 1;
                while matches!(self.ikuti(), Some(b'0'..=b'9')) {
                    self.posisi += 1;
                }
            }
            _ => return Err(self.sintaks("angka tidak sah")),
        }
        if self.ikuti() == Some(b'.') {
            self.posisi += 1;
            let awal = self.posisi;
            while matches!(self.ikuti(), Some(b'0'..=b'9')) {
                self.posisi += 1;
            }
            if self.posisi == awal {
                return Err(self.sintaks("pecahan tanpa digit"));
            }
        }
        if matches!(self.ikuti(), Some(b'e' | b'E')) {
            self.posisi += 1;
            if matches!(self.ikuti(), Some(b'+' | b'-')) {
                self.posisi += 1;
            }
            let awal = self.posisi;
            while matches!(self.ikuti(), Some(b'0'..=b'9')) {
                self.posisi += 1;
            }
            if self.posisi == awal {
                return Err(self.sintaks("eksponen tanpa digit"));
            }
        }
        let potongan = match self.bita.get(mulai..self.posisi) {
            Some(potongan) => potongan,
            None => return Err(self.sintaks("angka tidak sah")),
        };
        std::str::from_utf8(potongan)
            .map(str::to_string)
            .map_err(|_| self.sintaks("angka tidak sah"))
    }
}

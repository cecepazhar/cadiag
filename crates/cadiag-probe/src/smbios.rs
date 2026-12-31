//! Parser tabel SMBIOS sendiri: tanpa crate luar dan tanpa panggilan sistem.
//!
//! Dua bentuk masukan:
//!
//! - `RawSMBIOSData` seperti dikembalikan `GetSystemFirmwareTable('RSMB')`:
//!   8 bita kepala (4 bita pertama: dipakai-20, versi mayor, versi minor,
//!   revisi DMI; 4 bita berikut: panjang tabel u32 little-endian) lalu tabel
//!   struktur. Dipakai [`urai_raw`].
//! - Tabel struktur saja, seperti `/sys/firmware/dmi/tables/DMI` di Linux.
//!   Dipakai [`urai_tabel`].
//!
//! Parser tidak pernah panic dan tidak memakai indexing tanpa pemeriksaan.
//! Data yang terpotong tidak membuat parser gagal total: struktur yang utuh
//! tetap dikembalikan, [`Tabel::terpotong`] bernilai benar, dan
//! [`Tabel::berakhir`] bernilai salah bila penanda akhir (tipe 127) tidak ada.

use std::fmt;

/// Panjang kepala `RawSMBIOSData`.
pub const PANJANG_KEPALA: usize = 8;

/// Jenis struktur penanda akhir tabel (End-of-Table).
pub const JENIS_AKHIR: u8 = 127;

/// Galat saat membaca kepala `RawSMBIOSData`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SmbiosError {
    /// Data lebih pendek dari kepala 8 bita.
    TerlaluPendek,
    /// Panjang tabel di kepala kurang dari 4 bita.
    PanjangTidakSah,
}

impl fmt::Display for SmbiosError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SmbiosError::TerlaluPendek => {
                f.write_str("data SMBIOS lebih pendek dari kepala 8 bita")
            }
            SmbiosError::PanjangTidakSah => f.write_str("panjang tabel SMBIOS tidak sah"),
        }
    }
}

impl std::error::Error for SmbiosError {}

/// Satu struktur SMBIOS hasil urai.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struktur {
    /// Jenis struktur (bita 0).
    pub jenis: u8,
    /// Pegangan struktur (bita 2..4).
    pub handle: u16,
    /// Bagian tetap struktur apa adanya, termasuk 4 bita kepala struktur.
    pub data: Vec<u8>,
    /// String di bagian string, urut indeks 1 (indeks nol berarti tanpa string).
    pub string: Vec<String>,
}

/// Tabel SMBIOS hasil urai.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Tabel {
    /// Versi SMBIOS dari kepala; `None` bila tabel dibaca tanpa kepala.
    pub versi: Option<(u8, u8)>,
    /// Struktur yang utuh, urut seperti di data.
    pub struktur: Vec<Struktur>,
    /// Benar bila data berakhir di tengah struktur, string, atau panjang tidak sah.
    pub terpotong: bool,
    /// Benar bila struktur penanda akhir (tipe 127) ditemukan.
    pub berakhir: bool,
}

fn le16(buf: &[u8], awal: usize) -> Option<u16> {
    let potong = buf.get(awal..awal.checked_add(2)?)?;
    let mut kotak = [0u8; 2];
    kotak.copy_from_slice(potong);
    Some(u16::from_le_bytes(kotak))
}

fn le32(buf: &[u8], awal: usize) -> Option<u32> {
    let potong = buf.get(awal..awal.checked_add(4)?)?;
    let mut kotak = [0u8; 4];
    kotak.copy_from_slice(potong);
    Some(u32::from_le_bytes(kotak))
}

/// Mengurai `RawSMBIOSData` lengkap dengan kepala 8 bita.
///
/// Galat hanya untuk kepala yang rusak. Tabel yang lebih pendek dari panjang
/// yang dinyatakan, atau berakhir tanpa penanda akhir, tetap diurai menjadi
/// [`Tabel`] dengan `terpotong = true`.
pub fn urai_raw(raw: &[u8]) -> Result<Tabel, SmbiosError> {
    if raw.len() < PANJANG_KEPALA {
        return Err(SmbiosError::TerlaluPendek);
    }
    let dinyatakan = le32(raw, 4).ok_or(SmbiosError::TerlaluPendek)? as usize;
    if dinyatakan < 4 {
        return Err(SmbiosError::PanjangTidakSah);
    }
    let versi = raw.get(1..3).and_then(|v| {
        let mayor = v.first().copied()?;
        let minor = v.get(1).copied()?;
        (mayor != 0 || minor != 0).then_some((mayor, minor))
    });
    let tersedia = raw.len().saturating_sub(PANJANG_KEPALA);
    let dipakai = dinyatakan.min(tersedia);
    let tabel = raw
        .get(PANJANG_KEPALA..PANJANG_KEPALA + dipakai)
        .unwrap_or(&[]);
    let mut hasil = urai_tabel(tabel);
    hasil.versi = versi;
    if dinyatakan > tersedia {
        hasil.terpotong = true;
    }
    Ok(hasil)
}

/// Mengurai tabel struktur SMBIOS tanpa kepala.
///
/// Tidak pernah gagal: struktur yang utuh dikembalikan, sisanya ditandai
/// `terpotong`. Tabel kosong menghasilkan daftar kosong dengan `terpotong`.
pub fn urai_tabel(tabel: &[u8]) -> Tabel {
    let mut hasil = Tabel::default();
    if tabel.is_empty() {
        hasil.terpotong = true;
        return hasil;
    }
    let mut pos = 0usize;
    loop {
        if pos >= tabel.len() {
            hasil.terpotong = true;
            break;
        }
        // Butuh sedikitnya 4 bita kepala struktur: jenis, panjang, handle.
        let (Some(jenis), Some(panjang), Some(handle)) = (
            tabel.get(pos).copied(),
            tabel.get(pos + 1).copied(),
            le16(tabel, pos + 2),
        ) else {
            hasil.terpotong = true;
            break;
        };
        let panjang = usize::from(panjang);
        if panjang < 4 {
            hasil.terpotong = true;
            break;
        }
        let akhir = match pos.checked_add(panjang) {
            Some(a) => a,
            None => {
                hasil.terpotong = true;
                break;
            }
        };
        let Some(data) = tabel.get(pos..akhir) else {
            hasil.terpotong = true;
            break;
        };
        let data = data.to_vec();

        // Bagian string: string-string dipisah NUL dan ditutup NUL kedua.
        // String-set kosong ditulis sebagai dua NUL.
        let mut string: Vec<String> = Vec::new();
        let mut j = akhir;
        let mut selesai_string = false;
        if tabel.get(j) == Some(&0) && tabel.get(j + 1) == Some(&0) {
            j += 2;
            selesai_string = true;
        } else {
            loop {
                let mulai = j;
                let mut ujung = j;
                while let Some(b) = tabel.get(ujung) {
                    if *b == 0 {
                        break;
                    }
                    ujung += 1;
                }
                if ujung >= tabel.len() {
                    // String tanpa NUL penutup: data terpotong.
                    break;
                }
                let teks = tabel.get(mulai..ujung).unwrap_or(&[]);
                string.push(String::from_utf8_lossy(teks).into_owned());
                j = ujung + 1;
                match tabel.get(j) {
                    Some(0) => {
                        j += 1;
                        selesai_string = true;
                        break;
                    }
                    Some(_) => continue,
                    None => break,
                }
            }
        }
        hasil.struktur.push(Struktur {
            jenis,
            handle,
            data,
            string,
        });
        if !selesai_string {
            // String-set terpotong: struktur ini tetap dicatat bagian tetapnya,
            // tetapi tabel belum berakhir dan data hilang.
            hasil.terpotong = true;
            break;
        }
        if jenis == JENIS_AKHIR {
            hasil.berakhir = true;
            break;
        }
        pos = j;
    }
    hasil
}

impl Struktur {
    /// Bita pada offset tertentu di bagian tetap.
    pub fn bita(&self, offset: usize) -> Option<u8> {
        self.data.get(offset).copied()
    }

    /// Kata 16 bit little-endian pada offset tertentu.
    pub fn kata(&self, offset: usize) -> Option<u16> {
        le16(&self.data, offset)
    }

    /// Kata 32 bit little-endian pada offset tertentu.
    pub fn kata32(&self, offset: usize) -> Option<u32> {
        le32(&self.data, offset)
    }

    /// String yang ditunjuk indeks pada offset tertentu, sudah dipangkas.
    ///
    /// `None` bila indeks nol, di luar jangkauan, kosong, atau hanya spasi.
    pub fn teks(&self, offset: usize) -> Option<String> {
        let indeks = self.bita(offset)?;
        self.string_ke(indeks)
    }

    /// String ke-`indeks` (mulai 1) milik struktur ini.
    pub fn string_ke(&self, indeks: u8) -> Option<String> {
        if indeks == 0 {
            return None;
        }
        let i = usize::from(indeks).checked_sub(1)?;
        let teks = self.string.get(i)?.trim();
        (!teks.is_empty()).then(|| teks.to_string())
    }

    /// Benar bila struktur cukup panjang untuk memuat medan sampai `akhir`
    /// (offset akhir, tidak termasuk).
    pub fn cukup(&self, akhir: usize) -> bool {
        self.data.len() >= akhir
    }
}

/// String yang secara umum hanya penanda "tidak diisi" dari firmware.
///
/// Nilai seperti `None`, `Not Available`, atau `To Be Filled By O.E.M.` tidak
/// dilaporkan sebagai nilai; medan itu menjadi tidak tersedia dengan alasan.
pub fn penanda_kosong(teks: &str) -> bool {
    let kecil = teks.trim().to_ascii_lowercase();
    matches!(
        kecil.as_str(),
        "none"
            | "not available"
            | "not specified"
            | "to be filled by o.e.m."
            | "to be filled by oem"
            | "default string"
            | "unknown"
            | "n/a"
            | "no asset information"
            | "empty"
            | "system serial number"
            | "invalid"
            | "-"
    )
}

/// String berguna: `None` bila tidak ada, kosong, atau hanya penanda kosong.
fn teks_berguna(s: &Struktur, offset: usize) -> Option<String> {
    let teks = s.teks(offset)?;
    (!penanda_kosong(&teks)).then_some(teks)
}

/// Semua struktur dengan jenis tertentu.
pub fn semua(tabel: &Tabel, jenis: u8) -> impl Iterator<Item = &Struktur> {
    tabel.struktur.iter().filter(move |s| s.jenis == jenis)
}

/// Struktur pertama dengan jenis tertentu.
pub fn pertama(tabel: &Tabel, jenis: u8) -> Option<&Struktur> {
    semua(tabel, jenis).next()
}

/// Isi struktur tipe 0 (BIOS).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bios {
    /// Pembuat BIOS.
    pub pembuat: Option<String>,
    /// Versi BIOS.
    pub versi: Option<String>,
    /// Tanggal rilis BIOS seperti dilaporkan, biasanya `MM/DD/YYYY`.
    pub tanggal: Option<String>,
}

/// Isi struktur tipe 2 (Baseboard).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Papan {
    /// Pembuat board.
    pub pembuat: Option<String>,
    /// Nama produk board.
    pub produk: Option<String>,
    /// Versi board.
    pub versi: Option<String>,
}

/// Isi struktur tipe 4 (Processor).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prosesor {
    /// Penanda soket.
    pub soket: Option<String>,
    /// Pembuat prosesor menurut firmware.
    pub pembuat: Option<String>,
    /// Versi prosesor menurut firmware.
    pub versi: Option<String>,
    /// Kecepatan maksimum menurut firmware, MHz.
    pub maks_mhz: Option<u32>,
    /// Kecepatan saat ini menurut firmware, MHz.
    pub kini_mhz: Option<u32>,
    /// Jumlah inti.
    pub inti: Option<u16>,
    /// Jumlah thread.
    pub thread: Option<u16>,
}

/// Isi satu struktur tipe 17 (Memory Device) yang terpasang.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Memori {
    /// Penanda lokasi slot, misalnya `ChannelA-DIMM0`.
    pub lokasi: Option<String>,
    /// Penanda bank.
    pub bank: Option<String>,
    /// Kapasitas modul dalam byte.
    pub kapasitas_byte: Option<u64>,
    /// Kecepatan terdaftar (rated) dalam MT/s.
    pub kecepatan_mts: Option<u32>,
    /// Kecepatan terpasang (configured) dalam MT/s.
    pub kecepatan_terpasang_mts: Option<u32>,
    /// Jenis memori, misalnya `DDR4`.
    pub jenis: Option<String>,
    /// Pembuat modul.
    pub pembuat: Option<String>,
    /// Nomor bagian modul.
    pub nomor_bagian: Option<String>,
}

/// Isi struktur tipe 16 (Physical Memory Array).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArrayMemori {
    /// Pegangan struktur.
    pub handle: u16,
    /// Jumlah slot menurut array.
    pub jumlah_slot: Option<u16>,
}

/// Ukuran dalam MB pada medan Size tipe 17, atau ukuran diperluas di 0x1C.
///
/// `None` untuk slot kosong (ukuran 0) atau ukuran tidak diketahui.
fn kapasitas_memori(s: &Struktur) -> Option<u64> {
    let ukuran = s.kata(0x0C)?;
    if ukuran == 0 {
        return None;
    }
    if ukuran == 0xFFFF {
        return None;
    }
    if ukuran == 0x7FFF {
        let diperluas = s.kata32(0x1C)?;
        if diperluas == 0 || diperluas == 0xFFFF_FFFF {
            return None;
        }
        return Some(u64::from(diperluas) * 1024 * 1024);
    }
    Some(u64::from(ukuran) * 1024 * 1024)
}

/// Nama jenis memori menurut kode SMBIOS tipe 17.
pub fn nama_jenis_memori(kode: u8) -> Option<&'static str> {
    Some(match kode {
        0x03 => "DRAM",
        0x0F => "SDRAM",
        0x11 => "RDRAM",
        0x12 => "DDR",
        0x13 => "DDR2",
        0x14 => "DDR2 FB-DIMM",
        0x18 => "DDR3",
        0x1A => "DDR4",
        0x1B => "LPDDR",
        0x1C => "LPDDR2",
        0x1D => "LPDDR3",
        0x1E => "LPDDR4",
        0x1F => "Logical non-volatile",
        0x20 => "HBM",
        0x21 => "HBM2",
        0x22 => "DDR5",
        0x23 => "LPDDR5",
        0x24 => "HBM3",
        _ => return None,
    })
}

/// Isi struktur tipe 0, bila ada.
pub fn bios(tabel: &Tabel) -> Option<Bios> {
    let s = pertama(tabel, 0)?;
    Some(Bios {
        pembuat: teks_berguna(s, 0x04),
        versi: teks_berguna(s, 0x05),
        tanggal: teks_berguna(s, 0x08),
    })
}

/// Isi struktur tipe 2, bila ada.
pub fn papan(tabel: &Tabel) -> Option<Papan> {
    let s = pertama(tabel, 2)?;
    Some(Papan {
        pembuat: teks_berguna(s, 0x04),
        produk: teks_berguna(s, 0x05),
        versi: teks_berguna(s, 0x06),
    })
}

/// Kecepatan MHz yang masuk akal (bukan 0 dan bukan penanda tak diketahui).
fn mhz(nilai: Option<u16>) -> Option<u32> {
    let n = u32::from(nilai?);
    (n > 0 && n != 0xFFFF).then_some(n)
}

/// Isi struktur tipe 4, bila ada.
pub fn prosesor(tabel: &Tabel) -> Option<Prosesor> {
    let s = pertama(tabel, 4)?;
    let panjang = s.data.len();
    let ambil16 = |offset: usize| -> Option<u16> {
        if panjang >= offset + 2 {
            s.kata(offset)
        } else {
            None
        }
    };
    let inti_byte = s.bita(0x23).filter(|n| *n > 0 && *n != 0xFF);
    let thread_byte = s.bita(0x25).filter(|n| *n > 0 && *n != 0xFF);
    let inti = inti_byte
        .map(u16::from)
        .or_else(|| ambil16(0x28).filter(|n| *n > 0 && *n != 0xFFFF));
    let thread = thread_byte
        .map(u16::from)
        .or_else(|| ambil16(0x2C).filter(|n| *n > 0 && *n != 0xFFFF));
    Some(Prosesor {
        soket: teks_berguna(s, 0x04),
        pembuat: teks_berguna(s, 0x07),
        versi: teks_berguna(s, 0x10),
        maks_mhz: mhz(if panjang >= 0x16 { s.kata(0x14) } else { None }),
        kini_mhz: mhz(if panjang >= 0x18 { s.kata(0x16) } else { None }),
        inti,
        thread,
    })
}

/// Semua modul memori terpasang dari struktur tipe 17.
///
/// Slot kosong (Size = 0) tidak dicantumkan.
pub fn memori(tabel: &Tabel) -> Vec<Memori> {
    let mut hasil = Vec::new();
    for s in semua(tabel, 17) {
        let Some(kapasitas) = kapasitas_memori(s) else {
            continue;
        };
        let kecepatan = s
            .kata(0x15)
            .filter(|n| *n > 0 && *n != 0xFFFF)
            .map(u32::from);
        let terpasang = if s.cukup(0x22) {
            s.kata(0x20)
                .filter(|n| *n > 0 && *n != 0xFFFF)
                .map(u32::from)
        } else {
            None
        };
        let jenis = s.bita(0x12).and_then(nama_jenis_memori).map(str::to_string);
        hasil.push(Memori {
            lokasi: teks_berguna(s, 0x10),
            bank: teks_berguna(s, 0x11),
            kapasitas_byte: Some(kapasitas),
            kecepatan_mts: kecepatan,
            kecepatan_terpasang_mts: terpasang,
            jenis,
            pembuat: teks_berguna(s, 0x17),
            nomor_bagian: teks_berguna(s, 0x1A),
        });
    }
    hasil
}

/// Semua struktur tipe 16 (Physical Memory Array).
pub fn array_memori(tabel: &Tabel) -> Vec<ArrayMemori> {
    semua(tabel, 16)
        .map(|s| ArrayMemori {
            handle: s.handle,
            jumlah_slot: s.kata(0x0D).filter(|n| *n != 0xFFFF),
        })
        .collect()
}

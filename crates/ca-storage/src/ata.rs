//! Uraian data mentah ATA/SATA: IDENTIFY DEVICE, SMART READ DATA, dan SMART
//! READ THRESHOLDS.
//!
//! Modul ini murni: hanya bita mentah yang diuraikan, tanpa OS dan tanpa I/O.
//! Tata letak mengikuti AT Attachment 8 - ATA/ATAPI Command Set (ATA8-ACS):
//!
//! - IDENTIFY DEVICE (opcode `0xEC`): 512 bita, 256 kata 16 bit little-endian.
//!   Teks (serial, firmware, model) disimpan berpasangan bita terbalik per kata.
//! - SMART READ DATA (opcode `0xB0`, fitur `0xD0`): 512 bita. 30 entri atribut
//!   masing-masing 12 bita mulai bita 2, lalu status koleksi, status self-test,
//!   kapabilitas, dan checksum di bita 511.
//! - SMART READ THRESHOLDS (opcode `0xB0`, fitur `0xD1`): 512 bita. 30 entri
//!   12 bita mulai bita 2; ID atribut di bita 0 dan ambangnya di bita 1.
//!
//! Nilai yang tidak dilaporkan perangkat menjadi `None`, tidak pernah diubah
//! menjadi 0 atau angka lain.

use crate::Galat;

/// Panjang data IDENTIFY DEVICE.
pub const PANJANG_IDENTIFY: usize = 512;
/// Panjang data SMART READ DATA.
pub const PANJANG_SMART: usize = 512;
/// Panjang data SMART READ THRESHOLDS.
pub const PANJANG_AMBANG: usize = 512;

/// Opcode IDENTIFY DEVICE.
pub const PERINTAH_IDENTIFY: u8 = 0xEC;
/// Opcode induk SMART.
pub const PERINTAH_SMART: u8 = 0xB0;
/// Fitur SMART READ DATA (perintah `0xB0`).
pub const FITUR_BACA_DATA: u8 = 0xD0;
/// Fitur SMART READ THRESHOLDS (perintah `0xB0`).
pub const FITUR_BACA_AMBANG: u8 = 0xD1;
/// Ciri perintah SMART di LBA tengah (`LBA` 15:8 = `0x4F`).
pub const LBA_TENGAH_SMART: u8 = 0x4F;
/// Ciri perintah SMART di LBA tinggi (`LBA` 23:16 = `0xC2`).
pub const LBA_TINGGI_SMART: u8 = 0xC2;
/// Nilai register perangkat/kepala untuk perintah baca ini.
pub const PERANGKAT_BAKU: u8 = 0xA0;

/// Jumlah atribut dalam satu halaman SMART.
pub const JUMLAH_ATRIBUT: usize = 30;
/// Panjang satu entri atribut atau ambang.
pub const PANJANG_ENTRI: usize = 12;
/// ID atribut suhu.
pub const ID_SUHU: u8 = 0xC2;

/// Register task file satu perintah ATA baca:
/// `[fitur, jumlah sektor, LBA rendah, LBA tengah, LBA tinggi, perangkat, perintah]`.
pub type Taskfile = [u8; 7];

/// Task file IDENTIFY DEVICE.
///
/// Tidak ada fitur, satu sektor, LBA 0, perangkat 0xA0, perintah `0xEC`
/// (ATA8-ACS 7.22).
pub fn taskfile_identitas() -> Taskfile {
    [0, 1, 0, 0, 0, PERANGKAT_BAKU, PERINTAH_IDENTIFY]
}

/// Task file SMART READ DATA.
///
/// Fitur `0xD0`, satu sektor, LBA rendah 0, LBA tengah `0x4F`, LBA tinggi
/// `0xC2`, perangkat 0xA0, perintah `0xB0` (ATA8-ACS 7.53.6).
pub fn taskfile_smart_data() -> Taskfile {
    [
        FITUR_BACA_DATA,
        1,
        0,
        LBA_TENGAH_SMART,
        LBA_TINGGI_SMART,
        PERANGKAT_BAKU,
        PERINTAH_SMART,
    ]
}

/// Task file SMART READ THRESHOLDS.
///
/// Fitur `0xD1`, satu sektor, LBA rendah 0, LBA tengah `0x4F`, LBA tinggi
/// `0xC2`, perangkat 0xA0, perintah `0xB0`.
pub fn taskfile_smart_ambang() -> Taskfile {
    [
        FITUR_BACA_AMBANG,
        1,
        0,
        LBA_TENGAH_SMART,
        LBA_TINGGI_SMART,
        PERANGKAT_BAKU,
        PERINTAH_SMART,
    ]
}

/// CDB SCSI ATA PASS-THROUGH(16) untuk satu task file ATA baca.
///
/// Dipakai backend Linux (`SG_IO`) dan jalur USB SCSI pass-through (SAT,
/// INCITS 431). Bita 1: PROTOCOL 4 (PIO data-in) di bit 4:1, EXTEND 0. Bita 2:
/// T_DIR = 1 (dari perangkat), BYT_BLOK = 1 (blok 512 bita), T_LENGTH = 2
/// (memakai medan SECTOR_COUNT). Bita 3..14 mengikuti ATA16: fitur, jumlah
/// sektor, LBA rendah/tengah/tinggi, perangkat, perintah.
pub fn cdb_sat16(taskfile: &Taskfile) -> [u8; 16] {
    let [
        fitur,
        jumlah,
        lba_rendah,
        lba_tengah,
        lba_tinggi,
        perangkat,
        perintah,
    ] = *taskfile;
    [
        0x85,
        4 << 1,
        0x0E,
        0,
        fitur,
        0,
        jumlah,
        0,
        lba_rendah,
        0,
        lba_tengah,
        0,
        lba_tinggi,
        perangkat,
        perintah,
        0,
    ]
}

/// Jenis media menurut kata 217 IDENTIFY DEVICE (Nominal Media Rotation Rate).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Media {
    /// Media tanpa putaran (misalnya SSD), kata 217 = `0x0001`.
    Padat,
    /// Media berputar dengan kecepatan nominal dalam rpm (kata 217 `0x0401..=0xFFFE`).
    Putar(u32),
    /// Tidak dilaporkan atau dicadangkan.
    TidakDiketahui,
}

/// IDENTIFY DEVICE yang terurai.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identitas {
    /// Nomor seri (kata 10..19). `None` bila medan kosong.
    pub serial: Option<String>,
    /// Revisi firmware (kata 23..26). `None` bila medan kosong.
    pub firmware: Option<String>,
    /// Nama model (kata 27..46). `None` bila medan kosong.
    pub model: Option<String>,
    /// Jumlah sektor yang dapat dialamati: kata 100..103 (48 bit), cadangan
    /// kata 60..61 (28 bit) bila yang 48 bit nol.
    pub jumlah_sektor: u64,
    /// Ukuran sektor logis dalam bita: kata 117..118 × 2 bila kata 106 bit 12
    /// menyala, selain itu 512 bita (baku ATA).
    pub ukuran_sektor: u32,
    /// Nomor versi utama ATA (kata 79), bit-signifikan.
    pub versi_utama: u16,
    /// Nomor versi minor ATA (kata 80).
    pub versi_minor: u16,
    /// Kata 217 apa adanya (Nominal Media Rotation Rate).
    pub rotasi: u16,
    /// Jenis media menurut kata 217.
    pub media: Media,
    /// Kata 222: tipe transport di bit 15:12 (0 paralel, 1 serial).
    pub transport: u16,
    /// SMART didukung (kata 82 bit 0).
    pub smart_didukung: bool,
    /// SMART aktif (kata 85 bit 0).
    pub smart_aktif: bool,
    /// Alamat LBA 48 bit didukung (kata 83 bit 10).
    pub lba48: bool,
    /// Form factor nominal (kata 168 bit 3:0); `None` bila 0 (tidak dilaporkan).
    pub bentuk: Option<u8>,
}

impl Identitas {
    /// Kapasitas dalam bita: jumlah sektor × ukuran sektor logis.
    pub fn kapasitas_bita(&self) -> u128 {
        u128::from(self.jumlah_sektor) * u128::from(self.ukuran_sektor)
    }

    /// Transport serial (SATA), kata 222 bit 15:12 = 1.
    pub fn transport_serial(&self) -> bool {
        (self.transport >> 12) == 1
    }
}

/// Satu atribut SMART dari halaman SMART READ DATA.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Atribut {
    /// ID atribut (bita 0 entri).
    pub id: u8,
    /// Bendera status (bita 1..2 entri, little-endian).
    pub bendera: u16,
    /// Nilai normalisasi sekarang (bita 3).
    pub nilai: u8,
    /// Nilai normalisasi terburuk (bita 4).
    pub terburuk: u8,
    /// Nilai mentah 48 bit (bita 5..10, little-endian).
    pub mentah: u64,
}

impl Atribut {
    /// Bendera bit 0: atribut pra-gagal (pre-failure advisory).
    pub fn pra_gagal(&self) -> bool {
        self.bendera & 0x0001 != 0
    }

    /// Bendera bit 1: diperbarui selama operasi normal.
    pub fn daring(&self) -> bool {
        self.bendera & 0x0002 != 0
    }
}

/// SMART READ DATA yang terurai.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kesehatan {
    /// Revisi struktur data (bita 0..1).
    pub revisi: u16,
    /// Atribut yang terisi (ID 0 dilewati).
    pub atribut: Vec<Atribut>,
    /// Status koleksi data offline (bita 362).
    pub status_koleksi_offline: u8,
    /// Status eksekusi self-test (bita 363).
    pub status_self_test: u8,
    /// Kapabilitas koleksi offline (bita 367).
    pub kapabilitas_offline: u8,
    /// Kapabilitas SMART (bita 368..369).
    pub kapabilitas_smart: u16,
    /// Log galat didukung (bita 370 bit 0).
    pub log_galat: bool,
    /// Checksum halaman benar (jumlah semua 512 bita modulo 256 = 0).
    pub checksum_sah: bool,
}

impl Kesehatan {
    /// Atribut pertama dengan ID `id`.
    pub fn atribut(&self, id: u8) -> Option<&Atribut> {
        self.atribut.iter().find(|a| a.id == id)
    }

    /// Nilai mentah atribut `id`.
    pub fn nilai_mentah(&self, id: u8) -> Option<u64> {
        self.atribut(id).map(|a| a.mentah)
    }

    /// Suhu dalam derajat Celsius dari atribut `0xC2`.
    ///
    /// Konvensi umum perangkat: bita terendah nilai mentah adalah suhu
    /// sekarang. Nilai di luar 1..=120 dianggap tidak dilaporkan (`None`).
    pub fn suhu_c(&self) -> Option<i16> {
        let mentah = self.atribut(ID_SUHU)?.mentah;
        let suhu = i16::try_from(mentah & 0xFF).ok()?;
        (1..=120).contains(&suhu).then_some(suhu)
    }
}

/// Satu entri SMART READ THRESHOLDS.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Batas {
    /// ID atribut (bita 0 entri).
    pub id: u8,
    /// Nilai ambang (bita 1 entri).
    pub ambang: u8,
}

/// SMART READ THRESHOLDS yang terurai.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ambang {
    /// Revisi struktur data (bita 0..1).
    pub revisi: u16,
    /// Ambang yang terisi (ID 0 dilewati).
    pub daftar: Vec<Batas>,
    /// Checksum halaman benar (jumlah semua 512 bita modulo 256 = 0).
    pub checksum_sah: bool,
}

impl Ambang {
    /// Nilai ambang untuk atribut `id`.
    pub fn batas(&self, id: u8) -> Option<u8> {
        self.daftar.iter().find(|b| b.id == id).map(|b| b.ambang)
    }

    /// Atribut yang nilai normalisasinya sudah mencapai ambang.
    ///
    /// Aturan per ATA8-ACS: ambang `0x00` selalu lolos, `0xFE` tidak valid
    /// (dilewati), `0xFF` selalu gagal. Selain itu gagal bila nilai bukan nol
    /// dan `nilai <= ambang`. Hasil diurutkan menurut urutan atribut.
    pub fn gagal(&self, kesehatan: &Kesehatan) -> Vec<u8> {
        let mut hasil = Vec::new();
        for a in &kesehatan.atribut {
            let Some(ambang) = self.batas(a.id) else {
                continue;
            };
            let gagal = match ambang {
                0x00 | 0xFE => false,
                0xFF => true,
                batas => a.nilai != 0 && a.nilai <= batas,
            };
            if gagal {
                hasil.push(a.id);
            }
        }
        hasil
    }
}

/// Nama data untuk alasan galat.
const NAMA_IDENTIFY: &str = "IDENTIFY DEVICE";
/// Nama data untuk alasan galat.
const NAMA_SMART: &str = "SMART READ DATA";
/// Nama data untuk alasan galat.
const NAMA_AMBANG: &str = "SMART READ THRESHOLDS";

/// Angka 16 bit little-endian dari bita ke-`posisi`.
fn u16_le(data: &[u8], posisi: usize) -> Option<u16> {
    let potong = data.get(posisi..posisi.checked_add(2)?)?;
    let kotak: [u8; 2] = potong.try_into().ok()?;
    Some(u16::from_le_bytes(kotak))
}

/// Angka 48 bit little-endian dari bita ke-`posisi`.
fn u48_le(data: &[u8], posisi: usize) -> Option<u64> {
    let potong = data.get(posisi..posisi.checked_add(6)?)?;
    let kotak: [u8; 6] = potong.try_into().ok()?;
    let [a, b, c, d, e, f] = kotak;
    Some(u64::from_le_bytes([a, b, c, d, e, f, 0, 0]))
}

/// Nilai yang tidak didapat dari data mentah menjadi galat panjang.
fn perlu<T>(nilai: Option<T>, nama: &'static str, dapat: usize, harus: usize) -> Result<T, Galat> {
    nilai.ok_or(Galat::Panjang { nama, dapat, harus })
}

/// Teks ATA medan tetap: tiap kata 16 bit disimpan berpasangan bita terbalik.
///
/// Spasi dan NUL di ujung dipangkas; medan kosong menjadi `None`.
fn teks_ata(data: &[u8], kata_mulai: usize, jumlah_kata: usize) -> Option<String> {
    let mulai = kata_mulai.checked_mul(2)?;
    let akhir = mulai.checked_add(jumlah_kata.checked_mul(2)?)?;
    let potong = data.get(mulai..akhir)?;
    let mut bita = Vec::with_capacity(potong.len());
    for pasang in potong.as_chunks::<2>().0 {
        let [a, b] = *pasang;
        bita.push(b);
        bita.push(a);
    }
    let teks = String::from_utf8_lossy(&bita);
    let rapi = teks
        .trim_matches(|c: char| c == ' ' || c == '\0')
        .to_string();
    (!rapi.is_empty()).then_some(rapi)
}

/// Jenis media dari kata 217 (Nominal Media Rotation Rate).
fn media_dari(rotasi: u16) -> Media {
    match rotasi {
        0x0001 => Media::Padat,
        0x0401..=0xFFFE => Media::Putar(u32::from(rotasi)),
        _ => Media::TidakDiketahui,
    }
}

/// Menguraikan IDENTIFY DEVICE (512 bita).
///
/// Panjang yang salah menjadi `Galat::Panjang`; isi apa pun tidak membuat panic.
pub fn urai_identitas(data: &[u8]) -> Result<Identitas, Galat> {
    let n = data.len();
    if n != PANJANG_IDENTIFY {
        return Err(Galat::Panjang {
            nama: NAMA_IDENTIFY,
            dapat: n,
            harus: PANJANG_IDENTIFY,
        });
    }
    let kata = |indeks: usize| {
        perlu(
            u16_le(data, indeks.saturating_mul(2)),
            NAMA_IDENTIFY,
            n,
            PANJANG_IDENTIFY,
        )
    };
    let sektor48 = u64::from(kata(100)?)
        | (u64::from(kata(101)?) << 16)
        | (u64::from(kata(102)?) << 32)
        | (u64::from(kata(103)?) << 48);
    let sektor28 = u64::from(kata(60)?) | (u64::from(kata(61)?) << 16);
    let jumlah_sektor = if sektor48 != 0 { sektor48 } else { sektor28 };
    let w106 = kata(106)?;
    let ukuran_sektor = if w106 & 0x1000 != 0 {
        let kata_per_sektor = u32::from(kata(117)?) | (u32::from(kata(118)?) << 16);
        if kata_per_sektor >= 256 {
            kata_per_sektor.saturating_mul(2)
        } else {
            512
        }
    } else {
        512
    };
    let rotasi = kata(217)?;
    let bentuk = kata(168)? & 0x000F;
    Ok(Identitas {
        serial: teks_ata(data, 10, 10),
        firmware: teks_ata(data, 23, 4),
        model: teks_ata(data, 27, 20),
        jumlah_sektor,
        ukuran_sektor,
        versi_utama: kata(79)?,
        versi_minor: kata(80)?,
        rotasi,
        media: media_dari(rotasi),
        transport: kata(222)?,
        smart_didukung: kata(82)? & 0x0001 != 0,
        smart_aktif: kata(85)? & 0x0001 != 0,
        lba48: kata(83)? & 0x0400 != 0,
        bentuk: u8::try_from(bentuk).ok().filter(|b| *b != 0),
    })
}

/// Jumlah semua bita modulo 256: nol berarti checksum halaman benar.
fn checksum_sah(data: &[u8]) -> bool {
    let jumlah = data
        .iter()
        .fold(0u8, |jumlah, bita| jumlah.wrapping_add(*bita));
    jumlah == 0
}

/// Daftar atribut SMART (30 entri 12 bita mulai bita 2).
fn urai_atribut(data: &[u8], nama: &'static str, harus: usize) -> Result<Vec<Atribut>, Galat> {
    let n = data.len();
    let mut hasil = Vec::new();
    for urutan in 0..JUMLAH_ATRIBUT {
        let mulai = 2 + urutan * PANJANG_ENTRI;
        let id = perlu(data.get(mulai).copied(), nama, n, harus)?;
        if id == 0 {
            continue;
        }
        hasil.push(Atribut {
            id,
            bendera: perlu(u16_le(data, mulai + 1), nama, n, harus)?,
            nilai: perlu(data.get(mulai + 3).copied(), nama, n, harus)?,
            terburuk: perlu(data.get(mulai + 4).copied(), nama, n, harus)?,
            mentah: perlu(u48_le(data, mulai + 5), nama, n, harus)?,
        });
    }
    Ok(hasil)
}

/// Menguraikan SMART READ DATA (512 bita).
pub fn urai_kesehatan(data: &[u8]) -> Result<Kesehatan, Galat> {
    let n = data.len();
    if n != PANJANG_SMART {
        return Err(Galat::Panjang {
            nama: NAMA_SMART,
            dapat: n,
            harus: PANJANG_SMART,
        });
    }
    let atribut = urai_atribut(data, NAMA_SMART, PANJANG_SMART)?;
    Ok(Kesehatan {
        revisi: perlu(u16_le(data, 0), NAMA_SMART, n, PANJANG_SMART)?,
        atribut,
        status_koleksi_offline: perlu(data.get(362).copied(), NAMA_SMART, n, PANJANG_SMART)?,
        status_self_test: perlu(data.get(363).copied(), NAMA_SMART, n, PANJANG_SMART)?,
        kapabilitas_offline: perlu(data.get(367).copied(), NAMA_SMART, n, PANJANG_SMART)?,
        kapabilitas_smart: perlu(u16_le(data, 368), NAMA_SMART, n, PANJANG_SMART)?,
        log_galat: perlu(data.get(370).copied(), NAMA_SMART, n, PANJANG_SMART)? & 0x01 != 0,
        checksum_sah: checksum_sah(data),
    })
}

/// Daftar ambang SMART (30 entri 12 bita mulai bita 2; ambang di bita 1).
fn urai_batas(data: &[u8], nama: &'static str, harus: usize) -> Result<Vec<Batas>, Galat> {
    let n = data.len();
    let mut hasil = Vec::new();
    for urutan in 0..JUMLAH_ATRIBUT {
        let mulai = 2 + urutan * PANJANG_ENTRI;
        let id = perlu(data.get(mulai).copied(), nama, n, harus)?;
        if id == 0 {
            continue;
        }
        let ambang = perlu(data.get(mulai + 1).copied(), nama, n, harus)?;
        hasil.push(Batas { id, ambang });
    }
    Ok(hasil)
}

/// Menguraikan SMART READ THRESHOLDS (512 bita).
pub fn urai_ambang(data: &[u8]) -> Result<Ambang, Galat> {
    let n = data.len();
    if n != PANJANG_AMBANG {
        return Err(Galat::Panjang {
            nama: NAMA_AMBANG,
            dapat: n,
            harus: PANJANG_AMBANG,
        });
    }
    Ok(Ambang {
        revisi: perlu(u16_le(data, 0), NAMA_AMBANG, n, PANJANG_AMBANG)?,
        daftar: urai_batas(data, NAMA_AMBANG, PANJANG_AMBANG)?,
        checksum_sah: checksum_sah(data),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tulis_kata(data: &mut [u8], indeks: usize, nilai: u16) {
        let mulai = indeks.saturating_mul(2);
        if let Some(bagian) = data.get_mut(mulai..mulai.saturating_add(2)) {
            bagian.copy_from_slice(&nilai.to_le_bytes());
        }
    }

    fn tulis_teks_ata(data: &mut [u8], kata_mulai: usize, teks: &str, jumlah_kata: usize) {
        let panjang = jumlah_kata.saturating_mul(2);
        let mut bita = vec![b' '; panjang];
        for (urutan, c) in teks.bytes().enumerate() {
            if let Some(b) = bita.get_mut(urutan) {
                *b = c;
            }
        }
        for (urutan, pasang) in bita.as_chunks::<2>().0.iter().enumerate() {
            let [a, b] = *pasang;
            tulis_kata(data, kata_mulai + urutan, u16::from_le_bytes([b, a]));
        }
    }

    /// IDENTIFY tiruan: hanya medan yang diuji yang diisi.
    fn identify_tiruan() -> Vec<u8> {
        let mut d = vec![0u8; PANJANG_IDENTIFY];
        tulis_teks_ata(&mut d, 10, "SN-UJI-ATA-01", 10);
        tulis_teks_ata(&mut d, 23, "CAFW1.0", 4);
        tulis_teks_ata(&mut d, 27, "DISK UJI ATA", 20);
        tulis_kata(&mut d, 60, 0xFFFF);
        tulis_kata(&mut d, 61, 0x0FFF);
        tulis_kata(&mut d, 79, 0x07F0);
        tulis_kata(&mut d, 82, 0x4001);
        tulis_kata(&mut d, 83, 0x4400);
        tulis_kata(&mut d, 85, 0x4001);
        tulis_kata(&mut d, 100, 0x6030);
        tulis_kata(&mut d, 101, 0x3A38);
        tulis_kata(&mut d, 106, 0x4000);
        tulis_kata(&mut d, 168, 0x0002);
        tulis_kata(&mut d, 217, 0x1C20);
        tulis_kata(&mut d, 222, 0x1020);
        d
    }

    #[test]
    fn identify_tiruan_terurai() {
        let i = urai_identitas(&identify_tiruan()).unwrap_or_else(|e| panic!("harus terurai: {e}"));
        assert_eq!(i.serial.as_deref(), Some("SN-UJI-ATA-01"));
        assert_eq!(i.firmware.as_deref(), Some("CAFW1.0"));
        assert_eq!(i.model.as_deref(), Some("DISK UJI ATA"));
        assert_eq!(i.jumlah_sektor, 0x3A38_6030);
        assert_eq!(i.ukuran_sektor, 512);
        assert_eq!(i.kapasitas_bita(), 0x3A38_6030u128 * 512);
        assert_eq!(i.versi_utama, 0x07F0);
        assert_eq!(i.rotasi, 0x1C20);
        assert_eq!(i.media, Media::Putar(7200));
        assert_eq!(i.transport, 0x1020);
        assert!(i.transport_serial());
        assert!(i.smart_didukung);
        assert!(i.smart_aktif);
        assert!(i.lba48);
        assert_eq!(i.bentuk, Some(2));
    }

    #[test]
    fn identify_kosong_menjadi_none_bukan_teks_palsu() {
        let d = vec![0u8; PANJANG_IDENTIFY];
        let i = urai_identitas(&d).unwrap_or_else(|e| panic!("harus terurai: {e}"));
        assert_eq!(i.serial, None);
        assert_eq!(i.firmware, None);
        assert_eq!(i.model, None);
        assert_eq!(i.jumlah_sektor, 0);
        assert_eq!(i.media, Media::TidakDiketahui);
        assert_eq!(i.bentuk, None);
        assert!(!i.smart_didukung);
        assert!(!i.smart_aktif);
        assert!(!i.lba48);
        assert!(!i.transport_serial());
    }

    #[test]
    fn lba28_dipakai_bila_lba48_nol_dan_sektor_4k_dari_kata_117_118() {
        let mut d = identify_tiruan();
        tulis_kata(&mut d, 100, 0);
        tulis_kata(&mut d, 101, 0);
        tulis_kata(&mut d, 102, 0);
        tulis_kata(&mut d, 103, 0);
        tulis_kata(&mut d, 106, 0x1000);
        tulis_kata(&mut d, 117, 2048);
        tulis_kata(&mut d, 118, 0);
        let i = urai_identitas(&d).unwrap_or_else(|e| panic!("harus terurai: {e}"));
        assert_eq!(i.jumlah_sektor, 0x0FFF_FFFF);
        assert_eq!(i.ukuran_sektor, 4096);
        assert_eq!(i.kapasitas_bita(), 0x0FFF_FFFFu128 * 4096);
    }

    #[test]
    fn media_dari_kata_rotasi_sesuai_spesifikasi() {
        assert_eq!(media_dari(0x0000), Media::TidakDiketahui);
        assert_eq!(media_dari(0x0001), Media::Padat);
        assert_eq!(media_dari(0x0002), Media::TidakDiketahui);
        assert_eq!(media_dari(0x0400), Media::TidakDiketahui);
        assert_eq!(media_dari(0x0401), Media::Putar(1025));
        assert_eq!(media_dari(0x1C20), Media::Putar(7200));
        assert_eq!(media_dari(0xFFFE), Media::Putar(65534));
        assert_eq!(media_dari(0xFFFF), Media::TidakDiketahui);
    }

    #[test]
    fn panjang_salah_ditolak_tanpa_panic() {
        for panjang in [0usize, 1, 2, 511, 513, 1024] {
            let data = vec![0u8; panjang];
            assert!(matches!(
                urai_identitas(&data),
                Err(Galat::Panjang {
                    nama: "IDENTIFY DEVICE",
                    ..
                })
            ));
            assert!(matches!(
                urai_kesehatan(&data),
                Err(Galat::Panjang {
                    nama: "SMART READ DATA",
                    ..
                })
            ));
            assert!(matches!(
                urai_ambang(&data),
                Err(Galat::Panjang {
                    nama: "SMART READ THRESHOLDS",
                    ..
                })
            ));
        }
    }

    /// Data acak deterministik untuk fuzz.
    fn acak(panjang: usize, awal: u64) -> Vec<u8> {
        let mut keadaan = awal;
        let mut data = vec![0u8; panjang];
        for bita in &mut data {
            keadaan = keadaan
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            *bita = (keadaan >> 33) as u8;
        }
        data
    }

    #[test]
    fn data_terpotong_dan_sampah_tidak_panic() {
        for panjang in 0..=600usize {
            let data = acak(panjang, 0x9E37_79B9_7F4A_7C15);
            assert_eq!(urai_identitas(&data).is_ok(), panjang == PANJANG_IDENTIFY);
            assert_eq!(urai_kesehatan(&data).is_ok(), panjang == PANJANG_SMART);
            assert_eq!(urai_ambang(&data).is_ok(), panjang == PANJANG_AMBANG);
        }
        // 512 bita acak: ketiganya terurai tanpa panic.
        let data = acak(PANJANG_IDENTIFY, 0x0123_4567_89AB_CDEF);
        if let Ok(i) = urai_identitas(&data) {
            let _ = (i.kapasitas_bita(), i.media, i.transport_serial());
        } else {
            panic!("512 bita acak harus terurai sebagai IDENTIFY");
        }
        if let Ok(k) = urai_kesehatan(&data) {
            assert!(k.atribut.len() <= JUMLAH_ATRIBUT);
            let _ = k.suhu_c();
        } else {
            panic!("512 bita acak harus terurai sebagai SMART");
        }
        if urai_ambang(&data).is_err() {
            panic!("512 bita acak harus terurai sebagai ambang");
        }
        // Semua 0xFF: tetap terurai; nilai mentah 48 bit penuh.
        let semua = [0xFFu8; PANJANG_SMART];
        let k = urai_kesehatan(&semua).unwrap_or_else(|e| panic!("0xFF harus terurai: {e}"));
        assert_eq!(k.atribut.len(), JUMLAH_ATRIBUT);
        if let Some(a) = k.atribut.first() {
            assert_eq!(a.id, 0xFF);
            assert_eq!(a.mentah, 0xFFFF_FFFF_FFFF);
            assert!(a.pra_gagal());
            assert!(a.daring());
        } else {
            panic!("0xFF harus berisi atribut");
        }
        let nol = [0u8; PANJANG_SMART];
        let k = urai_kesehatan(&nol).unwrap_or_else(|e| panic!("nol harus terurai: {e}"));
        assert!(k.atribut.is_empty());
        assert_eq!(k.suhu_c(), None);
        assert!(k.checksum_sah);
    }

    #[test]
    fn checksum_halaman_menjadi_sah_hanya_bila_jumlah_nol() {
        let mut data = vec![0u8; PANJANG_SMART];
        if let Some(b) = data.get_mut(0) {
            *b = 0x10;
        }
        if let Some(b) = data.get_mut(511) {
            *b = 0xF0; // 0x10 + 0xF0 = 0x100 -> modulo 256 = 0
        }
        let k = urai_kesehatan(&data).unwrap_or_else(|e| panic!("harus terurai: {e}"));
        assert!(k.checksum_sah);
        if let Some(b) = data.get_mut(0) {
            *b = 0x11;
        }
        let k = urai_kesehatan(&data).unwrap_or_else(|e| panic!("harus terurai: {e}"));
        assert!(!k.checksum_sah);
        let a = urai_ambang(&data).unwrap_or_else(|e| panic!("harus terurai: {e}"));
        assert!(!a.checksum_sah);
    }

    #[test]
    fn ambang_gagal_mengikuti_aturan_ata() {
        let mut data = vec![0u8; PANJANG_SMART];
        let tambah = |data: &mut Vec<u8>, urutan: usize, id: u8, nilai: u8| {
            let mulai = 2 + urutan * PANJANG_ENTRI;
            if let Some(b) = data.get_mut(mulai) {
                *b = id;
            }
            if let Some(b) = data.get_mut(mulai + 3) {
                *b = nilai;
            }
        };
        tambah(&mut data, 0, 0x05, 100); // di atas ambang 36 -> lolos
        tambah(&mut data, 1, 0xC5, 0); // nilai nol -> tidak dihitung gagal
        tambah(&mut data, 2, 0xBB, 50); // ambang 0xFF -> selalu gagal
        tambah(&mut data, 3, 0xBC, 30); // ambang 0xFE -> dilewati
        tambah(&mut data, 4, 0xC7, 10); // ambang 0x00 -> selalu lolos
        let k = urai_kesehatan(&data).unwrap_or_else(|e| panic!("harus terurai: {e}"));

        let mut a = vec![0u8; PANJANG_AMBANG];
        let ambang = |a: &mut Vec<u8>, urutan: usize, id: u8, nilai: u8| {
            let mulai = 2 + urutan * PANJANG_ENTRI;
            if let Some(b) = a.get_mut(mulai) {
                *b = id;
            }
            if let Some(b) = a.get_mut(mulai + 1) {
                *b = nilai;
            }
        };
        ambang(&mut a, 0, 0x05, 36);
        ambang(&mut a, 1, 0xC5, 0x20);
        ambang(&mut a, 2, 0xBB, 0xFF);
        ambang(&mut a, 3, 0xBC, 0xFE);
        ambang(&mut a, 4, 0xC7, 0x00);
        let t = urai_ambang(&a).unwrap_or_else(|e| panic!("harus terurai: {e}"));
        assert_eq!(t.batas(0x05), Some(36));
        assert_eq!(t.batas(0x09), None);
        assert_eq!(t.gagal(&k), vec![0xBB]);
    }

    #[test]
    fn taskfile_hanya_perintah_baca_ata() {
        assert_eq!(taskfile_identitas(), [0, 1, 0, 0, 0, 0xA0, 0xEC]);
        assert_eq!(taskfile_smart_data(), [0xD0, 1, 0, 0x4F, 0xC2, 0xA0, 0xB0]);
        assert_eq!(
            taskfile_smart_ambang(),
            [0xD1, 1, 0, 0x4F, 0xC2, 0xA0, 0xB0]
        );
        // Semua perintah yang bisa dibentuk modul ini hanya baca.
        for tf in [
            taskfile_identitas(),
            taskfile_smart_data(),
            taskfile_smart_ambang(),
        ] {
            let perintah = tf.get(6).copied().unwrap_or(0);
            assert!(matches!(perintah, PERINTAH_IDENTIFY | PERINTAH_SMART));
        }
        assert_eq!(PERINTAH_IDENTIFY, 0xEC);
        assert_eq!(PERINTAH_SMART, 0xB0);
        assert_eq!(FITUR_BACA_DATA, 0xD0);
        assert_eq!(FITUR_BACA_AMBANG, 0xD1);
        assert_eq!(LBA_TENGAH_SMART, 0x4F);
        assert_eq!(LBA_TINGGI_SMART, 0xC2);
        assert_eq!(JUMLAH_ATRIBUT * PANJANG_ENTRI, 360);
    }
}

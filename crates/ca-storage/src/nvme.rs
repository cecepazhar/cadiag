//! Uraian data mentah NVMe: Identify Controller dan SMART/Health Information
//! log.
//!
//! Modul ini murni: hanya bita mentah yang diuraikan, tanpa OS, tanpa I/O.
//! Tata letak mengikuti NVM Express Base Specification 1.4:
//!
//! - Identify Controller (Gambar 249), 4096 bita.
//! - SMART/Health Information Log (LID `0x02`, Gambar 207), 512 bita.
//!
//! Nilai yang tidak dilaporkan pengendali (suhu 0 K, sensor bernilai 0) menjadi
//! `None`, tidak pernah diubah menjadi 0 derajat atau angka lain.

use crate::Galat;

/// Panjang Identify Controller.
pub const PANJANG_IDENTIFY: usize = 4096;
/// Panjang SMART/Health Information log.
pub const PANJANG_HEALTH: usize = 512;

/// Satu satuan Data Units Read/Written: 1000 unit × 512 bita.
pub const BITA_PER_UNIT: u128 = 512_000;

/// Opcode perintah Admin Identify.
pub const OPCODE_IDENTIFY: u64 = 0x06;
/// Opcode perintah Admin Get Log Page.
pub const OPCODE_GET_LOG_PAGE: u64 = 0x02;
/// CNS 0x01: Identify Controller.
pub const CNS_CONTROLLER: u32 = 0x01;
/// LID 0x02: SMART/Health Information.
pub const LID_HEALTH: u32 = 0x02;
/// NSID untuk log tingkat pengendali (bukan log per namespace).
pub const NSID_PENGENDALI: u32 = 0xFFFF_FFFF;

/// `cdw10` perintah Identify Controller: CNS di bit 7:0, CNTID (0) di bit 31:16.
pub fn cdw10_identify() -> u32 {
    CNS_CONTROLLER
}

/// `cdw10` perintah Get Log Page SMART/Health: LID di bit 7:0, NUMDL (jumlah
/// DWORD − 1) di bit 31:16.
pub fn cdw10_log_health() -> u32 {
    const NUMD: u32 = (PANJANG_HEALTH / 4) as u32 - 1;
    (NUMD << 16) | LID_HEALTH
}

/// Identify Controller yang terurai.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identitas {
    /// PCI Vendor ID (bita 0..2).
    pub vendor_id: u16,
    /// PCI Subsystem Vendor ID (bita 2..4).
    pub sub_vendor_id: u16,
    /// Nomor seri (bita 4..24). `None` bila medan kosong.
    pub serial: Option<String>,
    /// Nama model (bita 24..64). `None` bila medan kosong.
    pub model: Option<String>,
    /// Revisi firmware (bita 64..72). `None` bila medan kosong.
    pub firmware: Option<String>,
    /// Versi NVMe yang didukung (bita 80..84): (mayor, minor, tersier).
    pub versi: (u16, u16, u16),
    /// WCTEMP: ambang suhu peringatan, kelvin (bita 266..268).
    pub suhu_peringatan_k: Option<u16>,
    /// CCTEMP: ambang suhu kritis, kelvin (bita 268..270).
    pub suhu_kritis_k: Option<u16>,
}

impl Identitas {
    /// Ambang suhu peringatan dalam derajat Celsius.
    pub fn suhu_peringatan_c(&self) -> Option<i32> {
        self.suhu_peringatan_k.map(|k| i32::from(k) - 273)
    }

    /// Ambang suhu kritis dalam derajat Celsius.
    pub fn suhu_kritis_c(&self) -> Option<i32> {
        self.suhu_kritis_k.map(|k| i32::from(k) - 273)
    }
}

/// SMART/Health Information log yang terurai.
///
/// Semua medan berasal dari satu halaman 512 bita yang dibaca utuh, jadi
/// tidak ada medan terpisah yang bisa gagal; bila halaman gagal dibaca atau
/// panjangnya salah, seluruh nilai tidak tersedia dengan alasan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kesehatan {
    /// Critical Warning (bita 0): bitfield peringatan kritis.
    pub peringatan_kritis: u8,
    /// Composite Temperature, kelvin (bita 1..3). `None` bila 0 (tidak dilaporkan).
    pub suhu_k: Option<u16>,
    /// Available Spare, persen (bita 3).
    pub cadangan_tersedia: u8,
    /// Available Spare Threshold, persen (bita 4).
    pub ambang_cadangan: u8,
    /// Percentage Used, persen (bita 5).
    pub persentase_terpakai: u8,
    /// Data Units Read (bita 32..48), satuan 1000 × 512 bita.
    pub unit_baca: u128,
    /// Data Units Written (bita 48..64), satuan 1000 × 512 bita.
    pub unit_tulis: u128,
    /// Host Read Commands (bita 64..80).
    pub perintah_baca: u128,
    /// Host Write Commands (bita 80..96).
    pub perintah_tulis: u128,
    /// Controller Busy Time, menit (bita 96..112).
    pub menit_sibuk: u128,
    /// Power Cycles (bita 112..128).
    pub siklus_daya: u128,
    /// Power On Hours (bita 128..144).
    pub jam_nyala: u128,
    /// Unsafe Shutdowns (bita 144..160).
    pub mati_tak_aman: u128,
    /// Media and Data Integrity Errors (bita 160..176).
    pub galat_media: u128,
    /// Number of Error Information Log Entries (bita 176..192).
    pub entri_galat: u128,
    /// Warning Composite Temperature Time, menit (bita 192..196).
    pub menit_suhu_peringatan: u32,
    /// Critical Composite Temperature Time, menit (bita 196..200).
    pub menit_suhu_kritis: u32,
    /// Temperature Sensor 1..8 yang dilaporkan (bita 200..218), kelvin.
    /// Sensor bernilai 0 berarti tidak ada dan tidak dimasukkan.
    pub sensor_k: Vec<u16>,
}

impl Kesehatan {
    /// Suhu komposit dalam derajat Celsius.
    pub fn suhu_c(&self) -> Option<i32> {
        self.suhu_k.map(|k| i32::from(k) - 273)
    }

    /// Jumlah bita yang dibaca host (Data Units Read × 1000 × 512 bita).
    pub fn bita_terbaca(&self) -> u128 {
        self.unit_baca.saturating_mul(BITA_PER_UNIT)
    }

    /// Jumlah bita yang ditulis host (Data Units Written × 1000 × 512 bita).
    pub fn bita_tertulis(&self) -> u128 {
        self.unit_tulis.saturating_mul(BITA_PER_UNIT)
    }
}

/// Angka 16 bit little-endian dari bita ke-`posisi`.
fn u16_le(data: &[u8], posisi: usize) -> Option<u16> {
    let potong = data.get(posisi..posisi.checked_add(2)?)?;
    let kotak: [u8; 2] = potong.try_into().ok()?;
    Some(u16::from_le_bytes(kotak))
}

/// Angka 32 bit little-endian dari bita ke-`posisi`.
fn u32_le(data: &[u8], posisi: usize) -> Option<u32> {
    let potong = data.get(posisi..posisi.checked_add(4)?)?;
    let kotak: [u8; 4] = potong.try_into().ok()?;
    Some(u32::from_le_bytes(kotak))
}

/// Angka 128 bit little-endian dari bita ke-`posisi`.
fn u128_le(data: &[u8], posisi: usize) -> Option<u128> {
    let potong = data.get(posisi..posisi.checked_add(16)?)?;
    let kotak: [u8; 16] = potong.try_into().ok()?;
    Some(u128::from_le_bytes(kotak))
}

/// Nilai yang tidak didapat dari data mentah menjadi galat panjang.
fn perlu<T>(nilai: Option<T>, nama: &'static str, dapat: usize, harus: usize) -> Result<T, Galat> {
    nilai.ok_or(Galat::Panjang { nama, dapat, harus })
}

/// Teks ASCII medan tetap: dipangkas spasi dan NUL di ujung.
///
/// Bita di luar ASCII dicetak sebagai pengganti oleh `from_utf8_lossy` supaya
/// isi yang aneh tidak membuat perangkat gagal dibaca. Medan kosong atau
/// seluruhnya spasi menjadi `None`.
fn teks(data: &[u8], posisi: usize, panjang: usize) -> Option<String> {
    let akhir = posisi.checked_add(panjang)?;
    let potong = data.get(posisi..akhir)?;
    let teks = String::from_utf8_lossy(potong);
    let rapi = teks
        .trim_matches(|c: char| c == ' ' || c == '\0')
        .to_string();
    (!rapi.is_empty()).then_some(rapi)
}

/// Nama data untuk alasan galat.
const NAMA_IDENTIFY: &str = "Identify Controller";
/// Nama data untuk alasan galat.
const NAMA_HEALTH: &str = "SMART/Health log";

/// Menguraikan Identify Controller (4096 bita).
///
/// Panjang yang salah menjadi `Galat::Panjang`; tidak ada panic untuk isi apa pun.
pub fn urai_identitas(data: &[u8]) -> Result<Identitas, Galat> {
    if data.len() != PANJANG_IDENTIFY {
        return Err(Galat::Panjang {
            nama: NAMA_IDENTIFY,
            dapat: data.len(),
            harus: PANJANG_IDENTIFY,
        });
    }
    let n = data.len();
    let ver = perlu(u32_le(data, 80), NAMA_IDENTIFY, n, PANJANG_IDENTIFY)?;
    let mayor = u16::try_from((ver >> 16) & 0xFFFF).unwrap_or(0);
    let minor = u16::try_from((ver >> 8) & 0xFF).unwrap_or(0);
    let tersier = u16::try_from(ver & 0xFF).unwrap_or(0);
    let peringatan = perlu(u16_le(data, 266), NAMA_IDENTIFY, n, PANJANG_IDENTIFY)?;
    let kritis = perlu(u16_le(data, 268), NAMA_IDENTIFY, n, PANJANG_IDENTIFY)?;
    Ok(Identitas {
        vendor_id: perlu(u16_le(data, 0), NAMA_IDENTIFY, n, PANJANG_IDENTIFY)?,
        sub_vendor_id: perlu(u16_le(data, 2), NAMA_IDENTIFY, n, PANJANG_IDENTIFY)?,
        serial: teks(data, 4, 20),
        model: teks(data, 24, 40),
        firmware: teks(data, 64, 8),
        versi: (mayor, minor, tersier),
        suhu_peringatan_k: (peringatan > 0).then_some(peringatan),
        suhu_kritis_k: (kritis > 0).then_some(kritis),
    })
}

/// Menguraikan SMART/Health Information log (512 bita).
///
/// Panjang yang salah menjadi `Galat::Panjang`; tidak ada panic untuk isi apa pun.
pub fn urai_kesehatan(data: &[u8]) -> Result<Kesehatan, Galat> {
    if data.len() != PANJANG_HEALTH {
        return Err(Galat::Panjang {
            nama: NAMA_HEALTH,
            dapat: data.len(),
            harus: PANJANG_HEALTH,
        });
    }
    let n = data.len();
    let mut sensor_k = Vec::new();
    for urutan in 0..8usize {
        let posisi = 200 + urutan * 2;
        let k = perlu(u16_le(data, posisi), NAMA_HEALTH, n, PANJANG_HEALTH)?;
        // Nilai 0 berarti sensor tidak ada menurut spesifikasi.
        if k > 0 {
            sensor_k.push(k);
        }
    }
    let suhu = perlu(u16_le(data, 1), NAMA_HEALTH, n, PANJANG_HEALTH)?;
    Ok(Kesehatan {
        peringatan_kritis: perlu(data.first().copied(), NAMA_HEALTH, n, PANJANG_HEALTH)?,
        suhu_k: (suhu > 0).then_some(suhu),
        cadangan_tersedia: perlu(data.get(3).copied(), NAMA_HEALTH, n, PANJANG_HEALTH)?,
        ambang_cadangan: perlu(data.get(4).copied(), NAMA_HEALTH, n, PANJANG_HEALTH)?,
        persentase_terpakai: perlu(data.get(5).copied(), NAMA_HEALTH, n, PANJANG_HEALTH)?,
        unit_baca: perlu(u128_le(data, 32), NAMA_HEALTH, n, PANJANG_HEALTH)?,
        unit_tulis: perlu(u128_le(data, 48), NAMA_HEALTH, n, PANJANG_HEALTH)?,
        perintah_baca: perlu(u128_le(data, 64), NAMA_HEALTH, n, PANJANG_HEALTH)?,
        perintah_tulis: perlu(u128_le(data, 80), NAMA_HEALTH, n, PANJANG_HEALTH)?,
        menit_sibuk: perlu(u128_le(data, 96), NAMA_HEALTH, n, PANJANG_HEALTH)?,
        siklus_daya: perlu(u128_le(data, 112), NAMA_HEALTH, n, PANJANG_HEALTH)?,
        jam_nyala: perlu(u128_le(data, 128), NAMA_HEALTH, n, PANJANG_HEALTH)?,
        mati_tak_aman: perlu(u128_le(data, 144), NAMA_HEALTH, n, PANJANG_HEALTH)?,
        galat_media: perlu(u128_le(data, 160), NAMA_HEALTH, n, PANJANG_HEALTH)?,
        entri_galat: perlu(u128_le(data, 176), NAMA_HEALTH, n, PANJANG_HEALTH)?,
        menit_suhu_peringatan: perlu(u32_le(data, 192), NAMA_HEALTH, n, PANJANG_HEALTH)?,
        menit_suhu_kritis: perlu(u32_le(data, 196), NAMA_HEALTH, n, PANJANG_HEALTH)?,
        sensor_k,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Identify tiruan: hanya medan yang diuji yang diisi.
    fn identify_tiruan() -> Vec<u8> {
        let mut d = vec![0u8; PANJANG_IDENTIFY];
        if let Some(b) = d.get_mut(..2) {
            b.copy_from_slice(&0x1cc1u16.to_le_bytes());
        }
        if let Some(b) = d.get_mut(4..24) {
            b.copy_from_slice(b"SN-UJI-001          ");
        }
        if let Some(b) = d.get_mut(24..64) {
            b.copy_from_slice(b"DISK UJI NVME                           ");
        }
        if let Some(b) = d.get_mut(64..72) {
            b.copy_from_slice(b"FW1.2.3 ");
        }
        if let Some(b) = d.get_mut(80..84) {
            b.copy_from_slice(&0x0001_0300u32.to_le_bytes());
        }
        if let Some(b) = d.get_mut(266..268) {
            b.copy_from_slice(&348u16.to_le_bytes());
        }
        if let Some(b) = d.get_mut(268..270) {
            b.copy_from_slice(&353u16.to_le_bytes());
        }
        d
    }

    #[test]
    fn identify_tiruan_terurai() {
        let i = urai_identitas(&identify_tiruan()).unwrap_or_else(|e| panic!("harus terurai: {e}"));
        assert_eq!(i.vendor_id, 0x1cc1);
        assert_eq!(i.serial.as_deref(), Some("SN-UJI-001"));
        assert_eq!(i.model.as_deref(), Some("DISK UJI NVME"));
        assert_eq!(i.firmware.as_deref(), Some("FW1.2.3"));
        assert_eq!(i.versi, (1, 3, 0));
        assert_eq!(i.suhu_peringatan_k, Some(348));
        assert_eq!(i.suhu_kritis_k, Some(353));
        assert_eq!(i.suhu_peringatan_c(), Some(75));
        assert_eq!(i.suhu_kritis_c(), Some(80));
    }

    #[test]
    fn identitas_kosong_menjadi_none_bukan_teks_palsu() {
        let mut d = identify_tiruan();
        // Medan model diisi spasi semua: pengendali tidak mengisi model.
        if let Some(b) = d.get_mut(24..64) {
            b.copy_from_slice(b"                                        ");
        }
        // WCTEMP/CCTEMP 0 berarti tidak dilaporkan.
        if let Some(b) = d.get_mut(266..270) {
            b.copy_from_slice(&[0, 0, 0, 0]);
        }
        let i = urai_identitas(&d).unwrap_or_else(|e| panic!("harus terurai: {e}"));
        assert_eq!(i.model, None);
        assert_eq!(i.suhu_peringatan_k, None);
        assert_eq!(i.suhu_kritis_k, None);
        assert_eq!(i.suhu_peringatan_c(), None);
    }

    #[test]
    fn panjang_salah_ditolak_tanpa_panic() {
        for panjang in [0usize, 1, 511, 4095, 4097, 8192] {
            let data = vec![0u8; panjang];
            assert!(matches!(
                urai_identitas(&data),
                Err(Galat::Panjang {
                    nama: "Identify Controller",
                    ..
                })
            ));
        }
        for panjang in [0usize, 1, 511, 513, 1024] {
            let data = vec![0u8; panjang];
            assert!(matches!(
                urai_kesehatan(&data),
                Err(Galat::Panjang {
                    nama: "SMART/Health log",
                    ..
                })
            ));
        }
    }

    #[test]
    fn health_terpotong_dan_sampah_tidak_panic() {
        // Data acak deterministik untuk semua panjang 0..=600.
        let mut keadaan: u64 = 0x9E37_79B9_7F4A_7C15;
        let mut acak = |panjang: usize| -> Vec<u8> {
            let mut data = vec![0u8; panjang];
            for bita in &mut data {
                keadaan = keadaan
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                *bita = (keadaan >> 33) as u8;
            }
            data
        };
        for panjang in 0..=600usize {
            let data = acak(panjang);
            assert_eq!(urai_kesehatan(&data).is_ok(), panjang == PANJANG_HEALTH);
            assert!(urai_identitas(&data).is_err());
        }
        // Identify berukuran tepat dengan isi acak: terurai tanpa panic.
        let data = acak(PANJANG_IDENTIFY);
        if let Ok(i) = urai_identitas(&data) {
            let _ = (i.versi, i.suhu_kritis_c());
        } else {
            panic!("4096 bita acak harus terurai");
        }
        // Semua bit menyala: tetap terurai, peringatan kritis 0xFF.
        let semua = [0xFFu8; PANJANG_HEALTH];
        if let Ok(k) = urai_kesehatan(&semua) {
            assert_eq!(k.peringatan_kritis, 0xFF);
            assert_eq!(k.persentase_terpakai, 0xFF);
            assert_eq!(k.unit_baca, u128::MAX);
            assert_eq!(k.unit_tulis, u128::MAX);
            assert_eq!(k.sensor_k.len(), 8);
            assert_eq!(k.bita_terbaca(), u128::MAX);
        } else {
            panic!("512 bita 0xFF harus terurai");
        }
        // Halaman berisi nol: suhu dan sensor tidak dilaporkan, bukan 0 derajat.
        let nol = [0u8; PANJANG_HEALTH];
        if let Ok(k) = urai_kesehatan(&nol) {
            assert_eq!(k.suhu_k, None);
            assert_eq!(k.suhu_c(), None);
            assert!(k.sensor_k.is_empty());
        } else {
            panic!("512 bita nol harus terurai");
        }
    }

    #[test]
    fn perintah_admin_cdw10_sesuai_spesifikasi() {
        // Identify: CNS 0x01 di bit 7:0.
        assert_eq!(cdw10_identify(), 0x0000_0001);
        // Get Log Page: LID 0x02 di bit 7:0, NUMDL 127 di bit 31:16.
        assert_eq!(cdw10_log_health(), 0x007F_0002);
        assert_eq!(PANJANG_HEALTH / 4 - 1, 127);
    }
}

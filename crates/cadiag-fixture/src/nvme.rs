//! Data mentah NVMe: Identify Controller (4096 bita) dan SMART/Health log
//! (512 bita).
//!
//! Identify Controller tidak punya checksum, jadi penyamaran hanya mengganti
//! nomor seri dengan teks sintetis yang sama panjang; offset medan lain tidak
//! bergeser. Health log tidak memuat pengenal PC, tetapi tetap diperiksa
//! panjangnya.

use crate::anon::{self, AWALAN_SERIAL, Jenis, PengenalSet};
use crate::galat::FixtureError;

/// Panjang Identify Controller.
pub const PANJANG_IDENTIFY: usize = 4096;
/// Panjang SMART/Health Information log.
pub const PANJANG_HEALTH: usize = 512;
/// Letak nomor seri di Identify Controller.
pub const OFFSET_SN: usize = 4;
/// Panjang medan nomor seri.
pub const PANJANG_SN: usize = 20;

/// Hasil penyamaran Identify Controller.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LaporanNvme {
    /// Panjang data.
    pub panjang: usize,
    /// Jumlah nomor seri yang diganti.
    pub serial: usize,
}

/// Teks medan 20 bita, dipangkas spasi dan NUL di ujung.
fn ambil_sn(data: &[u8]) -> Option<String> {
    let mentah = data.get(OFFSET_SN..OFFSET_SN + PANJANG_SN)?;
    let teks = String::from_utf8_lossy(mentah).to_string();
    Some(
        teks.trim_matches(|c: char| c == ' ' || c == '\0')
            .to_string(),
    )
}

/// Menyamarkan nomor seri di Identify Controller.
pub fn samarkan_identify(
    data: &mut [u8],
    ids: &mut PengenalSet,
) -> Result<LaporanNvme, FixtureError> {
    if data.len() != PANJANG_IDENTIFY {
        return Err(FixtureError::NvmePanjang(data.len()));
    }
    let mut laporan = LaporanNvme {
        panjang: data.len(),
        serial: 0,
    };
    let asli = match ambil_sn(data) {
        Some(x) => x,
        None => return Ok(laporan),
    };
    if asli.is_empty() || anon::umum(&asli) {
        return Ok(laporan);
    }
    let baru = anon::teks_sintetis(Jenis::Serial, &asli);
    if baru.len() != asli.len() {
        return Ok(laporan);
    }
    if let Some(tujuan) = data.get_mut(OFFSET_SN..OFFSET_SN + asli.len()) {
        tujuan.copy_from_slice(baru.as_bytes());
        ids.tambah(Jenis::Serial, &asli);
        laporan.serial += 1;
    }
    Ok(laporan)
}

/// Memeriksa Identify Controller yang sudah disamarkan.
pub fn periksa_identify(data: &[u8]) -> Result<LaporanNvme, FixtureError> {
    if data.len() != PANJANG_IDENTIFY {
        return Err(FixtureError::NvmePanjang(data.len()));
    }
    let mut laporan = LaporanNvme {
        panjang: data.len(),
        serial: 0,
    };
    if let Some(asli) = ambil_sn(data)
        && !asli.is_empty()
        && !anon::umum(&asli)
    {
        if !asli.starts_with(AWALAN_SERIAL) {
            return Err(FixtureError::BelumDisamarkan {
                apa: "nomor seri NVMe",
            });
        }
        laporan.serial += 1;
    }
    Ok(laporan)
}

/// Memeriksa panjang SMART/Health log.
pub fn periksa_health(data: &[u8]) -> Result<usize, FixtureError> {
    if data.len() != PANJANG_HEALTH {
        return Err(FixtureError::NvmePanjang(data.len()));
    }
    Ok(data.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identify_uji() -> Vec<u8> {
        let mut d = vec![0u8; PANJANG_IDENTIFY];
        if let Some(v) = d.get_mut(..2) {
            v.copy_from_slice(&0x1cc1u16.to_le_bytes());
        }
        if let Some(s) = d.get_mut(OFFSET_SN..OFFSET_SN + PANJANG_SN) {
            s.copy_from_slice(b"NVME01234567        ");
        }
        if let Some(m) = d.get_mut(24..64) {
            m.copy_from_slice(b"ADATA SX8200PNP                         ");
        }
        d
    }

    #[test]
    fn serial_nvme_diganti_sama_panjang() {
        let asli = identify_uji();
        let mut d = asli.clone();
        let mut ids = PengenalSet::new();
        let Ok(lap) = samarkan_identify(&mut d, &mut ids) else {
            panic!("penyamaran harus jalan");
        };
        assert_eq!(d.len(), PANJANG_IDENTIFY);
        assert_eq!(lap.serial, 1);
        let sn = ambil_sn(&d).unwrap_or_default();
        assert_eq!(sn.len(), 12);
        assert!(sn.starts_with(AWALAN_SERIAL));
        assert_eq!(d.get(24..64), asli.get(24..64), "model tidak berubah");
        assert!(periksa_identify(&d).is_ok());
        assert!(periksa_identify(&asli).is_err());
        assert_eq!(ids.residu(&[d.as_slice()]), 0);
    }

    #[test]
    fn panjang_salah_ditolak() {
        let mut d = vec![0u8; 512];
        let mut ids = PengenalSet::new();
        assert!(matches!(
            samarkan_identify(&mut d, &mut ids),
            Err(FixtureError::NvmePanjang(512))
        ));
        assert!(periksa_health(&[0u8; 100]).is_err());
        assert!(periksa_health(&[0u8; 512]).is_ok());
    }
}

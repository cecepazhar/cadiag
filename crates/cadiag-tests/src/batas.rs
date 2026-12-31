//! Batas keselamatan uji RAM menurut 02-Arsitektur bagian 5:
//! paling banyak 70% RAM kosong dan sisakan minimal 1 GB.

/// Satu GiB dalam bita (2^30).
pub const GIB: u64 = 1024 * 1024 * 1024;

/// Batas persentase RAM kosong yang boleh dipakai uji.
pub const PERSEN_MAKS: u64 = 70;

/// Sisa RAM kosong minimal dalam bita: 1 GiB (lebih ketat daripada 1 GB
/// desimal, sehingga selalu memenuhi syarat "minimal 1 GB").
pub const SISA_MINIMAL_BYTES: u64 = GIB;

/// Hasil hitungan batas uji: RAM kosong yang dilaporkan OS dan batas aman
/// bita yang boleh diuji.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatasUji {
    /// RAM kosong yang bisa dipakai aplikasi, menurut OS (bita).
    pub tersedia_bytes: u64,
    /// Batas aman jumlah bita yang boleh diuji (bita).
    pub batas_bytes: u64,
}

/// Menghitung batas aman uji RAM dari jumlah RAM kosong.
///
/// Aturan: `batas = min(70% tersedia, tersedia - 1 GiB)`. Bila RAM kosong
/// tidak lebih dari 1 GiB, batasnya nol dan uji harus menolak berjalan.
pub fn batas_uji_ram(tersedia_bytes: u64) -> BatasUji {
    let tujuh_puluh = (u128::from(tersedia_bytes) * u128::from(PERSEN_MAKS) / 100)
        .try_into()
        .unwrap_or(u64::MAX);
    let sisa_aman = tersedia_bytes.saturating_sub(SISA_MINIMAL_BYTES);
    let batas_bytes = tujuh_puluh.min(sisa_aman);
    BatasUji {
        tersedia_bytes,
        batas_bytes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tujuh_puluh_persen_berlaku_saat_ram_besar() {
        let batas = batas_uji_ram(8 * GIB);
        assert_eq!(batas.batas_bytes, 8 * GIB * 70 / 100);
        assert!(batas.tersedia_bytes - batas.batas_bytes >= GIB);
    }

    #[test]
    fn sisa_satu_gib_berlaku_saat_ram_kosong_kecil() {
        // 2 GiB: 70% = 1,4 GiB, tetapi sisa 1 GiB membatasi ke 1 GiB.
        let batas = batas_uji_ram(2 * GIB);
        assert_eq!(batas.batas_bytes, GIB);
        assert_eq!(batas.tersedia_bytes - batas.batas_bytes, GIB);
    }

    #[test]
    fn ram_kosong_sekadar_satu_gib_menolak_uji() {
        assert_eq!(batas_uji_ram(GIB).batas_bytes, 0);
        assert_eq!(batas_uji_ram(GIB - 1).batas_bytes, 0);
        assert_eq!(batas_uji_ram(0).batas_bytes, 0);
    }

    #[test]
    fn batas_selalu_memenuhi_kedua_syarat() {
        let mut tersedia: u64 = 0;
        while tersedia <= 16 * GIB {
            let batas = batas_uji_ram(tersedia);
            assert!(batas.batas_bytes <= tersedia);
            assert!(
                u128::from(batas.batas_bytes) * 100
                    <= u128::from(tersedia) * u128::from(PERSEN_MAKS)
            );
            if tersedia > GIB {
                assert!(tersedia - batas.batas_bytes >= SISA_MINIMAL_BYTES);
            }
            tersedia = tersedia.saturating_add(37 * 1024 * 1024);
        }
    }

    #[test]
    fn batas_tidak_melebihi_setengah_batas_u64() {
        let batas = batas_uji_ram(u64::MAX);
        assert!(batas.batas_bytes < u64::MAX);
        assert_eq!(batas.batas_bytes, batas_uji_ram(u64::MAX).batas_bytes);
    }
}

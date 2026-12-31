//! Utilitas heksadesimal kecil untuk penyimpanan agen.
//!
//! Hanya huruf kecil; dipakai oleh berkas konfigurasi, kunci, dan antrean.

use crate::galat::GalatAgen;

fn digit(bita: u8) -> Option<u8> {
    match bita {
        b'0'..=b'9' => Some(bita - b'0'),
        b'a'..=b'f' => Some(bita - b'a' + 10),
        _ => None,
    }
}

/// Mengubah bita menjadi heksadesimal huruf kecil.
pub(crate) fn ke_hex(data: &[u8]) -> String {
    use std::fmt::Write;
    let mut hasil = String::with_capacity(data.len().saturating_mul(2));
    for bita in data {
        let _ = write!(hasil, "{bita:02x}");
    }
    hasil
}

/// Mengurai heksadesimal huruf kecil dengan panjang genap.
pub(crate) fn dari_hex(teks: &str) -> Result<Vec<u8>, GalatAgen> {
    if !teks.len().is_multiple_of(2) {
        return Err(GalatAgen::Data(
            "heksadesimal harus berpanjang genap".to_string(),
        ));
    }
    let mut hasil = Vec::with_capacity(teks.len() / 2);
    let mut iter = teks.bytes();
    while let Some(tinggi) = iter.next() {
        let rendah = iter
            .next()
            .ok_or_else(|| GalatAgen::Data("heksadesimal terpotong".to_string()))?;
        let atas = digit(tinggi)
            .ok_or_else(|| GalatAgen::Data(format!("digit heksadesimal tidak sah: {tinggi}")))?;
        let bawah = digit(rendah)
            .ok_or_else(|| GalatAgen::Data(format!("digit heksadesimal tidak sah: {rendah}")))?;
        hasil.push((atas << 4) | bawah);
    }
    Ok(hasil)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heks_bolak_balik_dan_menolak_teks_rusak() {
        assert_eq!(ke_hex(&[0, 15, 16, 255]), "000f10ff");
        assert_eq!(dari_hex("000f10ff").ok(), Some(vec![0, 15, 16, 255]));
        assert!(dari_hex("abc").is_err());
        assert!(dari_hex("zz").is_err());
        assert!(dari_hex("AB").is_err());
    }
}

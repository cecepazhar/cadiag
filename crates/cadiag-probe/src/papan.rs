//! Bagian board dan BIOS: pembuat, nama, versi board; pembuat, versi, dan
//! tanggal BIOS. Semua dari tabel SMBIOS tipe 2 dan tipe 0 yang diurai sendiri.

use cadiag_model::{Board, Reason, Value};

use crate::nilai::{alasan, sumber};
use crate::smbios::{self, Tabel};
use crate::tabel;

/// Sumber board.
const SUMBER_PAPAN: &str = "SMBIOS tipe 2 (Baseboard)";
/// Sumber BIOS.
const SUMBER_BIOS: &str = "SMBIOS tipe 0 (BIOS Information)";

/// Membaca bagian board dan BIOS.
pub fn baca_papan() -> Result<Board, Reason> {
    let tabel = tabel::smbios()?;
    papan_dari(&tabel)
}

/// Menyusun bagian board dari tabel SMBIOS yang sudah terurai.
///
/// Galat bila tabel tidak memuat struktur tipe 0 maupun tipe 2.
pub fn papan_dari(tabel: &Tabel) -> Result<Board, Reason> {
    let papan = smbios::papan(tabel);
    let bios = smbios::bios(tabel);
    if papan.is_none() && bios.is_none() {
        return Err(alasan(
            "tabel SMBIOS tidak memuat struktur tipe 0 (BIOS) maupun tipe 2 (board)",
        ));
    }
    Ok(Board {
        board_vendor: teks(
            papan.as_ref().and_then(|p| p.pembuat.clone()),
            SUMBER_PAPAN,
            "pembuat board",
        ),
        board_name: teks(
            papan.as_ref().and_then(|p| p.produk.clone()),
            SUMBER_PAPAN,
            "nama board",
        ),
        board_version: teks(
            papan.as_ref().and_then(|p| p.versi.clone()),
            SUMBER_PAPAN,
            "versi board",
        ),
        bios_vendor: teks(
            bios.as_ref().and_then(|b| b.pembuat.clone()),
            SUMBER_BIOS,
            "pembuat BIOS",
        ),
        bios_version: teks(
            bios.as_ref().and_then(|b| b.versi.clone()),
            SUMBER_BIOS,
            "versi BIOS",
        ),
        bios_date: teks(
            bios.as_ref().and_then(|b| b.tanggal.clone()),
            SUMBER_BIOS,
            "tanggal BIOS",
        ),
    })
}

/// Nilai teks SMBIOS atau tidak tersedia dengan alasan yang menyebut medannya.
fn teks(nilai: Option<String>, sumber_teks: &str, medan: &str) -> Value<String> {
    match nilai {
        Some(v) => Value::reported(v, sumber(sumber_teks)),
        None => Value::absent(alasan(format!("SMBIOS tidak melaporkan {medan}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn papan_terbaca_dan_tidak_kosong() {
        let board = baca_papan().unwrap_or_else(|e| panic!("board harus terbaca: {e}"));
        assert!(
            board.board_vendor.value().is_some() || board.bios_version.value().is_some(),
            "board atau BIOS harus terbaca"
        );
    }

    #[test]
    fn tabel_tanpa_tipe_0_dan_2_menjadi_alasan() {
        let kosong = Tabel {
            versi: Some((3, 0)),
            struktur: vec![smbios::Struktur {
                jenis: 127,
                handle: 0,
                data: vec![127, 4, 0, 0],
                string: Vec::new(),
            }],
            terpotong: false,
            berakhir: true,
        };
        assert!(papan_dari(&kosong).is_err());
    }
}

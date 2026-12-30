//! Bagian sistem operasi (FR-01): nama, versi, build, arsitektur, tanggal
//! pemasangan bila sumbernya ada.

use cadiag_model::{Os, Reason, Value};

use crate::plat;

/// Membaca bagian sistem operasi.
///
/// Gagal hanya bila nama dan versi sama-sama tidak terbaca (platform belum
/// didukung); medan lain yang kosong tetap dilaporkan sebagai tidak tersedia.
pub fn baca_os() -> Result<Os, Reason> {
    let os = plat::sistem_operasi();
    match (&os.name, &os.version) {
        (Value::Absent { reason }, Value::Absent { .. }) => Err(reason.clone()),
        _ => Ok(os),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn os_terbaca_dengan_nama_atau_versi() {
        let os = baca_os().unwrap_or_else(|e| panic!("OS harus terbaca: {e}"));
        assert!(
            os.name.value().is_some() || os.version.value().is_some(),
            "nama atau versi OS harus ada"
        );
        assert!(os.architecture.value().is_some());
    }
}

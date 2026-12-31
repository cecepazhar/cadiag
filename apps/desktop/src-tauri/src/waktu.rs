//! Waktu RFC 3339 UTC tanpa dependensi jam crate: hanya `std::time`.
//! Model tidak membaca jam; pemanggil desktop yang menyediakan waktu.

use std::time::{SystemTime, UNIX_EPOCH};

use cadiag_model::Timestamp;

/// Ubah detik epoch Unix (UTC) menjadi `YYYY-MM-DDTHH:MM:SSZ`.
pub fn rfc3339_dari_detik(detik: i64) -> String {
    let hari = detik.div_euclid(86_400);
    let sisa = detik.rem_euclid(86_400);
    let (tahun, bulan, tanggal) = tanggal_dari_hari(hari);
    let jam = sisa / 3_600;
    let menit = (sisa % 3_600) / 60;
    let detik_ke = sisa % 60;
    format!("{tahun:04}-{bulan:02}-{tanggal:02}T{jam:02}:{menit:02}:{detik_ke:02}Z")
}

/// Algoritma civil-from-days (Howard Hinnant), hari 0 = 1970-01-01.
fn tanggal_dari_hari(hari: i64) -> (i64, i64, i64) {
    let z = hari + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let tahun = if m <= 2 { y + 1 } else { y };
    (tahun, m, d)
}

/// Waktu sekarang sebagai `Timestamp` model.
pub fn sekarang() -> Result<Timestamp, String> {
    let durasi = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| format!("jam sistem sebelum 1970: {e}"))?;
    let detik: i64 = durasi
        .as_secs()
        .try_into()
        .map_err(|_| "detik epoch di luar jangkauan".to_string())?;
    Timestamp::new(rfc3339_dari_detik(detik)).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epoch_dan_tanggal_dikenal() {
        assert_eq!(rfc3339_dari_detik(0), "1970-01-01T00:00:00Z");
        assert_eq!(rfc3339_dari_detik(1_700_000_000), "2023-11-14T22:13:20Z");
        assert_eq!(rfc3339_dari_detik(1_767_225_600), "2026-01-01T00:00:00Z");
        assert_eq!(rfc3339_dari_detik(1_798_761_600), "2027-01-01T00:00:00Z");
        assert_eq!(rfc3339_dari_detik(951_782_400), "2000-02-29T00:00:00Z");
    }

    #[test]
    fn detik_sekarang_menjadi_timestamp_sah() {
        let ts = sekarang();
        match ts {
            Ok(t) => {
                assert_eq!(t.as_str().len(), 20);
                assert!(t.as_str().ends_with('Z'));
            }
            Err(e) => panic!("jam sistem harus terbaca: {e}"),
        }
    }
}

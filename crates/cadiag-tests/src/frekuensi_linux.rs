//! Frekuensi CPU Linux lewat baris `cpu MHz` di `/proc/cpuinfo`.

use cadiag_model::{Reason, Source, Value};

/// Membaca rata-rata `cpu MHz` dari `/proc/cpuinfo`.
pub(crate) fn baca() -> Value<f64> {
    match std::fs::read_to_string("/proc/cpuinfo") {
        Ok(teks) => parse_cpu_mhz(&teks),
        Err(e) => Value::absent(Reason::dari_teks(format!(
            "/proc/cpuinfo tidak terbaca: {e}"
        ))),
    }
}

fn parse_cpu_mhz(teks: &str) -> Value<f64> {
    let mut total = 0.0_f64;
    let mut jumlah = 0_u64;
    for baris in teks.lines() {
        let Some(sisa) = baris.strip_prefix("cpu MHz") else {
            continue;
        };
        let Some((_, angka)) = sisa.split_once(':') else {
            continue;
        };
        if let Ok(mhz) = angka.trim().parse::<f64>()
            && mhz.is_finite()
            && mhz > 0.0
        {
            total += mhz;
            jumlah += 1;
        }
    }
    if jumlah == 0 {
        return Value::absent(Reason::dari_teks(
            "/proc/cpuinfo tidak memuat baris cpu MHz yang bisa dibaca",
        ));
    }
    Value::reported(
        total / jumlah as f64,
        Source::dari_teks("/proc/cpuinfo cpu MHz rata-rata"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rata_rata_dua_prosesor() {
        let teks = "processor\t: 0\ncpu MHz\t\t: 2000.000\nprocessor\t: 1\ncpu MHz\t\t: 3000.000\n";
        let hasil = parse_cpu_mhz(teks);
        assert_eq!(hasil.value().copied(), Some(2500.0));
    }

    #[test]
    fn tanpa_baris_cpu_mhz_menjadi_alasan() {
        let hasil = parse_cpu_mhz("processor\t: 0\nmodel name\t: Uji\n");
        assert!(hasil.value().is_none());
        assert!(hasil.reason().is_some());
    }
}

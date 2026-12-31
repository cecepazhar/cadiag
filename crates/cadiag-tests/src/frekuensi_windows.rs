//! Frekuensi CPU Windows lewat `CallNtPowerInformation(ProcessorInformation)`.
//!
//! Hanya membaca; tidak ada penulisan MSR atau register. Panggilan FFI berada
//! di satu pembungkus kecil dengan komentar SAFETY.

use std::ffi::c_void;
use std::mem::size_of;

use cadiag_model::{Reason, Source, Value};

/// Nilai `POWER_INFORMATION_LEVEL::ProcessorInformation` (winnt.h).
const PROCESSOR_INFORMATION: i32 = 11;

/// `PROCESSOR_POWER_INFORMATION` (winnt.h), 6 x u32 = 24 bita.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct ProcessorPowerInformation {
    number: u32,
    max_mhz: u32,
    current_mhz: u32,
    mhz_limit: u32,
    max_idle_state: u32,
    current_idle_state: u32,
}

#[link(name = "powrprof")]
unsafe extern "system" {
    fn CallNtPowerInformation(
        information_level: i32,
        input_buffer: *mut c_void,
        input_buffer_length: u32,
        output_buffer: *mut c_void,
        output_buffer_length: u32,
    ) -> i32;
}

pub(crate) fn baca() -> Value<f64> {
    let jumlah = match std::thread::available_parallelism() {
        Ok(n) => n.get(),
        Err(e) => {
            return Value::absent(Reason::dari_teks(format!(
                "jumlah prosesor logis tidak terbaca: {e}"
            )));
        }
    };
    let Ok(jumlah) = u32::try_from(jumlah) else {
        return Value::absent(Reason::dari_teks(
            "jumlah prosesor logis melebihi batas u32",
        ));
    };
    let Ok(panjang) = usize::try_from(jumlah) else {
        return Value::absent(Reason::dari_teks(
            "jumlah prosesor logis tidak muat di usize",
        ));
    };
    let Some(ukuran) = panjang.checked_mul(size_of::<ProcessorPowerInformation>()) else {
        return Value::absent(Reason::dari_teks("ukuran buffer frekuensi meluap"));
    };
    let Ok(ukuran_u32) = u32::try_from(ukuran) else {
        return Value::absent(Reason::dari_teks("ukuran buffer frekuensi melebihi u32"));
    };
    let mut buffer = vec![ProcessorPowerInformation::default(); panjang];

    // SAFETY: `CallNtPowerInformation` dengan level ProcessorInformation hanya
    // menulis ke output buffer. `input_buffer` null dengan panjang 0 sesuai
    // kontrak API untuk level ini. `buffer` sah untuk `ukuran` bita dan tidak
    // dibaca/ditulis bersamaan oleh thread lain. Tidak ada register yang ditulis.
    let status = unsafe {
        CallNtPowerInformation(
            PROCESSOR_INFORMATION,
            std::ptr::null_mut(),
            0,
            buffer.as_mut_ptr().cast::<c_void>(),
            ukuran_u32,
        )
    };
    if status != 0 {
        let kode = status as u32;
        return Value::absent(Reason::dari_teks(format!(
            "CallNtPowerInformation(ProcessorInformation) gagal dengan status 0x{kode:08X}"
        )));
    }
    let mut total = 0.0_f64;
    let mut terhitung = 0_u32;
    for entri in &buffer {
        if entri.current_mhz > 0 {
            total += f64::from(entri.current_mhz);
            terhitung += 1;
        }
    }
    if terhitung == 0 {
        return Value::absent(Reason::dari_teks(
            "CallNtPowerInformation tidak melaporkan CurrentMhz di atas 0",
        ));
    }
    Value::reported(
        total / f64::from(terhitung),
        Source::dari_teks("CallNtPowerInformation(ProcessorInformation) CurrentMhz rata-rata"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ukuran_struktur_sesuai_header() {
        assert_eq!(
            size_of::<ProcessorPowerInformation>(),
            6 * size_of::<u32>(),
            "PROCESSOR_POWER_INFORMATION harus 6 x u32"
        );
    }

    #[test]
    fn pembacaan_nyata_membawa_nilai_atau_alasan() {
        let hasil = baca();
        match &hasil {
            Value::Present { value, .. } => {
                assert!(*value > 0.0 && *value < 100_000.0, "frekuensi {value}");
            }
            Value::Absent { reason } => {
                assert!(!reason.as_str().is_empty());
            }
        }
    }
}

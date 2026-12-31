//! Tes stres, RAM, kecepatan, dan audio.
//!
//! Tahap 3 (CD-019): tes stres CPU aman (FR-13) di [`stres`] dengan batas
//! keselamatan 02-Arsitektur bagian 5:
//!
//! - berhenti pada 95 °C atau 5 °C di bawah batas suhu CPU, mana yang lebih
//!   rendah;
//! - tanpa bacaan suhu, paling lama 60 detik;
//! - pembatalan selalu tersedia dan selesai di bawah 1 detik;
//! - frekuensi, suhu, dan throttling dicatat bila sumbernya menyediakan.
//!
//! Sumber sensor dipisah lewat trait [`SumberStres`], sehingga uji memakai
//! sensor tiruan dan berjalan di Windows tanpa hardware khusus. Kode beban
//! hanya memakai aritmetika Rust yang aman: tidak ada penulisan MSR, register,
//! atau berkas.

#![cfg_attr(not(windows), forbid(unsafe_code))]

#[cfg(target_os = "linux")]
mod frekuensi_linux;
#[cfg(windows)]
#[allow(unsafe_code)]
mod frekuensi_windows;
mod stres;
mod sumber;

pub use stres::{
    BATAS_SUHU_C, BATAS_WAKTU_TANPA_SUHU, HasilStres, INTERVAL_SAMPEL_BAKU, INTERVAL_SAMPEL_MIN,
    NilaiSensor, OpsiStres, Pembatalan, SELISIH_BATAS_CPU_C, Sampel, SebabBerhenti, SumberStres,
    batas_waktu_efektif, jalankan_stres, suhu_henti_c,
};
pub use sumber::{SumberSistem, pilih_suhu_cpu};

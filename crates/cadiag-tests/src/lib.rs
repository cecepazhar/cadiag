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
//!
//! Tahap 3 (CD-020): uji RAM kosong yang dapat dipakai aplikasi (FR-14) di
//! modul [`ram`]. Tiga pola dijalankan berurutan pada satu penyangga yang
//! dialokasikan sendiri oleh proses ini: **tetap** (satu bita diulang),
//! **acak** (aliran SplitMix64 deterministik dari benih), dan **alamat**
//! (kata yang diturunkan dari alamat selnya). Jumlah GB/GiB yang diuji
//! dilaporkan di [`LaporanUjiRam`].
//!
//! Batas keselamatan (02-Arsitektur bagian 5): paling banyak 70% RAM kosong
//! dan sisakan minimal 1 GiB. Batas dihitung di [`batas_uji_ram`]; ukuran uji
//! sebenarnya selalu `min(permintaan, batas)`. Bila RAM kosong tidak lebih dari
//! 1 GiB, uji menolak berjalan dengan alasan dua bahasa.
//!
//! Tahap 3 (CD-021): mesin audio FR-11 di [`audio`]: kanal kiri, kanan, sapuan
//! nada, dan level mikrofon. Generator sinyal murni dapat diuji tanpa perangkat
//! keras; integrasi `cpal` ada di [`audio::perangkat`] dan tidak pernah
//! menyimpan suara ke disk.
//!
//! Tahap 3 (CD-022): uji kewajaran kecepatan FR-15 di [`kecepatan`]: CPU, RAM,
//! dan berkas sementara milik sendiri. Tanpa skor atau peringkat; setiap nilai
//! dibandingkan dengan rentang wajar yang sumbernya selalu ditampilkan.
//! Berkas sementara hanya dibuat dengan persetujuan pengguna di folder temp
//! dan selalu dihapus lewat penjaga `Drop`, termasuk saat dibatalkan.
//!
//! Aturan keamanan:
//!
//! - Hanya membaca RAM milik proses ini lewat `Vec<u8>`; tidak ada API yang
//!   membaca atau menulis memori proses lain. Satu-satunya `unsafe` adalah
//!   pembungkus `GlobalMemoryStatusEx` di Windows (baca status memori OS).
//! - Tidak ada hak administrator yang dibutuhkan.
//! - Tidak ada nilai karangan: RAM kosong yang tidak terbaca menjadi galat
//!   beralasan dalam Bahasa Indonesia dan Inggris.
//!
//! ```
//! let laporan = cadiag_tests::uji_ram(1024 * 1024)?;
//! assert!(laporan.lulus());
//! assert!(laporan.bytes_diuji <= laporan.batas_bytes);
//! # Ok::<(), cadiag_tests::GalatUjiRam>(())
//! ```

#![cfg_attr(not(windows), forbid(unsafe_code))]

pub mod audio;
mod batas;
#[cfg(target_os = "linux")]
mod frekuensi_linux;
#[cfg(windows)]
#[allow(unsafe_code)]
mod frekuensi_windows;
mod kecepatan;
mod memori;
mod pola;
mod ram;
mod stres;
mod sumber;
mod teks;

pub use batas::{BatasUji, GIB, PERSEN_MAKS, SISA_MINIMAL_BYTES, batas_uji_ram};
pub use kecepatan::{
    ACUAN_CPU, ACUAN_DISK_BACA, ACUAN_DISK_TULIS, ACUAN_RAM, DURASI_CPU_BAKU, DURASI_RAM_BAKU,
    HasilUkur, Kewajaran, LaporanKecepatan, Medan, NilaiKecepatan, OpsiKecepatan, RentangWajar,
    Satuan, StatusBerkas, UKURAN_BERKAS_BAKU_BYTES, UKURAN_BERKAS_MAKS_BYTES,
    UKURAN_RAM_BAKU_BYTES, UKURAN_RAM_MAKS_BYTES, jalankan_uji_kecepatan,
};
pub use memori::{StatusMemori, status_memori};
pub use pola::{
    HasilPola, Kesalahan, MAKS_CONTOH, Pola, isi_pola, periksa_pola, suntik_kesalahan_bita,
};
pub use ram::{
    BENIH_BAKU, GalatUjiRam, HasilPolaUji, LaporanUjiRam, pola_baku, uji_ram,
    uji_ram_dengan_tersedia,
};
pub use stres::{
    BATAS_SUHU_C, BATAS_WAKTU_TANPA_SUHU, HasilStres, INTERVAL_SAMPEL_BAKU, INTERVAL_SAMPEL_MIN,
    NilaiSensor, OpsiStres, Pembatalan, SELISIH_BATAS_CPU_C, Sampel, SebabBerhenti, SumberStres,
    batas_waktu_efektif, jalankan_stres, suhu_henti_c,
};
pub use sumber::{SumberSistem, pilih_suhu_cpu};
pub use teks::{Bahasa, TeksDua};

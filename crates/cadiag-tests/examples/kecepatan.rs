//! Alat bukti uji kewajaran kecepatan (bukan bagian produk).
//!
//! ```sh
//! cargo run -p cadiag-tests --example kecepatan
//! cargo run -p cadiag-tests --example kecepatan -- --izinkan-berkas-sementara
//! ```
//!
//! Tanpa `--izinkan-berkas-sementara`, bagian disk tidak dijalankan dan tidak
//! ada berkas yang dibuat. Dengan bendera itu, berkas sementara dibuat di
//! folder temp OS lalu dihapus sebelum program selesai.

use cadiag_tests::{Bahasa, OpsiKecepatan, jalankan_uji_kecepatan};

fn main() {
    let izin = std::env::args().any(|argumen| argumen == "--izinkan-berkas-sementara");
    let mut opsi = OpsiKecepatan::baru();
    if izin {
        opsi = opsi.dengan_persetujuan_berkas_sementara();
    }
    let laporan = jalankan_uji_kecepatan(opsi);
    println!("{}", laporan.teks_ringkas(Bahasa::Indonesia));
    println!();
    println!("{}", laporan.teks_ringkas(Bahasa::Inggris));
}

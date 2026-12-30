//! Binary `cadiag`, termasuk subperintah `tui` di tugas berikutnya.
//!
//! Semua logika ada di crate pustaka `cadiag_cli`; berkas ini hanya
//! menyalurkan argumen proses dan mengembalikan kode keluar tetap.

use std::io;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned());
    let mut out = io::stdout().lock();
    let mut err = io::stderr().lock();
    let kode = cadiag_cli::jalankan(args, &mut out, &mut err);
    ExitCode::from(kode.kode())
}

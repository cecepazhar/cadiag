//! Perintah `license` pada build CORE.
//!
//! - `agent` menjalankan `enroll|status|run` lewat crate `cadiag-agent`
//!   (lihat [`crate::agen`]).
//! - `license` melaporkan status apa adanya: build terbuka ini tidak memuat
//!   pemeriksaan lisensi Pro, jadi paket yang berjalan adalah Free.
//! - `agent` menjalankan `enroll|status|run` lewat crate `cadiag-agent`
//!   (lihat [`crate::agen`]).

use std::io::Write;

use cadiag_rules::{Bahasa, Teks};

use crate::kode::KodeKeluar;
use crate::perintah::VERSI;

/// Skema JSON `license`.
pub const SKEMA_LISENSI: &str = "cadiag.license/1";

fn l(bahasa: Bahasa, id: &'static str, en: &'static str) -> &'static str {
    Teks::new(id, en).pilih(bahasa)
}

/// Menjalankan `cadiag license`.
pub fn jalankan_lisensi(
    bahasa: Bahasa,
    json: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> KodeKeluar {
    let pesan = l(
        bahasa,
        "belum ada lisensi Pro: build terbuka ini tidak memuat pemeriksaan lisensi Pro",
        "no Pro licence: this open build contains no Pro licence checks",
    );
    if json {
        let isi = serde_json::json!({
            "schema": SKEMA_LISENSI,
            "tool_version": VERSI,
            "language": bahasa.kode(),
            "exit_code": 0,
            "tier": "free",
            "licensed": false,
            "status": "not_licensed",
            "pro_features": false,
            "message": pesan,
        });
        return match serde_json::to_string_pretty(&isi) {
            Ok(mut teks) => {
                teks.push('\n');
                if out.write_all(teks.as_bytes()).is_err() {
                    return KodeKeluar::GalatProgram;
                }
                KodeKeluar::Sehat
            }
            Err(e) => {
                let _ = writeln!(err, "cadiag: {e}");
                KodeKeluar::GalatProgram
            }
        };
    }
    let teks = format!(
        "CADiag {VERSI} - license\n{}: Free\n{}: {pesan}\n",
        l(bahasa, "Paket", "Tier"),
        l(bahasa, "Lisensi Pro", "Pro licence"),
    );
    if out.write_all(teks.as_bytes()).is_err() {
        return KodeKeluar::GalatProgram;
    }
    KodeKeluar::Sehat
}

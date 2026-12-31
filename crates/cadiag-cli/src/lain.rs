//! Perintah `license`, `agent enroll|status|run`, dan `tui` pada build CORE.
//!
//! - `license` melaporkan status apa adanya: build terbuka ini tidak memuat
//!   pemeriksaan lisensi Pro, jadi paket yang berjalan adalah Free.
//! - `agent` mengenali ketiga subperintah, tetapi runtime agen belum ada di
//!   CORE (tugas agen menyusul); perintah berhenti dengan pesan jujur dan
//!   tidak mengubah apa pun.
//! - `tui` sudah dipindah ke [`crate::tui`] sejak CD-024 (CATUI).

use std::io::Write;

use cadiag_rules::{Bahasa, Teks};

use crate::kode::KodeKeluar;
use crate::perintah::{Agen, VERSI};

/// Skema JSON `license`.
pub const SKEMA_LISENSI: &str = "cadiag.license/1";

fn l(bahasa: Bahasa, id: &'static str, en: &'static str) -> &'static str {
    Teks::new(id, en).pilih(bahasa)
}

/// Menulis galat bentuk tetap: JSON bila diminta, selain itu ke stderr.
fn galat(
    perintah: &str,
    kode: KodeKeluar,
    pesan: &str,
    bahasa: Bahasa,
    json: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> KodeKeluar {
    if !json {
        let _ = writeln!(err, "cadiag: {pesan}");
        return kode;
    }
    match crate::keluaran::galat_json(perintah, kode, "belum_tersedia", pesan, bahasa) {
        Ok(teks) => {
            if out.write_all(teks.as_bytes()).is_err() {
                return KodeKeluar::GalatProgram;
            }
            kode
        }
        Err(e) => {
            let _ = writeln!(err, "cadiag: {e}");
            KodeKeluar::GalatProgram
        }
    }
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

/// Menjalankan `cadiag agent enroll|status|run`.
pub fn jalankan_agen(
    aksi: Agen,
    bahasa: Bahasa,
    json: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> KodeKeluar {
    let perintah = format!("agent {}", aksi.nama());
    let pesan = match aksi {
        Agen::Enroll => l(
            bahasa,
            "CLI pendaftaran agen belum tersambung ke crate cadiag-agent; tidak ada yang diubah",
            "agent enrolment CLI is not connected to the cadiag-agent crate yet; nothing was changed",
        ),
        Agen::Status => l(
            bahasa,
            "CLI status agen belum tersambung ke crate cadiag-agent",
            "agent status CLI is not connected to the cadiag-agent crate yet",
        ),
        Agen::Run => l(
            bahasa,
            "agen belum dijalankan lewat CLI: crate cadiag-agent tersedia tetapi sambungan CLI/service belum dibuat",
            "agent was not started from the CLI: the cadiag-agent crate exists but CLI/service wiring is not connected yet",
        ),
    };
    galat(
        &perintah,
        KodeKeluar::GalatProgram,
        pesan,
        bahasa,
        json,
        out,
        err,
    )
}

//! Perintah `license`, `agent enroll|status|run`, dan `tui` pada build CORE.
//!
//! - `license` melaporkan status apa adanya: build terbuka ini tidak memuat
//!   pemeriksaan lisensi Pro, jadi paket yang berjalan adalah Free.
//! - `agent` mengenali ketiga subperintah, tetapi runtime agen belum ada di
//!   CORE (tugas agen menyusul); perintah berhenti dengan pesan jujur dan
//!   tidak mengubah apa pun.
//! - `tui` membutuhkan crate CATUI yang belum tersedia di build ini (CD-024);
//!   perintah berhenti dengan pesan jujur dan kode keluar 10.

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
            "pendaftaran agen belum tersedia: runtime agen belum ada di build CORE ini; tidak ada yang diubah",
            "agent enrolment is not available: the agent runtime is not in this CORE build yet; nothing was changed",
        ),
        Agen::Status => l(
            bahasa,
            "status agen tidak tersedia: runtime agen belum ada di build CORE ini",
            "agent status is unavailable: the agent runtime is not in this CORE build yet",
        ),
        Agen::Run => l(
            bahasa,
            "agen tidak dijalankan: runtime agen belum ada di build CORE ini",
            "agent not started: the agent runtime is not in this CORE build yet",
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

/// Menjalankan `cadiag tui`.
pub fn jalankan_tui(
    bahasa: Bahasa,
    json: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> KodeKeluar {
    let pesan = l(
        bahasa,
        "TUI membutuhkan crate catui yang belum tersedia untuk build ini (CD-024); antarmuka tidak dibuka",
        "the TUI needs the catui crate, which is not available in this build yet (CD-024); no interface was opened",
    );
    galat(
        "tui",
        KodeKeluar::GalatProgram,
        pesan,
        bahasa,
        json,
        out,
        err,
    )
}

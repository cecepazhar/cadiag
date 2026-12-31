//! Perintah `inspect`: menjalankan semua probe, menilai kesehatan, dan
//! merangkum temuan (FR-16, FR-17).
//!
//! Engine dipanggil dengan seluruh probe yang terpasang dan hasil penilaian
//! dari `cadiag-rules`. Waktu dan ID mesin diberikan oleh lapisan CLI
//! (`identitas`); model dan aturan tetap murni.

use std::io::Write;

use cadiag_engine::{Engine, Sampul};
use cadiag_model::{Section, Snapshot};
use cadiag_probe::Bagian;
use cadiag_rules::{Bahasa, Nilai, Penilaian, Teks};
use serde::Serialize;

use crate::identitas;
use crate::kode::{KodeKeluar, kode_dari_hasil};
use crate::perintah::VERSI;

/// Skema JSON keluaran `inspect`.
pub const SKEMA_INSPEKSI: &str = "cadiag.inspect/1";

#[derive(Serialize)]
struct KegagalanJson {
    section: &'static str,
    reason: String,
}

#[derive(Serialize)]
struct InspeksiJson<'a> {
    schema: &'a str,
    tool_version: &'a str,
    language: &'a str,
    exit_code: u8,
    rating: &'static str,
    snapshot: &'a Snapshot,
    assessment: &'a Penilaian,
    failures: Vec<KegagalanJson>,
}

fn l(bahasa: Bahasa, id: &'static str, en: &'static str) -> &'static str {
    Teks::new(id, en).pilih(bahasa)
}

/// Arti singkat nilai kesehatan untuk manusia.
fn arti_nilai(nilai: Nilai, bahasa: Bahasa) -> &'static str {
    match (nilai, bahasa) {
        (Nilai::A, Bahasa::Indonesia) => "tidak ada temuan pada bagian yang terbaca",
        (Nilai::A, Bahasa::Inggris) => "no findings on readable sections",
        (Nilai::B, Bahasa::Indonesia) => "ada yang perlu diperhatikan",
        (Nilai::B, Bahasa::Inggris) => "something needs attention",
        (Nilai::C, Bahasa::Indonesia) => "ada masalah yang perlu diperbaiki",
        (Nilai::C, Bahasa::Inggris) => "a problem needs fixing",
        (Nilai::D, Bahasa::Indonesia) => "risiko kehilangan data atau kerusakan",
        (Nilai::D, Bahasa::Inggris) => "risk of data loss or damage",
        (Nilai::TidakCukup, Bahasa::Indonesia) => "data utama tidak cukup untuk menilai",
        (Nilai::TidakCukup, Bahasa::Inggris) => "not enough primary data to rate",
    }
}

/// Status satu bagian snapshot untuk baris manusia.
fn status_bagian(snapshot: &Snapshot, bagian: Bagian, bahasa: Bahasa) -> String {
    let siap = l(bahasa, "terbaca", "readable").to_string();
    let kosong = |alasan: &str| match bahasa {
        Bahasa::Indonesia => format!("tidak tersedia ({alasan})"),
        Bahasa::Inggris => format!("unavailable ({alasan})"),
    };
    let tak_ada = l(bahasa, "tidak dijalankan", "not run").to_string();
    match bagian {
        Bagian::Cpu => match &snapshot.sections.cpu {
            Some(Section::Ready { .. }) => siap,
            Some(Section::Unavailable { reason }) => kosong(reason.as_str()),
            None => tak_ada,
        },
        Bagian::Ram => match &snapshot.sections.ram {
            Some(Section::Ready { .. }) => siap,
            Some(Section::Unavailable { reason }) => kosong(reason.as_str()),
            None => tak_ada,
        },
        Bagian::Board => match &snapshot.sections.board {
            Some(Section::Ready { .. }) => siap,
            Some(Section::Unavailable { reason }) => kosong(reason.as_str()),
            None => tak_ada,
        },
        Bagian::Gpu => match &snapshot.sections.gpu {
            Some(Section::Ready { .. }) => siap,
            Some(Section::Unavailable { reason }) => kosong(reason.as_str()),
            None => tak_ada,
        },
        Bagian::Storage => match &snapshot.sections.storage {
            Some(Section::Ready { .. }) => siap,
            Some(Section::Unavailable { reason }) => kosong(reason.as_str()),
            None => tak_ada,
        },
        Bagian::Battery => match &snapshot.sections.battery {
            Some(Section::Ready { .. }) => siap,
            Some(Section::Unavailable { reason }) => kosong(reason.as_str()),
            None => tak_ada,
        },
        Bagian::Ports => match &snapshot.sections.ports {
            Some(Section::Ready { .. }) => siap,
            Some(Section::Unavailable { reason }) => kosong(reason.as_str()),
            None => tak_ada,
        },
        Bagian::Sensors => match &snapshot.sections.sensors {
            Some(Section::Ready { .. }) => siap,
            Some(Section::Unavailable { reason }) => kosong(reason.as_str()),
            None => tak_ada,
        },
        Bagian::Software => match &snapshot.sections.software {
            Some(Section::Ready { .. }) => siap,
            Some(Section::Unavailable { reason }) => kosong(reason.as_str()),
            None => tak_ada,
        },
        Bagian::Os => match &snapshot.sections.os {
            Some(Section::Ready { .. }) => siap,
            Some(Section::Unavailable { reason }) => kosong(reason.as_str()),
            None => tak_ada,
        },
        Bagian::Crash => match &snapshot.sections.crash {
            Some(Section::Ready { .. }) => siap,
            Some(Section::Unavailable { reason }) => kosong(reason.as_str()),
            None => tak_ada,
        },
    }
}

fn laporan_manusia(snapshot: &Snapshot, penilaian: &Penilaian, bahasa: Bahasa) -> String {
    let mut t = String::new();
    t.push_str(&format!("CADiag {VERSI} - inspect\n"));
    t.push_str(&format!(
        "{}: {} - {}\n",
        l(bahasa, "Nilai", "Rating"),
        penilaian.nilai.as_str(),
        arti_nilai(penilaian.nilai, bahasa)
    ));
    t.push_str(&format!(
        "{}: {}\n",
        l(bahasa, "Bahasa", "Language"),
        l(bahasa, "Indonesia", "English")
    ));
    t.push_str(&format!("{}:\n", l(bahasa, "Bagian", "Sections")));
    for bagian in Bagian::SEMUA {
        t.push_str(&format!(
            "  {:<10} {}\n",
            bagian.kunci(),
            status_bagian(snapshot, bagian, bahasa)
        ));
    }
    t.push_str(&format!(
        "{} ({}):\n",
        l(bahasa, "Temuan", "Findings"),
        penilaian.temuan.len()
    ));
    for temuan in &penilaian.temuan {
        t.push_str(&format!(
            "  - [{}] {} ({})",
            temuan.aturan,
            temuan.judul.pilih(bahasa),
            temuan.nilai.as_str()
        ));
        if let Some(subjek) = &temuan.subjek {
            t.push_str(&format!(" - {subjek}"));
        }
        t.push('\n');
        t.push_str(&format!(
            "    {}: {}\n",
            l(bahasa, "Saran", "Advice"),
            temuan.saran.pilih(bahasa)
        ));
    }
    if penilaian.kekosongan.is_empty() {
        t.push_str(&format!(
            "{} (0)\n",
            l(bahasa, "Data kosong", "Missing data")
        ));
    } else {
        t.push_str(&format!(
            "{} ({}):\n",
            l(bahasa, "Data kosong", "Missing data"),
            penilaian.kekosongan.len()
        ));
        for k in &penilaian.kekosongan {
            let utama = if k.utama {
                l(bahasa, "utama", "primary")
            } else {
                l(bahasa, "bukan utama", "not primary")
            };
            t.push_str(&format!("  - {} [{}]: {}\n", k.jalur, utama, k.alasan));
        }
    }
    t
}

/// Menjalankan `cadiag inspect`.
pub fn jalankan_inspeksi(
    bahasa: Bahasa,
    json: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> KodeKeluar {
    let machine_id = match identitas::id_mesin() {
        Ok(id) => id,
        Err(e) => {
            let _ = writeln!(err, "cadiag: ID mesin: {e}");
            return KodeKeluar::GalatProgram;
        }
    };
    let taken_at = match identitas::sekarang() {
        Ok(w) => w,
        Err(e) => {
            let _ = writeln!(err, "cadiag: waktu: {e}");
            return KodeKeluar::GalatProgram;
        }
    };
    let sampul = Sampul {
        machine_id,
        taken_at,
        tool_version: VERSI.to_string(),
    };

    let mut engine = Engine::baru();
    for probe in crate::dokter::probe_terpasang() {
        engine = engine.dengan_probe_bersama(probe);
    }
    let hasil = match engine.jalankan(&sampul) {
        Ok(h) => h,
        Err(e) => {
            let _ = writeln!(err, "cadiag: {e}");
            return KodeKeluar::GalatProgram;
        }
    };
    let kode = kode_dari_hasil(&hasil.penilaian, &hasil.gagal);

    if json {
        let isi = InspeksiJson {
            schema: SKEMA_INSPEKSI,
            tool_version: VERSI,
            language: bahasa.kode(),
            exit_code: kode.kode(),
            rating: hasil.penilaian.nilai.as_str(),
            snapshot: &hasil.snapshot,
            assessment: &hasil.penilaian,
            failures: hasil
                .gagal
                .iter()
                .map(|g| KegagalanJson {
                    section: g.bagian.kunci(),
                    reason: g.sebab.teks(),
                })
                .collect(),
        };
        match serde_json::to_string_pretty(&isi) {
            Ok(mut teks) => {
                teks.push('\n');
                if out.write_all(teks.as_bytes()).is_err() {
                    return KodeKeluar::GalatProgram;
                }
                return kode;
            }
            Err(e) => {
                let _ = writeln!(err, "cadiag: {e}");
                return KodeKeluar::GalatProgram;
            }
        }
    }

    let teks = laporan_manusia(&hasil.snapshot, &hasil.penilaian, bahasa);
    if out.write_all(teks.as_bytes()).is_err() {
        return KodeKeluar::GalatProgram;
    }
    let _ = out.write_all(b"\n");
    kode
}

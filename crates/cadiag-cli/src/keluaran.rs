//! Bentuk keluaran CLI: teks manusia dan JSON.
//!
//! Kunci JSON memakai nama dan nilai yang stabil (bahasa Inggris, seperti
//! skema snapshot); hanya teks `reason`, `message`, dan keluaran manusia yang
//! mengikuti bahasa pilihan.

use std::fmt::Write as _;

use cadiag_model::{Board, Cpu, Gpu, Os, Ram, Section};
use cadiag_rules::{Bahasa, Teks};
use serde::Serialize;

use crate::dokter::{LaporanDokter, StatusBagian};
use crate::kode::KodeKeluar;

/// Skema JSON keluaran `doctor`.
pub const SKEMA_DOKTER: &str = "cadiag.doctor/1";

/// Skema JSON keluaran galat.
pub const SKEMA_GALAT: &str = "cadiag.cli.error/1";

#[derive(Serialize)]
struct DokterJson<'a> {
    schema: &'a str,
    tool_version: &'a str,
    language: &'a str,
    elevated: bool,
    sections: Vec<BagianJson>,
    summary: RingkasanJson,
}

#[derive(Serialize)]
struct BagianJson {
    name: &'static str,
    status: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<String>,
}

#[derive(Serialize)]
struct RingkasanJson {
    readable: usize,
    unavailable: usize,
}

#[derive(Serialize)]
struct GalatJson<'a> {
    schema: &'a str,
    ok: bool,
    command: &'a str,
    exit_code: u8,
    language: &'a str,
    error: RinciGalat<'a>,
}

#[derive(Serialize)]
struct RinciGalat<'a> {
    code: &'a str,
    message: &'a str,
}

/// `doctor` dalam JSON.
pub fn dokter_json(laporan: &LaporanDokter) -> Result<String, serde_json::Error> {
    let isi = DokterJson {
        schema: SKEMA_DOKTER,
        tool_version: &laporan.tool_version,
        language: laporan.bahasa.kode(),
        elevated: laporan.elevated,
        sections: laporan
            .baris
            .iter()
            .map(|b| match &b.status {
                StatusBagian::Terbaca => BagianJson {
                    name: b.bagian.kunci(),
                    status: "ok",
                    reason: None,
                },
                StatusBagian::TidakTersedia { alasan } => BagianJson {
                    name: b.bagian.kunci(),
                    status: "unavailable",
                    reason: Some(alasan.clone()),
                },
            })
            .collect(),
        summary: RingkasanJson {
            readable: laporan.terbaca,
            unavailable: laporan.tidak_tersedia(),
        },
    };
    let mut teks = serde_json::to_string_pretty(&isi)?;
    teks.push('\n');
    Ok(teks)
}

/// Teks status satu bagian untuk manusia.
fn teks_status(status: &StatusBagian, bahasa: Bahasa) -> &'static str {
    match status {
        StatusBagian::Terbaca => Teks::new("terbaca", "readable").pilih(bahasa),
        StatusBagian::TidakTersedia { .. } => {
            Teks::new("tidak tersedia", "unavailable").pilih(bahasa)
        }
    }
}

/// `doctor` untuk manusia: tabel bagian, status, dan alasan.
pub fn dokter_manusia(laporan: &LaporanDokter) -> String {
    let bahasa = laporan.bahasa;
    let judul_bagian = Teks::new("Bagian", "Section").pilih(bahasa);
    let judul_status = Teks::new("Status", "Status").pilih(bahasa);
    let judul_alasan = Teks::new("Alasan", "Reason").pilih(bahasa);

    let lebar_nama = laporan
        .baris
        .iter()
        .map(|b| b.bagian.kunci().len())
        .max()
        .unwrap_or(0)
        .max(judul_bagian.len());
    let lebar_status = laporan
        .baris
        .iter()
        .map(|b| teks_status(&b.status, bahasa).len())
        .max()
        .unwrap_or(0)
        .max(judul_status.len());

    let mut teks = String::new();
    let _ = writeln!(teks, "CADiag {} - doctor", laporan.tool_version);
    let _ = writeln!(
        teks,
        "{}: {}",
        Teks::new("Hak administrator", "Administrator rights").pilih(bahasa),
        if laporan.elevated {
            Teks::new("ya", "yes").pilih(bahasa)
        } else {
            Teks::new("tidak", "no").pilih(bahasa)
        }
    );
    let _ = writeln!(
        teks,
        "{}: {} ({})",
        Teks::new("Bahasa", "Language").pilih(bahasa),
        Teks::new("Indonesia", "English").pilih(bahasa),
        bahasa.kode()
    );
    let _ = writeln!(teks);
    let _ = writeln!(
        teks,
        "{judul_bagian:<lebar_nama$}  {judul_status:<lebar_status$}  {judul_alasan}"
    );
    for baris in &laporan.baris {
        let (status, alasan) = match &baris.status {
            StatusBagian::Terbaca => (teks_status(&baris.status, bahasa), "-".to_string()),
            StatusBagian::TidakTersedia { alasan } => {
                (teks_status(&baris.status, bahasa), alasan.clone())
            }
        };
        let _ = writeln!(
            teks,
            "{:<lebar_nama$}  {status:<lebar_status$}  {alasan}",
            baris.bagian.kunci()
        );
    }
    let _ = writeln!(teks);
    let _ = writeln!(
        teks,
        "{}",
        if bahasa == Bahasa::Indonesia {
            format!(
                "Terbaca {} dari {} bagian; {} tidak tersedia.",
                laporan.terbaca,
                laporan.baris.len(),
                laporan.tidak_tersedia()
            )
        } else {
            format!(
                "{} of {} sections readable; {} unavailable.",
                laporan.terbaca,
                laporan.baris.len(),
                laporan.tidak_tersedia()
            )
        }
    );
    if laporan.butuh_hak {
        let _ = writeln!(
            teks,
            "{}",
            Teks::new(
                "Sebagian bagian butuh hak administrator: jalankan ulang dari terminal administrator.",
                "Some sections need administrator rights: run again from an elevated terminal."
            )
            .pilih(bahasa)
        );
    }
    teks
}

/// Skema JSON keluaran satu bagian (`cpu`, `ram`).
pub const SKEMA_BAGIAN: &str = "cadiag.section/1";

/// Skema JSON keluaran `summary`.
pub const SKEMA_RINGKASAN: &str = "cadiag.summary/1";

/// Keluaran JSON satu bagian: sampul tetap + status/data bagian.
///
/// Bentuk `data` sama dengan isi bagian snapshot (`cadiag.snapshot/1`);
/// bagian yang gagal berisi `status` dan `reason` tanpa `data`.
pub fn bagian_json<T: Serialize>(
    nama: &str,
    bagian: &Section<T>,
    versi: &str,
    bahasa: Bahasa,
) -> Result<String, serde_json::Error> {
    let mut isi = serde_json::Map::new();
    isi.insert("schema".into(), SKEMA_BAGIAN.into());
    isi.insert("tool_version".into(), versi.into());
    isi.insert("language".into(), bahasa.kode().into());
    isi.insert("section".into(), nama.into());
    match bagian {
        Section::Ready { data } => {
            isi.insert("status".into(), "ok".into());
            isi.insert("data".into(), serde_json::to_value(data)?);
        }
        Section::Unavailable { reason } => {
            isi.insert("status".into(), "unavailable".into());
            isi.insert("reason".into(), reason.as_str().into());
        }
    }
    let mut teks = serde_json::to_string_pretty(&serde_json::Value::Object(isi))?;
    teks.push('\n');
    Ok(teks)
}

/// Keluaran JSON `summary`: lima bagian dalam satu dokumen.
pub fn ringkasan_json(
    cpu: &Section<Cpu>,
    ram: &Section<Ram>,
    papan: &Section<Board>,
    gpu: &Section<Gpu>,
    os: &Section<Os>,
    versi: &str,
    bahasa: Bahasa,
) -> Result<String, serde_json::Error> {
    let mut bagian = serde_json::Map::new();
    bagian.insert("cpu".into(), serde_json::to_value(cpu)?);
    bagian.insert("ram".into(), serde_json::to_value(ram)?);
    bagian.insert("board".into(), serde_json::to_value(papan)?);
    bagian.insert("gpu".into(), serde_json::to_value(gpu)?);
    bagian.insert("os".into(), serde_json::to_value(os)?);
    let mut isi = serde_json::Map::new();
    isi.insert("schema".into(), SKEMA_RINGKASAN.into());
    isi.insert("tool_version".into(), versi.into());
    isi.insert("language".into(), bahasa.kode().into());
    isi.insert("sections".into(), serde_json::Value::Object(bagian));
    let mut teks = serde_json::to_string_pretty(&serde_json::Value::Object(isi))?;
    teks.push('\n');
    Ok(teks)
}

/// Galat dalam JSON.
pub fn galat_json(
    perintah: &str,
    kode: KodeKeluar,
    kode_galat: &str,
    pesan: &str,
    bahasa: Bahasa,
) -> Result<String, serde_json::Error> {
    let isi = GalatJson {
        schema: SKEMA_GALAT,
        ok: false,
        command: perintah,
        exit_code: kode.kode(),
        language: bahasa.kode(),
        error: RinciGalat {
            code: kode_galat,
            message: pesan,
        },
    };
    let mut teks = serde_json::to_string_pretty(&isi)?;
    teks.push('\n');
    Ok(teks)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dokter::periksa;

    #[test]
    fn json_doctor_memuat_11_bagian_dan_ringkasan() -> Result<(), Box<dyn std::error::Error>> {
        let laporan = periksa(&[], false, Bahasa::Indonesia);
        let teks = dokter_json(&laporan)?;
        let nilai: serde_json::Value = serde_json::from_str(&teks)?;
        assert_eq!(
            nilai.get("schema").and_then(|v| v.as_str()),
            Some(SKEMA_DOKTER)
        );
        assert_eq!(nilai.get("language").and_then(|v| v.as_str()), Some("id"));
        assert_eq!(nilai.get("elevated").and_then(|v| v.as_bool()), Some(false));
        assert_eq!(
            nilai
                .get("summary")
                .and_then(|v| v.get("readable"))
                .and_then(|v| v.as_u64()),
            Some(0)
        );
        assert_eq!(
            nilai
                .get("summary")
                .and_then(|v| v.get("unavailable"))
                .and_then(|v| v.as_u64()),
            Some(11)
        );
        let bagian = nilai
            .get("sections")
            .and_then(|v| v.as_array())
            .map(Vec::len);
        assert_eq!(bagian, Some(11));
        let pertama = nilai
            .get("sections")
            .and_then(|v| v.as_array())
            .and_then(|a| a.first());
        assert_eq!(
            pertama.and_then(|v| v.get("name")).and_then(|v| v.as_str()),
            Some("cpu")
        );
        assert_eq!(
            pertama
                .and_then(|v| v.get("status"))
                .and_then(|v| v.as_str()),
            Some("unavailable")
        );
        Ok(())
    }

    #[test]
    fn manusia_menampilkan_semua_bagian_dan_bahasa() {
        let id = periksa(&[], false, Bahasa::Indonesia);
        let teks = dokter_manusia(&id);
        assert!(teks.contains("Hak administrator: tidak"));
        assert!(teks.contains("Bahasa: Indonesia (id)"));
        assert!(teks.contains("Bagian"));
        assert!(teks.contains("tidak tersedia"));
        assert!(teks.contains("Terbaca 0 dari 11 bagian; 11 tidak tersedia."));
        for bagian in cadiag_probe::Bagian::SEMUA {
            assert!(teks.contains(bagian.kunci()));
        }

        let en = periksa(&[], false, Bahasa::Inggris);
        let teks = dokter_manusia(&en);
        assert!(teks.contains("Administrator rights: no"));
        assert!(teks.contains("Language: English (en)"));
        assert!(teks.contains("0 of 11 sections readable; 11 unavailable."));
        assert!(teks.contains("unavailable"));
    }

    #[test]
    fn galat_json_berbentuk_tetap() -> Result<(), Box<dyn std::error::Error>> {
        let teks = galat_json(
            "cpu",
            KodeKeluar::GalatProgram,
            "belum_tersedia",
            "contoh",
            Bahasa::Indonesia,
        )?;
        let nilai: serde_json::Value = serde_json::from_str(&teks)?;
        assert_eq!(
            nilai.get("schema").and_then(|v| v.as_str()),
            Some(SKEMA_GALAT)
        );
        assert_eq!(nilai.get("ok").and_then(|v| v.as_bool()), Some(false));
        assert_eq!(nilai.get("command").and_then(|v| v.as_str()), Some("cpu"));
        assert_eq!(nilai.get("exit_code").and_then(|v| v.as_u64()), Some(10));
        assert_eq!(nilai.get("language").and_then(|v| v.as_str()), Some("id"));
        assert_eq!(
            nilai
                .get("error")
                .and_then(|v| v.get("code"))
                .and_then(|v| v.as_str()),
            Some("belum_tersedia")
        );
        assert_eq!(
            nilai
                .get("error")
                .and_then(|v| v.get("message"))
                .and_then(|v| v.as_str()),
            Some("contoh")
        );
        Ok(())
    }
}

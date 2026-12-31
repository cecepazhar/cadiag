//! Titik masuk CLI: mengurai argumen, menjalankan perintah, dan memilih kode
//! keluar.
//!
//! Pemilihan kode keluar (02-Arsitektur bagian 7):
//!
//! - `--help` dan `--version` → 0.
//! - `doctor` → 0, atau 3 bila ada bagian yang tidak terbaca karena butuh hak
//!   administrator.
//! - Perintah paket Pro yang belum punya lisensi aktif → 4.
//! - Perintah paket Free yang belum diimplementasikan pada tahap 1 → 10.
//! - Argumen salah, perintah asing, atau tanpa subperintah → 10.
//!
//! Dengan `--json`, keluaran mesin selalu satu dokumen JSON di stdout; tanpa
//! `--json`, pesan galat ditulis ke stderr.

use std::io::Write;

use cadiag_probe::adalah_admin;
use cadiag_rules::{Bahasa, Teks};
use clap::error::ErrorKind;

use crate::bagian;
use crate::bahasa;
use crate::dokter;
use crate::keluaran;
use crate::kode::KodeKeluar;
use crate::perintah::{self, Paket, Perintah};

/// Menjalankan CLI dengan argumen tanpa nama program.
///
/// `out` dan `err` adalah tujuan keluaran; uji memakai buffer memori.
pub fn jalankan<I>(args: I, out: &mut dyn Write, err: &mut dyn Write) -> KodeKeluar
where
    I: IntoIterator<Item = String>,
{
    let args: Vec<String> = args.into_iter().collect();
    let json = args.iter().any(|a| a == "--json");
    let bahasa_awal = bahasa::dari_args(args.iter().cloned()).unwrap_or_else(bahasa::baku);

    let lengkap = std::iter::once(String::from("cadiag")).chain(args.iter().cloned());
    let cocok = match perintah::bangun(bahasa_awal).try_get_matches_from(lengkap) {
        Ok(cocok) => cocok,
        Err(e) => return tangani_galat_clap(&e, bahasa_awal, json, out, err),
    };

    let bahasa = cocok
        .get_one::<String>("lang")
        .and_then(|nilai| bahasa::dari_kode(nilai))
        .unwrap_or(bahasa_awal);

    let Some(perintah) = perintah::dari_matches(&cocok) else {
        let _ = writeln!(
            err,
            "cadiag: {}",
            Teks::new("tidak ada perintah", "no command given").pilih(bahasa)
        );
        return KodeKeluar::GalatProgram;
    };

    match perintah {
        Perintah::Doctor => jalankan_dokter(bahasa, json, out, err),
        Perintah::Cpu => bagian::jalankan_cpu(bahasa, json, out, err),
        Perintah::Ram => bagian::jalankan_ram(bahasa, json, out, err),
        Perintah::Gpu => bagian::jalankan_gpu(bahasa, json, out, err),
        Perintah::Battery => bagian::jalankan_baterai(bahasa, json, out, err),
        Perintah::Ports => bagian::jalankan_port(bahasa, json, out, err),
        Perintah::Sensors => bagian::jalankan_sensors(bahasa, json, out, err),
        Perintah::Software => bagian::jalankan_software(bahasa, json, out, err),
        Perintah::Summary => bagian::jalankan_ringkasan(bahasa, json, out, err),
        lain => {
            let nama = lain.nama();
            let galat = match lain.paket() {
                Paket::Pro => Galat {
                    perintah: nama,
                    kode: KodeKeluar::ButuhLisensi,
                    kode_galat: "butuh_lisensi",
                    pesan: pesan_butuh_lisensi(nama, bahasa),
                },
                Paket::Gratis => Galat {
                    perintah: nama,
                    kode: KodeKeluar::GalatProgram,
                    kode_galat: "belum_tersedia",
                    pesan: pesan_belum_tersedia(nama, bahasa),
                },
            };
            tulis_galat(out, err, json, bahasa, &galat)
        }
    }
}

/// Menjalankan `doctor`.
fn jalankan_dokter(
    bahasa: Bahasa,
    json: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> KodeKeluar {
    let probes = dokter::probe_terpasang();
    let laporan = dokter::periksa(&probes, adalah_admin(), bahasa);
    let teks = if json {
        keluaran::dokter_json(&laporan)
    } else {
        Ok(keluaran::dokter_manusia(&laporan))
    };
    match teks {
        Ok(teks) => {
            if write!(out, "{teks}").is_err() {
                return KodeKeluar::GalatProgram;
            }
            laporan.kode()
        }
        Err(e) => {
            let _ = writeln!(err, "cadiag: {e}");
            KodeKeluar::GalatProgram
        }
    }
}

/// Menangani galat clap: bantuan dan versi dianggap berhasil, argumen salah 10.
fn tangani_galat_clap(
    e: &clap::Error,
    bahasa: Bahasa,
    json: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> KodeKeluar {
    let teks = e.render().to_string();
    match e.kind() {
        ErrorKind::DisplayHelp | ErrorKind::DisplayVersion => {
            let _ = write!(out, "{teks}");
            KodeKeluar::Sehat
        }
        ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand => {
            let _ = write!(out, "{teks}");
            let _ = writeln!(
                err,
                "cadiag: {}",
                Teks::new(
                    "perintah belum disebut; lihat bantuan di atas",
                    "no command given; see the help above"
                )
                .pilih(bahasa)
            );
            KodeKeluar::GalatProgram
        }
        _ => {
            let _ = write!(err, "{teks}");
            if json {
                let galat = Galat {
                    perintah: "",
                    kode: KodeKeluar::GalatProgram,
                    kode_galat: "argumen_tidak_valid",
                    pesan: teks.trim().to_string(),
                };
                return tulis_galat(out, err, true, bahasa, &galat);
            }
            KodeKeluar::GalatProgram
        }
    }
}

/// Satu pesan galat program: perintah, kode, kode galat, dan pesannya.
struct Galat {
    perintah: &'static str,
    kode: KodeKeluar,
    kode_galat: &'static str,
    pesan: String,
}

/// Menulis satu galat ke tujuan yang sesuai bahasa dan mode keluaran.
fn tulis_galat(
    out: &mut dyn Write,
    err: &mut dyn Write,
    json: bool,
    bahasa: Bahasa,
    galat: &Galat,
) -> KodeKeluar {
    if !json {
        let _ = writeln!(err, "cadiag: {}", galat.pesan);
        return galat.kode;
    }
    match keluaran::galat_json(
        galat.perintah,
        galat.kode,
        galat.kode_galat,
        &galat.pesan,
        bahasa,
    ) {
        Ok(teks) => {
            if write!(out, "{teks}").is_err() {
                return KodeKeluar::GalatProgram;
            }
            galat.kode
        }
        Err(e) => {
            let _ = writeln!(err, "cadiag: {e}");
            KodeKeluar::GalatProgram
        }
    }
}

/// Pesan perintah Free yang belum diimplementasikan pada tahap 1.
fn pesan_belum_tersedia(perintah: &str, bahasa: Bahasa) -> String {
    match bahasa {
        Bahasa::Indonesia => {
            format!("perintah `{perintah}` dikenali tetapi belum diimplementasikan pada tahap 1")
        }
        Bahasa::Inggris => {
            format!("command `{perintah}` is recognised but not implemented in stage 1")
        }
    }
}

/// Pesan perintah paket Pro yang belum punya lisensi aktif.
fn pesan_butuh_lisensi(perintah: &str, bahasa: Bahasa) -> String {
    match bahasa {
        Bahasa::Indonesia => format!(
            "perintah `{perintah}` termasuk paket Pro dan belum ada lisensi aktif; pemeriksaan lisensi menyusul"
        ),
        Bahasa::Inggris => format!(
            "command `{perintah}` is part of the Pro tier and no licence is active yet; licence checks come later"
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argumen(daftar: &[&str]) -> Vec<String> {
        daftar.iter().map(|s| (*s).to_string()).collect()
    }

    fn jalan(daftar: &[&str]) -> (KodeKeluar, String, String) {
        let mut out: Vec<u8> = Vec::new();
        let mut err: Vec<u8> = Vec::new();
        let kode = jalankan(argumen(daftar), &mut out, &mut err);
        (
            kode,
            String::from_utf8_lossy(&out).into_owned(),
            String::from_utf8_lossy(&err).into_owned(),
        )
    }

    #[test]
    fn doctor_manusia_menyebut_semua_bagian_dan_statusnya() {
        let (kode, out, err) = jalan(&["--lang", "id", "doctor"]);
        assert!(
            matches!(kode, KodeKeluar::Sehat | KodeKeluar::ButuhHak),
            "kode doctor: {}",
            kode.kode()
        );
        assert!(err.is_empty());
        assert!(out.contains("dari 11 bagian"));
        for bagian in cadiag_probe::Bagian::SEMUA {
            assert!(out.contains(bagian.kunci()));
        }
        // Sejak CD-007 CPU dan OS selalu punya pembaca di Windows dan Linux;
        // sejak CD-008 GPU juga.
        assert!(
            out.lines()
                .any(|b| b.starts_with("cpu") && b.contains("terbaca")),
            "cpu harus terbaca:\n{out}"
        );
        assert!(
            out.lines()
                .any(|b| b.starts_with("os") && b.contains("terbaca")),
            "os harus terbaca:\n{out}"
        );
        assert!(
            out.lines()
                .any(|b| b.starts_with("gpu") && b.contains("terbaca")),
            "gpu harus terbaca:\n{out}"
        );
        // Bagian yang belum punya pembaca tetap menyebut alasannya.
        assert!(
            out.lines()
                .any(|b| b.starts_with("storage") && b.contains("belum ada pembaca"))
        );
    }

    #[test]
    fn doctor_json_keluar_0_dan_bisa_diurai() -> Result<(), Box<dyn std::error::Error>> {
        let (kode, out, err) = jalan(&["doctor", "--json"]);
        assert!(
            matches!(kode, KodeKeluar::Sehat | KodeKeluar::ButuhHak),
            "kode doctor: {}",
            kode.kode()
        );
        assert!(err.is_empty());
        let nilai: serde_json::Value = serde_json::from_str(&out)?;
        assert_eq!(
            nilai.get("schema").and_then(|v| v.as_str()),
            Some(keluaran::SKEMA_DOKTER)
        );
        Ok(())
    }

    #[test]
    fn doctor_bahasa_inggris_lewat_lang() {
        let (kode, out, err) = jalan(&["doctor", "--lang", "en"]);
        assert!(matches!(kode, KodeKeluar::Sehat | KodeKeluar::ButuhHak));
        assert!(err.is_empty());
        assert!(out.contains("Administrator rights"));
        assert!(out.contains("no reader for this section yet"));
    }

    #[test]
    fn perintah_pro_keluar_4_dengan_json() -> Result<(), Box<dyn std::error::Error>> {
        let (kode, out, err) = jalan(&["report", "--json"]);
        assert_eq!(kode, KodeKeluar::ButuhLisensi);
        assert!(err.is_empty());
        let nilai: serde_json::Value = serde_json::from_str(&out)?;
        assert_eq!(nilai.get("exit_code").and_then(|v| v.as_u64()), Some(4));
        assert_eq!(
            nilai
                .get("error")
                .and_then(|v| v.get("code"))
                .and_then(|v| v.as_str()),
            Some("butuh_lisensi")
        );
        Ok(())
    }

    #[test]
    fn perintah_pro_tanpa_json_ke_stderr() {
        let (kode, out, err) = jalan(&["--lang", "id", "test", "ram"]);
        assert_eq!(kode, KodeKeluar::ButuhLisensi);
        assert!(out.is_empty());
        assert!(err.contains("paket Pro"));
    }

    #[test]
    fn perintah_free_belum_ada_keluar_10() {
        let (kode, out, err) = jalan(&["--lang", "id", "storage"]);
        assert_eq!(kode, KodeKeluar::GalatProgram);
        assert!(out.is_empty());
        assert!(err.contains("belum diimplementasikan"));
    }

    #[test]
    fn argumen_salah_keluar_10_dan_json_bila_diminta() -> Result<(), Box<dyn std::error::Error>> {
        let (kode, out, err) = jalan(&["--json", "bukan-perintah"]);
        assert_eq!(kode, KodeKeluar::GalatProgram);
        assert!(!err.is_empty());
        let nilai: serde_json::Value = serde_json::from_str(&out)?;
        assert_eq!(
            nilai
                .get("error")
                .and_then(|v| v.get("code"))
                .and_then(|v| v.as_str()),
            Some("argumen_tidak_valid")
        );
        assert_eq!(nilai.get("exit_code").and_then(|v| v.as_u64()), Some(10));
        Ok(())
    }

    #[test]
    fn bantuan_dan_versi_keluar_0() {
        let (kode, out, _) = jalan(&["--help"]);
        assert_eq!(kode, KodeKeluar::Sehat);
        assert!(out.contains("Usage"));
        let (kode, out, _) = jalan(&["--version"]);
        assert_eq!(kode, KodeKeluar::Sehat);
        assert!(out.contains(perintah::VERSI));
    }

    #[test]
    fn tanpa_argumen_keluar_10_dengan_bantuan() {
        let (kode, out, err) = jalan(&[]);
        assert_eq!(kode, KodeKeluar::GalatProgram);
        assert!(out.contains("Usage"));
        assert!(!err.is_empty());
    }

    #[test]
    fn bahasa_tanpa_subperintah_keluar_10() {
        let (kode, _out, err) = jalan(&["--lang", "id"]);
        assert_eq!(kode, KodeKeluar::GalatProgram);
        assert!(!err.is_empty());
    }
}

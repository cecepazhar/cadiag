//! Perintah `cadiag agent enroll|status|run` (FR-31, FR-32).
//!
//! - `enroll <token>`: mendaftarkan agen dengan token sekali pakai, membuat
//!   pasangan kunci Ed25519, menandatangani tantangan, lalu menyimpan
//!   konfigurasi dan kunci privat ke folder data (hak berkas ketat).
//! - `status`: melaporkan konfigurasi tersimpan; berhenti jujur dengan kode 10
//!   bila agen belum terdaftar.
//! - `run`: mode konsol. Meminta tantangan baru, mengautentikasi sesi,
//!   mengirim snapshot (antrean 24 jam / 50 MB persisten bila server putus),
//!   dan mengambil perintah tertutup. `--once` menjalankan satu siklus lalu
//!   keluar; tanpa `--once` berjalan terus dengan jeda sambung acak maksimal
//!   5 menit. Tidak ada shell, transfer berkas, atau perintah bebas.

use std::io::Write;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use cadiag_agent::{
    Antrean, AuditAgen, GalatAgen, INTERVAL_BAWAAN_DETIK, IdentitasAgen, JedaSambung, KlienAgen,
    KonfigurasiAgen, KonteksKeamanan, Pemberitahuan, PemberitahuanLokal, PerintahSiap,
    SimpananAgen, acak_u8, folder_data_baku, id_pesan_baru, perintah_dan_id_dari_bingkai_server,
    proses_perintah as proses_perintah_agen,
};
use cadiag_engine::{Engine, Sampul};
use cadiag_model::{MachineId, Snapshot};
use cadiag_proto::{IdPesan, IsiPesan, Konfirmasi, Perintah, Pesan, StatusKonfirmasi, TokenServer};
use cadiag_rules::{Bahasa, Teks};
use cadiag_tests::{SumberSistem, SumberStres, status_memori};
use clap::ArgMatches;

use crate::identitas;
use crate::kode::KodeKeluar;
use crate::perintah::VERSI;

/// Skema JSON `agent enroll`.
pub const SKEMA_ENROLL: &str = "cadiag.agent.enroll/1";
/// Skema JSON `agent status`.
pub const SKEMA_STATUS: &str = "cadiag.agent.status/1";
/// Skema JSON `agent run --once`.
pub const SKEMA_RUN: &str = "cadiag.agent.run/1";

const BATAS_PERINTAH_PER_SIKLUS: usize = 50;

fn l(bahasa: Bahasa, id: &'static str, en: &'static str) -> &'static str {
    Teks::new(id, en).pilih(bahasa)
}

fn sebelah(bahasa: Bahasa, id: &str, en: &str) -> String {
    match bahasa {
        Bahasa::Indonesia => id.to_string(),
        Bahasa::Inggris => en.to_string(),
    }
}

fn detik_sekarang() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Folder data agen dari `--data-dir` atau bawaan sistem.
pub fn folder_data(cocok: Option<&ArgMatches>) -> PathBuf {
    cocok
        .and_then(|m| m.get_one::<String>("data-dir"))
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(folder_data_baku)
}

fn pesan_galat(galat: &GalatAgen, bahasa: Bahasa) -> String {
    match bahasa {
        Bahasa::Indonesia => galat.pesan_id(),
        Bahasa::Inggris => galat.pesan_en(),
    }
}

fn tulis_galat(
    perintah: &str,
    kode_galat: &str,
    pesan: &str,
    bahasa: Bahasa,
    json: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> KodeKeluar {
    if !json {
        let _ = writeln!(err, "cadiag: {pesan}");
        return KodeKeluar::GalatProgram;
    }
    match crate::keluaran::galat_json(
        perintah,
        KodeKeluar::GalatProgram,
        kode_galat,
        pesan,
        bahasa,
    ) {
        Ok(teks) => {
            if out.write_all(teks.as_bytes()).is_err() {
                return KodeKeluar::GalatProgram;
            }
            KodeKeluar::GalatProgram
        }
        Err(e) => {
            let _ = writeln!(err, "cadiag: {e}");
            KodeKeluar::GalatProgram
        }
    }
}

fn tulis_json<T: serde::Serialize>(
    nilai: &T,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<(), KodeKeluar> {
    match serde_json::to_string_pretty(nilai) {
        Ok(mut teks) => {
            teks.push('\n');
            match out.write_all(teks.as_bytes()) {
                Ok(()) => Ok(()),
                Err(_) => Err(KodeKeluar::GalatProgram),
            }
        }
        Err(e) => {
            let _ = writeln!(err, "cadiag: {e}");
            Err(KodeKeluar::GalatProgram)
        }
    }
}

/// Menjalankan `cadiag agent enroll <token>`.
pub fn jalankan_enroll(
    token_teks: &str,
    data_dir: PathBuf,
    bahasa: Bahasa,
    json: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> KodeKeluar {
    let perintah = "agent enroll";
    if token_teks.trim().is_empty() {
        let pesan = sebelah(
            bahasa,
            "token pendaftaran wajib diisi",
            "an enrolment token is required",
        );
        return tulis_galat(
            perintah,
            "argumen_tidak_valid",
            &pesan,
            bahasa,
            json,
            out,
            err,
        );
    }
    let simpanan = SimpananAgen::baru(data_dir);
    if simpanan.sudah_terdaftar() {
        let pesan = sebelah(
            bahasa,
            "agen sudah terdaftar di folder data; hapus konfigurasi agen lebih dulu untuk mendaftar ulang",
            "agent is already enrolled in the data folder; remove the agent configuration first to enrol again",
        );
        return tulis_galat(perintah, "sudah_terdaftar", &pesan, bahasa, json, out, err);
    }
    let token = match TokenServer::urai(token_teks.trim()) {
        Ok(t) => t,
        Err(e) => {
            let pesan = sebelah(bahasa, &e.pesan_id(), &e.pesan_en());
            return tulis_galat(perintah, "token_tidak_sah", &pesan, bahasa, json, out, err);
        }
    };
    let machine_id = match identitas::id_mesin() {
        Ok(id) => id,
        Err(e) => {
            let pesan = sebelah(
                bahasa,
                &format!("ID mesin gagal disusun: {e}"),
                &format!("failed to derive machine ID: {e}"),
            );
            return tulis_galat(perintah, "galat_agen", &pesan, bahasa, json, out, err);
        }
    };
    let identitas_agen = match IdentitasAgen::baru() {
        Ok(i) => i,
        Err(e) => {
            return tulis_galat(
                perintah,
                "galat_agen",
                &pesan_galat(&e, bahasa),
                bahasa,
                json,
                out,
                err,
            );
        }
    };
    let benih = identitas_agen.ke_benih();
    let alamat = token.alamat().to_string();
    let sidik_jari = token.sidik_jari().clone();
    let mut klien = match KlienAgen::dengan_identitas(token, identitas_agen) {
        Ok(k) => k,
        Err(e) => {
            return tulis_galat(
                perintah,
                "galat_agen",
                &pesan_galat(&e, bahasa),
                bahasa,
                json,
                out,
                err,
            );
        }
    };
    let daftar = match klien.daftar(&machine_id) {
        Ok(d) => d,
        Err(e) => {
            return tulis_galat(
                perintah,
                "galat_agen",
                &pesan_galat(&e, bahasa),
                bahasa,
                json,
                out,
                err,
            );
        }
    };
    if let Err(e) = klien.autentikasi(&daftar.nonce) {
        return tulis_galat(
            perintah,
            "galat_agen",
            &pesan_galat(&e, bahasa),
            bahasa,
            json,
            out,
            err,
        );
    }
    let konfigurasi = KonfigurasiAgen {
        alamat: alamat.clone(),
        sidik_jari,
        agent_id: daftar.agent_id.clone(),
        machine_id: machine_id.clone(),
        interval_detik: INTERVAL_BAWAAN_DETIK,
    };
    if let Err(e) = simpanan.simpan(&konfigurasi, &IdentitasAgen::dari_benih(benih)) {
        return tulis_galat(
            perintah,
            "galat_agen",
            &pesan_galat(&e, bahasa),
            bahasa,
            json,
            out,
            err,
        );
    }

    if json {
        let isi = serde_json::json!({
            "schema": SKEMA_ENROLL,
            "tool_version": VERSI,
            "language": bahasa.kode(),
            "ok": true,
            "exit_code": 0,
            "agent_id": daftar.agent_id.ke_hex(),
            "machine_id": machine_id.as_str(),
            "alamat": alamat,
            "interval_detik": INTERVAL_BAWAAN_DETIK,
            "message": l(
                bahasa,
                "agen terdaftar dan kunci privat tersimpan",
                "agent enrolled and private key stored",
            ),
        });
        return match tulis_json(&isi, out, err) {
            Ok(()) => KodeKeluar::Sehat,
            Err(kode) => kode,
        };
    }
    let teks = format!(
        "CADiag {VERSI} - agent enroll\n{}: {}\n{}: {}\n{}: {}\n{}: {}\n",
        l(bahasa, "Server", "Server"),
        alamat,
        l(bahasa, "ID agen", "Agent ID"),
        daftar.agent_id.ke_hex(),
        l(bahasa, "ID mesin", "Machine ID"),
        machine_id.as_str(),
        l(bahasa, "Status", "Status"),
        l(
            bahasa,
            "terdaftar; kunci privat tersimpan dengan hak ketat",
            "enrolled; private key stored with restricted permissions"
        ),
    );
    if out.write_all(teks.as_bytes()).is_err() {
        return KodeKeluar::GalatProgram;
    }
    KodeKeluar::Sehat
}

/// Menjalankan `cadiag agent status`.
pub fn jalankan_status(
    data_dir: PathBuf,
    bahasa: Bahasa,
    json: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> KodeKeluar {
    let perintah = "agent status";
    let simpanan = SimpananAgen::baru(data_dir);
    let konfigurasi = match simpanan.muat_konfigurasi() {
        Ok(k) => k,
        Err(GalatAgen::BelumTerdaftar) => {
            let pesan = sebelah(
                bahasa,
                "agen belum terdaftar di folder data; jalankan `cadiag agent enroll <token>`",
                "agent is not enrolled in the data folder; run `cadiag agent enroll <token>`",
            );
            return tulis_galat(perintah, "belum_terdaftar", &pesan, bahasa, json, out, err);
        }
        Err(e) => {
            return tulis_galat(
                perintah,
                "galat_agen",
                &pesan_galat(&e, bahasa),
                bahasa,
                json,
                out,
                err,
            );
        }
    };
    let kunci_ada = simpanan.kunci_ada();
    let utuh = simpanan.muat().is_ok();
    if json {
        let isi = serde_json::json!({
            "schema": SKEMA_STATUS,
            "tool_version": VERSI,
            "language": bahasa.kode(),
            "exit_code": 0,
            "enrolled": true,
            "key_present": kunci_ada,
            "pair_valid": utuh,
            "agent_id": konfigurasi.agent_id.ke_hex(),
            "machine_id": konfigurasi.machine_id.as_str(),
            "alamat": konfigurasi.alamat,
            "sidik_jari": konfigurasi.sidik_jari.ke_hex(),
            "interval_detik": konfigurasi.interval_detik,
        });
        return match tulis_json(&isi, out, err) {
            Ok(()) => KodeKeluar::Sehat,
            Err(kode) => kode,
        };
    }
    let kunci_teks = if kunci_ada {
        l(bahasa, "ada", "present")
    } else {
        l(bahasa, "tidak ada", "missing")
    };
    let interval_teks = format!("({}s)", konfigurasi.interval_detik);
    let teks = format!(
        "CADiag {VERSI} - agent status\n{}: {}\n{}: {}\n{}: {}\n{}: {}\n{}: {}\n{}: {} {}\n",
        l(bahasa, "Terdaftar", "Enrolled"),
        l(bahasa, "ya", "yes"),
        l(bahasa, "Server", "Server"),
        konfigurasi.alamat,
        l(bahasa, "ID agen", "Agent ID"),
        konfigurasi.agent_id.ke_hex(),
        l(bahasa, "ID mesin", "Machine ID"),
        konfigurasi.machine_id.as_str(),
        l(bahasa, "Sidik jari server", "Server fingerprint"),
        konfigurasi.sidik_jari.ke_hex(),
        l(bahasa, "Kunci privat", "Private key"),
        kunci_teks,
        interval_teks,
    );
    if out.write_all(teks.as_bytes()).is_err() {
        return KodeKeluar::GalatProgram;
    }
    KodeKeluar::Sehat
}

fn buat_snapshot(machine_id: &MachineId) -> Result<Snapshot, String> {
    let taken_at = identitas::sekarang()?;
    let sampul = Sampul {
        machine_id: machine_id.clone(),
        taken_at,
        tool_version: VERSI.to_string(),
    };
    let mut engine = Engine::baru();
    for probe in crate::dokter::probe_terpasang() {
        engine = engine.dengan_probe_bersama(probe);
    }
    engine
        .jalankan(&sampul)
        .map(|h| h.snapshot)
        .map_err(|e| e.to_string())
}

fn antrekan(pesan: &Pesan, antrean: &mut Antrean, sekarang: u64) -> Result<(), GalatAgen> {
    let bingkai = pesan.ke_bingkai().map_err(GalatAgen::Protokol)?;
    let _ = antrean.masukkan(pesan.id.clone(), bingkai, sekarang)?;
    Ok(())
}

fn kirim_antrean(
    klien: &mut KlienAgen,
    antrean: &mut Antrean,
    sekarang: u64,
) -> Result<usize, GalatAgen> {
    let mut terkirim = 0_usize;
    for id in antrean.untuk_dikirim(sekarang) {
        let bingkai = match antrean.ambil(&id) {
            Some(item) => item.bingkai.clone(),
            None => continue,
        };
        let hasil = klien.kirim_bingkai_mentah(&bingkai)?;
        if (hasil.status == 200 || hasil.status == 409) && antrean.hapus(&id) {
            terkirim = terkirim.saturating_add(1);
        }
    }
    Ok(terkirim)
}

fn tambah_snapshot(
    snapshot: Snapshot,
    antrean: &mut Antrean,
    sekarang: u64,
) -> Result<(), GalatAgen> {
    let pesan = Pesan::new(
        id_pesan_baru("snap")?,
        IsiPesan::Snapshot(Box::new(snapshot)),
    );
    antrekan(&pesan, antrean, sekarang)
}

fn tambah_ack(
    merujuk: IdPesan,
    status: StatusKonfirmasi,
    antrean: &mut Antrean,
    sekarang: u64,
) -> Result<(), GalatAgen> {
    let pesan = Pesan::new(
        id_pesan_baru("ack")?,
        IsiPesan::Konfirmasi(Konfirmasi { merujuk, status }),
    );
    antrekan(&pesan, antrean, sekarang)
}

struct HasilSiklus {
    perintah: usize,
    terkirim: usize,
    sisa_antrean: usize,
}

struct KonteksPerintah<'a> {
    konfigurasi: &'a mut KonfigurasiAgen,
    simpanan: &'a SimpananAgen,
    antrean: &'a mut Antrean,
    bahasa: Bahasa,
    log: &'a mut dyn Write,
    catat: bool,
}

/// Pemberitahuan lokal mode konsol: ditulis ke stderr pengguna sebelum
/// perintah tertutup dijalankan (03 bagian 3, CD-043).
struct PemberitahuanKonsol<'a> {
    log: &'a mut dyn Write,
    bahasa: Bahasa,
}

impl PemberitahuanLokal for PemberitahuanKonsol<'_> {
    fn tampilkan(&mut self, pemberitahuan: &Pemberitahuan) -> Result<(), GalatAgen> {
        let teks = match self.bahasa {
            Bahasa::Indonesia => pemberitahuan.teks_id(),
            Bahasa::Inggris => pemberitahuan.teks_en(),
        };
        writeln!(self.log, "{teks}")
            .map_err(|e| GalatAgen::Data(format!("pemberitahuan lokal gagal ditampilkan: {e}")))
    }
}

/// Susun konteks keselamatan dari bacaan nyata; nilai yang tidak dibaca
/// dibiarkan `None` (bukan dikarang). Suhu hanya dibaca bila perintahnya
/// benar-benar tes stres agar perintah lain tidak tertunda.
fn konteks_keamanan(perlu_suhu: bool) -> KonteksKeamanan {
    let ram = status_memori().map(|s| s.tersedia_bytes).unwrap_or(0);
    let suhu = if perlu_suhu {
        let mut sumber = SumberSistem::baru();
        let sampel = sumber.sampel();
        sampel.suhu_c.value().copied()
    } else {
        None
    };
    KonteksKeamanan::baru(ram, suhu, None, None, false)
}

fn perlu_baca_suhu(bingkai: &[u8]) -> bool {
    matches!(
        perintah_dan_id_dari_bingkai_server(true, bingkai),
        Ok((_, Perintah::CpuTestShort))
    )
}

/// Terima perintah lewat pemeriksaan agen: daftar tertutup, batas
/// keselamatan, pemberitahuan lokal konsol, dan audit (CD-043).
fn terima_perintah(
    bingkai: &[u8],
    konteks: &KonteksKeamanan,
    bahasa: Bahasa,
    log: &mut dyn Write,
    audit: &mut AuditAgen,
) -> Result<PerintahSiap, GalatAgen> {
    let mut notifikasi = PemberitahuanKonsol { log, bahasa };
    proses_perintah_agen(true, bingkai, konteks, &mut notifikasi, audit)
}

fn proses_perintah(
    id: IdPesan,
    perintah: Perintah,
    ctx: &mut KonteksPerintah<'_>,
) -> Result<(), GalatAgen> {
    let sekarang = detik_sekarang();
    let bahasa = ctx.bahasa;
    match perintah {
        Perintah::RescanAll | Perintah::SmartRefresh => {
            let snapshot = buat_snapshot(&ctx.konfigurasi.machine_id).map_err(GalatAgen::Data)?;
            tambah_snapshot(snapshot, ctx.antrean, sekarang)?;
            tambah_ack(id, StatusKonfirmasi::Ok, ctx.antrean, sekarang)?;
            if ctx.catat {
                let _ = writeln!(
                    ctx.log,
                    "{}: {}",
                    l(bahasa, "perintah", "command"),
                    perintah.nama()
                );
            }
        }
        Perintah::SetInterval { detik } => {
            ctx.konfigurasi.interval_detik = detik;
            ctx.simpanan
                .simpan_konfigurasi(ctx.konfigurasi)
                .map_err(|e| {
                    GalatAgen::Data(match bahasa {
                        Bahasa::Indonesia => e.pesan_id(),
                        Bahasa::Inggris => e.pesan_en(),
                    })
                })?;
            tambah_ack(id, StatusKonfirmasi::Ok, ctx.antrean, sekarang)?;
            if ctx.catat {
                let _ = writeln!(
                    ctx.log,
                    "{}: SetInterval {}s",
                    l(bahasa, "perintah", "command"),
                    detik
                );
            }
        }
        Perintah::CpuTestShort | Perintah::RamTestQuick => {
            // Tes aman dari dashboard belum dijalankan agen konsol tahap ini;
            // konfirmasi gagal secara jujur, bukan mengaku selesai.
            tambah_ack(id, StatusKonfirmasi::Gagal, ctx.antrean, sekarang)?;
            if ctx.catat {
                let _ = writeln!(
                    ctx.log,
                    "{}: {} ({})",
                    l(bahasa, "perintah", "command"),
                    perintah.nama(),
                    l(
                        bahasa,
                        "belum dijalankan agen konsol tahap ini",
                        "not executed by the console agent at this stage"
                    )
                );
            }
        }
    }
    Ok(())
}

/// Status konfirmasi untuk perintah yang ditolak sebelum dijalankan: pelanggaran
/// batas keselamatan dikonfirmasi `rejected`, penolakan lain `failed`.
fn status_penolakan(galat: &GalatAgen) -> StatusKonfirmasi {
    match galat {
        GalatAgen::Keamanan(_) => StatusKonfirmasi::Ditolak,
        _ => StatusKonfirmasi::Gagal,
    }
}

/// Keluaran dan penampung audit untuk satu siklus `agent run`.
///
/// Dikumpulkan dalam satu struct agar tanda tangan `siklus` tetap ringkas dan
/// `AuditAgen` yang sama dipakai lintas siklus selama proses berjalan.
struct KeluaranSiklus<'a> {
    bahasa: Bahasa,
    log: &'a mut dyn Write,
    err: &'a mut dyn Write,
    catat: bool,
    audit: &'a mut AuditAgen,
}

fn siklus(
    klien: &mut KlienAgen,
    konfigurasi: &mut KonfigurasiAgen,
    simpanan: &SimpananAgen,
    antrean: &mut Antrean,
    keluaran: &mut KeluaranSiklus<'_>,
) -> Result<HasilSiklus, GalatAgen> {
    let bahasa = keluaran.bahasa;
    let catat = keluaran.catat;
    let nonce = klien.minta_tantangan()?;
    klien.autentikasi(&nonce)?;
    let sekarang = detik_sekarang();
    let mut terkirim = kirim_antrean(klien, antrean, sekarang)?;

    let mut jumlah_perintah = 0_usize;
    loop {
        if jumlah_perintah >= BATAS_PERINTAH_PER_SIKLUS {
            break;
        }
        match klien.ambil_bingkai_perintah()? {
            Some(bingkai) => {
                let konteks = konteks_keamanan(perlu_baca_suhu(&bingkai));
                let diterima = terima_perintah(
                    &bingkai,
                    &konteks,
                    bahasa,
                    &mut *keluaran.err,
                    &mut *keluaran.audit,
                );
                match diterima {
                    Ok(siap) => {
                        let mut ctx = KonteksPerintah {
                            konfigurasi,
                            simpanan,
                            antrean,
                            bahasa,
                            log: &mut *keluaran.log,
                            catat,
                        };
                        proses_perintah(siap.id, siap.perintah, &mut ctx)?;
                    }
                    Err(galat) => {
                        let Ok((id, perintah)) =
                            perintah_dan_id_dari_bingkai_server(true, &bingkai)
                        else {
                            return Err(galat);
                        };
                        let status = status_penolakan(&galat);
                        let sekarang = detik_sekarang();
                        tambah_ack(id, status, antrean, sekarang)?;
                        if catat {
                            let pesan = match bahasa {
                                Bahasa::Indonesia => galat.pesan_id(),
                                Bahasa::Inggris => galat.pesan_en(),
                            };
                            let _ = writeln!(
                                keluaran.log,
                                "{}: {} ({})",
                                l(bahasa, "perintah ditolak", "command rejected"),
                                perintah.nama(),
                                pesan
                            );
                        }
                    }
                }
                jumlah_perintah = jumlah_perintah.saturating_add(1);
                terkirim = terkirim.saturating_add(kirim_antrean(klien, antrean, sekarang)?);
            }
            None => break,
        }
    }
    Ok(HasilSiklus {
        perintah: jumlah_perintah,
        terkirim,
        sisa_antrean: antrean.jumlah(),
    })
}

/// Menjalankan `cadiag agent run` (mode konsol).
pub fn jalankan_run(
    data_dir: PathBuf,
    sekali: bool,
    bahasa: Bahasa,
    json: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> KodeKeluar {
    let perintah = "agent run";
    let simpanan = SimpananAgen::baru(data_dir);
    let (mut konfigurasi, identitas_agen) = match simpanan.muat() {
        Ok(pasangan) => pasangan,
        Err(GalatAgen::BelumTerdaftar) => {
            let pesan = sebelah(
                bahasa,
                "agen belum terdaftar di folder data; jalankan `cadiag agent enroll <token>` lebih dulu",
                "agent is not enrolled in the data folder; run `cadiag agent enroll <token>` first",
            );
            return tulis_galat(perintah, "belum_terdaftar", &pesan, bahasa, json, out, err);
        }
        Err(e) => {
            return tulis_galat(
                perintah,
                "galat_agen",
                &pesan_galat(&e, bahasa),
                bahasa,
                json,
                out,
                err,
            );
        }
    };
    let mut klien = match KlienAgen::dari_tersimpan(
        &konfigurasi.alamat,
        &konfigurasi.sidik_jari,
        identitas_agen,
        konfigurasi.agent_id.clone(),
    ) {
        Ok(k) => k,
        Err(e) => {
            return tulis_galat(
                perintah,
                "galat_agen",
                &pesan_galat(&e, bahasa),
                bahasa,
                json,
                out,
                err,
            );
        }
    };
    let mut antrean = match simpanan.muat_antrean(detik_sekarang()) {
        Ok(a) => a,
        Err(e) => {
            return tulis_galat(
                perintah,
                "galat_agen",
                &pesan_galat(&e, bahasa),
                bahasa,
                json,
                out,
                err,
            );
        }
    };

    let mut jeda = JedaSambung::baru();
    let mut audit = AuditAgen::baru();
    let mut siklus_ke: u64 = 0;
    loop {
        siklus_ke = siklus_ke.saturating_add(1);
        // Susun snapshot lebih dulu lalu antrekan agar data tetap terkirim
        // saat server sedang putus (antrean 24 jam / 50 MB persisten).
        let snapshot = match buat_snapshot(&konfigurasi.machine_id) {
            Ok(s) => s,
            Err(alasan) => {
                let pesan = sebelah(
                    bahasa,
                    &format!("snapshot gagal disusun: {alasan}"),
                    &format!("failed to build snapshot: {alasan}"),
                );
                return tulis_galat(perintah, "galat_agen", &pesan, bahasa, json, out, err);
            }
        };
        let sekarang = detik_sekarang();
        if let Err(e) = tambah_snapshot(snapshot, &mut antrean, sekarang) {
            return tulis_galat(
                perintah,
                "galat_agen",
                &pesan_galat(&e, bahasa),
                bahasa,
                json,
                out,
                err,
            );
        }
        if let Err(e) = simpanan.simpan_antrean(&antrean) {
            return tulis_galat(
                perintah,
                "galat_agen",
                &pesan_galat(&e, bahasa),
                bahasa,
                json,
                out,
                err,
            );
        }
        let hasil = {
            let mut keluaran = KeluaranSiklus {
                bahasa,
                log: &mut *out,
                err: &mut *err,
                catat: !json,
                audit: &mut audit,
            };
            siklus(
                &mut klien,
                &mut konfigurasi,
                &simpanan,
                &mut antrean,
                &mut keluaran,
            )
        };
        let simpan_hasil = simpanan.simpan_antrean(&antrean);
        match hasil {
            Ok(ringkasan) => {
                jeda.reset();
                if json && sekali {
                    let isi = serde_json::json!({
                        "schema": SKEMA_RUN,
                        "tool_version": VERSI,
                        "language": bahasa.kode(),
                        "ok": true,
                        "exit_code": 0,
                        "status": "sent",
                        "cycles": siklus_ke,
                        "commands": ringkasan.perintah,
                        "frames_sent": ringkasan.terkirim,
                        "queued": ringkasan.sisa_antrean,
                        "interval_detik": konfigurasi.interval_detik,
                    });
                    return match tulis_json(&isi, out, err) {
                        Ok(()) => KodeKeluar::Sehat,
                        Err(kode) => kode,
                    };
                }
                if !json {
                    let baris = format!(
                        "{} {}: {}={}, {}={}, {}={}\n",
                        l(
                            bahasa,
                            "Agen terautentikasi; siklus",
                            "Agent authenticated; cycle"
                        ),
                        siklus_ke,
                        l(bahasa, "bingkai terkirim", "frames sent"),
                        ringkasan.terkirim,
                        l(bahasa, "perintah", "commands"),
                        ringkasan.perintah,
                        l(bahasa, "antrean", "queued"),
                        ringkasan.sisa_antrean
                    );
                    let _ = out.write_all(baris.as_bytes());
                    let _ = out.flush();
                }
                if sekali {
                    return KodeKeluar::Sehat;
                }
            }
            Err(e) => {
                if let Err(simpan) = simpan_hasil {
                    let _ = writeln!(err, "cadiag: {}", pesan_galat(&simpan, bahasa));
                }
                let pesan = sebelah(
                    bahasa,
                    &format!(
                        "{}; data disimpan di antrean ({} pesan, {} bita)",
                        pesan_galat(&e, bahasa),
                        antrean.jumlah(),
                        antrean.total_bita()
                    ),
                    &format!(
                        "{}; data saved in queue ({} messages, {} bytes)",
                        pesan_galat(&e, bahasa),
                        antrean.jumlah(),
                        antrean.total_bita()
                    ),
                );
                if sekali {
                    return tulis_galat(perintah, "galat_agen", &pesan, bahasa, json, out, err);
                }
                if !json {
                    let _ = writeln!(err, "cadiag: {pesan}");
                }
                let tidur = jeda.berikut(acak_u8());
                std::thread::sleep(Duration::from_secs(tidur));
            }
        }
        if !sekali {
            let tidur = Duration::from_secs(u64::from(konfigurasi.interval_detik.max(1)));
            std::thread::sleep(tidur);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cadiag_agent::{GIB, GalatKeamanan, HasilAudit};

    type Galat = Box<dyn std::error::Error>;

    fn bingkai(perintah: Perintah) -> Result<Vec<u8>, Galat> {
        let pesan = Pesan::new(IdPesan::new("cmd-uji")?, IsiPesan::Perintah(perintah));
        Ok(pesan.ke_bingkai()?)
    }

    #[test]
    fn konsol_memakai_pemberitahuan_dan_audit_agen() -> Result<(), Galat> {
        let bingkai = bingkai(Perintah::RescanAll)?;
        let konteks = KonteksKeamanan::baru(8 * GIB, Some(50.0), None, None, false);
        let mut log: Vec<u8> = Vec::new();
        let mut audit = AuditAgen::baru();
        let siap = terima_perintah(&bingkai, &konteks, Bahasa::Indonesia, &mut log, &mut audit)?;
        assert_eq!(siap.perintah, Perintah::RescanAll);
        let teks = String::from_utf8(log)?;
        assert!(
            teks.contains("CADiag: perintah dari server"),
            "pemberitahuan konsol tidak tampil: {teks}"
        );
        assert_eq!(audit.jumlah_hasil(HasilAudit::Diterima), 1);
        assert_eq!(audit.jumlah_hasil(HasilAudit::Ditolak), 0);
        Ok(())
    }

    #[test]
    fn konsol_menolak_tes_di_luar_batas_keselamatan_dan_mencatat_audit() -> Result<(), Galat> {
        let bingkai = bingkai(Perintah::CpuTestShort)?;
        let konteks = KonteksKeamanan::baru(8 * GIB, Some(96.0), None, None, false);
        let mut log: Vec<u8> = Vec::new();
        let mut audit = AuditAgen::baru();
        let hasil = terima_perintah(&bingkai, &konteks, Bahasa::Indonesia, &mut log, &mut audit);
        assert!(matches!(
            hasil,
            Err(GalatAgen::Keamanan(GalatKeamanan::SuhuTerlaluTinggi { .. }))
        ));
        assert!(
            log.is_empty(),
            "tes yang ditolak tidak boleh diberi pemberitahuan jalan"
        );
        assert_eq!(audit.jumlah_hasil(HasilAudit::Ditolak), 1);
        assert_eq!(audit.jumlah_hasil(HasilAudit::Diterima), 0);
        Ok(())
    }

    #[test]
    fn penolakan_batas_keselamatan_dikonfirmasi_ditolak() -> Result<(), Galat> {
        let bingkai = bingkai(Perintah::CpuTestShort)?;
        let konteks = KonteksKeamanan::baru(8 * GIB, Some(96.0), None, None, false);
        let mut log: Vec<u8> = Vec::new();
        let mut audit = AuditAgen::baru();
        let galat =
            match terima_perintah(&bingkai, &konteks, Bahasa::Indonesia, &mut log, &mut audit) {
                Err(galat) => galat,
                Ok(_) => return Err("tes di atas batas suhu harus ditolak".into()),
            };
        assert_eq!(status_penolakan(&galat), StatusKonfirmasi::Ditolak);
        assert_eq!(
            status_penolakan(&GalatAgen::Data("contoh".to_string())),
            StatusKonfirmasi::Gagal
        );
        Ok(())
    }
}

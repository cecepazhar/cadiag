//! Daftar perintah CLI CADiag menurut 02-Arsitektur bagian 7.
//!
//! Pohon perintah punya 25 perintah daun: `summary`, `cpu`, `ram`, `gpu`,
//! `storage`, `battery`, `ports`, `sensors`, `software`, `test
//! cpu|ram|audio|speed`, `inspect`, `report`, `history`, `crash`, `verify-hw`,
//! `ai`, `license`, `agent enroll|status|run`, `tui`, dan `doctor`.
//!
//! Sejak CD-023 semua perintah Free berjalan; perintah paket Pro berhenti
//! dengan kode 4 (butuh lisensi). Sejak CD-039 `agent enroll|status|run`
//! tersambung ke crate `cadiag-agent` (FR-31); `tui` berjalan sejak CD-024.

use cadiag_rules::{Bahasa, Teks};
use clap::{Arg, ArgAction, ArgMatches, Command};

/// Versi alat, dari `Cargo.toml`.
pub const VERSI: &str = env!("CARGO_PKG_VERSION");

/// Paket yang memiliki sebuah perintah.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Paket {
    /// Paket Free: bisa dipakai tanpa lisensi.
    Gratis,
    /// Paket Pro (01-PRD bagian 3): butuh lisensi.
    Pro,
}

/// Subperintah `test`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tes {
    /// `test cpu`: stres CPU.
    Cpu,
    /// `test ram`: uji RAM kosong (Pro).
    Ram,
    /// `test audio`: tes audio kiri/kanan.
    Audio,
    /// `test speed`: uji kewajaran kecepatan (Pro).
    Speed,
}

impl Tes {
    /// Nama subperintah.
    pub const SEMUA: [Tes; 4] = [Tes::Cpu, Tes::Ram, Tes::Audio, Tes::Speed];

    /// Nama subperintah untuk clap.
    pub fn nama(self) -> &'static str {
        match self {
            Tes::Cpu => "cpu",
            Tes::Ram => "ram",
            Tes::Audio => "audio",
            Tes::Speed => "speed",
        }
    }

    fn dari_nama(nama: &str) -> Option<Tes> {
        Tes::SEMUA.into_iter().find(|t| t.nama() == nama)
    }
}

/// Subperintah `agent`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Agen {
    /// `agent enroll`: daftarkan agen dengan token.
    Enroll,
    /// `agent status`: status agen.
    Status,
    /// `agent run`: jalankan agen di mode konsol.
    Run,
}

impl Agen {
    /// Semua subperintah agen.
    pub const SEMUA: [Agen; 3] = [Agen::Enroll, Agen::Status, Agen::Run];

    /// Nama subperintah untuk clap.
    pub fn nama(self) -> &'static str {
        match self {
            Agen::Enroll => "enroll",
            Agen::Status => "status",
            Agen::Run => "run",
        }
    }

    fn dari_nama(nama: &str) -> Option<Agen> {
        Agen::SEMUA.into_iter().find(|a| a.nama() == nama)
    }
}

/// Perintah daun CLI CADiag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Perintah {
    /// `summary`: ringkasan sistem.
    Summary,
    /// `cpu`: data CPU.
    Cpu,
    /// `ram`: data RAM.
    Ram,
    /// `gpu`: GPU, monitor, EDID.
    Gpu,
    /// `storage`: disk dan SMART.
    Storage,
    /// `battery`: baterai dan daya.
    Battery,
    /// `ports`: port dan perangkat.
    Ports,
    /// `sensors`: sensor.
    Sensors,
    /// `software`: software, driver, update tertunda.
    Software,
    /// `test <tes>`: uji CPU, RAM, audio, atau kecepatan.
    Test(Tes),
    /// `inspect`: inspeksi terpandu.
    Inspect,
    /// `report`: laporan HTML A4 (Pro).
    Report,
    /// `history`: riwayat dan perbandingan (Pro).
    History,
    /// `crash`: analisa crash (Pro).
    Crash,
    /// `verify-hw`: cek kejanggalan identitas hardware (Pro).
    VerifyHw,
    /// `ai`: ringkasan AI dengan key pengguna (Pro).
    Ai,
    /// `license`: status lisensi.
    License,
    /// `agent <aksi>`: perintah agen.
    Agent(Agen),
    /// `tui`: antarmuka teks CATUI.
    Tui,
    /// `doctor`: apa yang bisa dan tidak bisa dibaca.
    Doctor,
}

impl Perintah {
    /// Nama lengkap perintah, misalnya `test ram`.
    pub fn nama(self) -> &'static str {
        match self {
            Perintah::Summary => "summary",
            Perintah::Cpu => "cpu",
            Perintah::Ram => "ram",
            Perintah::Gpu => "gpu",
            Perintah::Storage => "storage",
            Perintah::Battery => "battery",
            Perintah::Ports => "ports",
            Perintah::Sensors => "sensors",
            Perintah::Software => "software",
            Perintah::Test(Tes::Cpu) => "test cpu",
            Perintah::Test(Tes::Ram) => "test ram",
            Perintah::Test(Tes::Audio) => "test audio",
            Perintah::Test(Tes::Speed) => "test speed",
            Perintah::Inspect => "inspect",
            Perintah::Report => "report",
            Perintah::History => "history",
            Perintah::Crash => "crash",
            Perintah::VerifyHw => "verify-hw",
            Perintah::Ai => "ai",
            Perintah::License => "license",
            Perintah::Agent(Agen::Enroll) => "agent enroll",
            Perintah::Agent(Agen::Status) => "agent status",
            Perintah::Agent(Agen::Run) => "agent run",
            Perintah::Tui => "tui",
            Perintah::Doctor => "doctor",
        }
    }

    /// Paket pemilik perintah (01-PRD bagian 3).
    pub fn paket(self) -> Paket {
        match self {
            Perintah::Report
            | Perintah::History
            | Perintah::Crash
            | Perintah::VerifyHw
            | Perintah::Ai
            | Perintah::Test(Tes::Ram)
            | Perintah::Test(Tes::Speed) => Paket::Pro,
            _ => Paket::Gratis,
        }
    }
}

/// Teks dua bahasa yang dipilih sesuai bahasa keluaran.
fn teks(bahasa: Bahasa, id: &'static str, en: &'static str) -> &'static str {
    Teks::new(id, en).pilih(bahasa)
}

/// Perintah daun tanpa argumen tambahan.
fn daun(nama: &'static str, id: &'static str, en: &'static str, bahasa: Bahasa) -> Command {
    Command::new(nama).about(teks(bahasa, id, en))
}

/// Pohon perintah `cadiag` dalam bahasa yang dipilih.
pub fn bangun(bahasa: Bahasa) -> Command {
    let mut cmd = Command::new("cadiag")
        .version(VERSI)
        .about(teks(
            bahasa,
            "Diagnosa hardware untuk satu PC dan armada",
            "Hardware diagnostics for one PC and a fleet",
        ))
        .arg_required_else_help(true)
        .arg(
            Arg::new("json")
                .long("json")
                .global(true)
                .action(ArgAction::SetTrue)
                .help(teks(
                    bahasa,
                    "Keluaran JSON untuk mesin",
                    "Machine-readable JSON output",
                )),
        )
        .arg(
            Arg::new("lang")
                .long("lang")
                .global(true)
                .value_name("id|en")
                .value_parser(["id", "en"])
                .ignore_case(true)
                .help(teks(
                    bahasa,
                    "Bahasa keluaran: id atau en",
                    "Output language: id or en",
                )),
        );

    for (nama, id, en) in [
        ("summary", "Ringkasan sistem", "System summary"),
        (
            "cpu",
            "CPU: topologi, cache, instruksi, frekuensi",
            "CPU: topology, cache, features, frequency",
        ),
        (
            "ram",
            "RAM: slot, kapasitas, kecepatan, dugaan channel",
            "RAM: slots, capacity, speed, channel estimate",
        ),
        ("gpu", "GPU, monitor, dan EDID", "GPU, monitors, and EDID"),
        ("storage", "Disk dan SMART", "Disks and SMART"),
        ("battery", "Baterai dan daya", "Battery and power"),
        (
            "ports",
            "Port, perangkat, dan jaringan",
            "Ports, devices, and network",
        ),
        (
            "sensors",
            "Sensor suhu, kipas, dan tegangan",
            "Temperature, fan, and voltage sensors",
        ),
        (
            "software",
            "Software, driver, dan update tertunda",
            "Software, drivers, and pending updates",
        ),
    ] {
        cmd = cmd.subcommand(daun(nama, id, en, bahasa));
    }

    let tes = Command::new("test")
        .about(teks(bahasa, "Jalankan satu tes aman", "Run one safe test"))
        .subcommand_required(true)
        .arg_required_else_help(true)
        .subcommand(
            Command::new("cpu")
                .about(teks(
                    bahasa,
                    "Stres CPU dengan henti otomatis menurut suhu",
                    "CPU stress with automatic temperature stop",
                ))
                .arg(
                    Arg::new("seconds")
                        .long("seconds")
                        .value_name("DETIK")
                        .value_parser(clap::value_parser!(u64).range(1..=60))
                        .default_value("60")
                        .help(teks(
                            bahasa,
                            "Lama stres dalam detik (1-60, bawaan 60)",
                            "Stress duration in seconds (1-60, default 60)",
                        )),
                ),
        )
        .subcommand(daun(
            "ram",
            "Uji RAM kosong (Pro)",
            "Free-memory RAM test (Pro)",
            bahasa,
        ))
        .subcommand(
            Command::new("audio")
                .about(teks(
                    bahasa,
                    "Tes audio kiri dan kanan (tanpa suara kecuali --play)",
                    "Left and right audio test (silent unless --play)",
                ))
                .arg(
                    Arg::new("play")
                        .long("play")
                        .action(ArgAction::SetTrue)
                        .help(teks(
                            bahasa,
                            "Benar-benar memutar suara (hitung mundur 3 detik, volume 30%)",
                            "Actually play sound (3-second countdown, 30% volume)",
                        )),
                )
                .arg(
                    Arg::new("mode")
                        .long("mode")
                        .value_name("MODE")
                        .value_parser(["left", "right", "both", "sweep", "mic"])
                        .ignore_case(true)
                        .default_value("both")
                        .help(teks(
                            bahasa,
                            "Mode: left, right, both, sweep, atau mic",
                            "Mode: left, right, both, sweep, or mic",
                        )),
                )
                .arg(
                    Arg::new("frequency-hz")
                        .long("frequency-hz")
                        .value_name("HZ")
                        .value_parser(clap::value_parser!(f32))
                        .default_value("440")
                        .help(teks(
                            bahasa,
                            "Frekuensi nada dalam Hz (bawaan 440)",
                            "Tone frequency in Hz (default 440)",
                        )),
                )
                .arg(
                    Arg::new("duration-ms")
                        .long("duration-ms")
                        .value_name("MS")
                        .value_parser(clap::value_parser!(u32).range(100..=10_000))
                        .default_value("1000")
                        .help(teks(
                            bahasa,
                            "Lama nada dalam milidetik (100-10000, bawaan 1000)",
                            "Tone duration in milliseconds (100-10000, default 1000)",
                        )),
                ),
        )
        .subcommand(daun(
            "speed",
            "Uji kewajaran kecepatan CPU, RAM, disk (Pro)",
            "CPU, RAM, disk speed sanity check (Pro)",
            bahasa,
        ));
    cmd = cmd.subcommand(tes);

    for (nama, id, en) in [
        ("inspect", "Inspeksi terpandu", "Guided inspection"),
        (
            "report",
            "Laporan HTML A4 berlogo (Pro)",
            "A4 HTML report with logo (Pro)",
        ),
        (
            "history",
            "Riwayat dan perbandingan dua pemeriksaan (Pro)",
            "History and comparison of two checks (Pro)",
        ),
        (
            "crash",
            "Analisa crash Windows dan Linux (Pro)",
            "Windows and Linux crash analysis (Pro)",
        ),
        (
            "verify-hw",
            "Cek kejanggalan identitas hardware (Pro)",
            "Hardware identity anomaly check (Pro)",
        ),
        (
            "ai",
            "Ringkasan AI dengan key pengguna (Pro)",
            "AI summary with your own key (Pro)",
        ),
        ("license", "Status lisensi", "Licence status"),
    ] {
        cmd = cmd.subcommand(daun(nama, id, en, bahasa));
    }

    let agen = Command::new("agent")
        .about(teks(bahasa, "Perintah agen", "Agent commands"))
        .subcommand_required(true)
        .arg_required_else_help(true)
        .arg(
            Arg::new("data-dir")
                .long("data-dir")
                .global(true)
                .value_name("FOLDER")
                .help(teks(
                    bahasa,
                    "Folder data agen (bawaan: folder data sistem)",
                    "Agent data folder (default: system data folder)",
                )),
        )
        .subcommand(
            Command::new("enroll")
                .about(teks(
                    bahasa,
                    "Daftarkan agen dengan token sekali pakai",
                    "Register the agent with a one-time token",
                ))
                .arg(
                    Arg::new("token")
                        .value_name("TOKEN")
                        .required(true)
                        .help(teks(
                            bahasa,
                            "Token pendaftaran sekali pakai dari server",
                            "One-time enrolment token from the server",
                        )),
                ),
        )
        .subcommand(daun("status", "Status agen", "Agent status", bahasa))
        .subcommand(
            Command::new("run")
                .about(teks(
                    bahasa,
                    "Jalankan agen di mode konsol",
                    "Run the agent in console mode",
                ))
                .arg(
                    Arg::new("once")
                        .long("once")
                        .action(ArgAction::SetTrue)
                        .help(teks(
                            bahasa,
                            "Satu siklus lalu keluar (untuk uji/otomasi)",
                            "Run one cycle then exit (for tests/automation)",
                        )),
                ),
        );
    cmd = cmd.subcommand(agen);

    let tui = Command::new("tui")
        .about(teks(bahasa, "Antarmuka teks CATUI", "CATUI text interface"))
        .arg(
            Arg::new("width")
                .long("width")
                .value_name("KOLOM")
                .value_parser(clap::value_parser!(u16).range(40..=240))
                .default_value("80")
                .help(teks(
                    bahasa,
                    "Lebar render offscreen --json (40-240, bawaan 80)",
                    "Offscreen render width for --json (40-240, default 80)",
                )),
        )
        .arg(
            Arg::new("height")
                .long("height")
                .value_name("BARIS")
                .value_parser(clap::value_parser!(u16).range(12..=120))
                .default_value("24")
                .help(teks(
                    bahasa,
                    "Tinggi render offscreen --json (12-120, bawaan 24)",
                    "Offscreen render height for --json (12-120, default 24)",
                )),
        );
    cmd.subcommand(tui).subcommand(daun(
        "doctor",
        "Periksa apa yang bisa dan tidak bisa dibaca",
        "Check what can and cannot be read",
        bahasa,
    ))
}

/// Perintah daun dari hasil parse clap; `None` bila tidak ada subperintah.
pub fn dari_matches(cocok: &ArgMatches) -> Option<Perintah> {
    let (nama, sub) = cocok.subcommand()?;
    match nama {
        "summary" => Some(Perintah::Summary),
        "cpu" => Some(Perintah::Cpu),
        "ram" => Some(Perintah::Ram),
        "gpu" => Some(Perintah::Gpu),
        "storage" => Some(Perintah::Storage),
        "battery" => Some(Perintah::Battery),
        "ports" => Some(Perintah::Ports),
        "sensors" => Some(Perintah::Sensors),
        "software" => Some(Perintah::Software),
        "test" => {
            let (sub_nama, _) = sub.subcommand()?;
            Tes::dari_nama(sub_nama).map(Perintah::Test)
        }
        "inspect" => Some(Perintah::Inspect),
        "report" => Some(Perintah::Report),
        "history" => Some(Perintah::History),
        "crash" => Some(Perintah::Crash),
        "verify-hw" => Some(Perintah::VerifyHw),
        "ai" => Some(Perintah::Ai),
        "license" => Some(Perintah::License),
        "agent" => {
            let (sub_nama, _) = sub.subcommand()?;
            Agen::dari_nama(sub_nama).map(Perintah::Agent)
        }
        "tui" => Some(Perintah::Tui),
        "doctor" => Some(Perintah::Doctor),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argumen(daftar: &[&str]) -> Vec<String> {
        let mut penuh = vec!["cadiag".to_string()];
        penuh.extend(daftar.iter().map(|s| (*s).to_string()));
        penuh
    }

    fn urai(daftar: &[&str]) -> Option<Perintah> {
        let cocok = bangun(Bahasa::Indonesia).try_get_matches_from(argumen(daftar));
        cocok.ok().as_ref().and_then(dari_matches)
    }

    /// Semua perintah daun, mengikuti pohon clap.
    fn daun_pohon(cmd: &Command, awalan: &str, keluar: &mut Vec<String>) {
        for sub in cmd.get_subcommands() {
            let nama = sub.get_name();
            let penuh = if awalan.is_empty() {
                nama.to_string()
            } else {
                format!("{awalan} {nama}")
            };
            if sub.get_subcommands().next().is_some() {
                daun_pohon(sub, &penuh, keluar);
            } else {
                keluar.push(penuh);
            }
        }
    }

    #[test]
    fn pohon_perintah_sesuai_02_bagian_7() {
        let mut dapat = Vec::new();
        daun_pohon(&bangun(Bahasa::Indonesia), "", &mut dapat);
        dapat.sort();
        let mut diharapkan = [
            "summary",
            "cpu",
            "ram",
            "gpu",
            "storage",
            "battery",
            "ports",
            "sensors",
            "software",
            "test cpu",
            "test ram",
            "test audio",
            "test speed",
            "inspect",
            "report",
            "history",
            "crash",
            "verify-hw",
            "ai",
            "license",
            "agent enroll",
            "agent status",
            "agent run",
            "tui",
            "doctor",
        ];
        diharapkan.sort();
        assert_eq!(dapat.len(), 25);
        assert_eq!(dapat, diharapkan);
    }

    #[test]
    fn setiap_perintah_daun_dikenali() {
        for daftar in [
            vec!["summary"],
            vec!["cpu"],
            vec!["ram"],
            vec!["gpu"],
            vec!["storage"],
            vec!["battery"],
            vec!["ports"],
            vec!["sensors"],
            vec!["software"],
            vec!["test", "cpu"],
            vec!["test", "ram"],
            vec!["test", "audio"],
            vec!["test", "speed"],
            vec!["inspect"],
            vec!["report"],
            vec!["history"],
            vec!["crash"],
            vec!["verify-hw"],
            vec!["ai"],
            vec!["license"],
            vec!["agent", "enroll"],
            vec!["agent", "status"],
            vec!["agent", "run"],
            vec!["tui"],
            vec!["doctor"],
        ] {
            let mut argumen_uji = daftar.clone();
            if daftar == ["agent", "enroll"] {
                argumen_uji.push("token-uji");
            }
            let perintah = urai(&argumen_uji);
            assert!(perintah.is_some(), "perintah {daftar:?} tidak dikenali");
            let perintah = perintah.unwrap_or(Perintah::Doctor);
            let nama = perintah.nama();
            assert_eq!(nama.split(' ').collect::<Vec<_>>(), daftar);
        }
    }

    #[test]
    fn paket_perintah_sesuai_01_bagian_3() {
        let pro = [
            Perintah::Report,
            Perintah::History,
            Perintah::Crash,
            Perintah::VerifyHw,
            Perintah::Ai,
            Perintah::Test(Tes::Ram),
            Perintah::Test(Tes::Speed),
        ];
        for p in pro {
            assert_eq!(p.paket(), Paket::Pro, "{} harus Pro", p.nama());
        }
        let gratis = [
            Perintah::Summary,
            Perintah::Cpu,
            Perintah::Ram,
            Perintah::Gpu,
            Perintah::Storage,
            Perintah::Battery,
            Perintah::Ports,
            Perintah::Sensors,
            Perintah::Software,
            Perintah::Test(Tes::Cpu),
            Perintah::Test(Tes::Audio),
            Perintah::Inspect,
            Perintah::License,
            Perintah::Agent(Agen::Enroll),
            Perintah::Agent(Agen::Status),
            Perintah::Agent(Agen::Run),
            Perintah::Tui,
            Perintah::Doctor,
        ];
        for p in gratis {
            assert_eq!(p.paket(), Paket::Gratis, "{} harus Free", p.nama());
        }
    }

    #[test]
    fn perintah_dua_kata_dipisah_spasi() {
        assert_eq!(urai(&["test", "ram"]).map(Perintah::nama), Some("test ram"));
        assert_eq!(
            urai(&["agent", "run"]).map(Perintah::nama),
            Some("agent run")
        );
        assert_eq!(urai(&["verify-hw"]).map(Perintah::nama), Some("verify-hw"));
    }

    #[test]
    fn test_dan_agent_tanpa_subperintah_ditolak() {
        assert!(
            bangun(Bahasa::Indonesia)
                .try_get_matches_from(argumen(&["test"]))
                .is_err()
        );
        assert!(
            bangun(Bahasa::Indonesia)
                .try_get_matches_from(argumen(&["agent"]))
                .is_err()
        );
    }

    #[test]
    fn tanpa_subperintah_tidak_ada_perintah() {
        assert!(
            bangun(Bahasa::Indonesia)
                .try_get_matches_from(argumen(&[]))
                .is_err()
        );
    }

    #[test]
    fn json_dan_lang_diterima_di_posisi_mana_pun() {
        let cocok = bangun(Bahasa::Indonesia)
            .try_get_matches_from(argumen(&["doctor", "--json"]))
            .ok();
        assert!(cocok.as_ref().map(|m| m.get_flag("json")).unwrap_or(false));
        let cocok = bangun(Bahasa::Indonesia)
            .try_get_matches_from(argumen(&["--json", "--lang", "en", "doctor"]))
            .ok();
        assert!(
            cocok
                .as_ref()
                .map(|m| m.get_flag("json")
                    && m.get_one::<String>("lang").map(String::as_str) == Some("en"))
                .unwrap_or(false)
        );
        assert!(urai(&["--json", "doctor"]).is_some());
    }

    #[test]
    fn lang_asing_ditolak_clap() {
        assert!(
            bangun(Bahasa::Indonesia)
                .try_get_matches_from(argumen(&["--lang", "fr", "doctor"]))
                .is_err()
        );
    }

    #[test]
    fn bantuan_dua_bahasa_berbeda() {
        let id = bangun(Bahasa::Indonesia).render_help().to_string();
        let en = bangun(Bahasa::Inggris).render_help().to_string();
        assert!(id.contains("Diagnosa hardware"));
        assert!(en.contains("Hardware diagnostics"));
        assert!(id.contains("Keluaran JSON"));
        assert!(en.contains("Machine-readable JSON"));
    }

    #[test]
    fn perintah_asing_tidak_dikenali() {
        assert!(
            bangun(Bahasa::Indonesia)
                .try_get_matches_from(argumen(&["tidak-ada"]))
                .is_err()
        );
        assert!(
            bangun(Bahasa::Indonesia)
                .try_get_matches_from(argumen(&["doctor", "--tidak-ada"]))
                .is_err()
        );
    }
}

//! TUI CADiag dengan CATUI (FR-52, 02-Arsitektur bagian 3).
//!
//! Layar yang disediakan mengikuti 04-Keputusan B3: ringkasan, sensor, disk,
//! dan temuan; bukan salinan semua fitur desktop. Isi layar berasal dari
//! snapshot dan penilaian `cadiag-rules` yang sama dengan `cadiag inspect`;
//! nilai yang tidak terbaca selalu ditulis "tidak tersedia" beserta alasannya.
//!
//! Semua layar dapat dirender offscreen ke buffer `ratatui::backend::TestBackend`
//! lewat [`render_layar`], sehingga uji snapshot 80x24 dan 120x40 berjalan
//! tanpa TTY nyata dan tidak menunggu input. Mode interaktif memakai
//! `catui::terminal::TerminalSession`: raw mode dan alternate screen dipulihkan
//! oleh Drop guard, `?`, dan panic hook milik CATUI.

use std::io::{self, IsTerminal, Write};
use std::time::Duration;

use cadiag_engine::{Engine, Sampul};
use cadiag_model::{Disk, Section, Snapshot, Storage, Value};
use cadiag_probe::Gagal;
use cadiag_rules::{Bahasa, Nilai, Penilaian, Teks};
use catui::prelude::*;
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::backend::TestBackend;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::{Frame, Terminal};

use crate::identitas;
use crate::kode::{KodeKeluar, kode_dari_hasil};
use crate::perintah::VERSI;
use crate::tampilan;

/// Skema JSON keluaran `cadiag tui --json`.
pub const SKEMA_TUI: &str = "cadiag.tui/1";

/// Lebar bawaan render offscreen (kolom).
pub const LEBAR_BAKU: u16 = 80;
/// Tinggi bawaan render offscreen (baris).
pub const TINGGI_BAKU: u16 = 24;

/// Ukuran minimal layout penuh CATUI; di bawah ini layar menampilkan pesan.
const LEBAR_MIN: u16 = catui::layout::MIN_WIDTH;
const TINGGI_MIN: u16 = catui::layout::MIN_HEIGHT;

fn l(bahasa: Bahasa, id: &'static str, en: &'static str) -> &'static str {
    Teks::new(id, en).pilih(bahasa)
}

/// "tidak tersedia (<alasan>)" dalam bahasa yang dipilih.
fn tidak_tersedia(alasan: &str, bahasa: Bahasa) -> String {
    match bahasa {
        Bahasa::Indonesia => format!("tidak tersedia ({alasan})"),
        Bahasa::Inggris => format!("unavailable ({alasan})"),
    }
}

/// Teks nilai tanpa mutu; nilai kosong menjadi "tidak tersedia" beralasan.
fn teks_nilai<T: std::fmt::Display>(nilai: &Value<T>, bahasa: Bahasa) -> String {
    match nilai {
        Value::Present { value, .. } => format!("{value}"),
        Value::Absent { reason } => tidak_tersedia(reason.as_str(), bahasa),
    }
}

/// Arti singkat nilai kesehatan untuk manusia (02-Arsitektur bagian 6).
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

/// Layar TUI yang dapat dipilih dengan angka `1`–`4`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layar {
    /// Ringkasan sistem dan nilai kesehatan.
    Ringkasan,
    /// Sensor suhu, kipas, tegangan, dan throttling.
    Sensor,
    /// Disk dan SMART.
    Disk,
    /// Temuan penilaian dan data yang kosong.
    Temuan,
}

impl Layar {
    /// Semua layar, urut sesuai tab.
    pub const SEMUA: [Layar; 4] = [Layar::Ringkasan, Layar::Sensor, Layar::Disk, Layar::Temuan];

    /// Kunci JSON layar.
    pub fn kunci(self) -> &'static str {
        match self {
            Layar::Ringkasan => "ringkasan",
            Layar::Sensor => "sensor",
            Layar::Disk => "disk",
            Layar::Temuan => "temuan",
        }
    }

    /// Judul tab dua bahasa.
    pub fn judul(self, bahasa: Bahasa) -> &'static str {
        match self {
            Layar::Ringkasan => l(bahasa, "Ringkasan", "Summary"),
            Layar::Sensor => l(bahasa, "Sensor", "Sensors"),
            Layar::Disk => l(bahasa, "Disk", "Disks"),
            Layar::Temuan => l(bahasa, "Temuan", "Findings"),
        }
    }

    /// Indeks tab (0-based).
    pub fn indeks(self) -> usize {
        Layar::SEMUA.iter().position(|l| *l == self).unwrap_or(0)
    }

    /// Layar berikutnya berputar.
    fn berikut(self) -> Layar {
        let i = (self.indeks() + 1) % Layar::SEMUA.len();
        Layar::SEMUA.get(i).copied().unwrap_or(Layar::Ringkasan)
    }

    /// Layar sebelumnya berputar.
    fn sebelumnya(self) -> Layar {
        let n = Layar::SEMUA.len();
        let i = (self.indeks() + n - 1) % n;
        Layar::SEMUA.get(i).copied().unwrap_or(Layar::Ringkasan)
    }
}

/// Data yang ditampilkan TUI: snapshot nyata dan hasil penilaian murni.
#[derive(Debug, Clone)]
pub struct DataTui {
    /// Snapshot hasil probe.
    pub snapshot: Snapshot,
    /// Penilaian kesehatan dari `cadiag-rules`.
    pub penilaian: Penilaian,
    /// Bahasa keluaran.
    pub bahasa: Bahasa,
}

/// Ukuran render offscreen untuk `cadiag tui --json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpsiTui {
    /// Lebar kolom.
    pub lebar: u16,
    /// Tinggi baris.
    pub tinggi: u16,
}

impl Default for OpsiTui {
    fn default() -> Self {
        OpsiTui {
            lebar: LEBAR_BAKU,
            tinggi: TINGGI_BAKU,
        }
    }
}

/// Menyiapkan tema CATUI; tanpa brand aplikasi khusus, `ca-dark` dari token CAUI.
fn tema() -> Theme {
    Theme::from_name("ca-dark").adapted()
}

/// Keadaan satu bagian snapshot.
enum Keadaan<'a, T> {
    Siap(&'a T),
    TidakTersedia(String),
}

fn keadaan<'a, T>(bagian: &'a Option<Section<T>>, bahasa: Bahasa) -> Keadaan<'a, T> {
    match bagian {
        Some(Section::Ready { data }) => Keadaan::Siap(data),
        Some(Section::Unavailable { reason }) => {
            Keadaan::TidakTersedia(tidak_tersedia(reason.as_str(), bahasa))
        }
        None => Keadaan::TidakTersedia(tidak_tersedia(
            l(bahasa, "bagian tidak dijalankan", "section not run"),
            bahasa,
        )),
    }
}

fn baris_ringkasan(data: &DataTui) -> Vec<String> {
    let b = data.bahasa;
    let mut baris = Vec::new();
    baris.push(format!(
        "{}: {} - {}",
        l(b, "Nilai", "Rating"),
        data.penilaian.nilai.as_str(),
        arti_nilai(data.penilaian.nilai, b)
    ));
    baris.push(String::new());

    match keadaan(&data.snapshot.sections.cpu, b) {
        Keadaan::Siap(cpu) => {
            baris.push(format!("CPU: {}", teks_nilai(&cpu.model, b)));
            baris.push(format!(
                "  {}: {} {} / {} {}; {} {} MHz - {} {} MHz",
                l(b, "Inti", "Cores"),
                teks_nilai(&cpu.physical_cores, b),
                l(b, "fisik", "physical"),
                teks_nilai(&cpu.logical_cores, b),
                l(b, "thread logis", "logical threads"),
                l(b, "dasar", "base"),
                teks_nilai(&cpu.base_mhz, b),
                l(b, "tertinggi", "boost"),
                teks_nilai(&cpu.boost_mhz, b),
            ));
        }
        Keadaan::TidakTersedia(s) => baris.push(format!("CPU: {s}")),
    }

    match keadaan(&data.snapshot.sections.ram, b) {
        Keadaan::Siap(ram) => {
            let slot = match &ram.slots {
                Value::Present { value, .. } => {
                    format!("{} {}", value.len(), l(b, "slot", "slots"))
                }
                Value::Absent { reason } => tidak_tersedia(reason.as_str(), b),
            };
            baris.push(format!(
                "RAM: {}; {slot}; {} {} ({})",
                tampilan::nilai_byte(&ram.total_bytes, b),
                teks_nilai(&ram.channels_estimated, b),
                l(b, "channel", "channels"),
                mutu_ringkas(&ram.channels_estimated, b),
            ));
        }
        Keadaan::TidakTersedia(s) => baris.push(format!("RAM: {s}")),
    }

    match keadaan(&data.snapshot.sections.board, b) {
        Keadaan::Siap(board) => {
            baris.push(format!(
                "{}: {} {} ({})",
                l(b, "Papan", "Board"),
                teks_nilai(&board.board_vendor, b),
                teks_nilai(&board.board_name, b),
                teks_nilai(&board.board_version, b),
            ));
            baris.push(format!(
                "BIOS: {} {} ({})",
                teks_nilai(&board.bios_vendor, b),
                teks_nilai(&board.bios_version, b),
                teks_nilai(&board.bios_date, b),
            ));
        }
        Keadaan::TidakTersedia(s) => {
            baris.push(format!("{}: {s}", l(b, "Papan dan BIOS", "Board and BIOS")));
        }
    }

    match keadaan(&data.snapshot.sections.gpu, b) {
        Keadaan::Siap(gpu) => {
            let adaptor = match &gpu.adapters {
                Value::Present { value, .. } => match value.first() {
                    Some(a) => format!(
                        "{} ({})",
                        teks_nilai(&a.name, b),
                        tampilan::nilai_byte(&a.vram_bytes, b)
                    ),
                    None => tidak_tersedia(l(b, "daftar adaptor kosong", "adapter list empty"), b),
                },
                Value::Absent { reason } => tidak_tersedia(reason.as_str(), b),
            };
            let monitor = match &gpu.monitors {
                Value::Present { value, .. } => {
                    format!("{} {}", value.len(), l(b, "monitor", "monitors"))
                }
                Value::Absent { reason } => tidak_tersedia(reason.as_str(), b),
            };
            baris.push(format!("GPU: {adaptor}; {monitor}"));
        }
        Keadaan::TidakTersedia(s) => baris.push(format!("GPU: {s}")),
    }

    match keadaan(&data.snapshot.sections.os, b) {
        Keadaan::Siap(os) => baris.push(format!(
            "OS: {} {} ({})",
            teks_nilai(&os.name, b),
            teks_nilai(&os.version, b),
            teks_nilai(&os.architecture, b),
        )),
        Keadaan::TidakTersedia(s) => baris.push(format!("OS: {s}")),
    }
    baris
}

/// Mutu ringkas untuk nilai yang selalu perkiraan (misalnya jumlah channel).
fn mutu_ringkas(v: &Value<u8>, b: Bahasa) -> String {
    match v {
        Value::Present { quality, .. } => match b {
            Bahasa::Indonesia => match quality {
                cadiag_model::Quality::Measured => "terukur".to_string(),
                cadiag_model::Quality::Reported => "dilaporkan".to_string(),
                cadiag_model::Quality::Estimated => "perkiraan".to_string(),
            },
            Bahasa::Inggris => match quality {
                cadiag_model::Quality::Measured => "measured".to_string(),
                cadiag_model::Quality::Reported => "reported".to_string(),
                cadiag_model::Quality::Estimated => "estimated".to_string(),
            },
        },
        Value::Absent { .. } => "-".to_string(),
    }
}

fn baris_sensor(data: &DataTui) -> Vec<String> {
    let b = data.bahasa;
    let sensors = match keadaan(&data.snapshot.sections.sensors, b) {
        Keadaan::Siap(s) => s,
        Keadaan::TidakTersedia(s) => return vec![format!("{}: {s}", l(b, "Sensor", "Sensors"))],
    };
    let mut baris = Vec::new();

    match &sensors.temperatures {
        Value::Present { value, .. } => {
            baris.push(format!(
                "{} ({}):",
                l(b, "Suhu", "Temperatures"),
                value.len()
            ));
            for r in value {
                baris.push(format!(
                    "  - {}: {}",
                    teks_nilai(&r.label, b),
                    tampilan::nilai_satuan(&r.celsius, " °C", b)
                ));
            }
        }
        Value::Absent { reason } => baris.push(format!(
            "{}: {}",
            l(b, "Suhu", "Temperatures"),
            tidak_tersedia(reason.as_str(), b)
        )),
    }

    match &sensors.fans {
        Value::Present { value, .. } => {
            baris.push(format!("{} ({}):", l(b, "Kipas", "Fans"), value.len()));
            for r in value {
                baris.push(format!(
                    "  - {}: {}",
                    teks_nilai(&r.label, b),
                    tampilan::nilai_satuan(&r.rpm, " rpm", b)
                ));
            }
        }
        Value::Absent { reason } => baris.push(format!(
            "{}: {}",
            l(b, "Kipas", "Fans"),
            tidak_tersedia(reason.as_str(), b)
        )),
    }

    match &sensors.voltages {
        Value::Present { value, .. } => {
            baris.push(format!(
                "{} ({}):",
                l(b, "Tegangan", "Voltages"),
                value.len()
            ));
            for r in value {
                baris.push(format!(
                    "  - {}: {}",
                    teks_nilai(&r.label, b),
                    tampilan::nilai_satuan(&r.volts, " V", b)
                ));
            }
        }
        Value::Absent { reason } => baris.push(format!(
            "{}: {}",
            l(b, "Tegangan", "Voltages"),
            tidak_tersedia(reason.as_str(), b)
        )),
    }

    match &sensors.throttling {
        Value::Present { value, quality, .. } => {
            let ya = match (value, b) {
                (true, Bahasa::Indonesia) => "ya",
                (true, Bahasa::Inggris) => "yes",
                (false, Bahasa::Indonesia) => "tidak",
                (false, Bahasa::Inggris) => "no",
            };
            let mutu = match (quality, b) {
                (cadiag_model::Quality::Measured, Bahasa::Indonesia) => "terukur",
                (cadiag_model::Quality::Measured, Bahasa::Inggris) => "measured",
                (cadiag_model::Quality::Reported, Bahasa::Indonesia) => "dilaporkan",
                (cadiag_model::Quality::Reported, Bahasa::Inggris) => "reported",
                (cadiag_model::Quality::Estimated, Bahasa::Indonesia) => "perkiraan",
                (cadiag_model::Quality::Estimated, Bahasa::Inggris) => "estimated",
            };
            baris.push(format!(
                "{}: {ya} ({mutu})",
                l(b, "Throttling", "Throttling")
            ));
        }
        Value::Absent { reason } => baris.push(format!(
            "{}: {}",
            l(b, "Throttling", "Throttling"),
            tidak_tersedia(reason.as_str(), b)
        )),
    }
    baris
}

fn disk_baris(d: &Disk, nomor: usize, b: Bahasa) -> Vec<String> {
    let mut baris = vec![format!("{nomor}. {}", teks_nilai(&d.model, b))];
    for (label, isi) in [
        (l(b, "Bus", "Bus"), tampilan::nilai(&d.bus, b)),
        (
            l(b, "Kapasitas", "Capacity"),
            tampilan::nilai_byte(&d.capacity_bytes, b),
        ),
        (
            l(b, "Firmware", "Firmware"),
            tampilan::nilai(&d.firmware, b),
        ),
        (
            l(b, "Suhu", "Temperature"),
            tampilan::nilai_satuan(&d.temperature_c, " °C", b),
        ),
        (
            l(b, "Jam menyala", "Power-on hours"),
            tampilan::nilai(&d.power_on_hours, b),
        ),
        (
            l(b, "Peringatan kritis", "Critical warning"),
            tampilan::nilai(&d.critical_warning, b),
        ),
        (
            l(b, "Persentase terpakai", "Percentage used"),
            tampilan::nilai_satuan(&d.percentage_used, "%", b),
        ),
        (
            l(b, "Kesalahan media", "Media errors"),
            tampilan::nilai(&d.media_errors, b),
        ),
        (
            l(b, "Sektor dialokasikan ulang", "Reallocated sectors"),
            tampilan::nilai(&d.reallocated_sectors, b),
        ),
        (
            l(b, "Sektor tertunda", "Pending sectors"),
            tampilan::nilai(&d.pending_sectors, b),
        ),
        (
            l(b, "Sektor tak terkoreksi", "Uncorrectable sectors"),
            tampilan::nilai(&d.uncorrectable_sectors, b),
        ),
    ] {
        baris.push(format!("   {label}: {isi}"));
    }
    baris
}

fn baris_disk(data: &DataTui) -> Vec<String> {
    let b = data.bahasa;
    let storage: &Storage = match keadaan(&data.snapshot.sections.storage, b) {
        Keadaan::Siap(s) => s,
        Keadaan::TidakTersedia(s) => return vec![format!("{}: {s}", l(b, "Disk", "Disks"))],
    };
    match &storage.disks {
        Value::Present { value, .. } => {
            if value.is_empty() {
                return vec![
                    l(
                        b,
                        "tidak ada disk NVMe/SATA/USB yang dilaporkan",
                        "no NVMe/SATA/USB disks reported",
                    )
                    .to_string(),
                ];
            }
            let mut baris = Vec::new();
            for (indeks, d) in value.iter().enumerate() {
                baris.extend(disk_baris(d, indeks + 1, b));
            }
            baris
        }
        Value::Absent { reason } => vec![format!(
            "{}: {}",
            l(b, "Disk", "Disks"),
            tidak_tersedia(reason.as_str(), b)
        )],
    }
}

fn baris_temuan(data: &DataTui) -> Vec<String> {
    let b = data.bahasa;
    let p = &data.penilaian;
    let mut baris = Vec::new();
    baris.push(format!(
        "{}: {} - {}",
        l(b, "Nilai", "Rating"),
        p.nilai.as_str(),
        arti_nilai(p.nilai, b)
    ));
    baris.push(String::new());
    baris.push(format!(
        "{} ({}):",
        l(b, "Temuan", "Findings"),
        p.temuan.len()
    ));
    if p.temuan.is_empty() {
        baris.push(format!("  - {}", l(b, "tidak ada temuan", "no findings")));
    }
    for t in &p.temuan {
        baris.push(format!(
            "  - [{}] {} ({})",
            t.aturan,
            t.judul.pilih(b),
            t.nilai.as_str()
        ));
        if let Some(subjek) = &t.subjek {
            baris.push(format!("      {}: {subjek}", l(b, "Subjek", "Subject")));
        }
        baris.push(format!(
            "      {}: {} ({})",
            l(b, "Nilai sumber", "Source value"),
            t.nilai_sumber.tampil,
            t.nilai_sumber.jalur
        ));
        baris.push(format!(
            "      {}: {}",
            l(b, "Saran", "Advice"),
            t.saran.pilih(b)
        ));
    }
    baris.push(String::new());
    baris.push(format!(
        "{} ({}):",
        l(b, "Data kosong", "Missing data"),
        p.kekosongan.len()
    ));
    for k in &p.kekosongan {
        let utama = if k.utama {
            l(b, "utama", "primary")
        } else {
            l(b, "bukan utama", "not primary")
        };
        baris.push(format!("  - {} [{utama}]: {}", k.jalur, k.alasan));
    }
    baris
}

fn baris_layar(data: &DataTui, layar: Layar) -> Vec<String> {
    match layar {
        Layar::Ringkasan => baris_ringkasan(data),
        Layar::Sensor => baris_sensor(data),
        Layar::Disk => baris_disk(data),
        Layar::Temuan => baris_temuan(data),
    }
}

/// Menggambar satu layar penuh ke `Frame`: header, tab, panel isi, footer.
fn gambar(f: &mut Frame<'_>, data: &DataTui, layar: Layar, theme: &Theme, gulir: usize) {
    let area = f.area();
    if area.width < LEBAR_MIN || area.height < TINGGI_MIN {
        let pesan = vec![
            Line::from(format!(
                "{} {}×{}",
                l(data.bahasa, "Terminal terlalu kecil", "Terminal too small"),
                area.width,
                area.height
            )),
            Line::from(format!(
                "{} {}×{}",
                l(data.bahasa, "Minimal", "Minimum"),
                LEBAR_MIN,
                TINGGI_MIN
            )),
        ];
        f.render_widget(Paragraph::new(pesan).style(theme.text()), area);
        return;
    }

    let tata = AppLayout::split(area);
    f.render_widget(
        HeaderBar::new(theme, format!("CADiag {} · TUI", VERSI))
            .item(Edition::Free.span(theme))
            .item(Span::styled(
                format!(" {} ", data.bahasa.kode().to_uppercase()),
                theme.muted(),
            )),
        tata.header,
    );
    let judul_tab: Vec<&'static str> = Layar::SEMUA.iter().map(|l| l.judul(data.bahasa)).collect();
    f.render_widget(
        TabBar::new(theme, judul_tab).select(layar.indeks()),
        tata.tabs,
    );

    let semua = baris_layar(data, layar);
    let tinggi_dalam = usize::from(tata.body.height.saturating_sub(2));
    let jumlah = semua.len();
    let mulai = gulir.min(jumlah.saturating_sub(tinggi_dalam.min(jumlah.saturating_sub(1))));
    let akhir = (mulai + tinggi_dalam).min(jumlah);
    let terlihat: Vec<Line> = semua
        .iter()
        .skip(mulai)
        .take(tinggi_dalam)
        .map(|s| Line::from(s.clone()))
        .collect();
    let penanda = if jumlah == 0 {
        "0/0".to_string()
    } else {
        format!("{}-{}/{}", mulai + 1, akhir, jumlah)
    };
    let panel = Panel::new(theme)
        .title(layar.judul(data.bahasa))
        .right_title(Span::styled(format!(" {penanda} "), theme.muted()))
        .focused(true);
    f.render_widget(
        Paragraph::new(terlihat)
            .block(panel.block())
            .style(theme.text()),
        tata.body,
    );

    f.render_widget(
        Footer::new(theme).hints([
            KeyHint::new("1-4", l(data.bahasa, "Layar", "Screen")),
            KeyHint::new("Tab", l(data.bahasa, "Ganti", "Cycle")),
            KeyHint::new("↑/↓", l(data.bahasa, "Gulir", "Scroll")),
            KeyHint::new("q/Esc", l(data.bahasa, "Keluar", "Quit")),
        ]),
        tata.footer,
    );
}

/// Merender satu layar ke buffer offscreen `lebar`×`tinggi` lalu
/// mengembalikan baris teksnya tanpa spasi akhir. Tidak menyentuh TTY dan
/// tidak menunggu input.
pub fn render_layar(
    data: &DataTui,
    layar: Layar,
    lebar: u16,
    tinggi: u16,
) -> Result<Vec<String>, String> {
    let theme = tema();
    let backend = TestBackend::new(lebar, tinggi);
    let mut terminal = Terminal::new(backend).map_err(|e| format!("terminal offscreen: {e}"))?;
    terminal
        .draw(|f| gambar(f, data, layar, &theme, 0))
        .map_err(|e| format!("gambar offscreen: {e}"))?;
    let buf = terminal.backend().buffer();
    let lebar_buf = usize::from(buf.area.width);
    if lebar_buf == 0 {
        return Ok(Vec::new());
    }
    let mut baris = Vec::new();
    for potong in buf.content.chunks(lebar_buf) {
        let teks: String = potong.iter().map(|c| c.symbol()).collect();
        baris.push(teks.trim_end().to_string());
    }
    Ok(baris)
}

/// Keadaan aplikasi interaktif: layar aktif, posisi gulir, dan tanda keluar.
struct Aplikasi {
    layar: Layar,
    gulir: usize,
    keluar: bool,
}

impl Aplikasi {
    fn baru() -> Self {
        Aplikasi {
            layar: Layar::Ringkasan,
            gulir: 0,
            keluar: false,
        }
    }

    fn tombol(&mut self, k: &KeyEvent) {
        if keys::is_quit(k) || keys::is_back(k) {
            self.keluar = true;
            return;
        }
        if let Some(i) = keys::tab_index(k) {
            if let Some(layar) = Layar::SEMUA.get(i) {
                self.layar = *layar;
                self.gulir = 0;
            }
            return;
        }
        if !keys::is_press(k) {
            return;
        }
        match k.code {
            KeyCode::Tab => {
                self.layar = self.layar.berikut();
                self.gulir = 0;
            }
            KeyCode::BackTab => {
                self.layar = self.layar.sebelumnya();
                self.gulir = 0;
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.gulir = self.gulir.saturating_sub(1);
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.gulir = self.gulir.saturating_add(1);
            }
            KeyCode::PageUp => {
                self.gulir = self.gulir.saturating_sub(10);
            }
            KeyCode::PageDown => {
                self.gulir = self.gulir.saturating_add(10);
            }
            KeyCode::Home => self.gulir = 0,
            KeyCode::End => self.gulir = usize::MAX / 2,
            _ => {}
        }
    }
}

/// Menjalankan loop interaktif sampai pengguna keluar (q, Esc, atau Ctrl+C).
///
/// `TerminalSession` milik CATUI memulihkan terminal lewat Drop, termasuk
/// ketika `?` gagal atau panic (panic hook CATUI memanggil restore sebelum
/// pesan panic dicetak).
fn interaktif(data: &DataTui) -> Result<(), String> {
    let theme = tema();
    let mut sesi = TerminalSession::enter(TerminalOptions::default())
        .map_err(|e| format!("terminal masuk: {e}"))?;
    let mut events = Events::new(Duration::from_millis(100));
    let mut app = Aplikasi::baru();
    let hasil = loop {
        if let Err(e) = sesi
            .terminal
            .draw(|f| gambar(f, data, app.layar, &theme, app.gulir))
        {
            break Err(format!("gambar: {e}"));
        }
        match events.next() {
            Ok(AppEvent::Key(k)) => {
                app.tombol(&k);
                if app.keluar {
                    break Ok(());
                }
            }
            Ok(_) => {}
            Err(e) => break Err(format!("terminal: {e}")),
        }
    };
    let _ = sesi.restore();
    hasil
}

/// Menulis galat TUI: JSON `cadiag.cli.error/1` bila diminta, selain itu stderr.
fn galat_tui(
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
    match crate::keluaran::galat_json("tui", KodeKeluar::GalatProgram, "galat_tui", pesan, bahasa) {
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

/// Mengumpulkan snapshot dan penilaian nyata lewat engine, sama seperti `inspect`.
fn kumpulkan(bahasa: Bahasa) -> Result<(DataTui, Vec<Gagal>), String> {
    let machine_id = identitas::id_mesin().map_err(|e| format!("ID mesin: {e}"))?;
    let taken_at = identitas::sekarang().map_err(|e| format!("waktu: {e}"))?;
    let sampul = Sampul {
        machine_id,
        taken_at,
        tool_version: VERSI.to_string(),
    };
    let mut engine = Engine::baru();
    for probe in crate::dokter::probe_terpasang() {
        engine = engine.dengan_probe_bersama(probe);
    }
    let hasil = engine.jalankan(&sampul).map_err(|e| e.to_string())?;
    Ok((
        DataTui {
            snapshot: hasil.snapshot,
            penilaian: hasil.penilaian,
            bahasa,
        },
        hasil.gagal,
    ))
}

/// Mode jalan `cadiag tui`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ModeTui {
    /// Render offscreen JSON, tanpa TTY dan tanpa input.
    Json,
    /// Layar penuh interaktif di terminal.
    Interaktif,
    /// Bukan terminal dan bukan `--json`: berhenti jujur agar otomasi tidak menggantung.
    TanpaTerminal,
}

/// Memilih mode: `--json` selalu offscreen; selain itu butuh stdout terminal.
fn pilih_mode(json: bool, terminal: bool) -> ModeTui {
    if json {
        ModeTui::Json
    } else if terminal {
        ModeTui::Interaktif
    } else {
        ModeTui::TanpaTerminal
    }
}

/// Menjalankan `cadiag tui`.
///
/// - `--json`: merender keempat layar offscreen pada `opsi.lebar`×`opsi.tinggi`
///   dan menulis satu dokumen JSON; tidak butuh TTY dan tidak menunggu input.
/// - Tanpa `--json` di terminal: membuka layar penuh interaktif.
/// - Tanpa `--json` tetapi stdout bukan terminal: berhenti dengan pesan jujur
///   (kode 10) supaya otomasi tidak menggantung.
pub fn jalankan_tui(
    bahasa: Bahasa,
    json: bool,
    opsi: OpsiTui,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> KodeKeluar {
    let (data, gagal) = match kumpulkan(bahasa) {
        Ok(h) => h,
        Err(pesan) => return galat_tui(&pesan, bahasa, json, out, err),
    };
    let kode = kode_dari_hasil(&data.penilaian, &gagal);

    match pilih_mode(json, io::stdout().is_terminal()) {
        ModeTui::Json => {
            let mut layar_json = serde_json::Map::new();
            for layar in Layar::SEMUA {
                match render_layar(&data, layar, opsi.lebar, opsi.tinggi) {
                    Ok(baris) => {
                        layar_json
                            .insert(layar.kunci().to_string(), serde_json::Value::from(baris));
                    }
                    Err(e) => return galat_tui(&e, bahasa, json, out, err),
                }
            }
            let isi = serde_json::json!({
                "schema": SKEMA_TUI,
                "tool_version": VERSI,
                "language": bahasa.kode(),
                "exit_code": kode.kode(),
                "width": opsi.lebar,
                "height": opsi.tinggi,
                "rating": data.penilaian.nilai.as_str(),
                "screens": serde_json::Value::Object(layar_json),
            });
            match serde_json::to_string_pretty(&isi) {
                Ok(mut teks) => {
                    teks.push('\n');
                    if out.write_all(teks.as_bytes()).is_err() {
                        KodeKeluar::GalatProgram
                    } else {
                        kode
                    }
                }
                Err(e) => {
                    let _ = writeln!(err, "cadiag: {e}");
                    KodeKeluar::GalatProgram
                }
            }
        }
        ModeTui::TanpaTerminal => {
            let pesan = l(
                bahasa,
                "mode interaktif membutuhkan terminal; jalankan `cadiag tui --json` untuk render offscreen tanpa terminal",
                "interactive mode needs a terminal; run `cadiag tui --json` to render offscreen without a terminal",
            );
            galat_tui(pesan, bahasa, false, out, err)
        }
        ModeTui::Interaktif => match interaktif(&data) {
            Ok(()) => kode,
            Err(pesan) => galat_tui(&pesan, bahasa, false, out, err),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cadiag_model::{
        Battery, Board, Cpu, Disk, FanReading, Gpu, GpuAdapter, MachineId, MemorySlot, Monitor, Os,
        Quality, Ram, Reason, Sensors, Source, TemperatureReading, Timestamp, VoltageReading,
    };

    type Hasil<T> = Result<T, Box<dyn std::error::Error>>;

    fn ada<T>(nilai: T) -> Value<T> {
        Value::reported(nilai, Source::dari_teks("uji"))
    }

    fn kosong<T>(alasan: &str) -> Value<T> {
        Value::absent(Reason::dari_teks(alasan))
    }

    fn snapshot_uji(sensor_kosong: bool) -> Hasil<Snapshot> {
        let mut s = Snapshot::new(
            MachineId::new("0".repeat(64))?,
            Timestamp::new("2026-12-31T00:00:00Z")?,
            "0.1.0",
            false,
        )?;

        s.sections.cpu = Some(Section::ready(Cpu {
            model: ada("Uji CPU 8-Core".to_string()),
            vendor: ada("Uji".to_string()),
            physical_cores: ada(8),
            logical_cores: ada(16),
            base_mhz: ada(3600),
            boost_mhz: ada(5000),
            cache_l1_bytes: ada(65_536),
            cache_l2_bytes: ada(1_048_576),
            cache_l3_bytes: ada(33_554_432),
            socket: ada("AM5".to_string()),
            instruction_sets: ada(vec!["avx2".to_string()]),
            virtualization: ada(true),
        }));

        s.sections.ram = Some(Section::ready(Ram {
            total_bytes: ada(34_359_738_368),
            slots: ada(vec![MemorySlot {
                locator: ada("DIMM_A1".to_string()),
                size_bytes: ada(17_179_869_184),
                installed_speed_mts: ada(6000),
                rated_speed_mts: ada(6400),
                memory_type: ada("DDR5".to_string()),
                manufacturer: ada("Uji".to_string()),
                part_number: ada("UJI-1".to_string()),
            }]),
            installed_speed_mts: ada(6000),
            rated_speed_mts: ada(6400),
            channels_estimated: Value::estimated(2, Source::dari_teks("uji")),
        }));

        s.sections.board = Some(Section::ready(Board {
            board_vendor: ada("UjiBoard".to_string()),
            board_name: ada("TestBoard X".to_string()),
            board_version: ada("1.0".to_string()),
            bios_vendor: ada("UEFI Vendor".to_string()),
            bios_version: ada("2.5".to_string()),
            bios_date: ada("01/02/2026".to_string()),
        }));

        s.sections.gpu = Some(Section::ready(Gpu {
            adapters: ada(vec![GpuAdapter {
                name: ada("Uji GPU".to_string()),
                vendor: ada("Uji".to_string()),
                vram_bytes: ada(8_589_934_592),
                driver_version: ada("1.2.3".to_string()),
            }]),
            monitors: ada(vec![Monitor {
                name: ada("Uji Monitor".to_string()),
                resolution_x: ada(1920),
                resolution_y: ada(1080),
                diagonal_mm: ada(604),
                gamut_claim: ada("sRGB".to_string()),
            }]),
        }));

        s.sections.os = Some(Section::ready(Os {
            name: ada("Uji OS".to_string()),
            version: ada("1.0".to_string()),
            build: ada("100".to_string()),
            architecture: ada("x86_64".to_string()),
            installed_at: ada("2026-01-01".to_string()),
        }));

        s.sections.sensors = Some(Section::ready(if sensor_kosong {
            Sensors {
                temperatures: kosong("tidak dilaporkan firmware"),
                fans: kosong("tidak ada kanal kipas"),
                voltages: kosong("tidak ada kanal tegangan"),
                throttling: kosong("butuh PawnIO"),
            }
        } else {
            Sensors {
                temperatures: ada(vec![TemperatureReading {
                    label: ada("Package".to_string()),
                    celsius: ada(45.5),
                }]),
                fans: ada(vec![FanReading {
                    label: ada("CPU Fan".to_string()),
                    rpm: ada(1200),
                }]),
                voltages: ada(vec![VoltageReading {
                    label: ada("VCore".to_string()),
                    volts: ada(1.2),
                }]),
                throttling: ada(false),
            }
        }));

        s.sections.storage = Some(Section::ready(Storage {
            disks: ada(vec![
                Disk {
                    model: ada("Uji NVMe 1TB".to_string()),
                    bus: ada("nvme".to_string()),
                    capacity_bytes: ada(1_000_204_886_016),
                    firmware: ada("1.0".to_string()),
                    critical_warning: ada(0),
                    percentage_used: ada(92),
                    media_errors: ada(0),
                    temperature_c: ada(41),
                    power_on_hours: ada(1234),
                    reallocated_sectors: kosong("tidak berlaku untuk NVMe"),
                    pending_sectors: kosong("tidak berlaku untuk NVMe"),
                    uncorrectable_sectors: kosong("tidak berlaku untuk NVMe"),
                },
                Disk {
                    model: ada("Uji SATA 500GB".to_string()),
                    bus: ada("sata".to_string()),
                    capacity_bytes: ada(500_107_862_016),
                    firmware: ada("2.0".to_string()),
                    critical_warning: kosong("tidak berlaku untuk SATA"),
                    percentage_used: kosong("tidak berlaku untuk SATA"),
                    media_errors: kosong("tidak berlaku untuk SATA"),
                    temperature_c: ada(36),
                    power_on_hours: ada(4321),
                    reallocated_sectors: ada(2),
                    pending_sectors: ada(0),
                    uncorrectable_sectors: ada(0),
                },
            ]),
        }));

        s.sections.battery = Some(Section::ready(Battery {
            name: ada("Uji Battery".to_string()),
            design_mwh: ada(50_000),
            full_mwh: ada(27_500),
            wear_percent: ada(45.0),
            cycles: ada(300),
            power_rate_mw: ada(-5000),
        }));

        Ok(s)
    }

    fn data_uji(sensor_kosong: bool, bahasa: Bahasa) -> Hasil<DataTui> {
        let snapshot = snapshot_uji(sensor_kosong)?;
        let penilaian = cadiag_rules::nilai_snapshot(&snapshot);
        Ok(DataTui {
            snapshot,
            penilaian,
            bahasa,
        })
    }

    fn gabung(baris: &[String]) -> String {
        baris.join("\n")
    }

    #[test]
    fn snapshot_80x24_ringkasan_berisi_data_nyata() -> Hasil<()> {
        let data = data_uji(false, Bahasa::Indonesia)?;
        let baris = render_layar(&data, Layar::Ringkasan, 80, 24)?;
        assert_eq!(baris.len(), 24);
        assert!(baris.iter().all(|b| b.chars().count() <= 80));
        let teks = gabung(&baris);
        assert!(teks.contains("CADiag"), "{teks}");
        assert!(teks.contains("TUI"), "{teks}");
        assert!(teks.contains("Ringkasan"), "{teks}");
        assert!(teks.contains("[1] Ringkasan"), "{teks}");
        assert!(teks.contains("[4] Temuan"), "{teks}");
        assert!(teks.contains("Nilai: C"), "{teks}");
        assert!(teks.contains("Uji CPU 8-Core"), "{teks}");
        assert!(teks.contains("TestBoard X"), "{teks}");
        assert!(teks.contains("Uji GPU"), "{teks}");
        assert!(teks.contains("Uji OS"), "{teks}");
        assert!(teks.contains("q/Esc"), "{teks}");
        Ok(())
    }

    #[test]
    fn snapshot_120x40_ringkasan_lengkap() -> Hasil<()> {
        let data = data_uji(false, Bahasa::Indonesia)?;
        let baris = render_layar(&data, Layar::Ringkasan, 120, 40)?;
        assert_eq!(baris.len(), 40);
        assert!(baris.iter().all(|b| b.chars().count() <= 120));
        let teks = gabung(&baris);
        assert!(teks.contains("Uji CPU 8-Core"), "{teks}");
        assert!(teks.contains("32 GiB"), "{teks}");
        assert!(teks.contains("1 slot"), "{teks}");
        assert!(teks.contains("Uji GPU"), "{teks}");
        assert!(teks.contains("Uji OS"), "{teks}");
        assert!(teks.contains("1-9/9"), "{teks}");
        Ok(())
    }

    #[test]
    fn snapshot_80x24_sensor_menampilkan_nilai_dan_alasan() -> Hasil<()> {
        let data = data_uji(false, Bahasa::Indonesia)?;
        let baris = render_layar(&data, Layar::Sensor, 80, 24)?;
        assert_eq!(baris.len(), 24);
        let teks = gabung(&baris);
        assert!(teks.contains("Package"), "{teks}");
        assert!(teks.contains("45.5 °C"), "{teks}");
        assert!(teks.contains("CPU Fan"), "{teks}");
        assert!(teks.contains("1200 rpm"), "{teks}");
        assert!(teks.contains("VCore"), "{teks}");
        assert!(teks.contains("Throttling: tidak"), "{teks}");

        let kosong = data_uji(true, Bahasa::Indonesia)?;
        let teks_kosong = gabung(&render_layar(&kosong, Layar::Sensor, 80, 24)?);
        assert!(
            teks_kosong.contains("tidak tersedia (tidak dilaporkan firmware)"),
            "{teks_kosong}"
        );
        assert!(
            teks_kosong.contains("tidak tersedia (butuh PawnIO)"),
            "{teks_kosong}"
        );
        assert!(
            teks_kosong.contains("tidak tersedia (tidak ada kanal kipas)"),
            "{teks_kosong}"
        );
        Ok(())
    }

    #[test]
    fn snapshot_120x40_sensor_bahasa_inggris() -> Hasil<()> {
        let data = data_uji(false, Bahasa::Inggris)?;
        let baris = render_layar(&data, Layar::Sensor, 120, 40)?;
        assert_eq!(baris.len(), 40);
        let teks = gabung(&baris);
        assert!(teks.contains("Temperatures"), "{teks}");
        assert!(teks.contains("Sensors"), "{teks}");
        assert!(teks.contains("Throttling: no"), "{teks}");
        assert!(teks.contains("45.5 °C"), "{teks}");
        Ok(())
    }

    #[test]
    fn snapshot_80x24_disk_menampilkan_smart_dan_alasan() -> Hasil<()> {
        let data = data_uji(false, Bahasa::Indonesia)?;
        let baris = render_layar(&data, Layar::Disk, 80, 24)?;
        assert_eq!(baris.len(), 24);
        let teks = gabung(&baris);
        assert!(teks.contains("Uji NVMe 1TB"), "{teks}");
        assert!(teks.contains("Persentase terpakai"), "{teks}");
        assert!(teks.contains("92%"), "{teks}");
        assert!(
            teks.contains("tidak tersedia (tidak berlaku untuk NVMe)"),
            "{teks}"
        );
        Ok(())
    }

    #[test]
    fn snapshot_120x40_disk_menampilkan_dua_disk() -> Hasil<()> {
        let data = data_uji(false, Bahasa::Indonesia)?;
        let baris = render_layar(&data, Layar::Disk, 120, 40)?;
        assert_eq!(baris.len(), 40);
        let teks = gabung(&baris);
        assert!(teks.contains("Uji NVMe 1TB"), "{teks}");
        assert!(teks.contains("Uji SATA 500GB"), "{teks}");
        assert!(teks.contains("Sektor dialokasikan ulang"), "{teks}");
        assert!(
            teks.contains("tidak tersedia (tidak berlaku untuk SATA)"),
            "{teks}"
        );
        Ok(())
    }

    #[test]
    fn snapshot_120x40_temuan_menampilkan_aturan_saran_dan_kosong() -> Hasil<()> {
        let data = data_uji(false, Bahasa::Indonesia)?;
        assert!(!data.penilaian.temuan.is_empty());
        let baris = render_layar(&data, Layar::Temuan, 120, 40)?;
        assert_eq!(baris.len(), 40);
        let teks = gabung(&baris);
        assert!(teks.contains("Nilai: C"), "{teks}");
        assert!(teks.contains("Temuan ("), "{teks}");
        assert!(teks.contains("Data kosong ("), "{teks}");
        for t in &data.penilaian.temuan {
            assert!(
                teks.contains(t.aturan),
                "aturan {} hilang dari layar: {teks}",
                t.aturan
            );
            // Saran panjang boleh terpotong di lebar 120; awalnya wajib tampil.
            let saran = t.saran.pilih(Bahasa::Indonesia);
            let awal: String = saran.chars().take(24).collect();
            assert!(
                teks.contains(&awal),
                "saran {} ({awal}) hilang dari layar: {teks}",
                t.aturan
            );
            assert!(teks.contains("Saran:"), "{teks}");
        }
        Ok(())
    }

    #[test]
    fn snapshot_80x24_temuan_bahasa_inggris() -> Hasil<()> {
        let data = data_uji(false, Bahasa::Inggris)?;
        let baris = render_layar(&data, Layar::Temuan, 80, 24)?;
        assert_eq!(baris.len(), 24);
        let teks = gabung(&baris);
        assert!(teks.contains("Rating: C"), "{teks}");
        assert!(teks.contains("Findings ("), "{teks}");
        assert!(teks.contains("Advice:"), "{teks}");
        Ok(())
    }

    #[test]
    fn bagian_tidak_tersedia_menjadi_alasan_bukan_sehat() -> Hasil<()> {
        let mut data = data_uji(false, Bahasa::Indonesia)?;
        data.snapshot.sections.sensors = Some(Section::unavailable(Reason::dari_teks(
            "akses sensor ditolak",
        )));
        data.snapshot.sections.storage = Some(Section::unavailable(Reason::dari_teks(
            "smart tidak didukung",
        )));
        let sensor = gabung(&render_layar(&data, Layar::Sensor, 80, 24)?);
        assert!(
            sensor.contains("tidak tersedia (akses sensor ditolak)"),
            "{sensor}"
        );
        let disk = gabung(&render_layar(&data, Layar::Disk, 80, 24)?);
        assert!(
            disk.contains("tidak tersedia (smart tidak didukung)"),
            "{disk}"
        );
        Ok(())
    }

    #[test]
    fn terminal_terlalu_kecil_memberi_pesan() -> Hasil<()> {
        let data = data_uji(false, Bahasa::Indonesia)?;
        let baris = render_layar(&data, Layar::Ringkasan, 40, 10)?;
        assert_eq!(baris.len(), 10);
        let teks = gabung(&baris);
        assert!(teks.contains("Terminal terlalu kecil 40×10"), "{teks}");
        assert!(teks.contains("Minimal 80×24"), "{teks}");
        Ok(())
    }

    #[test]
    fn data_kosong_dirinci_dengan_alasan() -> Hasil<()> {
        let data = data_uji(false, Bahasa::Indonesia)?;
        let teks = gabung(&render_layar(&data, Layar::Temuan, 120, 40)?);
        assert!(teks.contains("battery"), "{teks}");
        Ok(())
    }

    #[test]
    fn tombol_mengganti_layar_dan_keluar() {
        let mut app = Aplikasi::baru();
        assert_eq!(app.layar, Layar::Ringkasan);
        let kanan = KeyEvent::new(KeyCode::Tab, crossterm::event::KeyModifiers::NONE);
        app.tombol(&kanan);
        assert_eq!(app.layar, Layar::Sensor);
        app.tombol(&KeyEvent::new(
            KeyCode::BackTab,
            crossterm::event::KeyModifiers::SHIFT,
        ));
        assert_eq!(app.layar, Layar::Ringkasan);
        app.tombol(&KeyEvent::new(
            KeyCode::Char('3'),
            crossterm::event::KeyModifiers::NONE,
        ));
        assert_eq!(app.layar, Layar::Disk);
        app.tombol(&KeyEvent::new(
            KeyCode::Down,
            crossterm::event::KeyModifiers::NONE,
        ));
        assert_eq!(app.gulir, 1);
        app.tombol(&KeyEvent::new(
            KeyCode::Up,
            crossterm::event::KeyModifiers::NONE,
        ));
        assert_eq!(app.gulir, 0);
        app.tombol(&KeyEvent::new(
            KeyCode::Char('q'),
            crossterm::event::KeyModifiers::NONE,
        ));
        assert!(app.keluar);
    }

    #[test]
    fn nilai_uji_memakai_mutu_dan_sumber() {
        let nilai = ada(7u32);
        assert_eq!(nilai.quality(), Some(Quality::Reported));
        assert_eq!(nilai.source().map(Source::as_str), Some("uji"));
        assert_eq!(
            teks_nilai(&kosong::<u32>("x"), Bahasa::Indonesia),
            "tidak tersedia (x)"
        );
    }

    #[test]
    fn mode_jalan_tui_menolak_otomasi_tanpa_json() {
        assert_eq!(pilih_mode(true, false), ModeTui::Json);
        assert_eq!(pilih_mode(true, true), ModeTui::Json);
        assert_eq!(pilih_mode(false, true), ModeTui::Interaktif);
        assert_eq!(pilih_mode(false, false), ModeTui::TanpaTerminal);
    }
}

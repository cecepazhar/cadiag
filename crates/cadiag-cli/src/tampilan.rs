//! Keluaran manusia untuk perintah data `cpu`, `ram`, `gpu`, dan `summary`.
//!
//! Semua label tersedia dalam Bahasa Indonesia dan Inggris. Nilai yang tidak
//! tersedia selalu ditulis bersama alasannya; nilai yang terbaca ditulis
//! bersama mutunya (`terukur`, `dilaporkan`, `perkiraan`).

use std::fmt;

use cadiag_model::{
    Battery, Board, Cpu, Gpu, GpuAdapter, MemorySlot, Monitor, Os, Quality, Ram, Section, Value,
};
use cadiag_rules::{Bahasa, Teks};

/// Label dua bahasa.
fn l(bahasa: Bahasa, id: &'static str, en: &'static str) -> &'static str {
    Teks::new(id, en).pilih(bahasa)
}

/// Keluaran manusia saat satu bagian tidak tersedia.
pub fn bagian_tidak_tersedia(judul: &str, versi: &str, alasan: &str, bahasa: Bahasa) -> String {
    format!(
        "CADiag {versi} - {judul}\n{}\n",
        tidak_tersedia(alasan, bahasa)
    )
}

/// Alasan tidak tersedia mengikuti bahasa.
fn tidak_tersedia(alasan: &str, bahasa: Bahasa) -> String {
    match bahasa {
        Bahasa::Indonesia => format!("tidak tersedia ({alasan})"),
        Bahasa::Inggris => format!("unavailable ({alasan})"),
    }
}

/// Nama mutu dua bahasa.
fn mutu(q: Quality, bahasa: Bahasa) -> &'static str {
    match (q, bahasa) {
        (Quality::Measured, Bahasa::Indonesia) => "terukur",
        (Quality::Measured, Bahasa::Inggris) => "measured",
        (Quality::Reported, Bahasa::Indonesia) => "dilaporkan",
        (Quality::Reported, Bahasa::Inggris) => "reported",
        (Quality::Estimated, Bahasa::Indonesia) => "perkiraan",
        (Quality::Estimated, Bahasa::Inggris) => "estimated",
    }
}

/// Nilai dengan mutunya, atau tidak tersedia dengan alasannya.
pub fn nilai<T: fmt::Display>(v: &Value<T>, bahasa: Bahasa) -> String {
    match v {
        Value::Present { value, quality, .. } => {
            format!("{value} ({})", mutu(*quality, bahasa))
        }
        Value::Absent { reason } => tidak_tersedia(reason.as_str(), bahasa),
    }
}

/// Nilai dengan satuan dan mutunya.
pub fn nilai_satuan<T: fmt::Display>(v: &Value<T>, satuan: &str, bahasa: Bahasa) -> String {
    match v {
        Value::Present { value, quality, .. } => {
            format!("{value}{satuan} ({})", mutu(*quality, bahasa))
        }
        Value::Absent { reason } => tidak_tersedia(reason.as_str(), bahasa),
    }
}

/// Ukuran byte dalam bentuk manusia, misalnya `16 GiB`.
pub fn byte_manusia(byte: u64) -> String {
    for (faktor, nama) in [
        (1u64 << 40, "TiB"),
        (1u64 << 30, "GiB"),
        (1u64 << 20, "MiB"),
        (1u64 << 10, "KiB"),
    ] {
        if byte >= faktor {
            let angka = byte as f64 / faktor as f64;
            return if byte.is_multiple_of(faktor) {
                format!("{angka:.0} {nama}")
            } else {
                format!("{angka:.1} {nama}")
            };
        }
    }
    format!("{byte} B")
}

/// Ukuran byte: nilai mentah, bentuk manusia, dan mutu.
pub fn nilai_byte(v: &Value<u64>, bahasa: Bahasa) -> String {
    match v {
        Value::Present { value, quality, .. } => {
            format!(
                "{value} byte ({}) ({})",
                byte_manusia(*value),
                mutu(*quality, bahasa)
            )
        }
        Value::Absent { reason } => tidak_tersedia(reason.as_str(), bahasa),
    }
}

/// Nilai teks ringkas untuk baris slot: nilai atau `-` bila tidak ada.
fn ringkas<T: fmt::Display>(v: &Value<T>, bahasa: Bahasa) -> String {
    match v {
        Value::Present { value, .. } => format!("{value}"),
        Value::Absent { reason } => tidak_tersedia(reason.as_str(), bahasa),
    }
}

/// Benar untuk ya/tidak mengikuti bahasa.
fn ya_tidak(nilai: bool, bahasa: Bahasa) -> &'static str {
    match (nilai, bahasa) {
        (true, Bahasa::Indonesia) => "ya",
        (true, Bahasa::Inggris) => "yes",
        (false, Bahasa::Indonesia) => "tidak",
        (false, Bahasa::Inggris) => "no",
    }
}

/// Daftar kumpulan instruksi sebagai satu baris.
fn daftar_fitur(v: &Value<Vec<String>>, bahasa: Bahasa) -> String {
    match v {
        Value::Present { value, quality, .. } => {
            let isi = if value.is_empty() {
                l(bahasa, "tidak ada", "none").to_string()
            } else {
                value.join(", ")
            };
            format!("{isi} ({})", mutu(*quality, bahasa))
        }
        Value::Absent { reason } => tidak_tersedia(reason.as_str(), bahasa),
    }
}

/// Keluaran manusia untuk `cadiag cpu`.
pub fn cpu_manusia(cpu: &Cpu, versi: &str, bahasa: Bahasa) -> String {
    let mut t = String::new();
    t.push_str(&format!("CADiag {versi} - cpu\n"));
    for (label, isi) in [
        (l(bahasa, "Model", "Model"), nilai(&cpu.model, bahasa)),
        (l(bahasa, "Pembuat", "Vendor"), nilai(&cpu.vendor, bahasa)),
        (
            l(bahasa, "Inti fisik", "Physical cores"),
            nilai(&cpu.physical_cores, bahasa),
        ),
        (
            l(bahasa, "Thread logis", "Logical threads"),
            nilai(&cpu.logical_cores, bahasa),
        ),
        (
            l(bahasa, "Frekuensi dasar", "Base frequency"),
            nilai_satuan(&cpu.base_mhz, " MHz", bahasa),
        ),
        (
            l(bahasa, "Frekuensi tertinggi", "Max frequency"),
            nilai_satuan(&cpu.boost_mhz, " MHz", bahasa),
        ),
        (
            l(bahasa, "Cache L1 data", "L1 data cache"),
            nilai_byte(&cpu.cache_l1_bytes, bahasa),
        ),
        (
            l(bahasa, "Cache L2", "L2 cache"),
            nilai_byte(&cpu.cache_l2_bytes, bahasa),
        ),
        (
            l(bahasa, "Cache L3", "L3 cache"),
            nilai_byte(&cpu.cache_l3_bytes, bahasa),
        ),
        (l(bahasa, "Soket", "Socket"), nilai(&cpu.socket, bahasa)),
        (
            l(bahasa, "Kumpulan instruksi", "Instruction sets"),
            daftar_fitur(&cpu.instruction_sets, bahasa),
        ),
        (
            l(bahasa, "Virtualisasi", "Virtualization"),
            match &cpu.virtualization {
                Value::Present { value, quality, .. } => {
                    format!("{} ({})", ya_tidak(*value, bahasa), mutu(*quality, bahasa))
                }
                Value::Absent { reason } => tidak_tersedia(reason.as_str(), bahasa),
            },
        ),
    ] {
        t.push_str(&format!("{label}: {isi}\n"));
    }
    t
}

/// Satu baris ringkas untuk satu slot memori.
fn slot_manusia(slot: &MemorySlot, nomor: usize, bahasa: Bahasa) -> String {
    format!(
        "  {nomor}. {} | {} | {} | {} | {} | {} | {}",
        ringkas(&slot.locator, bahasa),
        nilai_byte(&slot.size_bytes, bahasa),
        nilai_satuan(&slot.installed_speed_mts, " MT/s", bahasa),
        nilai_satuan(&slot.rated_speed_mts, " MT/s", bahasa),
        ringkas(&slot.memory_type, bahasa),
        ringkas(&slot.manufacturer, bahasa),
        ringkas(&slot.part_number, bahasa),
    )
}

/// Keluaran manusia untuk `cadiag ram`.
pub fn ram_manusia(ram: &Ram, versi: &str, bahasa: Bahasa) -> String {
    let mut t = String::new();
    t.push_str(&format!("CADiag {versi} - ram\n"));
    t.push_str(&format!(
        "{}: {}\n",
        l(bahasa, "Total", "Total"),
        nilai_byte(&ram.total_bytes, bahasa)
    ));
    t.push_str(&format!(
        "{}: {}\n",
        l(bahasa, "Kecepatan terpasang", "Installed speed"),
        nilai_satuan(&ram.installed_speed_mts, " MT/s", bahasa)
    ));
    t.push_str(&format!(
        "{}: {}\n",
        l(bahasa, "Kecepatan terdaftar", "Rated speed"),
        nilai_satuan(&ram.rated_speed_mts, " MT/s", bahasa)
    ));
    t.push_str(&format!(
        "{}: {}\n",
        l(bahasa, "Dugaan channel", "Estimated channels"),
        nilai(&ram.channels_estimated, bahasa)
    ));
    match &ram.slots {
        Value::Present { value, .. } => {
            t.push_str(&format!(
                "{} ({}):\n",
                l(bahasa, "Slot terisi", "Populated slots"),
                value.len()
            ));
            for (i, slot) in value.iter().enumerate() {
                t.push_str(&slot_manusia(slot, i + 1, bahasa));
                t.push('\n');
            }
        }
        Value::Absent { reason } => {
            t.push_str(&format!(
                "{}: {}\n",
                l(bahasa, "Slot", "Slots"),
                tidak_tersedia(reason.as_str(), bahasa)
            ));
        }
    }
    t
}

/// Satu baris adaptor grafis.
fn adaptor_manusia(a: &GpuAdapter, nomor: usize, bahasa: Bahasa) -> String {
    format!(
        "  {nomor}. {} | {}: {} | {}: {} | {}: {}",
        ringkas(&a.name, bahasa),
        l(bahasa, "Pembuat", "Vendor"),
        nilai(&a.vendor, bahasa),
        l(bahasa, "VRAM", "VRAM"),
        nilai_byte(&a.vram_bytes, bahasa),
        l(bahasa, "Driver", "Driver"),
        nilai(&a.driver_version, bahasa),
    )
}

/// Satu baris monitor: nama, resolusi, diagonal, dan klaim gamut.
fn monitor_manusia(m: &Monitor, nomor: usize, bahasa: Bahasa) -> String {
    let resolusi = match (&m.resolution_x, &m.resolution_y) {
        (Value::Present { value: x, .. }, Value::Present { value: y, .. }) => format!("{x}x{y}"),
        (Value::Absent { reason }, _) => tidak_tersedia(reason.as_str(), bahasa),
        (_, Value::Absent { reason }) => tidak_tersedia(reason.as_str(), bahasa),
    };
    format!(
        "  {nomor}. {} | {}: {resolusi} | {}: {} | {}: {}",
        ringkas(&m.name, bahasa),
        l(bahasa, "Resolusi", "Resolution"),
        l(bahasa, "Diagonal", "Diagonal"),
        nilai_satuan(&m.diagonal_mm, " mm", bahasa),
        l(bahasa, "Klaim gamut", "Gamut claim"),
        nilai(&m.gamut_claim, bahasa),
    )
}

/// Keluaran manusia untuk `cadiag gpu`.
pub fn gpu_manusia(gpu: &Gpu, versi: &str, bahasa: Bahasa) -> String {
    let mut t = String::new();
    t.push_str(&format!("CADiag {versi} - gpu\n"));
    match &gpu.adapters {
        Value::Present { value, .. } => {
            t.push_str(&format!(
                "{} ({}):\n",
                l(bahasa, "Adaptor grafis", "Graphics adapters"),
                value.len()
            ));
            for (i, a) in value.iter().enumerate() {
                t.push_str(&adaptor_manusia(a, i + 1, bahasa));
                t.push('\n');
            }
        }
        Value::Absent { reason } => {
            t.push_str(&format!(
                "{}: {}\n",
                l(bahasa, "Adaptor grafis", "Graphics adapters"),
                tidak_tersedia(reason.as_str(), bahasa)
            ));
        }
    }
    match &gpu.monitors {
        Value::Present { value, .. } => {
            t.push_str(&format!(
                "{} ({}):\n",
                l(bahasa, "Monitor", "Monitors"),
                value.len()
            ));
            for (i, m) in value.iter().enumerate() {
                t.push_str(&monitor_manusia(m, i + 1, bahasa));
                t.push('\n');
            }
        }
        Value::Absent { reason } => {
            t.push_str(&format!(
                "{}: {}\n",
                l(bahasa, "Monitor", "Monitors"),
                tidak_tersedia(reason.as_str(), bahasa)
            ));
        }
    }
    t
}

/// Baris papan dan BIOS untuk ringkasan.
fn papan_baris(board: &Board, bahasa: Bahasa) -> Vec<String> {
    let papan = format!(
        "{} {} ({})",
        ringkas(&board.board_vendor, bahasa),
        ringkas(&board.board_name, bahasa),
        ringkas(&board.board_version, bahasa)
    );
    let bios = format!(
        "{} {} ({})",
        ringkas(&board.bios_vendor, bahasa),
        ringkas(&board.bios_version, bahasa),
        ringkas(&board.bios_date, bahasa)
    );
    vec![
        format!("{}: {papan}", l(bahasa, "Papan", "Board")),
        format!("{}: {bios}", l(bahasa, "BIOS", "BIOS")),
    ]
}

/// Baris CPU untuk ringkasan.
fn cpu_baris(cpu: &Cpu, bahasa: Bahasa) -> String {
    format!(
        "CPU: {}; {} {}, {} {}",
        ringkas(&cpu.model, bahasa),
        ringkas(&cpu.physical_cores, bahasa),
        l(bahasa, "inti fisik", "physical cores"),
        ringkas(&cpu.logical_cores, bahasa),
        l(bahasa, "thread logis", "logical threads"),
    )
}

/// Baris RAM untuk ringkasan.
fn ram_baris(ram: &Ram, bahasa: Bahasa) -> String {
    let jumlah_slot = match &ram.slots {
        Value::Present { value, .. } => format!("{} {}", value.len(), l(bahasa, "slot", "slots")),
        Value::Absent { reason } => tidak_tersedia(reason.as_str(), bahasa),
    };
    format!(
        "RAM: {}; {jumlah_slot}; {} {}",
        nilai_byte(&ram.total_bytes, bahasa),
        nilai(&ram.channels_estimated, bahasa),
        l(bahasa, "channel", "channels"),
    )
}

/// Baris GPU untuk ringkasan.
fn gpu_baris(gpu: &Gpu, bahasa: Bahasa) -> String {
    let adaptor = match &gpu.adapters {
        Value::Present { value, .. } => match value.first() {
            Some(a) => format!(
                "{} ({})",
                ringkas(&a.name, bahasa),
                nilai_byte(&a.vram_bytes, bahasa)
            ),
            None => tidak_tersedia("daftar adaptor kosong", bahasa),
        },
        Value::Absent { reason } => tidak_tersedia(reason.as_str(), bahasa),
    };
    let monitor = match &gpu.monitors {
        Value::Present { value, .. } => {
            format!("{} {}", value.len(), l(bahasa, "monitor", "monitors"))
        }
        Value::Absent { reason } => tidak_tersedia(reason.as_str(), bahasa),
    };
    format!("GPU: {adaptor}; {monitor}")
}

/// Baris OS untuk ringkasan.
fn os_baris(os: &Os, bahasa: Bahasa) -> String {
    format!(
        "OS: {} {} ({}) - {}: {}",
        ringkas(&os.name, bahasa),
        ringkas(&os.version, bahasa),
        ringkas(&os.architecture, bahasa),
        l(bahasa, "dipasang", "installed"),
        ringkas(&os.installed_at, bahasa),
    )
}

/// Satu baris bagian ringkasan: isi bila terbaca, alasan bila tidak.
fn bagian_atau_alasan<T>(
    bagian: &Section<T>,
    isi: impl Fn(&T) -> String,
    bahasa: Bahasa,
) -> String {
    match bagian {
        Section::Ready { data } => isi(data),
        Section::Unavailable { reason } => tidak_tersedia(reason.as_str(), bahasa),
    }
}

/// Keluaran manusia untuk `cadiag battery`: kapasitas, keausan, siklus, laju daya.
pub fn baterai_manusia(baterai: &Battery, versi: &str, bahasa: Bahasa) -> String {
    let mut t = String::new();
    t.push_str(&format!("CADiag {versi} - battery\n"));
    for (label, isi) in [
        (l(bahasa, "Nama", "Name"), nilai(&baterai.name, bahasa)),
        (
            l(bahasa, "Kapasitas desain", "Design capacity"),
            nilai_satuan(&baterai.design_mwh, " mWh", bahasa),
        ),
        (
            l(bahasa, "Kapasitas penuh", "Full charge capacity"),
            nilai_satuan(&baterai.full_mwh, " mWh", bahasa),
        ),
        (
            l(bahasa, "Keausan", "Wear"),
            nilai_persen(&baterai.wear_percent, bahasa),
        ),
        (
            l(bahasa, "Siklus", "Cycle count"),
            nilai(&baterai.cycles, bahasa),
        ),
        (
            l(bahasa, "Laju daya", "Power rate"),
            nilai_satuan(&baterai.power_rate_mw, " mW", bahasa),
        ),
    ] {
        t.push_str(&format!("{label}: {isi}\n"));
    }
    t
}

/// Nilai persen dengan satu desimal dan mutunya, atau alasan bila kosong.
fn nilai_persen(v: &Value<f64>, bahasa: Bahasa) -> String {
    match v {
        Value::Present { value, quality, .. } => {
            format!("{value:.1}% ({})", mutu(*quality, bahasa))
        }
        Value::Absent { reason } => tidak_tersedia(reason.as_str(), bahasa),
    }
}

/// Keluaran manusia untuk `cadiag summary`.
pub fn ringkasan_manusia(
    cpu: &Section<Cpu>,
    ram: &Section<Ram>,
    board: &Section<Board>,
    gpu: &Section<Gpu>,
    os: &Section<Os>,
    versi: &str,
    bahasa: Bahasa,
) -> String {
    let mut t = String::new();
    t.push_str(&format!("CADiag {versi} - summary\n"));
    t.push_str(&bagian_atau_alasan(cpu, |c| cpu_baris(c, bahasa), bahasa));
    t.push('\n');
    t.push_str(&bagian_atau_alasan(ram, |r| ram_baris(r, bahasa), bahasa));
    t.push('\n');
    match board {
        Section::Ready { data } => {
            for baris in papan_baris(data, bahasa) {
                t.push_str(&baris);
                t.push('\n');
            }
        }
        Section::Unavailable { reason } => {
            t.push_str(&format!(
                "{}: {}\n",
                l(bahasa, "Papan dan BIOS", "Board and BIOS"),
                tidak_tersedia(reason.as_str(), bahasa)
            ));
        }
    }
    t.push_str(&bagian_atau_alasan(gpu, |g| gpu_baris(g, bahasa), bahasa));
    t.push('\n');
    t.push_str(&bagian_atau_alasan(os, |o| os_baris(o, bahasa), bahasa));
    t.push('\n');
    t
}

#[cfg(test)]
mod tests {
    use super::*;
    use cadiag_model::{Source, Value};

    fn sumber() -> Source {
        Source::dari_teks("uji")
    }

    fn cpu_contoh() -> Cpu {
        Cpu {
            model: Value::reported("Contoh CPU".to_string(), sumber()),
            vendor: Value::reported("VEKTOR".to_string(), sumber()),
            physical_cores: Value::reported(4, sumber()),
            logical_cores: Value::measured(8, sumber()),
            base_mhz: Value::reported(1900, sumber()),
            boost_mhz: Value::absent(cadiag_model::Reason::dari_teks("tidak dilaporkan")),
            cache_l1_bytes: Value::measured(32768, sumber()),
            cache_l2_bytes: Value::measured(262144, sumber()),
            cache_l3_bytes: Value::measured(8 * 1024 * 1024, sumber()),
            socket: Value::reported("U3E1".to_string(), sumber()),
            instruction_sets: Value::measured(
                vec!["sse".to_string(), "sse2".to_string()],
                sumber(),
            ),
            virtualization: Value::measured(true, sumber()),
        }
    }

    #[test]
    fn byte_manusia_memakai_satuan_biner() {
        assert_eq!(byte_manusia(16 * 1024 * 1024 * 1024), "16 GiB");
        assert_eq!(byte_manusia(32 * 1024), "32 KiB");
        assert_eq!(byte_manusia(8 * 1024 * 1024), "8 MiB");
        assert_eq!(byte_manusia(1536 * 1024 * 1024), "1.5 GiB");
        assert_eq!(byte_manusia(512), "512 B");
        assert_eq!(byte_manusia(0), "0 B");
    }

    #[test]
    fn gpu_manusia_menyebut_adaptor_dan_monitor() {
        let gpu = Gpu {
            adapters: Value::reported(
                vec![GpuAdapter {
                    name: Value::reported("Contoh GPU".to_string(), sumber()),
                    vendor: Value::reported("Pembuat GPU".to_string(), sumber()),
                    vram_bytes: Value::reported(128 * 1024 * 1024, sumber()),
                    driver_version: Value::reported("1.2.3.4".to_string(), sumber()),
                }],
                sumber(),
            ),
            monitors: Value::reported(
                vec![Monitor {
                    name: Value::reported("CONTOH 24".to_string(), sumber()),
                    resolution_x: Value::reported(1920, sumber()),
                    resolution_y: Value::reported(1080, sumber()),
                    diagonal_mm: Value::reported(609, sumber()),
                    gamut_claim: Value::reported("sRGB".to_string(), sumber()),
                }],
                sumber(),
            ),
        };
        let id = gpu_manusia(&gpu, "0.1.0", Bahasa::Indonesia);
        assert!(id.contains("Adaptor grafis (1):"));
        assert!(id.contains("Contoh GPU | Pembuat: Pembuat GPU (dilaporkan)"));
        assert!(id.contains("VRAM: 134217728 byte (128 MiB) (dilaporkan)"));
        assert!(id.contains("Driver: 1.2.3.4 (dilaporkan)"));
        assert!(id.contains("Monitor (1):"));
        assert!(id.contains("CONTOH 24 | Resolusi: 1920x1080 | Diagonal: 609 mm (dilaporkan)"));
        assert!(id.contains("Klaim gamut: sRGB (dilaporkan)"));
        let en = gpu_manusia(&gpu, "0.1.0", Bahasa::Inggris);
        assert!(en.contains("Graphics adapters (1):"));
        assert!(en.contains("Resolution: 1920x1080"));
        assert!(en.contains("Gamut claim: sRGB (reported)"));
    }

    #[test]
    fn cpu_manusia_menyebut_mutu_dan_alasan() {
        let teks = cpu_manusia(&cpu_contoh(), "0.1.0", Bahasa::Indonesia);
        assert!(teks.contains("Model: Contoh CPU (dilaporkan)"));
        assert!(teks.contains("Thread logis: 8 (terukur)"));
        assert!(teks.contains("Frekuensi tertinggi: tidak tersedia (tidak dilaporkan)"));
        assert!(teks.contains("Cache L1 data: 32768 byte (32 KiB) (terukur)"));
        assert!(teks.contains("Kumpulan instruksi: sse, sse2 (terukur)"));
        assert!(teks.contains("Virtualisasi: ya (terukur)"));
        let en = cpu_manusia(&cpu_contoh(), "0.1.0", Bahasa::Inggris);
        assert!(en.contains("Physical cores: 4 (reported)"));
        assert!(en.contains("unavailable (tidak dilaporkan)"));
    }
}

//! Keluaran manusia untuk perintah data `cpu`, `ram`, `gpu`, dan `summary`.
//!
//! Semua label tersedia dalam Bahasa Indonesia dan Inggris. Nilai yang tidak
//! tersedia selalu ditulis bersama alasannya; nilai yang terbaca ditulis
//! bersama mutunya (`terukur`, `dilaporkan`, `perkiraan`).

use std::fmt;

use cadiag_model::{
    Battery, Board, Cpu, Disk, FanReading, Gpu, GpuAdapter, MemorySlot, Monitor, NetworkAdapter,
    Os, PciDevice, Ports, Quality, Ram, Section, Sensors, Software, SoftwareEntry, Storage,
    TemperatureReading, UsbDevice, Value, VoltageReading,
};
use cadiag_probe::ports::dugaan_usb_lambat;
use cadiag_rules::{Bahasa, Teks};
use cadiag_tests::{HasilStres, SebabBerhenti};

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

/// Satu adaptor jaringan untuk `cadiag ports`.
fn jaringan_manusia(j: &NetworkAdapter, nomor: usize, bahasa: Bahasa) -> String {
    let mut t = String::new();
    t.push_str(&format!("  {nomor}. {}\n", ringkas(&j.name, bahasa)));
    t.push_str(&format!(
        "     {}: {}\n",
        l(bahasa, "MAC", "MAC"),
        nilai(&j.mac, bahasa)
    ));
    t.push_str(&format!(
        "     {}: {}\n",
        l(bahasa, "Kecepatan saat ini", "Current link speed"),
        nilai_satuan(&j.link_speed_mbps, " Mbps", bahasa)
    ));
    t.push_str(&format!(
        "     {}: {}\n",
        l(bahasa, "Kecepatan maksimum", "Maximum link speed"),
        nilai_satuan(&j.max_speed_mbps, " Mbps", bahasa)
    ));
    let nirkabel = match &j.wireless {
        Value::Present { value, quality, .. } => {
            format!("{} ({})", ya_tidak(*value, bahasa), mutu(*quality, bahasa))
        }
        Value::Absent { reason } => tidak_tersedia(reason.as_str(), bahasa),
    };
    t.push_str(&format!(
        "     {}: {nirkabel}\n",
        l(bahasa, "Nirkabel", "Wireless")
    ));
    t
}

/// Satu perangkat USB untuk `cadiag ports`.
///
/// USB yang lambat hanya diberi dugaan: kabel atau perangkat bisa menjadi
/// sebab, jadi tidak dilaporkan sebagai kerusakan.
fn usb_manusia(u: &UsbDevice, bahasa: Bahasa) -> String {
    let mut t = String::new();
    t.push_str(&format!("  - {}\n", ringkas(&u.name, bahasa)));
    t.push_str(&format!(
        "    VID: {} | PID: {}\n",
        ringkas(&u.vendor_id, bahasa),
        ringkas(&u.product_id, bahasa)
    ));
    let dugaan = match &u.speed_mbps {
        Value::Present { value, .. } => match dugaan_usb_lambat(*value) {
            Some(teks) => format!(" - {teks}"),
            None => String::new(),
        },
        Value::Absent { .. } => String::new(),
    };
    t.push_str(&format!(
        "    {}: {}{dugaan}\n",
        l(bahasa, "Kecepatan", "Speed"),
        nilai_satuan(&u.speed_mbps, " Mbps", bahasa)
    ));
    t
}

/// Satu perangkat PCI untuk `cadiag ports`.
fn pci_manusia(p: &PciDevice, nomor: usize, bahasa: Bahasa) -> String {
    format!(
        "  {nomor}. {} | VID: {} | DID: {} | {}: {}\n",
        ringkas(&p.name, bahasa),
        ringkas(&p.vendor_id, bahasa),
        ringkas(&p.device_id, bahasa),
        l(bahasa, "Kecepatan link", "Link speed"),
        nilai(&p.link_speed, bahasa)
    )
}

/// Keluaran manusia untuk `cadiag ports`: jaringan, USB, PCI, Bluetooth.
pub fn port_manusia(ports: &Ports, versi: &str, bahasa: Bahasa) -> String {
    let mut t = String::new();
    t.push_str(&format!("CADiag {versi} - ports\n"));
    match &ports.network_adapters {
        Value::Present { value, .. } => {
            t.push_str(&format!(
                "{} ({}):\n",
                l(bahasa, "Jaringan", "Network"),
                value.len()
            ));
            for (i, j) in value.iter().enumerate() {
                t.push_str(&jaringan_manusia(j, i + 1, bahasa));
            }
        }
        Value::Absent { reason } => t.push_str(&format!(
            "{}: {}\n",
            l(bahasa, "Jaringan", "Network"),
            tidak_tersedia(reason.as_str(), bahasa)
        )),
    }
    match &ports.usb_devices {
        Value::Present { value, .. } => {
            t.push_str(&format!("USB ({}):\n", value.len()));
            for u in value {
                t.push_str(&usb_manusia(u, bahasa));
            }
        }
        Value::Absent { reason } => t.push_str(&format!(
            "USB: {}\n",
            tidak_tersedia(reason.as_str(), bahasa)
        )),
    }
    match &ports.pci_devices {
        Value::Present { value, .. } => {
            t.push_str(&format!("PCI ({}):\n", value.len()));
            for (i, p) in value.iter().enumerate() {
                t.push_str(&pci_manusia(p, i + 1, bahasa));
            }
        }
        Value::Absent { reason } => t.push_str(&format!(
            "PCI: {}\n",
            tidak_tersedia(reason.as_str(), bahasa)
        )),
    }
    match &ports.bluetooth {
        Value::Present { value, quality, .. } => {
            t.push_str(&format!(
                "{} ({}): {} ({})\n",
                l(bahasa, "Bluetooth", "Bluetooth"),
                value.len(),
                if value.is_empty() {
                    l(bahasa, "tidak ada", "none").to_string()
                } else {
                    value.join(", ")
                },
                mutu(*quality, bahasa)
            ));
        }
        Value::Absent { reason } => t.push_str(&format!(
            "Bluetooth: {}\n",
            tidak_tersedia(reason.as_str(), bahasa)
        )),
    }
    t
}

/// Satu entri aplikasi atau driver untuk `cadiag software`.
fn software_entri_manusia(e: &SoftwareEntry, bahasa: Bahasa) -> String {
    format!(
        "  - {} | {}: {} | {}: {}\n",
        ringkas(&e.name, bahasa),
        l(bahasa, "versi", "version"),
        ringkas(&e.version, bahasa),
        l(bahasa, "pembuat", "publisher"),
        ringkas(&e.publisher, bahasa)
    )
}

/// Keluaran manusia untuk `cadiag software`: aplikasi, driver, update tertunda.
pub fn software_manusia(software: &Software, versi: &str, bahasa: Bahasa) -> String {
    let mut t = String::new();
    t.push_str(&format!("CADiag {versi} - software\n"));

    let judul = l(bahasa, "Aplikasi terpasang", "Installed applications");
    match &software.installed {
        Value::Present { value, .. } => {
            t.push_str(&format!("{judul} ({}):\n", value.len()));
            for e in value {
                t.push_str(&software_entri_manusia(e, bahasa));
            }
        }
        Value::Absent { reason } => t.push_str(&format!(
            "{judul}: {}\n",
            tidak_tersedia(reason.as_str(), bahasa)
        )),
    }

    let judul = l(bahasa, "Driver", "Drivers");
    match &software.drivers {
        Value::Present { value, .. } => {
            t.push_str(&format!("{judul} ({}):\n", value.len()));
            for e in value {
                t.push_str(&software_entri_manusia(e, bahasa));
            }
        }
        Value::Absent { reason } => t.push_str(&format!(
            "{judul}: {}\n",
            tidak_tersedia(reason.as_str(), bahasa)
        )),
    }

    let judul = l(bahasa, "Update tertunda", "Pending updates");
    match &software.pending_updates {
        Value::Present { value, quality, .. } => {
            if value.is_empty() {
                t.push_str(&format!(
                    "{judul}: {} ({})\n",
                    l(bahasa, "tidak ada", "none"),
                    mutu(*quality, bahasa)
                ));
            } else {
                t.push_str(&format!("{judul} ({}):\n", value.len()));
                for u in value {
                    t.push_str(&format!(
                        "  - {} | {}: {}\n",
                        ringkas(&u.title, bahasa),
                        l(bahasa, "jenis", "kind"),
                        ringkas(&u.kind, bahasa)
                    ));
                }
            }
        }
        Value::Absent { reason } => t.push_str(&format!(
            "{judul}: {}\n",
            tidak_tersedia(reason.as_str(), bahasa)
        )),
    }
    t
}

/// Satu bacaan suhu untuk `cadiag sensors`.
fn suhu_manusia(r: &TemperatureReading, bahasa: Bahasa) -> String {
    format!(
        "  - {}: {}\n",
        ringkas(&r.label, bahasa),
        nilai_satuan(&r.celsius, " °C", bahasa)
    )
}

/// Satu bacaan kipas untuk `cadiag sensors`.
fn kipas_manusia(r: &FanReading, bahasa: Bahasa) -> String {
    format!(
        "  - {}: {}\n",
        ringkas(&r.label, bahasa),
        nilai_satuan(&r.rpm, " rpm", bahasa)
    )
}

/// Satu bacaan tegangan untuk `cadiag sensors`.
fn tegangan_manusia(r: &VoltageReading, bahasa: Bahasa) -> String {
    format!(
        "  - {}: {}\n",
        ringkas(&r.label, bahasa),
        nilai_satuan(&r.volts, " V", bahasa)
    )
}

/// Keluaran manusia untuk `cadiag sensors`: suhu, kipas, tegangan, throttling.
pub fn sensors_manusia(sensors: &Sensors, versi: &str, bahasa: Bahasa) -> String {
    let mut t = String::new();
    t.push_str(&format!("CADiag {versi} - sensors\n"));

    let judul = l(bahasa, "Suhu", "Temperatures");
    match &sensors.temperatures {
        Value::Present { value, .. } => {
            t.push_str(&format!("{judul} ({}):\n", value.len()));
            for r in value {
                t.push_str(&suhu_manusia(r, bahasa));
            }
        }
        Value::Absent { reason } => t.push_str(&format!(
            "{judul}: {}\n",
            tidak_tersedia(reason.as_str(), bahasa)
        )),
    }

    let judul = l(bahasa, "Kipas", "Fans");
    match &sensors.fans {
        Value::Present { value, .. } => {
            t.push_str(&format!("{judul} ({}):\n", value.len()));
            for r in value {
                t.push_str(&kipas_manusia(r, bahasa));
            }
        }
        Value::Absent { reason } => t.push_str(&format!(
            "{judul}: {}\n",
            tidak_tersedia(reason.as_str(), bahasa)
        )),
    }

    let judul = l(bahasa, "Tegangan", "Voltages");
    match &sensors.voltages {
        Value::Present { value, .. } => {
            t.push_str(&format!("{judul} ({}):\n", value.len()));
            for r in value {
                t.push_str(&tegangan_manusia(r, bahasa));
            }
        }
        Value::Absent { reason } => t.push_str(&format!(
            "{judul}: {}\n",
            tidak_tersedia(reason.as_str(), bahasa)
        )),
    }

    let judul = l(bahasa, "Throttling", "Throttling");
    match &sensors.throttling {
        Value::Present { value, quality, .. } => t.push_str(&format!(
            "{judul}: {} ({})\n",
            ya_tidak(*value, bahasa),
            mutu(*quality, bahasa)
        )),
        Value::Absent { reason } => t.push_str(&format!(
            "{judul}: {}\n",
            tidak_tersedia(reason.as_str(), bahasa)
        )),
    }
    t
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

/// Satu disk untuk `cadiag storage`.
fn disk_manusia(d: &Disk, nomor: usize, bahasa: Bahasa) -> String {
    let mut t = String::new();
    t.push_str(&format!("  {nomor}. {}\n", ringkas(&d.model, bahasa)));
    for (label, isi) in [
        (l(bahasa, "Bus", "Bus"), nilai(&d.bus, bahasa)),
        (
            l(bahasa, "Kapasitas", "Capacity"),
            nilai_byte(&d.capacity_bytes, bahasa),
        ),
        (
            l(bahasa, "Firmware", "Firmware"),
            nilai(&d.firmware, bahasa),
        ),
        (
            l(bahasa, "Peringatan kritis", "Critical warning"),
            nilai(&d.critical_warning, bahasa),
        ),
        (
            l(bahasa, "Persentase terpakai", "Percentage used"),
            nilai_satuan(&d.percentage_used, "%", bahasa),
        ),
        (
            l(bahasa, "Kesalahan media", "Media errors"),
            nilai(&d.media_errors, bahasa),
        ),
        (
            l(bahasa, "Suhu", "Temperature"),
            nilai_satuan(&d.temperature_c, " °C", bahasa),
        ),
        (
            l(bahasa, "Jam menyala", "Power-on hours"),
            nilai(&d.power_on_hours, bahasa),
        ),
        (
            l(bahasa, "Sektor dialokasikan ulang", "Reallocated sectors"),
            nilai(&d.reallocated_sectors, bahasa),
        ),
        (
            l(bahasa, "Sektor tertunda", "Pending sectors"),
            nilai(&d.pending_sectors, bahasa),
        ),
        (
            l(bahasa, "Sektor tak terkoreksi", "Uncorrectable sectors"),
            nilai(&d.uncorrectable_sectors, bahasa),
        ),
    ] {
        t.push_str(&format!("     {label}: {isi}\n"));
    }
    t
}

/// Keluaran manusia untuk `cadiag storage`: daftar disk dan ringkasan SMART.
pub fn storage_manusia(storage: &Storage, versi: &str, bahasa: Bahasa) -> String {
    let mut t = String::new();
    t.push_str(&format!("CADiag {versi} - storage\n"));
    let judul = l(bahasa, "Disk", "Disks");
    match &storage.disks {
        Value::Present { value, .. } => {
            t.push_str(&format!("{judul} ({}):\n", value.len()));
            for (i, d) in value.iter().enumerate() {
                t.push_str(&disk_manusia(d, i + 1, bahasa));
            }
            if value.is_empty() {
                t.push_str(&format!(
                    "{}\n",
                    l(
                        bahasa,
                        "tidak ada disk NVMe/SATA/USB yang dilaporkan",
                        "no NVMe/SATA/USB disks reported"
                    )
                ));
            }
        }
        Value::Absent { reason } => {
            t.push_str(&format!(
                "{judul}: {}\n",
                tidak_tersedia(reason.as_str(), bahasa)
            ));
        }
    }
    t
}

/// Nama sebab berhenti stres mengikuti bahasa.
fn sebab_stres(sebab: SebabBerhenti, bahasa: Bahasa) -> &'static str {
    match (sebab, bahasa) {
        (SebabBerhenti::SuhuBatas, Bahasa::Indonesia) => "suhu mencapai batas henti",
        (SebabBerhenti::SuhuBatas, Bahasa::Inggris) => "temperature reached stop limit",
        (SebabBerhenti::WaktuHabis, Bahasa::Indonesia) => "durasi habis",
        (SebabBerhenti::WaktuHabis, Bahasa::Inggris) => "duration elapsed",
        (SebabBerhenti::Dibatalkan, Bahasa::Indonesia) => "dibatalkan pengguna",
        (SebabBerhenti::Dibatalkan, Bahasa::Inggris) => "cancelled by user",
        (SebabBerhenti::SensorSuhuHilang, Bahasa::Indonesia) => "sensor suhu hilang",
        (SebabBerhenti::SensorSuhuHilang, Bahasa::Inggris) => "temperature sensor lost",
    }
}

/// Keluaran manusia untuk `cadiag test cpu`.
pub fn stres_manusia(hasil: &HasilStres, versi: &str, bahasa: Bahasa) -> String {
    let mut t = String::new();
    t.push_str(&format!("CADiag {versi} - test cpu\n"));
    for (label, isi) in [
        (
            l(bahasa, "Berhenti karena", "Stopped by"),
            sebab_stres(hasil.sebab_berhenti, bahasa).to_string(),
        ),
        (
            l(bahasa, "Durasi", "Duration"),
            format!("{} ms", hasil.durasi_ms),
        ),
        (
            l(bahasa, "Batas suhu henti", "Stop temperature"),
            format!("{:.1} °C", hasil.suhu_henti_c),
        ),
        (
            l(bahasa, "Batas suhu CPU", "CPU temperature limit"),
            nilai_satuan(&hasil.batas_cpu_c, " °C", bahasa),
        ),
        (
            l(bahasa, "Suhu tertinggi", "Maximum temperature"),
            nilai_satuan(&hasil.suhu_tertinggi_c, " °C", bahasa),
        ),
        (
            l(bahasa, "Frekuensi tertinggi", "Maximum frequency"),
            nilai_satuan(&hasil.frekuensi_tertinggi_mhz, " MHz", bahasa),
        ),
        (
            l(bahasa, "Frekuensi rata-rata", "Average frequency"),
            nilai_satuan(&hasil.frekuensi_rata_mhz, " MHz", bahasa),
        ),
        (
            l(bahasa, "Throttling", "Throttling"),
            match &hasil.throttling {
                Value::Present { value, quality, .. } => {
                    format!("{} ({})", ya_tidak(*value, bahasa), mutu(*quality, bahasa))
                }
                Value::Absent { reason } => tidak_tersedia(reason.as_str(), bahasa),
            },
        ),
        (
            l(bahasa, "Thread beban", "Load threads"),
            hasil.jumlah_thread.to_string(),
        ),
        (
            l(bahasa, "Sampel", "Samples"),
            hasil.sampel.len().to_string(),
        ),
    ] {
        t.push_str(&format!("{label}: {isi}\n"));
    }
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
    fn port_manusia_menyebut_jaringan_usb_pci_dan_dugaan() {
        let ports = Ports {
            network_adapters: Value::reported(
                vec![NetworkAdapter {
                    name: Value::reported("Kartu Kabel".to_string(), sumber()),
                    mac: Value::reported("02:00:00:00:00:01".to_string(), sumber()),
                    link_speed_mbps: Value::reported(1_000, sumber()),
                    max_speed_mbps: Value::reported(1_000, sumber()),
                    wireless: Value::reported(false, sumber()),
                }],
                sumber(),
            ),
            usb_devices: Value::reported(
                vec![
                    UsbDevice {
                        name: Value::reported("Mouse".to_string(), sumber()),
                        vendor_id: Value::reported("046D".to_string(), sumber()),
                        product_id: Value::reported("C077".to_string(), sumber()),
                        speed_mbps: Value::reported(12, sumber()),
                    },
                    UsbDevice {
                        name: Value::reported("Kartu USB".to_string(), sumber()),
                        vendor_id: Value::reported("0BDA".to_string(), sumber()),
                        product_id: Value::reported("8152".to_string(), sumber()),
                        speed_mbps: Value::reported(480, sumber()),
                    },
                ],
                sumber(),
            ),
            pci_devices: Value::reported(
                vec![PciDevice {
                    name: Value::reported("NIC PCI".to_string(), sumber()),
                    vendor_id: Value::reported("8086".to_string(), sumber()),
                    device_id: Value::reported("15D7".to_string(), sumber()),
                    link_speed: Value::reported("8 GT/s".to_string(), sumber()),
                }],
                sumber(),
            ),
            bluetooth: Value::reported(vec!["BT Uji".to_string()], sumber()),
        };
        let id = port_manusia(&ports, "0.1.0", Bahasa::Indonesia);
        assert!(id.contains("Jaringan (1):"));
        assert!(id.contains("Kecepatan saat ini: 1000 Mbps (dilaporkan)"));
        assert!(id.contains("Kecepatan maksimum: 1000 Mbps (dilaporkan)"));
        assert!(id.contains("Nirkabel: tidak (dilaporkan)"));
        assert!(
            id.contains("Kecepatan: 12 Mbps (dilaporkan) - dugaan:"),
            "{id}"
        );
        assert!(
            !id.contains("480 Mbps (dilaporkan) - dugaan"),
            "USB cepat bukan USB lambat: {id}"
        );
        assert!(id.contains("PCI (1):"));
        assert!(id.contains("Kecepatan link: 8 GT/s (dilaporkan)"));
        assert!(id.contains("Bluetooth (1): BT Uji (dilaporkan)"));
        let en = port_manusia(&ports, "0.1.0", Bahasa::Inggris);
        assert!(en.contains("Network (1):"));
        assert!(en.contains("Current link speed: 1000 Mbps (reported)"));
        assert!(en.contains("Maximum link speed: 1000 Mbps (reported)"));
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

//! Perbandingan dua snapshot: komponen dan keausan.
//!
//! Fungsi di sini murni: tanpa OS, jam, atau I/O. Perbandingan dilakukan atas
//! isi `sections` saja; sampul (`taken_at`, `tool_version`, `elevated`, dan
//! `machine_id`) tidak dianggap perubahan komponen.
//!
//! Nilai yang selalu bergerak tidak dianggap perubahan (03 bagian 2): suhu,
//! kipas, tegangan, throttling, laju daya sesaat, kecepatan tautan sesaat, dan
//! jam menyala. Bagian yang tidak terbaca pada salah satu snapshot dilewati
//! karena tidak ada nilai yang bisa dibandingkan.
//!
//! ```ignore
//! let perbandingan = bandingkan_snapshot(&sebelum, &sesudah)?;
//! assert!(perbandingan.sama() || !perbandingan.komponen().collect::<Vec<_>>().is_empty());
//! ```

use std::collections::BTreeSet;

use cadiag_model::Snapshot;
use serde::Serialize;
use serde_json::{Map, Value as Json};

use crate::teks::{Bahasa, Teks};

/// Bagian snapshot yang dibandingkan, dalam urutan tetap.
const BAGIAN: [&str; 11] = [
    "cpu", "ram", "board", "gpu", "storage", "battery", "ports", "sensors", "software", "os",
    "crash",
];

/// Jenis perubahan: komponen keras atau keausan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-rules.ts"))]
#[serde(rename_all = "lowercase")]
pub enum JenisPerubahan {
    /// Komponen atau identitas perangkat berubah, misalnya RAM atau disk diganti.
    Komponen,
    /// Nilai keausan berubah, misalnya keausan baterai atau `percentage_used`.
    Keausan,
}

impl JenisPerubahan {
    /// Kode jenis perubahan untuk mesin.
    pub fn as_str(self) -> &'static str {
        match self {
            JenisPerubahan::Komponen => "komponen",
            JenisPerubahan::Keausan => "keausan",
        }
    }

    /// Label jenis perubahan dua bahasa.
    pub fn label(self) -> Teks {
        match self {
            JenisPerubahan::Komponen => Teks::new("Komponen", "Component"),
            JenisPerubahan::Keausan => Teks::new("Keausan", "Wear"),
        }
    }
}

/// Satu perubahan antara dua snapshot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-rules.ts"))]
pub struct Perubahan {
    /// Bagian snapshot, misalnya `ram` atau `storage`.
    pub bagian: String,
    /// Jalur data, misalnya `ram.slots[1].size_bytes`.
    pub jalur: String,
    /// Komponen atau keausan.
    pub jenis: JenisPerubahan,
    /// Nilai sebelum sebagai teks JSON; `None` bila tidak tersedia.
    pub sebelum: Option<String>,
    /// Nilai sesudah sebagai teks JSON; `None` bila tidak tersedia.
    pub sesudah: Option<String>,
}

/// Hasil perbandingan dua snapshot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Default)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-rules.ts"))]
pub struct Perbandingan {
    /// Semua perubahan yang terdeteksi, urut menurut bagian lalu jalur.
    pub perubahan: Vec<Perubahan>,
}

impl Perbandingan {
    /// Benar bila tidak ada perubahan komponen maupun keausan.
    pub fn sama(&self) -> bool {
        self.perubahan.is_empty()
    }

    /// Perubahan komponen saja.
    pub fn komponen(&self) -> impl Iterator<Item = &Perubahan> {
        self.perubahan
            .iter()
            .filter(|p| p.jenis == JenisPerubahan::Komponen)
    }

    /// Perubahan keausan saja.
    pub fn keausan(&self) -> impl Iterator<Item = &Perubahan> {
        self.perubahan
            .iter()
            .filter(|p| p.jenis == JenisPerubahan::Keausan)
    }

    /// Ringkasan dua bahasa.
    pub fn ringkas(&self, bahasa: Bahasa) -> String {
        match bahasa {
            Bahasa::Indonesia => {
                format!("{} perubahan", self.perubahan.len())
            }
            Bahasa::Inggris => {
                format!("{} changes", self.perubahan.len())
            }
        }
    }
}

/// Membandingkan dua snapshot: komponen dan keausan.
///
/// Nilai bergerak (suhu, kipas, tegangan, throttling, laju daya, kecepatan
/// tautan sesaat, jam menyala) diabaikan. Sampul snapshot tidak dibandingkan.
pub fn bandingkan_snapshot(
    sebelum: &Snapshot,
    sesudah: &Snapshot,
) -> Result<Perbandingan, serde_json::Error> {
    let kiri = serde_json::to_value(sebelum)?;
    let kanan = serde_json::to_value(sesudah)?;
    let kosong = Map::new();
    let sections_kiri = kiri
        .get("sections")
        .and_then(Json::as_object)
        .unwrap_or(&kosong);
    let sections_kanan = kanan
        .get("sections")
        .and_then(Json::as_object)
        .unwrap_or(&kosong);

    let mut perubahan = Vec::new();
    for bagian in BAGIAN {
        let (Some(a), Some(b)) = (sections_kiri.get(bagian), sections_kanan.get(bagian)) else {
            continue;
        };
        if !bagian_siap(a) || !bagian_siap(b) {
            continue;
        }
        let (Some(data_a), Some(data_b)) = (
            a.get("data").and_then(Json::as_object),
            b.get("data").and_then(Json::as_object),
        ) else {
            continue;
        };
        banding_objek(data_a, data_b, bagian, "", bagian, &mut perubahan);
    }

    perubahan.sort_by(|a, b| a.bagian.cmp(&b.bagian).then_with(|| a.jalur.cmp(&b.jalur)));
    Ok(Perbandingan { perubahan })
}

/// Jenis perubahan untuk satu jalur: keausan atau komponen.
pub fn jenis_jalur(jalur: &str) -> JenisPerubahan {
    let normal = normalisasi_jalur(jalur);
    if jalur_keausan(&normal) {
        JenisPerubahan::Keausan
    } else {
        JenisPerubahan::Komponen
    }
}

fn bagian_siap(node: &Json) -> bool {
    node.get("status").and_then(Json::as_str) == Some("ok")
}

fn banding_objek(
    kiri: &Map<String, Json>,
    kanan: &Map<String, Json>,
    bagian: &str,
    awalan: &str,
    bagian_jalur: &str,
    hasil: &mut Vec<Perubahan>,
) {
    let mut kunci = BTreeSet::new();
    kunci.extend(kiri.keys().map(String::as_str));
    kunci.extend(kanan.keys().map(String::as_str));
    for nama in kunci {
        // Kolom yang tidak ada di salah satu sisi bisa berasal dari versi skema
        // berbeda; bukan perubahan komponen.
        let (Some(a), Some(b)) = (kiri.get(nama), kanan.get(nama)) else {
            continue;
        };
        let jalur = if awalan.is_empty() {
            format!("{bagian_jalur}.{nama}")
        } else {
            format!("{awalan}.{nama}")
        };
        banding_node(a, b, &jalur, bagian, hasil);
    }
}

fn banding_node(kiri: &Json, kanan: &Json, jalur: &str, bagian: &str, hasil: &mut Vec<Perubahan>) {
    if let (Some(a), Some(b)) = (nilai_inti(kiri), nilai_inti(kanan)) {
        banding_inti(&a, &b, jalur, bagian, hasil);
        return;
    }
    if let (Some(a), Some(b)) = (kiri.as_object(), kanan.as_object()) {
        banding_objek(a, b, bagian, jalur, bagian, hasil);
        return;
    }
    if let (Some(a), Some(b)) = (kiri.as_array(), kanan.as_array()) {
        banding_larik(a, b, jalur, bagian, hasil);
        return;
    }
    if kiri != kanan {
        catat(hasil, bagian, jalur, Some(kiri), Some(kanan));
    }
}

fn banding_inti(kiri: &Json, kanan: &Json, jalur: &str, bagian: &str, hasil: &mut Vec<Perubahan>) {
    if kiri.is_null() || kanan.is_null() {
        if kiri != kanan {
            catat(hasil, bagian, jalur, Some(kiri), Some(kanan));
        }
        return;
    }
    if let (Some(a), Some(b)) = (kiri.as_array(), kanan.as_array()) {
        banding_larik(a, b, jalur, bagian, hasil);
        return;
    }
    if let (Some(a), Some(b)) = (kiri.as_object(), kanan.as_object()) {
        banding_objek(a, b, bagian, jalur, bagian, hasil);
        return;
    }
    if kiri != kanan {
        catat(hasil, bagian, jalur, Some(kiri), Some(kanan));
    }
}

fn banding_larik(
    kiri: &[Json],
    kanan: &[Json],
    jalur: &str,
    bagian: &str,
    hasil: &mut Vec<Perubahan>,
) {
    let ada_objek = kiri.iter().chain(kanan.iter()).any(Json::is_object);
    if ada_objek {
        let jumlah = kiri.len().max(kanan.len());
        for indeks in 0..jumlah {
            let anak = format!("{jalur}[{indeks}]");
            match (kiri.get(indeks), kanan.get(indeks)) {
                (Some(a), Some(b)) => banding_node(a, b, &anak, bagian, hasil),
                (Some(a), None) => catat(hasil, bagian, &anak, Some(a), None),
                (None, Some(b)) => catat(hasil, bagian, &anak, None, Some(b)),
                (None, None) => {}
            }
        }
        return;
    }
    if kiri != kanan {
        let a = Json::Array(kiri.to_vec());
        let b = Json::Array(kanan.to_vec());
        catat(hasil, bagian, jalur, Some(&a), Some(&b));
    }
}

/// Bila node adalah `Value<T>` (punya `value`/`reason`), kembalikan isi
/// nilainya; nilai tidak tersedia menjadi `Json::Null`. Mutu, sumber, dan
/// teks alasan tidak ikut dibandingkan.
fn nilai_inti(node: &Json) -> Option<Json> {
    let objek = node.as_object()?;
    let ada_value = objek.contains_key("value");
    let ada_reason = objek.contains_key("reason");
    let bungkus = (ada_value && objek.contains_key("quality") && objek.contains_key("source"))
        || (ada_value && ada_reason)
        || (objek.len() == 1 && ada_reason);
    if !bungkus {
        return None;
    }
    let nilai = objek.get("value").cloned().unwrap_or(Json::Null);
    if nilai.is_null() {
        Some(Json::Null)
    } else {
        Some(nilai)
    }
}

fn catat(
    hasil: &mut Vec<Perubahan>,
    bagian: &str,
    jalur: &str,
    sebelum: Option<&Json>,
    sesudah: Option<&Json>,
) {
    let normal = normalisasi_jalur(jalur);
    if jalur_bergerak(&normal) {
        return;
    }
    let jenis = if jalur_keausan(&normal) {
        JenisPerubahan::Keausan
    } else {
        JenisPerubahan::Komponen
    };
    hasil.push(Perubahan {
        bagian: bagian.to_string(),
        jalur: jalur.to_string(),
        jenis,
        sebelum: teks_nilai(sebelum),
        sesudah: teks_nilai(sesudah),
    });
}

fn teks_nilai(nilai: Option<&Json>) -> Option<String> {
    match nilai {
        None => None,
        Some(v) if v.is_null() => None,
        Some(v) => Some(v.to_string()),
    }
}

/// Mengganti indeks larik (`[0]`) menjadi `[]` agar aturan jalur tetap cocok.
fn normalisasi_jalur(jalur: &str) -> String {
    let mut hasil = String::with_capacity(jalur.len());
    let mut dalam_indeks = false;
    for karakter in jalur.chars() {
        if karakter == '[' {
            dalam_indeks = true;
            hasil.push('[');
        } else if karakter == ']' {
            dalam_indeks = false;
            hasil.push(']');
        } else if !dalam_indeks {
            hasil.push(karakter);
        }
    }
    hasil
}

/// Nilai yang selalu bergerak: tidak dicatat sebagai perubahan (03 bagian 2).
fn jalur_bergerak(jalur_normal: &str) -> bool {
    if jalur_normal == "sensors"
        || jalur_normal.starts_with("sensors.")
        || jalur_normal.starts_with("sensors[")
    {
        return true;
    }
    matches!(
        jalur_normal,
        "battery.power_rate_mw"
            | "storage.disks[].temperature_c"
            | "storage.disks[].power_on_hours"
            | "ports.network_adapters[].link_speed_mbps"
            | "ports.usb_devices[].speed_mbps"
            | "ports.pci_devices[].link_speed"
    )
}

/// Jalur yang termasuk keausan, bukan penggantian komponen.
fn jalur_keausan(jalur_normal: &str) -> bool {
    matches!(
        jalur_normal,
        "battery.wear_percent"
            | "battery.full_mwh"
            | "battery.cycles"
            | "storage.disks[].percentage_used"
            | "storage.disks[].critical_warning"
            | "storage.disks[].media_errors"
            | "storage.disks[].reallocated_sectors"
            | "storage.disks[].pending_sectors"
            | "storage.disks[].uncorrectable_sectors"
    )
}

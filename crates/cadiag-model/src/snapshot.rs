//! Snapshot: sampul data, bagian, dan pengenal mesin.
//!
//! Bentuk JSON mengikuti 03-Data-Protokol-Keamanan bagian 1. Crate ini tidak
//! membaca jam dan tidak menghitung `machine_id`; keduanya diberikan pemanggil.

use std::fmt;

use serde::de::Error as _;
use serde::ser::SerializeStruct;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::error::ModelError;
use crate::sections::*;
use crate::value::Reason;

/// Penanda skema JSON snapshot tahap ini.
pub const SCHEMA: &str = "cadiag.snapshot/1";

/// Nomor versi skema snapshot.
pub const VERSI_SKEMA: u32 = 1;

/// ID mesin: SHA-256 mesin sebagai 64 digit heksadesimal, atau UUID.
///
/// Ini bukan `device_id` lisensi.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-model.ts"))]
pub struct MachineId(String);

impl MachineId {
    /// Membentuk ID mesin; bentuk lain ditolak.
    pub fn new(teks: impl Into<String>) -> Result<Self, ModelError> {
        let teks = teks.into();
        if id_mesin_valid(&teks) {
            Ok(MachineId(teks))
        } else {
            Err(ModelError::MachineIdTidakValid)
        }
    }

    /// Isi ID mesin.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for MachineId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Serialize for MachineId {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for MachineId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let teks = String::deserialize(deserializer)?;
        MachineId::new(teks).map_err(D::Error::custom)
    }
}

/// 64 digit heksadesimal (SHA-256) atau UUID 8-4-4-4-12.
fn id_mesin_valid(teks: &str) -> bool {
    let b = teks.as_bytes();
    if b.len() == 64 {
        return b.iter().all(u8::is_ascii_hexdigit);
    }
    if b.len() == 36 {
        for (posisi, c) in b.iter().enumerate() {
            let tanda = matches!(posisi, 8 | 13 | 18 | 23);
            if tanda {
                if *c != b'-' {
                    return false;
                }
            } else if !c.is_ascii_hexdigit() {
                return false;
            }
        }
        return true;
    }
    false
}

/// Waktu RFC 3339, misalnya `2026-12-30T08:00:00Z`.
///
/// Crate ini tidak membaca jam; waktu yang sah diberikan pemanggil.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-model.ts"))]
pub struct Timestamp(String);

impl Timestamp {
    /// Membentuk waktu; bentuk selain RFC 3339 ditolak.
    pub fn new(teks: impl Into<String>) -> Result<Self, ModelError> {
        let teks = teks.into();
        if rfc3339_valid(&teks) {
            Ok(Timestamp(teks))
        } else {
            Err(ModelError::WaktuTidakValid)
        }
    }

    /// Isi waktu seperti diberikan.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Timestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Serialize for Timestamp {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for Timestamp {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let teks = String::deserialize(deserializer)?;
        Timestamp::new(teks).map_err(D::Error::custom)
    }
}

/// Angka desimal pada potongan byte tertentu.
fn angka(b: &[u8], mulai: usize, panjang: usize) -> Option<u32> {
    let potong = b.get(mulai..mulai + panjang)?;
    let mut nilai = 0_u32;
    for c in potong {
        let digit = u32::from(c.checked_sub(b'0')?);
        if digit > 9 {
            return None;
        }
        nilai = nilai * 10 + digit;
    }
    Some(nilai)
}

fn rfc3339_valid(teks: &str) -> bool {
    let b = teks.as_bytes();
    if b.len() < 20 {
        return false;
    }
    if b.get(4) != Some(&b'-')
        || b.get(7) != Some(&b'-')
        || b.get(10) != Some(&b'T')
        || b.get(13) != Some(&b':')
        || b.get(16) != Some(&b':')
    {
        return false;
    }
    let (Some(tahun), Some(bulan), Some(hari), Some(jam), Some(menit), Some(detik)) = (
        angka(b, 0, 4),
        angka(b, 5, 2),
        angka(b, 8, 2),
        angka(b, 11, 2),
        angka(b, 14, 2),
        angka(b, 17, 2),
    ) else {
        return false;
    };
    if tahun < 1970 || !(1..=12).contains(&bulan) || !(1..=31).contains(&hari) {
        return false;
    }
    if jam > 23 || menit > 59 || detik > 60 {
        return false;
    }
    let mut sisa = b.get(19..).unwrap_or_default();
    if sisa.first() == Some(&b'.') {
        let pecahan = sisa.get(1..).unwrap_or_default();
        let panjang = pecahan.iter().take_while(|c| c.is_ascii_digit()).count();
        if panjang == 0 {
            return false;
        }
        sisa = pecahan.get(panjang..).unwrap_or_default();
    }
    if sisa == b"Z" || sisa == b"z" {
        return true;
    }
    if sisa.len() != 6 {
        return false;
    }
    if !matches!(sisa.first(), Some(b'+') | Some(b'-')) || sisa.get(3) != Some(&b':') {
        return false;
    }
    let (Some(jam_zona), Some(menit_zona)) = (angka(sisa, 1, 2), angka(sisa, 4, 2)) else {
        return false;
    };
    jam_zona <= 23 && menit_zona <= 59
}

/// Satu bagian snapshot: berhasil dengan data, atau gagal dengan alasan.
#[derive(Debug, Clone, PartialEq)]
pub enum Section<T> {
    /// Bagian terbaca; membawa datanya.
    Ready {
        /// Isi bagian.
        data: T,
    },
    /// Bagian tidak terbaca; membawa alasannya.
    Unavailable {
        /// Alasan bagian tidak tersedia.
        reason: Reason,
    },
}

impl<T> Section<T> {
    /// Bagian terbaca dengan data.
    pub fn ready(data: T) -> Self {
        Section::Ready { data }
    }

    /// Bagian gagal terbaca dengan alasan.
    pub fn unavailable(reason: Reason) -> Self {
        Section::Unavailable { reason }
    }

    /// Data bagian, bila terbaca.
    pub fn data(&self) -> Option<&T> {
        match self {
            Section::Ready { data } => Some(data),
            Section::Unavailable { .. } => None,
        }
    }

    /// Alasan bagian tidak tersedia, bila gagal.
    pub fn reason(&self) -> Option<&Reason> {
        match self {
            Section::Ready { .. } => None,
            Section::Unavailable { reason } => Some(reason),
        }
    }

    /// Benar bila bagian terbaca.
    pub fn is_ready(&self) -> bool {
        matches!(self, Section::Ready { .. })
    }
}

impl<T: Serialize> Serialize for Section<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Section::Ready { data } => {
                let mut s = serializer.serialize_struct("Section", 2)?;
                s.serialize_field("status", "ok")?;
                s.serialize_field("data", data)?;
                s.end()
            }
            Section::Unavailable { reason } => {
                let mut s = serializer.serialize_struct("Section", 2)?;
                s.serialize_field("status", "unavailable")?;
                s.serialize_field("reason", reason)?;
                s.end()
            }
        }
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Section<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        struct Mentah<T> {
            status: String,
            data: Option<T>,
            reason: Option<Reason>,
        }

        let mentah = Mentah::<T>::deserialize(deserializer)?;
        match (mentah.status.as_str(), mentah.data, mentah.reason) {
            ("ok", Some(data), None) => Ok(Section::Ready { data }),
            ("unavailable", None, Some(reason)) => Ok(Section::Unavailable { reason }),
            ("ok", _, _) | ("unavailable", _, _) => Err(D::Error::custom(
                "bagian ok harus berisi data tanpa reason; bagian unavailable harus berisi reason tanpa data",
            )),
            _ => Err(D::Error::custom(ModelError::StatusBagianTidakDikenal)),
        }
    }
}

/// Semua bagian snapshot.
///
/// Bagian yang tidak ada pada snapshot bernilai `None`; bagian yang gagal
/// terbaca bernilai `Some(Section::Unavailable { .. })`.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-model.ts"))]
pub struct Sections {
    /// CPU.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cpu: Option<Section<Cpu>>,
    /// RAM.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ram: Option<Section<Ram>>,
    /// Board dan BIOS.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub board: Option<Section<Board>>,
    /// GPU dan monitor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gpu: Option<Section<Gpu>>,
    /// Disk dan SMART.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub storage: Option<Section<Storage>>,
    /// Baterai.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub battery: Option<Section<Battery>>,
    /// Port dan perangkat.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ports: Option<Section<Ports>>,
    /// Sensor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sensors: Option<Section<Sensors>>,
    /// Software, driver, dan update.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub software: Option<Section<Software>>,
    /// Sistem operasi.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub os: Option<Section<Os>>,
    /// Kejadian crash.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crash: Option<Section<Crash>>,
}

/// Satu snapshot mesin: sampul dan semua bagian.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-model.ts"))]
pub struct Snapshot {
    schema: String,
    /// ID mesin; bukan `device_id` lisensi.
    pub machine_id: MachineId,
    /// Waktu snapshot diambil.
    pub taken_at: Timestamp,
    /// Versi alat yang mengambil snapshot.
    pub tool_version: String,
    /// Benar bila alat berjalan dengan hak administrator.
    pub elevated: bool,
    /// Semua bagian snapshot.
    pub sections: Sections,
}

impl Snapshot {
    /// Membentuk snapshot kosong dengan skema tahap ini.
    pub fn new(
        machine_id: MachineId,
        taken_at: Timestamp,
        tool_version: impl Into<String>,
        elevated: bool,
    ) -> Result<Self, ModelError> {
        let tool_version = tool_version.into();
        if tool_version.trim().is_empty() {
            return Err(ModelError::TeksKosong("tool_version"));
        }
        Ok(Snapshot {
            schema: SCHEMA.to_string(),
            machine_id,
            taken_at,
            tool_version,
            elevated,
            sections: Sections::default(),
        })
    }

    /// Penanda skema snapshot.
    pub fn schema(&self) -> &str {
        &self.schema
    }
}

impl<'de> Deserialize<'de> for Snapshot {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        struct Mentah {
            schema: String,
            machine_id: MachineId,
            taken_at: Timestamp,
            tool_version: String,
            elevated: bool,
            sections: Sections,
        }

        let mentah = Mentah::deserialize(deserializer)?;
        if mentah.schema != SCHEMA {
            return Err(D::Error::custom(ModelError::SkemaTidakDikenal));
        }
        if mentah.tool_version.trim().is_empty() {
            return Err(D::Error::custom(ModelError::TeksKosong("tool_version")));
        }
        Ok(Snapshot {
            schema: mentah.schema,
            machine_id: mentah.machine_id,
            taken_at: mentah.taken_at,
            tool_version: mentah.tool_version,
            elevated: mentah.elevated,
            sections: mentah.sections,
        })
    }
}

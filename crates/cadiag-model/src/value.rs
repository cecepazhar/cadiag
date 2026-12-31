//! Nilai beserta mutu, sumber, dan alasan.
//!
//! Bentuk JSON mengikuti 03-Data-Protokol-Keamanan bagian 1:
//!
//! ```json
//! { "value": 50000, "quality": "dilaporkan", "source": "IOCTL_BATTERY_QUERY_INFORMATION" }
//! { "value": null, "reason": "tidak dilaporkan firmware" }
//! ```
//!
//! Nilai kosong tidak bisa dibuat tanpa alasan: [`Value::Absent`] menyimpan
//! [`Reason`], dan [`Reason`] hanya bisa dibentuk dari teks yang tidak kosong.

use std::fmt;
use std::str::FromStr;

use serde::de::Error as _;
use serde::ser::SerializeStruct;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::error::ModelError;

/// Mutu sebuah nilai: bagaimana nilai itu didapat (02 bagian 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-model.ts"))]
pub enum Quality {
    /// Dibaca langsung dari sumbernya, tanpa perkiraan.
    #[serde(rename = "terukur")]
    Measured,
    /// Disampaikan firmware, driver, atau sistem; bisa keliru.
    #[serde(rename = "dilaporkan")]
    Reported,
    /// Diturunkan dari data lain; bukan bacaan langsung.
    #[serde(rename = "perkiraan")]
    Estimated,
}

impl Quality {
    /// Nama mutu seperti tertulis di JSON dan dokumen.
    pub fn as_str(self) -> &'static str {
        match self {
            Quality::Measured => "terukur",
            Quality::Reported => "dilaporkan",
            Quality::Estimated => "perkiraan",
        }
    }
}

impl fmt::Display for Quality {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Quality {
    type Err = ModelError;

    fn from_str(teks: &str) -> Result<Self, Self::Err> {
        match teks {
            "terukur" => Ok(Quality::Measured),
            "dilaporkan" => Ok(Quality::Reported),
            "perkiraan" => Ok(Quality::Estimated),
            _ => Err(ModelError::MutuTidakDikenal),
        }
    }
}

/// Teks wajib: ditolak bila kosong atau hanya spasi.
fn teks_wajib(teks: String, medan: &'static str) -> Result<String, ModelError> {
    if teks.trim().is_empty() {
        return Err(ModelError::TeksKosong(medan));
    }
    Ok(teks)
}

/// Sumber data, misalnya nama API OS atau nama berkas sysfs.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-model.ts"))]
pub struct Source(String);

impl Source {
    /// Membentuk sumber; teks kosong ditolak.
    pub fn new(teks: impl Into<String>) -> Result<Self, ModelError> {
        Ok(Source(teks_wajib(teks.into(), "source")?))
    }

    /// Isi sumber.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Source {
    /// Sumber dari teks apa pun; teks kosong menjadi `tidak diketahui`.
    ///
    /// Dipakai jalur runtime yang menyusun teks sumbernya sendiri dan tidak
    /// perlu menangani [`ModelError`] untuk kasus teks kosong.
    pub fn dari_teks(teks: impl Into<String>) -> Source {
        match Source::new(teks) {
            Ok(sumber) => sumber,
            Err(_) => Source("tidak diketahui".to_string()),
        }
    }
}

impl fmt::Display for Source {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Serialize for Source {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for Source {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let teks = String::deserialize(deserializer)?;
        Source::new(teks).map_err(D::Error::custom)
    }
}

/// Alasan sebuah nilai tidak tersedia.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-model.ts"))]
pub struct Reason(String);

impl Reason {
    /// Membentuk alasan; teks kosong ditolak.
    pub fn new(teks: impl Into<String>) -> Result<Self, ModelError> {
        Ok(Reason(teks_wajib(teks.into(), "reason")?))
    }

    /// Isi alasan.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Reason {
    /// Alasan dari teks apa pun; teks kosong menjadi `tidak tersedia`.
    ///
    /// Dipakai jalur runtime yang menyusun teks alasannya sendiri dan tidak
    /// perlu menangani [`ModelError`] untuk kasus teks kosong.
    pub fn dari_teks(teks: impl Into<String>) -> Reason {
        match Reason::new(teks) {
            Ok(alasan) => alasan,
            Err(_) => Reason("tidak tersedia".to_string()),
        }
    }
}

impl fmt::Display for Reason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Serialize for Reason {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for Reason {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let teks = String::deserialize(deserializer)?;
        Reason::new(teks).map_err(D::Error::custom)
    }
}

/// Satu nilai data: terbaca dengan mutu dan sumber, atau tidak tersedia dengan alasan.
///
/// Tidak ada jalur untuk membuat nilai kosong tanpa [`Reason`].
#[derive(Debug, Clone, PartialEq)]
pub enum Value<T> {
    /// Nilai terbaca; selalu membawa mutu dan sumber.
    Present {
        /// Nilai itu sendiri.
        value: T,
        /// Mutu nilai.
        quality: Quality,
        /// Sumber nilai.
        source: Source,
    },
    /// Nilai tidak tersedia; selalu membawa alasan.
    Absent {
        /// Alasan nilai tidak tersedia.
        reason: Reason,
    },
}

impl<T> Value<T> {
    /// Nilai terukur dari sumber tertentu.
    pub fn measured(value: T, source: Source) -> Self {
        Value::Present {
            value,
            quality: Quality::Measured,
            source,
        }
    }

    /// Nilai yang dilaporkan firmware, driver, atau sistem.
    pub fn reported(value: T, source: Source) -> Self {
        Value::Present {
            value,
            quality: Quality::Reported,
            source,
        }
    }

    /// Nilai perkiraan yang diturunkan dari data lain.
    pub fn estimated(value: T, source: Source) -> Self {
        Value::Present {
            value,
            quality: Quality::Estimated,
            source,
        }
    }

    /// Nilai tidak tersedia, selalu dengan alasan.
    pub fn absent(reason: Reason) -> Self {
        Value::Absent { reason }
    }

    /// Nilai terbaca, bila ada.
    pub fn value(&self) -> Option<&T> {
        match self {
            Value::Present { value, .. } => Some(value),
            Value::Absent { .. } => None,
        }
    }

    /// Mutu nilai, bila ada.
    pub fn quality(&self) -> Option<Quality> {
        match self {
            Value::Present { quality, .. } => Some(*quality),
            Value::Absent { .. } => None,
        }
    }

    /// Sumber nilai, bila ada.
    pub fn source(&self) -> Option<&Source> {
        match self {
            Value::Present { source, .. } => Some(source),
            Value::Absent { .. } => None,
        }
    }

    /// Alasan nilai tidak tersedia, bila tidak ada.
    pub fn reason(&self) -> Option<&Reason> {
        match self {
            Value::Present { .. } => None,
            Value::Absent { reason } => Some(reason),
        }
    }

    /// Benar bila nilai terbaca.
    pub fn is_available(&self) -> bool {
        matches!(self, Value::Present { .. })
    }

    /// Mengubah nilai terbaca tanpa mengubah mutu dan sumbernya.
    pub fn map<U>(self, ubah: impl FnOnce(T) -> U) -> Value<U> {
        match self {
            Value::Present {
                value,
                quality,
                source,
            } => Value::Present {
                value: ubah(value),
                quality,
                source,
            },
            Value::Absent { reason } => Value::Absent { reason },
        }
    }
}

impl<T: Serialize> Serialize for Value<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Value::Present {
                value,
                quality,
                source,
            } => {
                let mut s = serializer.serialize_struct("Value", 3)?;
                s.serialize_field("value", value)?;
                s.serialize_field("quality", quality)?;
                s.serialize_field("source", source)?;
                s.end()
            }
            Value::Absent { reason } => {
                let mut s = serializer.serialize_struct("Value", 2)?;
                s.serialize_field("value", &Option::<T>::None)?;
                s.serialize_field("reason", reason)?;
                s.end()
            }
        }
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Value<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        struct Mentah<T> {
            value: Option<T>,
            quality: Option<Quality>,
            source: Option<Source>,
            reason: Option<Reason>,
        }

        let mentah = Mentah::<T>::deserialize(deserializer)?;
        match (mentah.value, mentah.quality, mentah.source, mentah.reason) {
            (Some(value), Some(quality), Some(source), None) => Ok(Value::Present {
                value,
                quality,
                source,
            }),
            (None, None, None, Some(reason)) => Ok(Value::Absent { reason }),
            (None, None, None, None) => Err(D::Error::custom(
                "nilai kosong tanpa alasan tidak diperbolehkan",
            )),
            _ => Err(D::Error::custom(
                "nilai harus berisi value+quality+source atau value kosong+reason",
            )),
        }
    }
}

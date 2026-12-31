//! Teks dua bahasa untuk judul dan saran aturan kesehatan.

use serde::Serialize;

/// Bahasa teks saran.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-rules.ts"))]
#[serde(rename_all = "lowercase")]
pub enum Bahasa {
    /// Bahasa Indonesia.
    Indonesia,
    /// English.
    Inggris,
}

impl Bahasa {
    /// Kode bahasa: `id` atau `en`.
    pub fn kode(self) -> &'static str {
        match self {
            Bahasa::Indonesia => "id",
            Bahasa::Inggris => "en",
        }
    }
}

/// Teks yang tersedia dalam Bahasa Indonesia dan Inggris.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export_to = "cadiag-rules.ts"))]
pub struct Teks {
    /// Teks Bahasa Indonesia.
    pub id: &'static str,
    /// Teks English.
    pub en: &'static str,
}

impl Teks {
    /// Membentuk teks dua bahasa.
    pub const fn new(id: &'static str, en: &'static str) -> Self {
        Teks { id, en }
    }

    /// Teks dalam bahasa yang dipilih.
    pub fn pilih(self, bahasa: Bahasa) -> &'static str {
        match bahasa {
            Bahasa::Indonesia => self.id,
            Bahasa::Inggris => self.en,
        }
    }
}

//! Teks dua bahasa untuk pesan agen (Indonesia dan Inggris).

/// Sepasang teks yang sama arti dalam Bahasa Indonesia dan Inggris.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeksDua {
    /// Teks Bahasa Indonesia.
    pub id: String,
    /// Teks Bahasa Inggris.
    pub en: String,
}

impl TeksDua {
    /// Menyusun teks dua bahasa.
    pub fn baru(id: impl Into<String>, en: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            en: en.into(),
        }
    }
}

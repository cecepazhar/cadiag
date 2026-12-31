//! Teks dua bahasa untuk pesan uji RAM (Indonesia dan Inggris).

/// Bahasa teks pengguna.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bahasa {
    /// Bahasa Indonesia.
    Indonesia,
    /// Bahasa Inggris.
    Inggris,
}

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

    /// Memilih teks menurut bahasa.
    pub fn pilih(&self, bahasa: Bahasa) -> &str {
        match bahasa {
            Bahasa::Indonesia => &self.id,
            Bahasa::Inggris => &self.en,
        }
    }
}

impl std::fmt::Display for TeksDua {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.id)
    }
}

impl std::error::Error for TeksDua {}

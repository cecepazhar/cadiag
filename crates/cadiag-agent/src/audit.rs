//! Catatan audit lokal agen atas perintah yang diterima atau ditolak (FR-37).
//!
//! Catatan berisi ID pesan, nama perintah tertutup (bila diketahui), hasil,
//! dan rincian dua bahasa. Catatan tidak memuat isi pesan bebas atau path.
//! Server tetap mencatat audit sisi server di tabel `audit`.

use crate::teks::TeksDua;

/// Hasil keputusan agen atas sebuah perintah.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HasilAudit {
    /// Perintah lolos validasi dan batas keselamatan; pemberitahuan sudah tampil.
    Diterima,
    /// Perintah ditolak sebelum dijalankan.
    Ditolak,
}

impl HasilAudit {
    /// Teks hasil yang stabil.
    pub fn as_str(self) -> &'static str {
        match self {
            HasilAudit::Diterima => "diterima",
            HasilAudit::Ditolak => "ditolak",
        }
    }
}

/// Satu baris catatan audit lokal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntriAudit {
    /// ID pesan perintah, bila pesan sempat diurai.
    pub id_perintah: Option<String>,
    /// Nama perintah tertutup, bila diketahui.
    pub perintah: Option<String>,
    /// Hasil keputusan agen.
    pub hasil: HasilAudit,
    /// Rincian dua bahasa.
    pub rincian: TeksDua,
}

/// Penampung catatan audit lokal agen.
#[derive(Debug, Default)]
pub struct AuditAgen {
    entri: Vec<EntriAudit>,
}

impl AuditAgen {
    /// Catatan audit kosong.
    pub fn baru() -> Self {
        Self::default()
    }

    /// Menambah satu baris audit.
    pub fn catat(
        &mut self,
        id_perintah: Option<&str>,
        perintah: Option<&str>,
        hasil: HasilAudit,
        rincian: TeksDua,
    ) {
        self.entri.push(EntriAudit {
            id_perintah: id_perintah.map(str::to_string),
            perintah: perintah.map(str::to_string),
            hasil,
            rincian,
        });
    }

    /// Semua baris audit, urut waktu.
    pub fn entri(&self) -> &[EntriAudit] {
        &self.entri
    }

    /// Jumlah baris audit.
    pub fn jumlah(&self) -> usize {
        self.entri.len()
    }

    /// Jumlah baris audit dengan hasil tertentu.
    pub fn jumlah_hasil(&self, hasil: HasilAudit) -> usize {
        self.entri
            .iter()
            .filter(|entri| entri.hasil == hasil)
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audit_mencatat_hasil_dua_bahasa() {
        let mut audit = AuditAgen::baru();
        audit.catat(
            Some("cmd-1"),
            Some("RescanAll"),
            HasilAudit::Diterima,
            TeksDua::baru("diterima", "accepted"),
        );
        audit.catat(
            None,
            None,
            HasilAudit::Ditolak,
            TeksDua::baru("perintah asing", "foreign command"),
        );
        assert_eq!(audit.jumlah(), 2);
        assert_eq!(audit.jumlah_hasil(HasilAudit::Diterima), 1);
        assert_eq!(audit.jumlah_hasil(HasilAudit::Ditolak), 1);
        let entri = audit.entri();
        assert_eq!(entri.len(), 2);
        if let Some(pertama) = entri.first() {
            assert_eq!(pertama.perintah.as_deref(), Some("RescanAll"));
            assert_eq!(pertama.rincian.en, "accepted");
        }
        assert_eq!(HasilAudit::Diterima.as_str(), "diterima");
        assert_eq!(HasilAudit::Ditolak.as_str(), "ditolak");
    }
}

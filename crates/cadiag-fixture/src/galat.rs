//! Galat alat fixture.

use std::fmt;

/// Semua kegagalan alat fixture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FixtureError {
    /// Tabel SMBIOS terpotong atau tidak diakhiri struktur jenis 127.
    SmbiosTerpotong,
    /// Panjang EDID bukan kelipatan 128 bita.
    EdidPanjang(usize),
    /// Kepala blok EDID bukan tanda EDID.
    EdidRusak,
    /// Checksum blok EDID tidak sah sebelum atau sesudah penyamaran.
    EdidChecksumTidakSah(usize),
    /// Panjang data NVMe tidak sesuai jenisnya.
    NvmePanjang(usize),
    /// Masih ada pengenal asli di berkas yang akan disimpan.
    BelumDisamarkan {
        /// Apa yang masih terlihat asli.
        apa: &'static str,
    },
    /// Masih ada pengenal asli di keluaran penyamaran.
    Residu(usize),
    /// Berkas tidak bisa dibaca atau ditulis.
    Berkas(String),
    /// Argumen baris perintah salah.
    Args(String),
    /// Alat ini tidak bisa berjalan di sistem ini.
    TidakDidukung(String),
    /// Panggilan API sistem gagal dengan kode galat Windows.
    Sistem(u32),
}

impl fmt::Display for FixtureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FixtureError::SmbiosTerpotong => f.write_str("tabel SMBIOS terpotong"),
            FixtureError::EdidPanjang(n) => write!(f, "panjang EDID {n} bukan kelipatan 128"),
            FixtureError::EdidRusak => f.write_str("kepala blok EDID tidak dikenali"),
            FixtureError::EdidChecksumTidakSah(i) => {
                write!(f, "checksum EDID blok {i} tidak sah")
            }
            FixtureError::NvmePanjang(n) => write!(f, "panjang data NVMe {n} tidak sesuai"),
            FixtureError::BelumDisamarkan { apa } => {
                write!(f, "{apa} masih berisi nilai asli")
            }
            FixtureError::Residu(n) => write!(f, "masih ada {n} kejadian pengenal asli"),
            FixtureError::Berkas(pesan) => write!(f, "berkas: {pesan}"),
            FixtureError::Args(pesan) => write!(f, "argumen: {pesan}"),
            FixtureError::TidakDidukung(pesan) => write!(f, "tidak didukung: {pesan}"),
            FixtureError::Sistem(kode) => write!(f, "API sistem gagal, kode {kode}"),
        }
    }
}

impl std::error::Error for FixtureError {}

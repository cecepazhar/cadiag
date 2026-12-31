//! Kesalahan runtime agen dengan teks dua bahasa.

use std::error::Error;
use std::fmt;

use cadiag_proto::Galat as GalatProtokol;

use crate::keamanan::GalatKeamanan;

/// Alasan operasi agen gagal.
#[derive(Debug)]
pub enum GalatAgen {
    /// Sumber acak sistem gagal.
    Acak(String),
    /// Kunci atau tanda tangan Ed25519 gagal dibuat/diverifikasi.
    Kripto(String),
    /// Handshake atau konfigurasi TLS gagal, termasuk pin sidik jari salah.
    Tls(String),
    /// Sambungan jaringan atau baca/tulis gagal.
    Jaringan(String),
    /// Jawaban HTTP server tidak bisa diurai.
    Http(String),
    /// Token pendaftaran tidak bisa diurai atau tidak sah.
    Token(String),
    /// Bingkai atau pesan protokol ditolak.
    Protokol(GalatProtokol),
    /// Perintah ditolak batas keselamatan agen (FR-37).
    Keamanan(GalatKeamanan),
    /// Server menolak permintaan dengan kode HTTP tertentu.
    Ditolak {
        /// Kode status HTTP.
        status: u16,
        /// Pesan Indonesia.
        pesan_id: String,
        /// Pesan Inggris.
        pesan_en: String,
    },
    /// Perintah atau pesan server datang sebelum sesi terautentikasi.
    SesiBelumAda,
    /// Folder data belum berisi konfigurasi dan kunci agen.
    BelumTerdaftar,
    /// Data internal agen tidak sah, misalnya bingkai antrean terlalu besar.
    Data(String),
}

impl GalatAgen {
    /// Pesan penolakan dalam Bahasa Indonesia.
    pub fn pesan_id(&self) -> String {
        match self {
            Self::Acak(e) => format!("sumber acak sistem gagal: {e}"),
            Self::Kripto(e) => format!("operasi kunci atau tanda tangan gagal: {e}"),
            Self::Tls(e) => format!("sambungan TLS ditolak: {e}"),
            Self::Jaringan(e) => format!("sambungan jaringan gagal: {e}"),
            Self::Http(e) => format!("jawaban HTTP server tidak sah: {e}"),
            Self::Token(e) => format!("token pendaftaran tidak sah: {e}"),
            Self::Protokol(g) => g.pesan_id(),
            Self::Keamanan(g) => g.pesan_id(),
            Self::Ditolak {
                status,
                pesan_id,
                pesan_en,
            } => format!("server menolak (HTTP {status}): {pesan_id} / {pesan_en}"),
            Self::SesiBelumAda => {
                "belum ada sesi agen yang terautentikasi; tantangan belum ditandatangani"
                    .to_string()
            }
            Self::BelumTerdaftar => {
                "agen belum terdaftar di folder data; jalankan `cadiag agent enroll <token>` lebih dulu"
                    .to_string()
            }
            Self::Data(e) => format!("data agen tidak sah: {e}"),
        }
    }

    /// Pesan penolakan dalam bahasa Inggris.
    pub fn pesan_en(&self) -> String {
        match self {
            Self::Acak(e) => format!("system random source failed: {e}"),
            Self::Kripto(e) => format!("key or signature operation failed: {e}"),
            Self::Tls(e) => format!("TLS connection rejected: {e}"),
            Self::Jaringan(e) => format!("network connection failed: {e}"),
            Self::Http(e) => format!("invalid server HTTP response: {e}"),
            Self::Token(e) => format!("invalid enrolment token: {e}"),
            Self::Protokol(g) => g.pesan_en(),
            Self::Keamanan(g) => g.pesan_en(),
            Self::Ditolak {
                status,
                pesan_id,
                pesan_en,
            } => format!("server rejected (HTTP {status}): {pesan_en} / {pesan_id}"),
            Self::SesiBelumAda => {
                "no authenticated agent session yet; challenge has not been signed".to_string()
            }
            Self::BelumTerdaftar => {
                "agent is not enrolled in the data folder; run `cadiag agent enroll <token>` first"
                    .to_string()
            }
            Self::Data(e) => format!("invalid agent data: {e}"),
        }
    }
}

impl fmt::Display for GalatAgen {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.pesan_id())
    }
}

impl Error for GalatAgen {}

impl From<GalatProtokol> for GalatAgen {
    fn from(value: GalatProtokol) -> Self {
        Self::Protokol(value)
    }
}

//! Kesalahan protokol agen dan server.
//!
//! Setiap penolakan membawa alasan yang bisa dibaca dalam Bahasa Indonesia
//! ([`Galat::pesan_id`]) dan Inggris ([`Galat::pesan_en`]). `Display` memakai
//! Bahasa Indonesia.

use std::error::Error;
use std::fmt;

use crate::pesan::Arah;

/// Alasan sebuah pesan atau bingkai ditolak.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Galat {
    /// Data lebih pendek dari kepala bingkai.
    BingkaiTerlaluPendek {
        /// Panjang data yang diberikan.
        panjang: usize,
        /// Panjang kepala bingkai yang wajib.
        minimal: usize,
    },
    /// Empat bita pertama bukan `CDGP`.
    SihirSalah,
    /// Versi protokol lebih lama dari versi tertua yang didukung.
    VersiTerlaluLama {
        /// Versi yang diminta pengirim.
        versi: u32,
    },
    /// Versi protokol lebih baru dari yang dikenal.
    VersiTerlaluBaru {
        /// Versi yang diminta pengirim.
        versi: u32,
    },
    /// Versi protokol di dalam rentang tetapi tidak dilayani.
    VersiTidakDidukung {
        /// Versi yang diminta.
        versi: u32,
    },
    /// Metode kompresi bukan zlib (kode 1).
    KompresiTidakDidukung {
        /// Kode metode pada kepala bingkai.
        metode: u8,
    },
    /// Bingkai melebihi batas 5 MiB (kepala ikut dihitung).
    BingkaiTerlaluBesar {
        /// Panjang bingkai yang diterima.
        panjang: usize,
        /// Batas panjang bingkai.
        batas: usize,
    },
    /// Panjang setelah dekompresi yang dinyatakan melebihi batas.
    DeklarasiTerlaluBesar {
        /// Panjang yang dinyatakan di kepala bingkai.
        dinyatakan: u32,
        /// Batas yang diizinkan.
        batas: usize,
    },
    /// Aliran zlib rusak, terpotong, atau checksum-nya salah.
    DekompresiGagal,
    /// Dekompresi menghasilkan lebih banyak bita dari yang dinyatakan.
    DekompresiMelebihiDeklarasi {
        /// Panjang yang dinyatakan di kepala bingkai.
        dinyatakan: u32,
        /// Jumlah bita yang sempat dibaca sebelum berhenti.
        dibaca: usize,
    },
    /// Dekompresi menghasilkan lebih sedikit bita dari yang dinyatakan.
    DekompresiTerpotong {
        /// Panjang yang dinyatakan di kepala bingkai.
        dinyatakan: u32,
        /// Jumlah bita yang benar-benar dihasilkan.
        nyata: usize,
    },
    /// Ada bita setelah aliran zlib berakhir.
    SisaKompresi {
        /// Bita aliran yang terpakai.
        terpakai: usize,
        /// Bita yang tersedia di bingkai.
        tersedia: usize,
    },
    /// Kompresi gagal saat menyusun bingkai.
    KompresiGagal,
    /// Isi setelah dekompresi bukan UTF-8 yang sah.
    Utf8TidakValid,
    /// Isi JSON kosong.
    JsonKosong,
    /// JSON melanggar tata bahasa pada posisi tertentu.
    JsonSintaks {
        /// Posisi bita.
        posisi: usize,
        /// Alasan singkat.
        alasan: &'static str,
    },
    /// Sarang objek atau larik JSON melebihi batas.
    JsonTerlaluDalam {
        /// Batas tingkat sarang.
        batas: usize,
    },
    /// Kunci objek JSON muncul dua kali.
    JsonKunciDuplikat {
        /// Nama kunci yang berulang.
        kunci: String,
    },
    /// Ada data setelah akar JSON.
    JsonSisa {
        /// Posisi bita data sisa.
        posisi: usize,
    },
    /// Teks JSON melebihi batas.
    JsonTerlaluBesar {
        /// Panjang teks.
        panjang: usize,
        /// Batas yang diizinkan.
        batas: usize,
    },
    /// Nilai JSON bertipe lain dari yang diwajibkan skema.
    TipeSalah {
        /// Nama medan.
        medan: String,
        /// Tipe yang diharapkan.
        diharapkan: &'static str,
    },
    /// Medan wajib tidak ada.
    MedanHilang {
        /// Nama medan.
        medan: String,
    },
    /// Medan tidak dikenal (skema tertutup).
    MedanTidakDikenal {
        /// Nama medan.
        medan: String,
    },
    /// Nilai medan di luar bentuk yang diizinkan.
    NilaiTidakValid {
        /// Nama medan.
        medan: String,
        /// Alasan penolakan.
        alasan: String,
    },
    /// Versi di kepala bingkai berbeda dengan versi di JSON.
    VersiTidakCocok {
        /// Versi kepala bingkai.
        bingkai: u32,
        /// Versi di dalam JSON.
        json: u32,
    },
    /// `type` pesan bukan salah satu tipe tertutup.
    TipePesanTidakDikenal {
        /// Nilai `type` yang diterima.
        tipe: String,
    },
    /// Nama perintah bukan salah satu perintah tertutup.
    PerintahTidakDikenal {
        /// Nilai `command` yang diterima.
        perintah: String,
    },
    /// Pesan dikirim ke arah yang salah (server ke agen atau sebaliknya).
    ArahSalah {
        /// Jenis pesan.
        pesan: &'static str,
        /// Arah yang diminta pembaca.
        arah: Arah,
    },
    /// Badan `snapshot` ditolak oleh skema cadiag-model.
    SnapshotTidakValid {
        /// Alasan dari pembaca snapshot.
        alasan: String,
    },
    /// Pesan atau JSON melebihi 5 MiB.
    PesanTerlaluBesar {
        /// Panjang yang dicoba.
        panjang: usize,
        /// Batas yang diizinkan.
        batas: usize,
    },
}

impl Galat {
    /// Pesan penolakan dalam Bahasa Indonesia.
    pub fn pesan_id(&self) -> String {
        match self {
            Galat::BingkaiTerlaluPendek { panjang, minimal } => {
                format!("bingkai terlalu pendek: {panjang} bita, minimal {minimal}")
            }
            Galat::SihirSalah => "penanda bingkai bukan CDGP".to_string(),
            Galat::VersiTerlaluLama { versi } => {
                format!("versi protokol {versi} terlalu lama")
            }
            Galat::VersiTerlaluBaru { versi } => {
                format!("versi protokol {versi} belum didukung")
            }
            Galat::VersiTidakDidukung { versi } => {
                format!("versi protokol {versi} tidak didukung")
            }
            Galat::KompresiTidakDidukung { metode } => {
                format!("metode kompresi {metode} tidak didukung")
            }
            Galat::BingkaiTerlaluBesar { panjang, batas } => {
                format!("bingkai {panjang} bita melebihi batas {batas} bita")
            }
            Galat::DeklarasiTerlaluBesar { dinyatakan, batas } => {
                format!("panjang deklarasi {dinyatakan} bita melebihi batas {batas} bita")
            }
            Galat::DekompresiGagal => "dekompresi gagal".to_string(),
            Galat::DekompresiMelebihiDeklarasi { dinyatakan, dibaca } => {
                format!(
                    "dekompresi melebihi panjang yang dinyatakan ({dinyatakan} bita); berhenti di {dibaca} bita"
                )
            }
            Galat::DekompresiTerpotong { dinyatakan, nyata } => {
                format!("dekompresi terpotong: {nyata} bita dari {dinyatakan} bita")
            }
            Galat::SisaKompresi { terpakai, tersedia } => {
                format!("ada data sisa setelah aliran terkompresi: {terpakai} dari {tersedia} bita")
            }
            Galat::KompresiGagal => "kompresi gagal".to_string(),
            Galat::Utf8TidakValid => "isi pesan bukan UTF-8 yang sah".to_string(),
            Galat::JsonKosong => "pesan JSON kosong".to_string(),
            Galat::JsonSintaks { posisi, alasan } => {
                format!("JSON tidak sah pada posisi {posisi}: {alasan}")
            }
            Galat::JsonTerlaluDalam { batas } => {
                format!("JSON terlalu dalam; batas {batas} tingkat")
            }
            Galat::JsonKunciDuplikat { kunci } => {
                format!("kunci JSON ganda: {kunci}")
            }
            Galat::JsonSisa { posisi } => {
                format!("ada data setelah JSON berakhir pada posisi {posisi}")
            }
            Galat::JsonTerlaluBesar { panjang, batas } => {
                format!("JSON {panjang} bita melebihi batas {batas} bita")
            }
            Galat::TipeSalah { medan, diharapkan } => {
                format!("{medan} harus bertipe {diharapkan}")
            }
            Galat::MedanHilang { medan } => format!("medan {medan} wajib ada"),
            Galat::MedanTidakDikenal { medan } => format!("medan {medan} tidak dikenal"),
            Galat::NilaiTidakValid { medan, alasan } => {
                format!("{medan} tidak valid: {alasan}")
            }
            Galat::VersiTidakCocok { bingkai, json } => {
                format!("versi bingkai {bingkai} berbeda dari versi JSON {json}")
            }
            Galat::TipePesanTidakDikenal { tipe } => {
                format!("tipe pesan {tipe} tidak dikenal")
            }
            Galat::PerintahTidakDikenal { perintah } => {
                format!("perintah {perintah} tidak dikenal")
            }
            Galat::ArahSalah { pesan, arah } => {
                format!("pesan {pesan} tidak boleh dikirim ke arah {arah}")
            }
            Galat::SnapshotTidakValid { alasan } => {
                format!("snapshot tidak valid: {alasan}")
            }
            Galat::PesanTerlaluBesar { panjang, batas } => {
                format!("pesan {panjang} bita melebihi batas {batas} bita")
            }
        }
    }

    /// Pesan penolakan dalam bahasa Inggris.
    pub fn pesan_en(&self) -> String {
        match self {
            Galat::BingkaiTerlaluPendek { panjang, minimal } => {
                format!("frame too short: {panjang} bytes, need at least {minimal}")
            }
            Galat::SihirSalah => "frame marker is not CDGP".to_string(),
            Galat::VersiTerlaluLama { versi } => {
                format!("protocol version {versi} is too old")
            }
            Galat::VersiTerlaluBaru { versi } => {
                format!("protocol version {versi} is not supported yet")
            }
            Galat::VersiTidakDidukung { versi } => {
                format!("protocol version {versi} is not supported")
            }
            Galat::KompresiTidakDidukung { metode } => {
                format!("compression method {metode} is not supported")
            }
            Galat::BingkaiTerlaluBesar { panjang, batas } => {
                format!("frame of {panjang} bytes exceeds limit of {batas} bytes")
            }
            Galat::DeklarasiTerlaluBesar { dinyatakan, batas } => {
                format!("declared length {dinyatakan} bytes exceeds limit of {batas} bytes")
            }
            Galat::DekompresiGagal => "decompression failed".to_string(),
            Galat::DekompresiMelebihiDeklarasi { dinyatakan, dibaca } => {
                format!(
                    "decompression exceeds declared length ({dinyatakan} bytes); stopped at {dibaca} bytes"
                )
            }
            Galat::DekompresiTerpotong { dinyatakan, nyata } => {
                format!("decompression is truncated: {nyata} of {dinyatakan} bytes")
            }
            Galat::SisaKompresi { terpakai, tersedia } => {
                format!(
                    "trailing data after compressed stream: {terpakai} of {tersedia} bytes used"
                )
            }
            Galat::KompresiGagal => "compression failed".to_string(),
            Galat::Utf8TidakValid => "message content is not valid UTF-8".to_string(),
            Galat::JsonKosong => "message JSON is empty".to_string(),
            Galat::JsonSintaks { posisi, alasan } => {
                format!("invalid JSON at position {posisi}: {alasan}")
            }
            Galat::JsonTerlaluDalam { batas } => {
                format!("JSON nesting is too deep; limit is {batas} levels")
            }
            Galat::JsonKunciDuplikat { kunci } => {
                format!("duplicate JSON key: {kunci}")
            }
            Galat::JsonSisa { posisi } => {
                format!("data after JSON value at position {posisi}")
            }
            Galat::JsonTerlaluBesar { panjang, batas } => {
                format!("JSON of {panjang} bytes exceeds limit of {batas} bytes")
            }
            Galat::TipeSalah { medan, diharapkan } => {
                format!("{medan} must be of type {diharapkan}")
            }
            Galat::MedanHilang { medan } => format!("required field {medan} is missing"),
            Galat::MedanTidakDikenal { medan } => format!("unknown field {medan}"),
            Galat::NilaiTidakValid { medan, alasan } => {
                format!("{medan} is invalid: {alasan}")
            }
            Galat::VersiTidakCocok { bingkai, json } => {
                format!("frame version {bingkai} differs from JSON version {json}")
            }
            Galat::TipePesanTidakDikenal { tipe } => {
                format!("unknown message type {tipe}")
            }
            Galat::PerintahTidakDikenal { perintah } => {
                format!("unknown command {perintah}")
            }
            Galat::ArahSalah { pesan, arah } => {
                format!("message {pesan} is not allowed in direction {arah}")
            }
            Galat::SnapshotTidakValid { alasan } => {
                format!("invalid snapshot: {alasan}")
            }
            Galat::PesanTerlaluBesar { panjang, batas } => {
                format!("message of {panjang} bytes exceeds limit of {batas} bytes")
            }
        }
    }
}

impl fmt::Display for Galat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.pesan_id())
    }
}

impl Error for Galat {}

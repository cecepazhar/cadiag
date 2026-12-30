//! Database atribut SMART ATA milik CADiag.
//!
//! Tabel ini disusun sendiri dari konvensi nomor atribut ATA8-ACS dan
//! dokumentasi publik pabrikan; tidak disalin dari basis data berlisensi GPL
//! seperti `drivedb.h` smartmontools. Hanya atribut yang artinya umum dipakai
//! banyak pabrikan yang dimasukkan.
//!
//! Atribut khusus pabrikan (misalnya `0xE7`, `0xE9`, `0xF1`, `0xF2`) sengaja
//! tidak ada di sini karena artinya berbeda per pabrikan. Sampai basis data
//! pabrikan tersedia, atribut seperti itu ditampilkan mentah lewat [`baris`].

use crate::ata;

/// Bahasa teks tampilan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

/// Satu atribut SMART yang dikenal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Definisi {
    /// Nomor atribut (bita 0 entri SMART).
    pub id: u8,
    /// Kode pendek yang stabil untuk aturan dan UI.
    pub kode: &'static str,
    /// Nama Inggris.
    pub nama: &'static str,
    /// Nama Indonesia.
    pub nama_id: &'static str,
}

/// Seluruh atribut yang dikenal, terurut menurut `id`.
pub const SEMUA: &[Definisi] = &[
    Definisi {
        id: 0x01,
        kode: "raw_read_error_rate",
        nama: "Raw Read Error Rate",
        nama_id: "Laju Galat Baca Mentah",
    },
    Definisi {
        id: 0x02,
        kode: "throughput_performance",
        nama: "Throughput Performance",
        nama_id: "Performa Throughput",
    },
    Definisi {
        id: 0x03,
        kode: "spin_up_time",
        nama: "Spin-Up Time",
        nama_id: "Waktu Putar Naik",
    },
    Definisi {
        id: 0x04,
        kode: "start_stop_count",
        nama: "Start/Stop Count",
        nama_id: "Jumlah Mulai dan Berhenti",
    },
    Definisi {
        id: 0x05,
        kode: "reallocated_sectors",
        nama: "Reallocated Sectors Count",
        nama_id: "Jumlah Sektor Dialokasikan Ulang",
    },
    Definisi {
        id: 0x07,
        kode: "seek_error_rate",
        nama: "Seek Error Rate",
        nama_id: "Laju Galat Pencarian",
    },
    Definisi {
        id: 0x08,
        kode: "seek_time_performance",
        nama: "Seek Time Performance",
        nama_id: "Performa Waktu Pencarian",
    },
    Definisi {
        id: 0x09,
        kode: "power_on_hours",
        nama: "Power-On Hours",
        nama_id: "Jam Menyala",
    },
    Definisi {
        id: 0x0A,
        kode: "spin_retry_count",
        nama: "Spin Retry Count",
        nama_id: "Jumlah Percobaan Putar Ulang",
    },
    Definisi {
        id: 0x0B,
        kode: "recalibration_retries",
        nama: "Recalibration Retries",
        nama_id: "Percobaan Kalibrasi Ulang",
    },
    Definisi {
        id: 0x0C,
        kode: "power_cycle_count",
        nama: "Power Cycle Count",
        nama_id: "Jumlah Siklus Daya",
    },
    Definisi {
        id: 0x0D,
        kode: "soft_read_error_rate",
        nama: "Soft Read Error Rate",
        nama_id: "Laju Galat Baca Lunak",
    },
    Definisi {
        id: 0xB8,
        kode: "end_to_end_error",
        nama: "End-to-End Data Error",
        nama_id: "Galat Data Ujung ke Ujung",
    },
    Definisi {
        id: 0xBB,
        kode: "reported_uncorrectable_errors",
        nama: "Reported Uncorrectable Errors",
        nama_id: "Galat Tak Terkoreksi yang Dilaporkan",
    },
    Definisi {
        id: 0xBC,
        kode: "command_timeout",
        nama: "Command Timeout",
        nama_id: "Batas Waktu Perintah",
    },
    Definisi {
        id: 0xBD,
        kode: "high_fly_writes",
        nama: "High Fly Writes",
        nama_id: "Penulisan Kepala Terangkat",
    },
    Definisi {
        id: 0xBE,
        kode: "airflow_temperature",
        nama: "Airflow Temperature",
        nama_id: "Suhu Aliran Udara",
    },
    Definisi {
        id: 0xBF,
        kode: "g_sense_error_rate",
        nama: "G-Sense Error Rate",
        nama_id: "Laju Galat G-Sense",
    },
    Definisi {
        id: 0xC0,
        kode: "power_off_retract_count",
        nama: "Power-off Retract Count",
        nama_id: "Jumlah Parkir Saat Daya Mati",
    },
    Definisi {
        id: 0xC1,
        kode: "load_unload_cycle_count",
        nama: "Load/Unload Cycle Count",
        nama_id: "Jumlah Siklus Muat dan Bongkar Kepala",
    },
    Definisi {
        id: 0xC2,
        kode: "temperature",
        nama: "Temperature",
        nama_id: "Suhu",
    },
    Definisi {
        id: 0xC3,
        kode: "hardware_ecc_recovered",
        nama: "Hardware ECC Recovered",
        nama_id: "ECC Perangkat Keras yang Dipulihkan",
    },
    Definisi {
        id: 0xC4,
        kode: "reallocation_event_count",
        nama: "Reallocation Event Count",
        nama_id: "Jumlah Peristiwa Alokasi Ulang",
    },
    Definisi {
        id: 0xC5,
        kode: "current_pending_sector_count",
        nama: "Current Pending Sector Count",
        nama_id: "Jumlah Sektor Menunggu Pemeriksaan",
    },
    Definisi {
        id: 0xC6,
        kode: "offline_uncorrectable_count",
        nama: "Offline Uncorrectable Sector Count",
        nama_id: "Jumlah Sektor Tak Terkoreksi Offline",
    },
    Definisi {
        id: 0xC7,
        kode: "udma_crc_error_count",
        nama: "UltraDMA CRC Error Count",
        nama_id: "Jumlah Galat CRC UltraDMA",
    },
    Definisi {
        id: 0xC8,
        kode: "multi_zone_error_rate",
        nama: "Multi-Zone Error Rate",
        nama_id: "Laju Galat Multi-Zona",
    },
    Definisi {
        id: 0xCA,
        kode: "data_address_mark_errors",
        nama: "Data Address Mark Errors",
        nama_id: "Galat Tanda Alamat Data",
    },
];

/// Definisi atribut `id`, atau `None` bila atribut tidak dikenal.
///
/// `SEMUA` terurut menurut `id` (dijaga uji), jadi pencarian memakai bisect.
pub fn cari(id: u8) -> Option<&'static Definisi> {
    SEMUA
        .binary_search_by_key(&id, |d| d.id)
        .ok()
        .and_then(|i| SEMUA.get(i))
}

/// Nama atribut dalam bahasa yang dipilih.
pub fn nama(d: &Definisi, bahasa: Bahasa) -> &'static str {
    match bahasa {
        Bahasa::Indonesia => d.nama_id,
        Bahasa::Inggris => d.nama,
    }
}

/// Satu baris atribut siap tampil.
///
/// Atribut yang dikenal memakai namanya dari database. Atribut yang tidak
/// dikenal ditampilkan **mentah**: nomor atributnya dalam heksadesimal, nilai
/// normalisasi, terburuk, ambang (bila ada), dan nilai mentahnya, tanpa nama
/// yang dikarang.
pub fn baris(a: &ata::Atribut, ambang: Option<u8>, bahasa: Bahasa) -> String {
    let id = format!("{:02X}", a.id);
    let ambang_teks = match ambang {
        Some(v) => v.to_string(),
        None => "-".to_string(),
    };
    let (label, nilai, terburuk, ambang_kata, mentah, pra_gagal, ya, tidak) = match bahasa {
        Bahasa::Indonesia => (
            cari(a.id)
                .map(|d| d.nama_id.to_string())
                .unwrap_or_else(|| "tidak dikenal".to_string()),
            "nilai",
            "terburuk",
            "ambang",
            "mentah",
            "pra-gagal",
            "ya",
            "tidak",
        ),
        Bahasa::Inggris => (
            cari(a.id)
                .map(|d| d.nama.to_string())
                .unwrap_or_else(|| "unknown".to_string()),
            "value",
            "worst",
            "threshold",
            "raw",
            "prefail",
            "yes",
            "no",
        ),
    };
    let pra = if a.pra_gagal() { ya } else { tidak };
    let label = match cari(a.id) {
        Some(_) => label,
        None => format!("({label})"),
    };
    format!(
        "{id} {label}: {nilai} {}, {terburuk} {}, {ambang_kata} {ambang_teks}, {mentah} {}, {pra_gagal} {pra}",
        a.nilai, a.terburuk, a.mentah
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tabel_terurut_tanpa_duplikat_dan_kode_unik() {
        let mut sebelumnya: Option<u8> = None;
        for d in SEMUA {
            assert_ne!(d.id, 0, "atribut 0 berarti slot kosong");
            if let Some(s) = sebelumnya {
                assert!(
                    d.id > s,
                    "tabel harus terurut naik: {:02X} setelah {s:02X}",
                    d.id
                );
            }
            sebelumnya = Some(d.id);
            assert!(!d.kode.is_empty());
            assert!(
                d.kode
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c == '_' || c.is_ascii_digit()),
                "kode harus huruf kecil dan garis bawah: {}",
                d.kode
            );
            assert!(!d.nama.is_empty() && !d.nama_id.is_empty());
        }
        let mut kode: Vec<&str> = SEMUA.iter().map(|d| d.kode).collect();
        kode.sort_unstable();
        let jumlah = kode.len();
        kode.dedup();
        assert_eq!(kode.len(), jumlah, "kode atribut harus unik");
    }

    #[test]
    fn atribut_standar_prd_ada_di_database() {
        // PRD CADisk v0.3 bagian 9.2.6.
        for id in [0x05u8, 0x0A, 0xB8, 0xBB, 0xBC, 0xC2, 0xC5, 0xC6, 0xC7] {
            let d = cari(id).unwrap_or_else(|| panic!("atribut {id:02X} harus dikenal"));
            assert_eq!(d.id, id);
            assert!(!d.nama.is_empty() && !d.nama_id.is_empty());
        }
    }

    #[test]
    fn atribut_khusus_pabrikan_tidak_dikarang_namanya() {
        // Artinya berbeda per pabrikan; tanpa basis data pabrikan, tetap mentah.
        for id in [0xE7u8, 0xE9, 0xF1, 0xF2, 0xAB, 0xFE] {
            assert!(cari(id).is_none(), "atribut {id:02X} belum boleh dikenali");
        }
    }

    #[test]
    fn pencarian_semua_id_0_sampai_255_konsisten() {
        let dikenal: Vec<u8> = SEMUA.iter().map(|d| d.id).collect();
        for id in 0..=255u8 {
            assert_eq!(cari(id).is_some(), dikenal.contains(&id), "id {id:02X}");
        }
        assert!(cari(0).is_none());
    }

    #[test]
    fn label_dan_kode_bahasa() {
        assert_eq!(Bahasa::Indonesia.kode(), "id");
        assert_eq!(Bahasa::Inggris.kode(), "en");
        let d = cari(0xC5).unwrap_or_else(|| panic!("0xC5 harus dikenal"));
        assert_eq!(
            nama(d, Bahasa::Indonesia),
            "Jumlah Sektor Menunggu Pemeriksaan"
        );
        assert_eq!(nama(d, Bahasa::Inggris), "Current Pending Sector Count");
    }

    fn atribut(id: u8, nilai: u8, terburuk: u8, mentah: u64) -> ata::Atribut {
        ata::Atribut {
            id,
            bendera: 0x0033,
            nilai,
            terburuk,
            mentah,
        }
    }

    #[test]
    fn baris_atribut_dikenal_memakai_nama_database() {
        let a = atribut(0x05, 100, 100, 8);
        assert_eq!(
            baris(&a, Some(36), Bahasa::Indonesia),
            "05 Jumlah Sektor Dialokasikan Ulang: nilai 100, terburuk 100, ambang 36, mentah 8, pra-gagal ya"
        );
        assert_eq!(
            baris(&a, Some(36), Bahasa::Inggris),
            "05 Reallocated Sectors Count: value 100, worst 100, threshold 36, raw 8, prefail yes"
        );
        // Tanpa ambang diketahui: ditulis tanda hubung, bukan 0.
        let tanpa = atribut(0x09, 88, 88, 12345);
        let teks = baris(&tanpa, None, Bahasa::Indonesia);
        assert!(teks.starts_with("09 Jam Menyala: "), "dapat: {teks}");
        assert!(teks.contains("ambang -"), "dapat: {teks}");
    }

    #[test]
    fn baris_atribut_tak_dikenal_tampil_mentah_tanpa_nama_karangan() {
        let mentah = 0x00AB_CDEF_1234u64;
        let a = atribut(0xE9, 200, 180, mentah);
        let id = baris(&a, Some(10), Bahasa::Indonesia);
        assert!(id.contains("E9"), "{id}");
        assert!(id.contains("(tidak dikenal)"), "{id}");
        assert!(id.contains("nilai 200"), "{id}");
        assert!(id.contains("terburuk 180"), "{id}");
        assert!(id.contains("ambang 10"), "{id}");
        assert!(id.contains(&format!("mentah {mentah}")), "{id}");
        let en = baris(&a, None, Bahasa::Inggris);
        assert!(en.contains("(unknown)"), "{en}");
        assert!(en.contains(&format!("raw {mentah}")), "{en}");
        // Tidak ada nama pabrikan yang dikarang untuk atribut ini.
        for larangan in ["Media", "Wear", "Endurance", "Life"] {
            assert!(!id.contains(larangan) && !en.contains(larangan));
        }
    }
}

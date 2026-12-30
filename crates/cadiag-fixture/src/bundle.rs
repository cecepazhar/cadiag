//! Kumpulan berkas tangkapan: baca, samarkan, periksa, dan tulis.
//!
//! Nama berkas menentukan cara penyamaran struktural:
//! `smbios.bin`, `edid-NN.bin`, `nvmeN-identify.bin`, `nvmeN-health.bin`.
//! Berkas lain hanya dilewati penyamaran berbasis nilai.

use std::fs;
use std::path::Path;

use crate::anon::{self, PengenalSet};
use crate::edid;
use crate::galat::FixtureError;
use crate::nvme;
use crate::smbios;

/// Satu berkas tangkapan: nama dan isinya.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Berkas {
    /// Nama berkas tanpa folder.
    pub nama: String,
    /// Isi bita.
    pub isi: Vec<u8>,
}

/// Jenis isi berkas menurut namanya.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JenisBerkas {
    /// Tabel SMBIOS mentah.
    Smbios,
    /// Satu blok EDID.
    Edid,
    /// Identify Controller NVMe.
    NvmeIdentify,
    /// SMART/Health log NVMe.
    NvmeHealth,
    /// Berkas lain.
    Lain,
}

/// Menentukan jenis berkas dari namanya.
pub fn jenis_berkas(nama: &str) -> JenisBerkas {
    if nama == "smbios.bin" {
        JenisBerkas::Smbios
    } else if nama.starts_with("edid-") && nama.ends_with(".bin") {
        JenisBerkas::Edid
    } else if nama.ends_with("-identify.bin") {
        JenisBerkas::NvmeIdentify
    } else if nama.ends_with("-health.bin") {
        JenisBerkas::NvmeHealth
    } else {
        JenisBerkas::Lain
    }
}

/// Laporan satu berkas setelah penyamaran.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaporanBerkas {
    /// Nama berkas.
    pub nama: String,
    /// Panjang sebelum penyamaran.
    pub sebelum: usize,
    /// Panjang sesudah penyamaran.
    pub sesudah: usize,
    /// Ringkasan apa yang diganti.
    pub ket: String,
}

/// Laporan seluruh kumpulan setelah penyamaran.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HasilSamar {
    /// Laporan per berkas.
    pub berkas: Vec<LaporanBerkas>,
    /// Jumlah pengenal yang terkumpul.
    pub pengenal: usize,
    /// Jumlah kejadian penggantian berbasis nilai.
    pub kejadian: usize,
    /// Jumlah kejadian pengenal asli yang masih tersisa.
    pub residu: usize,
}

fn galat_io(e: std::io::Error) -> FixtureError {
    FixtureError::Berkas(e.to_string())
}

/// Membaca semua berkas `.bin` di sebuah folder, terurut nama.
pub fn baca_kumpulan(dir: &Path) -> Result<Vec<Berkas>, FixtureError> {
    let mut nama: Vec<String> = Vec::new();
    let isi_dir = fs::read_dir(dir).map_err(galat_io)?;
    for entri in isi_dir {
        let entri = entri.map_err(galat_io)?;
        let nama_berkas = entri.file_name().to_string_lossy().to_string();
        if !nama_berkas.ends_with(".bin") {
            continue;
        }
        if entri.file_type().map_err(galat_io)?.is_file() {
            nama.push(nama_berkas);
        }
    }
    nama.sort();
    let mut hasil: Vec<Berkas> = Vec::new();
    for n in nama {
        let isi = fs::read(dir.join(&n)).map_err(galat_io)?;
        hasil.push(Berkas { nama: n, isi });
    }
    Ok(hasil)
}

/// Menulis semua berkas ke sebuah folder, terurut nama.
pub fn tulis_kumpulan(dir: &Path, berkas: &[Berkas]) -> Result<(), FixtureError> {
    fs::create_dir_all(dir).map_err(galat_io)?;
    for b in berkas {
        fs::write(dir.join(&b.nama), &b.isi).map_err(galat_io)?;
    }
    Ok(())
}

/// Menyamarkan seluruh kumpulan: penyamaran struktural per jenis berkas, lalu
/// penggantian berbasis nilai, lalu pemeriksaan residu.
///
/// Gagal bila masih ada pengenal asli di hasil; tidak ada yang ditulis bila
/// gagal.
pub fn samarkan_kumpulan(
    berkas: &mut [Berkas],
    ids: &mut PengenalSet,
) -> Result<HasilSamar, FixtureError> {
    let mut laporan: Vec<LaporanBerkas> = Vec::new();
    for b in berkas.iter_mut() {
        let sebelum = b.isi.len();
        let ket = match jenis_berkas(&b.nama) {
            JenisBerkas::Smbios => {
                let l = smbios::samarkan(&mut b.isi, ids)?;
                format!(
                    "{} struktur, {} serial, {} uuid",
                    l.struktur, l.serial, l.uuid
                )
            }
            JenisBerkas::Edid => {
                let l = edid::samarkan(&mut b.isi, ids)?;
                format!(
                    "{} blok, {} serial, checksum dihitung ulang",
                    l.blok, l.serial
                )
            }
            JenisBerkas::NvmeIdentify => {
                let l = nvme::samarkan_identify(&mut b.isi, ids)?;
                format!("{} serial", l.serial)
            }
            JenisBerkas::NvmeHealth => format!("{} bita, tanpa pengenal", b.isi.len()),
            JenisBerkas::Lain => "tanpa penyamaran struktural".to_string(),
        };
        laporan.push(LaporanBerkas {
            nama: b.nama.clone(),
            sebelum,
            sesudah: b.isi.len(),
            ket,
        });
    }

    let pola = ids.pola();
    let mut kejadian = 0usize;
    for b in berkas.iter_mut() {
        kejadian += anon::ganti_semua(&mut b.isi, &pola);
    }

    let residu = {
        let potongan: Vec<&[u8]> = berkas.iter().map(|b| b.isi.as_slice()).collect();
        ids.residu(&potongan)
    };
    let laporan = laporan
        .into_iter()
        .zip(berkas.iter())
        .map(|(mut l, b)| {
            l.sesudah = b.isi.len();
            l
        })
        .collect::<Vec<_>>();
    let hasil = HasilSamar {
        berkas: laporan,
        pengenal: ids.jumlah(),
        kejadian,
        residu,
    };
    if residu > 0 {
        return Err(FixtureError::Residu(residu));
    }
    Ok(hasil)
}

/// Rangkuman pemeriksaan satu kumpulan yang sudah disamarkan.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HasilPeriksa {
    /// Jumlah berkas diperiksa.
    pub berkas: usize,
    /// Jumlah serial bertanda sintetis.
    pub serial: usize,
    /// Jumlah blok EDID dengan checksum sah.
    pub blok_edid: usize,
}

/// Memeriksa kumpulan yang sudah disamarkan: struktur utuh, checksum sah, dan
/// pengenal bertanda sintetis.
pub fn periksa_kumpulan(berkas: &[Berkas]) -> Result<HasilPeriksa, FixtureError> {
    let mut hasil = HasilPeriksa::default();
    for b in berkas {
        hasil.berkas += 1;
        match jenis_berkas(&b.nama) {
            JenisBerkas::Smbios => {
                let l = smbios::periksa(&b.isi)?;
                hasil.serial += l.serial;
            }
            JenisBerkas::Edid => {
                let l = edid::periksa(&b.isi)?;
                hasil.serial += l.serial;
                hasil.blok_edid += l.blok;
            }
            JenisBerkas::NvmeIdentify => {
                let l = nvme::periksa_identify(&b.isi)?;
                hasil.serial += l.serial;
            }
            JenisBerkas::NvmeHealth => {
                nvme::periksa_health(&b.isi)?;
            }
            JenisBerkas::Lain => {}
        }
    }
    Ok(hasil)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Kumpulan uji: SMBIOS, satu EDID, satu Identify, satu Health.
    pub fn kumpulan_uji() -> Vec<Berkas> {
        vec![
            Berkas {
                nama: "smbios.bin".to_string(),
                isi: smbios::uji::tabel_uji(),
            },
            Berkas {
                nama: "edid-00.bin".to_string(),
                isi: edid::uji::blok_uji(),
            },
            Berkas {
                nama: "nvme0-identify.bin".to_string(),
                isi: {
                    let mut d = vec![0u8; nvme::PANJANG_IDENTIFY];
                    if let Some(s) = d.get_mut(4..24) {
                        s.copy_from_slice(b"NVME01234567        ");
                    }
                    d
                },
            },
            Berkas {
                nama: "nvme0-health.bin".to_string(),
                isi: vec![0u8; nvme::PANJANG_HEALTH],
            },
        ]
    }

    #[test]
    fn kumpulan_uji_bersih_dari_pengenal_dan_panjang_tetap() {
        let asli = kumpulan_uji();
        let mut berkas = kumpulan_uji();
        // Berkas tambahan yang memuat pengenal dalam bentuk teks biasa:
        // penggantian berbasis nilai harus menangkapnya.
        berkas.push(Berkas {
            nama: "catatan-uji.bin".to_string(),
            isi: b"salinan 1S20FAKE0000R90VR9FQ dan 54:E1:AD:39:10:7B".to_vec(),
        });
        let mut ids = PengenalSet::new();
        ids.tambah(anon::Jenis::NamaPc, "LAPTOP-CEEPAZ");
        ids.tambah(anon::Jenis::Mac, "54:E1:AD:39:10:7B");
        ids.tambah(anon::Jenis::Ip, "192.168.100.24");
        // Nama PC dan IP tidak ada di berkas ini, tetapi tetap dicari.
        let Ok(hasil) = samarkan_kumpulan(&mut berkas, &mut ids) else {
            panic!("penyamaran harus berhasil");
        };
        assert_eq!(hasil.residu, 0);
        assert_eq!(hasil.berkas.len(), asli.len() + 1);
        for (a, b) in asli.iter().zip(berkas.iter()) {
            assert_eq!(a.isi.len(), b.isi.len(), "{}", a.nama);
        }
        assert!(
            hasil.kejadian >= 2,
            "penggantian berbasis nilai jalan: {}",
            hasil.kejadian
        );
        let ekor = berkas
            .get(4)
            .map(|b| String::from_utf8_lossy(&b.isi).to_string())
            .unwrap_or_default();
        assert!(!ekor.contains("1S20FAKE0000R90VR9FQ"));
        assert!(!ekor.contains("54:E1:AD:39:10:7B"));
        assert!(ekor.contains("CADX"));
        assert!(periksa_kumpulan(&berkas).is_ok());
    }

    #[test]
    fn jenis_berkas_dikenali() {
        assert_eq!(jenis_berkas("smbios.bin"), JenisBerkas::Smbios);
        assert_eq!(jenis_berkas("edid-03.bin"), JenisBerkas::Edid);
        assert_eq!(
            jenis_berkas("nvme0-identify.bin"),
            JenisBerkas::NvmeIdentify
        );
        assert_eq!(jenis_berkas("nvme0-health.bin"), JenisBerkas::NvmeHealth);
        assert_eq!(jenis_berkas("catatan.txt"), JenisBerkas::Lain);
    }
}

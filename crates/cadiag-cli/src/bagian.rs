//! Perintah data `cpu`, `ram`, `gpu`, `battery`, `ports`, `sensors`, `software`,
//! dan `summary` (FR-01 sampai FR-06, FR-08, FR-09).
//!
//! Setiap perintah menjalankan probe bagiannya lewat penjalan yang sama dengan
//! `doctor` (batas waktu 5 detik per bagian, isolasi panic, pemeriksaan hak
//! administrator). Bagian yang gagal menjadi `unavailable` dengan alasan;
//! perintah tetap mencetak hasilnya dan memberi kode keluar:
//!
//! - `0`: semua bagian yang diminta terbaca.
//! - `1`: ada bagian yang tidak tersedia (bukan karena hak administrator).
//! - `3`: ada bagian yang butuh hak administrator.
//! - `10`: argumen atau keluaran gagal.

use std::io::Write;
use std::sync::Arc;

use cadiag_model::{
    Battery, Board, Cpu, Gpu, Os, Ports, Ram, Reason, Section, Sensors, Software, Storage,
};
use cadiag_probe::{
    BATAS_BAKU, Bagian, DataBagian, HasilProbe, Konteks, Probe, ProbeBaterai, ProbeCpu, ProbeGpu,
    ProbeOs, ProbePapan, ProbePorts, ProbeRam, ProbeSensors, ProbeSoftware, ProbeStorage,
    SebabGagal, adalah_admin, jalankan_semua,
};
use cadiag_rules::Bahasa;

use crate::keluaran;
use crate::kode::KodeKeluar;
use crate::perintah::VERSI;
use crate::tampilan;

/// Menjalankan probe yang diberikan dengan hak administrator proses ini.
fn jalankan_probe(probes: Vec<Arc<dyn Probe>>) -> Vec<HasilProbe> {
    let konteks = Konteks {
        elevated: adalah_admin(),
    };
    jalankan_semua(&probes, &konteks, BATAS_BAKU)
}

/// Mengambil satu bagian dari hasil probe menjadi [`Section`].
fn ekstrak<T: Clone>(
    hasil: &[HasilProbe],
    bagian: Bagian,
    ambil: fn(&DataBagian) -> Option<&T>,
) -> Section<T> {
    match hasil.iter().find(|h| h.bagian() == bagian) {
        Some(HasilProbe::Terbaca(data)) => match ambil(data.as_ref()) {
            Some(isi) => Section::ready(isi.clone()),
            None => Section::unavailable(Reason::dari_teks(
                "probe mengembalikan data untuk bagian lain",
            )),
        },
        Some(HasilProbe::Gagal(gagal)) => {
            Section::unavailable(Reason::dari_teks(gagal.sebab.teks()))
        }
        None => Section::unavailable(Reason::dari_teks("probe bagian ini tidak dijalankan")),
    }
}

fn ke_cpu(hasil: &[HasilProbe]) -> Section<Cpu> {
    ekstrak(hasil, Bagian::Cpu, |d| match d {
        DataBagian::Cpu(c) => Some(c),
        _ => None,
    })
}

fn ke_ram(hasil: &[HasilProbe]) -> Section<Ram> {
    ekstrak(hasil, Bagian::Ram, |d| match d {
        DataBagian::Ram(r) => Some(r),
        _ => None,
    })
}

fn ke_papan(hasil: &[HasilProbe]) -> Section<Board> {
    ekstrak(hasil, Bagian::Board, |d| match d {
        DataBagian::Board(b) => Some(b),
        _ => None,
    })
}

fn ke_os(hasil: &[HasilProbe]) -> Section<Os> {
    ekstrak(hasil, Bagian::Os, |d| match d {
        DataBagian::Os(o) => Some(o),
        _ => None,
    })
}

fn ke_gpu(hasil: &[HasilProbe]) -> Section<Gpu> {
    ekstrak(hasil, Bagian::Gpu, |d| match d {
        DataBagian::Gpu(g) => Some(g),
        _ => None,
    })
}

fn ke_storage(hasil: &[HasilProbe]) -> Section<Storage> {
    ekstrak(hasil, Bagian::Storage, |d| match d {
        DataBagian::Storage(s) => Some(s),
        _ => None,
    })
}

fn ke_baterai(hasil: &[HasilProbe]) -> Section<Battery> {
    ekstrak(hasil, Bagian::Battery, |d| match d {
        DataBagian::Battery(b) => Some(b),
        _ => None,
    })
}

fn ke_ports(hasil: &[HasilProbe]) -> Section<Ports> {
    ekstrak(hasil, Bagian::Ports, |d| match d {
        DataBagian::Ports(p) => Some(p),
        _ => None,
    })
}

fn ke_sensors(hasil: &[HasilProbe]) -> Section<Sensors> {
    ekstrak(hasil, Bagian::Sensors, |d| match d {
        DataBagian::Sensors(s) => Some(s),
        _ => None,
    })
}

fn ke_software(hasil: &[HasilProbe]) -> Section<Software> {
    ekstrak(hasil, Bagian::Software, |d| match d {
        DataBagian::Software(s) => Some(s),
        _ => None,
    })
}

/// Kode keluar dari hasil probe: hak lebih dulu, lalu kelengkapan bagian.
fn kode_hasil(hasil: &[HasilProbe], bagian: &[Bagian]) -> KodeKeluar {
    let butuh_hak = hasil.iter().any(|h| match h {
        HasilProbe::Gagal(gagal) => {
            bagian.contains(&gagal.bagian) && matches!(gagal.sebab, SebabGagal::TanpaIzin { .. })
        }
        HasilProbe::Terbaca(_) => false,
    });
    if butuh_hak {
        return KodeKeluar::ButuhHak;
    }
    let lengkap = bagian.iter().all(|b| {
        hasil
            .iter()
            .any(|h| h.bagian() == *b && matches!(h, HasilProbe::Terbaca(_)))
    });
    if lengkap {
        KodeKeluar::Sehat
    } else {
        KodeKeluar::Peringatan
    }
}

/// Menulis teks hasil; kesalahan tulis menjadi kode 10.
fn keluarkan(
    kode: KodeKeluar,
    teks: Result<String, serde_json::Error>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> KodeKeluar {
    match teks {
        Ok(t) => {
            if out.write_all(t.as_bytes()).is_err() {
                return KodeKeluar::GalatProgram;
            }
            kode
        }
        Err(e) => {
            let _ = writeln!(err, "cadiag: {e}");
            KodeKeluar::GalatProgram
        }
    }
}

/// Teks manusia untuk satu bagian: isi bila terbaca, alasan bila tidak.
fn manusia_bagian<T>(
    bagian: &Section<T>,
    judul: &str,
    isi: fn(&T, &str, Bahasa) -> String,
    bahasa: Bahasa,
) -> String {
    match bagian {
        Section::Ready { data } => isi(data, VERSI, bahasa),
        Section::Unavailable { reason } => {
            tampilan::bagian_tidak_tersedia(judul, VERSI, reason.as_str(), bahasa)
        }
    }
}

/// Menjalankan `cadiag cpu`.
pub fn jalankan_cpu(
    bahasa: Bahasa,
    json: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> KodeKeluar {
    let hasil = jalankan_probe(vec![Arc::new(ProbeCpu)]);
    let bagian = ke_cpu(&hasil);
    let teks = if json {
        keluaran::bagian_json("cpu", &bagian, VERSI, bahasa)
    } else {
        Ok(manusia_bagian(
            &bagian,
            "cpu",
            tampilan::cpu_manusia,
            bahasa,
        ))
    };
    keluarkan(kode_hasil(&hasil, &[Bagian::Cpu]), teks, out, err)
}

/// Menjalankan `cadiag ram`.
pub fn jalankan_ram(
    bahasa: Bahasa,
    json: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> KodeKeluar {
    let hasil = jalankan_probe(vec![Arc::new(ProbeRam)]);
    let bagian = ke_ram(&hasil);
    let teks = if json {
        keluaran::bagian_json("ram", &bagian, VERSI, bahasa)
    } else {
        Ok(manusia_bagian(
            &bagian,
            "ram",
            tampilan::ram_manusia,
            bahasa,
        ))
    };
    keluarkan(kode_hasil(&hasil, &[Bagian::Ram]), teks, out, err)
}

/// Menjalankan `cadiag gpu`.
pub fn jalankan_gpu(
    bahasa: Bahasa,
    json: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> KodeKeluar {
    let hasil = jalankan_probe(vec![Arc::new(ProbeGpu)]);
    let bagian = ke_gpu(&hasil);
    let teks = if json {
        keluaran::bagian_json("gpu", &bagian, VERSI, bahasa)
    } else {
        Ok(manusia_bagian(
            &bagian,
            "gpu",
            tampilan::gpu_manusia,
            bahasa,
        ))
    };
    keluarkan(kode_hasil(&hasil, &[Bagian::Gpu]), teks, out, err)
}

/// Menjalankan `cadiag storage`.
pub fn jalankan_storage(
    bahasa: Bahasa,
    json: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> KodeKeluar {
    let hasil = jalankan_probe(vec![Arc::new(ProbeStorage)]);
    let bagian = ke_storage(&hasil);
    let teks = if json {
        keluaran::bagian_json("storage", &bagian, VERSI, bahasa)
    } else {
        Ok(manusia_bagian(
            &bagian,
            "storage",
            tampilan::storage_manusia,
            bahasa,
        ))
    };
    keluarkan(kode_hasil(&hasil, &[Bagian::Storage]), teks, out, err)
}

/// Menjalankan `cadiag battery`.
pub fn jalankan_baterai(
    bahasa: Bahasa,
    json: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> KodeKeluar {
    let hasil = jalankan_probe(vec![Arc::new(ProbeBaterai)]);
    let bagian = ke_baterai(&hasil);
    let teks = if json {
        keluaran::bagian_json("battery", &bagian, VERSI, bahasa)
    } else {
        Ok(manusia_bagian(
            &bagian,
            "battery",
            tampilan::baterai_manusia,
            bahasa,
        ))
    };
    keluarkan(kode_hasil(&hasil, &[Bagian::Battery]), teks, out, err)
}

/// Menjalankan `cadiag ports`.
pub fn jalankan_port(
    bahasa: Bahasa,
    json: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> KodeKeluar {
    let hasil = jalankan_probe(vec![Arc::new(ProbePorts)]);
    let bagian = ke_ports(&hasil);
    let teks = if json {
        keluaran::bagian_json("ports", &bagian, VERSI, bahasa)
    } else {
        Ok(manusia_bagian(
            &bagian,
            "ports",
            tampilan::port_manusia,
            bahasa,
        ))
    };
    keluarkan(kode_hasil(&hasil, &[Bagian::Ports]), teks, out, err)
}

/// Menjalankan `cadiag sensors`.
pub fn jalankan_sensors(
    bahasa: Bahasa,
    json: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> KodeKeluar {
    let hasil = jalankan_probe(vec![Arc::new(ProbeSensors)]);
    let bagian = ke_sensors(&hasil);
    let teks = if json {
        keluaran::bagian_json("sensors", &bagian, VERSI, bahasa)
    } else {
        Ok(manusia_bagian(
            &bagian,
            "sensors",
            tampilan::sensors_manusia,
            bahasa,
        ))
    };
    keluarkan(kode_hasil(&hasil, &[Bagian::Sensors]), teks, out, err)
}

/// Menjalankan `cadiag software`.
pub fn jalankan_software(
    bahasa: Bahasa,
    json: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> KodeKeluar {
    let hasil = jalankan_probe(vec![Arc::new(ProbeSoftware)]);
    let bagian = ke_software(&hasil);
    let teks = if json {
        keluaran::bagian_json("software", &bagian, VERSI, bahasa)
    } else {
        Ok(manusia_bagian(
            &bagian,
            "software",
            tampilan::software_manusia,
            bahasa,
        ))
    };
    keluarkan(kode_hasil(&hasil, &[Bagian::Software]), teks, out, err)
}

/// Menjalankan `cadiag summary`: CPU, RAM, board/BIOS, GPU, dan OS.
pub fn jalankan_ringkasan(
    bahasa: Bahasa,
    json: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> KodeKeluar {
    let hasil = jalankan_probe(vec![
        Arc::new(ProbeCpu),
        Arc::new(ProbeRam),
        Arc::new(ProbePapan),
        Arc::new(ProbeGpu),
        Arc::new(ProbeOs),
    ]);
    let cpu = ke_cpu(&hasil);
    let ram = ke_ram(&hasil);
    let papan = ke_papan(&hasil);
    let gpu = ke_gpu(&hasil);
    let os = ke_os(&hasil);
    let teks = if json {
        keluaran::ringkasan_json(&cpu, &ram, &papan, &gpu, &os, VERSI, bahasa)
    } else {
        Ok(tampilan::ringkasan_manusia(
            &cpu, &ram, &papan, &gpu, &os, VERSI, bahasa,
        ))
    };
    keluarkan(
        kode_hasil(
            &hasil,
            &[
                Bagian::Cpu,
                Bagian::Ram,
                Bagian::Board,
                Bagian::Gpu,
                Bagian::Os,
            ],
        ),
        teks,
        out,
        err,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpu_dan_ram_terbaca_lewat_perintah() {
        let mut out: Vec<u8> = Vec::new();
        let mut err: Vec<u8> = Vec::new();
        let kode = jalankan_cpu(Bahasa::Indonesia, false, &mut out, &mut err);
        assert_eq!(
            kode,
            KodeKeluar::Sehat,
            "err: {}",
            String::from_utf8_lossy(&err)
        );
        let teks = String::from_utf8_lossy(&out);
        assert!(teks.contains("CADiag"));
        assert!(teks.contains("Model:"));
        assert!(err.is_empty());
    }

    #[test]
    fn ringkasan_json_memuat_lima_bagian() -> Result<(), Box<dyn std::error::Error>> {
        let mut out: Vec<u8> = Vec::new();
        let mut err: Vec<u8> = Vec::new();
        let kode = jalankan_ringkasan(Bahasa::Inggris, true, &mut out, &mut err);
        assert!(matches!(
            kode,
            KodeKeluar::Sehat | KodeKeluar::Peringatan | KodeKeluar::ButuhHak
        ));
        let nilai: serde_json::Value = serde_json::from_slice(&out)?;
        assert_eq!(
            nilai.get("schema").and_then(|v| v.as_str()),
            Some(keluaran::SKEMA_RINGKASAN)
        );
        let bagian = nilai
            .get("sections")
            .and_then(|v| v.as_object())
            .ok_or("sections bukan objek")?;
        for nama in ["cpu", "ram", "board", "gpu", "os"] {
            assert!(bagian.contains_key(nama), "{nama} harus ada");
        }
        Ok(())
    }
}

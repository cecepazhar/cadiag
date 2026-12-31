//! Uji integrasi: probe tahap 2 (CPU, RAM, board, OS) terpasang ke engine dan
//! mengisi bagian snapshot dengan alasan yang benar.

use std::error::Error;

use cadiag_engine::{Engine, Sampul};
use cadiag_model::{MachineId, Timestamp};
use cadiag_probe::{ProbeCpu, ProbeOs, ProbePapan, ProbeRam};

type Galat = Box<dyn Error>;

fn sampul() -> Result<Sampul, Galat> {
    Ok(Sampul {
        machine_id: MachineId::new(
            "0000000000000000000000000000000000000000000000000000000000000001",
        )?,
        taken_at: Timestamp::new("2026-12-30T08:00:00Z")?,
        tool_version: "0.1.0".to_string(),
    })
}

#[test]
fn engine_mengisi_bagian_cpu_ram_board_os() -> Result<(), Galat> {
    // Tanpa hak administrator: di Windows keempatnya tetap terisi; di Linux
    // bagian ram dan board menjadi unavailable karena butuh hak.
    let hasil = Engine::baru()
        .dengan_admin(false)
        .dengan_probe(ProbeCpu)
        .dengan_probe(ProbeRam)
        .dengan_probe(ProbePapan)
        .dengan_probe(ProbeOs)
        .jalankan(&sampul()?)?;

    let cpu = hasil
        .snapshot
        .sections
        .cpu
        .as_ref()
        .ok_or("bagian cpu tidak ada")?;
    assert!(cpu.is_ready(), "cpu harus terbaca tanpa hak administrator");
    let data_cpu = cpu.data().ok_or("data cpu tidak ada")?;
    let vendor = data_cpu.vendor.value().cloned().unwrap_or_default();
    assert!(!vendor.is_empty());

    let os = hasil
        .snapshot
        .sections
        .os
        .as_ref()
        .ok_or("bagian os tidak ada")?;
    assert!(os.is_ready(), "os harus terbaca tanpa hak administrator");

    // Bagian yang gagal harus membawa alasan yang menyebut hak administrator.
    for (nama, bagian) in [
        (
            "ram",
            hasil
                .snapshot
                .sections
                .ram
                .as_ref()
                .map(|s| s.is_ready())
                .unwrap_or(false),
        ),
        (
            "board",
            hasil
                .snapshot
                .sections
                .board
                .as_ref()
                .map(|s| s.is_ready())
                .unwrap_or(false),
        ),
    ] {
        if !bagian {
            let gagal = hasil
                .gagal
                .iter()
                .find(|g| g.sebab.teks().contains("hak administrator"));
            assert!(
                gagal.is_some(),
                "{nama} tidak terbaca harus karena hak administrator"
            );
        }
    }
    Ok(())
}

#[cfg(windows)]
#[test]
fn engine_mengisi_bagian_baterai_tanpa_hak_admin() -> Result<(), Galat> {
    use cadiag_probe::ProbeBaterai;

    let hasil = Engine::baru()
        .dengan_admin(false)
        .dengan_probe(ProbeBaterai)
        .jalankan(&sampul()?)?;

    let baterai = hasil
        .snapshot
        .sections
        .battery
        .as_ref()
        .ok_or("bagian battery tidak ada")?;
    assert!(
        baterai.is_ready(),
        "battery harus terbaca tanpa hak administrator"
    );
    let data = baterai.data().ok_or("data battery tidak ada")?;
    let nama = data.name.value().cloned().unwrap_or_default();
    assert!(!nama.is_empty(), "nama baterai harus terbaca");
    assert!(
        data.design_mwh.value().is_some() && data.full_mwh.value().is_some(),
        "kapasitas desain dan penuh harus terbaca"
    );
    // PC uji punya baterai berkapasitas: keausan terhitung dari kedua kapasitas.
    let aus = data.wear_percent.value().copied().unwrap_or(f64::NAN);
    assert!(aus.is_finite(), "keausan harus terhitung: {aus}");
    Ok(())
}

#[cfg(windows)]
#[test]
fn engine_mengisi_bagian_ports_tanpa_hak_admin() -> Result<(), Galat> {
    use cadiag_probe::ProbePorts;

    let hasil = Engine::baru()
        .dengan_admin(false)
        .dengan_probe(ProbePorts)
        .jalankan(&sampul()?)?;

    let ports = hasil
        .snapshot
        .sections
        .ports
        .as_ref()
        .ok_or("bagian ports tidak ada")?;
    assert!(
        ports.is_ready(),
        "ports harus terbaca tanpa hak administrator"
    );
    let data = ports.data().ok_or("data ports tidak ada")?;
    let adaptor = data.network_adapters.value().cloned().unwrap_or_default();
    assert!(!adaptor.is_empty(), "adaptor jaringan harus terbaca");
    assert!(
        adaptor.iter().any(|a| a.name.value().is_some()),
        "adaptor jaringan harus punya nama"
    );
    let usb = data.usb_devices.value().cloned().unwrap_or_default();
    assert!(!usb.is_empty(), "perangkat USB harus terbaca");
    let pci = data.pci_devices.value().cloned().unwrap_or_default();
    assert!(!pci.is_empty(), "perangkat PCI harus terbaca");
    Ok(())
}

#[cfg(windows)]
#[test]
fn engine_mengisi_bagian_software_tanpa_hak_admin() -> Result<(), Galat> {
    use cadiag_probe::ProbeSoftware;

    let hasil = Engine::baru()
        .dengan_admin(false)
        .dengan_probe(ProbeSoftware)
        .jalankan(&sampul()?)?;

    let software = hasil
        .snapshot
        .sections
        .software
        .as_ref()
        .ok_or("bagian software tidak ada")?;
    assert!(
        software.is_ready(),
        "software harus terbaca tanpa hak administrator"
    );
    let data = software.data().ok_or("data software tidak ada")?;
    let aplikasi = data.installed.value().cloned().unwrap_or_default();
    assert!(!aplikasi.is_empty(), "aplikasi terpasang harus terbaca");
    assert!(
        aplikasi.iter().any(|a| a.name.value().is_some()),
        "setiap aplikasi harus punya nama"
    );
    let driver = data.drivers.value().cloned().unwrap_or_default();
    assert!(!driver.is_empty(), "driver harus terbaca");
    Ok(())
}

#[cfg(windows)]
#[test]
fn engine_mengisi_bagian_gpu_tanpa_hak_admin() -> Result<(), Galat> {
    use cadiag_probe::ProbeGpu;

    let hasil = Engine::baru()
        .dengan_admin(false)
        .dengan_probe(ProbeGpu)
        .jalankan(&sampul()?)?;

    let gpu = hasil
        .snapshot
        .sections
        .gpu
        .as_ref()
        .ok_or("bagian gpu tidak ada")?;
    assert!(gpu.is_ready(), "gpu harus terbaca tanpa hak administrator");
    let data = gpu.data().ok_or("data gpu tidak ada")?;
    let adaptor = data.adapters.value().cloned().unwrap_or_default();
    assert!(!adaptor.is_empty(), "adaptor grafis harus terbaca");
    let monitor = data.monitors.value().cloned().unwrap_or_default();
    assert!(!monitor.is_empty(), "monitor harus terbaca dari EDID");
    assert!(
        monitor
            .iter()
            .any(|m| m.resolution_x.value().is_some() && m.resolution_y.value().is_some()),
        "minimal satu monitor harus punya resolusi"
    );
    Ok(())
}

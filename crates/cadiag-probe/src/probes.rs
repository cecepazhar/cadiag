//! Probe tahap 2: CPU, RAM, board/BIOS, GPU/monitor, baterai, port dan
//! perangkat, sensor, software, serta sistem operasi.
//!
//! Probe ini mengisi bagian `cpu`, `ram`, `board`, `gpu`, `battery`, `ports`,
//! `sensors`, `software`, dan `os`. Di Linux, probe RAM dan board butuh hak
//! administrator karena tabel DMI di sysfs hanya bisa dibaca root; di Windows
//! `GetSystemFirmwareTable` bisa dibaca tanpa hak administrator. Probe GPU,
//! baterai, port, sensor, dan software tidak butuh hak administrator di kedua
//! sistem.
//!
//! Probe sensor (CD-015, CD-016) memakai crate `cadiag_sensors`: di Linux
//! hwmon dan `thermal_throttle`; di Windows zona termal ACPI lewat PDH, suhu
//! GPU NVIDIA lewat NVML, dan alasan untuk yang tidak tersedia tanpa driver.

use std::sync::Arc;

use cadiag_model::Reason;

use crate::baterai::baca_baterai;
use crate::cpu::baca_cpu;
use crate::gpu::baca_gpu;
use crate::papan::baca_papan;
use crate::ports::baca_ports;
use crate::probe::{Bagian, DataBagian, Konteks, Probe};
use crate::ram::baca_ram;
use crate::sistem::baca_os;
use crate::software::baca_software;
use crate::storage::baca_storage;

/// Benar bila tabel SMBIOS di platform ini hanya bisa dibaca administrator.
const SMBIOS_BUTUH_ADMIN: bool = cfg!(target_os = "linux");

/// Probe bagian CPU (CPUID + soket SMBIOS).
pub struct ProbeCpu;

impl Probe for ProbeCpu {
    fn bagian(&self) -> Bagian {
        Bagian::Cpu
    }

    fn nama(&self) -> &'static str {
        "cpu-cpuid"
    }

    fn baca(&self, _konteks: &Konteks) -> Result<DataBagian, Reason> {
        Ok(DataBagian::Cpu(baca_cpu()?))
    }
}

/// Probe bagian RAM (SMBIOS tipe 17 + total dari OS).
pub struct ProbeRam;

impl Probe for ProbeRam {
    fn bagian(&self) -> Bagian {
        Bagian::Ram
    }

    fn nama(&self) -> &'static str {
        "ram-smbios"
    }

    fn butuh_admin(&self) -> bool {
        SMBIOS_BUTUH_ADMIN
    }

    fn baca(&self, _konteks: &Konteks) -> Result<DataBagian, Reason> {
        Ok(DataBagian::Ram(baca_ram()?))
    }
}

/// Probe bagian board dan BIOS (SMBIOS tipe 0 dan 2).
pub struct ProbePapan;

impl Probe for ProbePapan {
    fn bagian(&self) -> Bagian {
        Bagian::Board
    }

    fn nama(&self) -> &'static str {
        "papan-smbios"
    }

    fn butuh_admin(&self) -> bool {
        SMBIOS_BUTUH_ADMIN
    }

    fn baca(&self, _konteks: &Konteks) -> Result<DataBagian, Reason> {
        Ok(DataBagian::Board(baca_papan()?))
    }
}

/// Probe bagian GPU dan monitor (DXGI/SetupAPI atau sysfs DRM, ditambah EDID).
pub struct ProbeGpu;

impl Probe for ProbeGpu {
    fn bagian(&self) -> Bagian {
        Bagian::Gpu
    }

    fn nama(&self) -> &'static str {
        "gpu-monitor"
    }

    fn baca(&self, _konteks: &Konteks) -> Result<DataBagian, Reason> {
        Ok(DataBagian::Gpu(baca_gpu()?))
    }
}

/// Probe bagian baterai dan daya (`IOCTL_BATTERY_*` atau sysfs `power_supply`).
pub struct ProbeBaterai;

impl Probe for ProbeBaterai {
    fn bagian(&self) -> Bagian {
        Bagian::Battery
    }

    fn nama(&self) -> &'static str {
        "baterai-daya"
    }

    fn baca(&self, _konteks: &Konteks) -> Result<DataBagian, Reason> {
        Ok(DataBagian::Battery(baca_baterai()?))
    }
}

/// Probe bagian sistem operasi.
pub struct ProbeOs;

impl Probe for ProbeOs {
    fn bagian(&self) -> Bagian {
        Bagian::Os
    }

    fn nama(&self) -> &'static str {
        "os-sistem"
    }

    fn baca(&self, _konteks: &Konteks) -> Result<DataBagian, Reason> {
        Ok(DataBagian::Os(baca_os()?))
    }
}

/// Probe bagian port dan perangkat (jaringan, USB, PCI, Bluetooth).
pub struct ProbePorts;

impl Probe for ProbePorts {
    fn bagian(&self) -> Bagian {
        Bagian::Ports
    }

    fn nama(&self) -> &'static str {
        "port-perangkat"
    }

    fn baca(&self, _konteks: &Konteks) -> Result<DataBagian, Reason> {
        Ok(DataBagian::Ports(baca_ports()?))
    }
}

/// Probe bagian sensor (hwmon dan `thermal_throttle` Linux; zona termal ACPI
/// dan suhu GPU NVIDIA di Windows tanpa driver).
pub struct ProbeSensors;

impl Probe for ProbeSensors {
    fn bagian(&self) -> Bagian {
        Bagian::Sensors
    }

    fn nama(&self) -> &'static str {
        "sensor-platform"
    }

    fn baca(&self, _konteks: &Konteks) -> Result<DataBagian, Reason> {
        Ok(DataBagian::Sensors(cadiag_sensors::baca()?))
    }
}

/// Probe bagian software (registry Uninstall/RPM/dpkg, driver, update tertunda).
pub struct ProbeSoftware;

impl Probe for ProbeSoftware {
    fn bagian(&self) -> Bagian {
        Bagian::Software
    }

    fn nama(&self) -> &'static str {
        "software-terpasang"
    }

    fn baca(&self, _konteks: &Konteks) -> Result<DataBagian, Reason> {
        Ok(DataBagian::Software(baca_software()?))
    }
}

/// Probe bagian penyimpanan (disk NVMe, SATA, dan USB lewat `ca-storage`).
pub struct ProbeStorage;

impl Probe for ProbeStorage {
    fn bagian(&self) -> Bagian {
        Bagian::Storage
    }

    fn nama(&self) -> &'static str {
        "storage-ca-storage"
    }

    fn baca(&self, _konteks: &Konteks) -> Result<DataBagian, Reason> {
        Ok(DataBagian::Storage(baca_storage()?))
    }
}

/// Semua probe tahap 2, urut seperti bagian snapshot.
pub fn probe_tahap2() -> Vec<Arc<dyn Probe>> {
    vec![
        Arc::new(ProbeCpu),
        Arc::new(ProbeRam),
        Arc::new(ProbePapan),
        Arc::new(ProbeGpu),
        Arc::new(ProbeStorage),
        Arc::new(ProbeBaterai),
        Arc::new(ProbePorts),
        Arc::new(ProbeSensors),
        Arc::new(ProbeSoftware),
        Arc::new(ProbeOs),
    ]
}

//! Uji sensor hwmon dan `thermal_throttle` memakai pohon sysfs tiruan dari
//! beberapa chip, nilai mustahil, batas rentang, dan berkas yang rusak.

use std::error::Error;
use std::path::PathBuf;

use cadiag_model::{Quality, Value};
use cadiag_sensors::{KIPAS_MAKS_RPM, SUHU_MAKS_C, SUHU_MIN_C, TEGANGAN_MAKS_V, nama_chip};

type Galat = Box<dyn Error>;

/// `sysfs` dengan galat `Reason` diubah menjadi galat uji.
fn ambil_sensor(akar: &std::path::Path) -> Result<cadiag_model::Sensors, Galat> {
    cadiag_sensors::sysfs(akar).map_err(|e| format!("sysfs: {}", e.as_str()).into())
}

/// Pohon sysfs tiruan di folder sementara; dihapus di akhir uji.
struct Pohon {
    akar: PathBuf,
}

impl Pohon {
    fn baru(nama: &str) -> Result<Self, std::io::Error> {
        let akar =
            std::env::temp_dir().join(format!("cadiag-sensors-{}-{nama}", std::process::id()));
        let _ = std::fs::remove_dir_all(&akar);
        std::fs::create_dir_all(&akar)?;
        Ok(Pohon { akar })
    }

    fn berkas(&self, relatif: &str, isi: &str) -> Result<(), std::io::Error> {
        let path = self.akar.join(relatif);
        if let Some(induk) = path.parent() {
            std::fs::create_dir_all(induk)?;
        }
        std::fs::write(path, isi)
    }

    fn folder(&self, relatif: &str) -> Result<(), std::io::Error> {
        std::fs::create_dir_all(self.akar.join(relatif))
    }
}

impl Drop for Pohon {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.akar);
    }
}

/// Daftar bacaan yang harus terbaca, dengan mutu `dilaporkan`.
fn daftar<'a, T>(nilai: &'a Value<Vec<T>>, apa: &str) -> Result<&'a [T], Galat> {
    match nilai {
        Value::Present { value, quality, .. } => {
            assert_eq!(*quality, Quality::Reported, "mutu daftar {apa}");
            Ok(value.as_slice())
        }
        Value::Absent { reason } => {
            Err(format!("{apa} tidak tersedia: {}", reason.as_str()).into())
        }
    }
}

/// Satu unsur daftar atau galat menyebut apa yang hilang.
fn ambil<'a, T>(daftar: &'a [T], i: usize, apa: &str) -> Result<&'a T, Galat> {
    daftar
        .get(i)
        .ok_or_else(|| format!("{apa} #{i} tidak ada").into())
}

/// Label bacaan sebagai teks.
fn label(v: &Value<String>) -> Option<&str> {
    v.value().map(String::as_str)
}

/// Alasan nilai tidak tersedia.
fn absen<T>(v: &Value<T>) -> String {
    match v {
        Value::Absent { reason } => reason.as_str().to_string(),
        Value::Present { .. } => String::new(),
    }
}

#[test]
fn beberapa_chip_terbaca_dengan_label_dan_satuan() -> Result<(), Galat> {
    let fx = Pohon::baru("beberapa-chip")?;
    // coretemp: dua suhu berlabel.
    fx.berkas("class/hwmon/hwmon0/name", "coretemp\n")?;
    fx.berkas("class/hwmon/hwmon0/temp1_input", "45000\n")?;
    fx.berkas("class/hwmon/hwmon0/temp1_label", "Package id 0\n")?;
    fx.berkas("class/hwmon/hwmon0/temp2_input", "40250\n")?;
    fx.berkas("class/hwmon/hwmon0/temp2_label", "Core 0\n")?;
    // nct6775: suhu tanpa label, kipas berlabel, dua tegangan (satu tanpa label).
    fx.berkas("class/hwmon/hwmon1/name", "nct6775\n")?;
    fx.berkas("class/hwmon/hwmon1/temp1_input", "35000\n")?;
    fx.berkas("class/hwmon/hwmon1/fan1_input", "1200\n")?;
    fx.berkas("class/hwmon/hwmon1/fan1_label", "cpu_fan\n")?;
    fx.berkas("class/hwmon/hwmon1/in0_input", "12000\n")?;
    fx.berkas("class/hwmon/hwmon1/in0_label", "VCC\n")?;
    fx.berkas("class/hwmon/hwmon1/in1_input", "896\n")?;
    // acpitz: label bahwa suhu ACPI bukan pengganti suhu CPU.
    fx.berkas("class/hwmon/hwmon2/name", "acpitz\n")?;
    fx.berkas("class/hwmon/hwmon2/temp1_input", "27800\n")?;
    // amdgpu: suhu edge.
    fx.berkas("class/hwmon/hwmon3/name", "amdgpu\n")?;
    fx.berkas("class/hwmon/hwmon3/temp1_input", "55000\n")?;
    fx.berkas("class/hwmon/hwmon3/temp1_label", "edge\n")?;
    // thinkpad: kipas saja.
    fx.berkas("class/hwmon/hwmon4/name", "thinkpad\n")?;
    fx.berkas("class/hwmon/hwmon4/fan1_input", "2100\n")?;
    // thermal_throttle: cpu0 bersih, cpu1 pernah throttle.
    fx.berkas(
        "devices/system/cpu/cpu0/thermal_throttle/core_throttle_count",
        "0\n",
    )?;
    fx.berkas(
        "devices/system/cpu/cpu0/thermal_throttle/package_throttle_count",
        "0\n",
    )?;
    fx.berkas(
        "devices/system/cpu/cpu1/thermal_throttle/core_throttle_count",
        "4\n",
    )?;
    fx.berkas(
        "devices/system/cpu/cpu1/thermal_throttle/package_throttle_count",
        "0\n",
    )?;

    let s = ambil_sensor(&fx.akar)?;
    let suhu = daftar(&s.temperatures, "suhu")?;
    assert_eq!(suhu.len(), 5, "lima bacaan suhu dari empat chip");
    let a = ambil(suhu, 0, "suhu")?;
    assert_eq!(label(&a.label), Some("CPU Intel (coretemp): Package id 0"));
    assert_eq!(a.celsius.value().copied(), Some(45.0));
    assert_eq!(a.celsius.quality(), Some(Quality::Reported));
    let b = ambil(suhu, 1, "suhu")?;
    assert_eq!(label(&b.label), Some("CPU Intel (coretemp): Core 0"));
    assert_eq!(b.celsius.value().copied(), Some(40.25));
    let c = ambil(suhu, 2, "suhu")?;
    assert_eq!(label(&c.label), Some("Pemantau board Nuvoton (nct): temp1"));
    assert_eq!(c.celsius.value().copied(), Some(35.0));
    let d = ambil(suhu, 3, "suhu")?;
    assert_eq!(
        label(&d.label),
        Some("Zona termal ACPI (acpitz; bukan pengganti suhu CPU): temp1")
    );
    assert_eq!(d.celsius.value().copied(), Some(27.8));
    let e = ambil(suhu, 4, "suhu")?;
    assert_eq!(label(&e.label), Some("GPU AMD (amdgpu): edge"));
    assert_eq!(e.celsius.value().copied(), Some(55.0));

    let kipas = daftar(&s.fans, "kipas")?;
    assert_eq!(kipas.len(), 2, "kipas nct6775 dan thinkpad");
    let k1 = ambil(kipas, 0, "kipas")?;
    assert_eq!(
        label(&k1.label),
        Some("Pemantau board Nuvoton (nct): cpu_fan")
    );
    assert_eq!(k1.rpm.value().copied(), Some(1200));
    let k2 = ambil(kipas, 1, "kipas")?;
    assert_eq!(
        label(&k2.label),
        Some("Laptop ThinkPad / EC (thinkpad): fan1")
    );
    assert_eq!(k2.rpm.value().copied(), Some(2100));

    let tegangan = daftar(&s.voltages, "tegangan")?;
    assert_eq!(tegangan.len(), 2, "dua rel nct6775");
    let v1 = ambil(tegangan, 0, "tegangan")?;
    assert_eq!(label(&v1.label), Some("Pemantau board Nuvoton (nct): VCC"));
    assert_eq!(v1.volts.value().copied(), Some(12.0));
    let v2 = ambil(tegangan, 1, "tegangan")?;
    assert_eq!(label(&v2.label), Some("Pemantau board Nuvoton (nct): in1"));
    assert_eq!(v2.volts.value().copied(), Some(0.896));

    assert_eq!(
        s.throttling.value().copied(),
        Some(true),
        "penghitung throttling cpu1 bukan nol"
    );
    Ok(())
}

#[test]
fn nama_chip_umum_dikenali_dan_lainnya_none() {
    assert_eq!(nama_chip("coretemp"), Some("CPU Intel (coretemp)"));
    assert_eq!(nama_chip("k10temp"), Some("CPU AMD (k10temp)"));
    assert_eq!(nama_chip("k8temp"), Some("CPU AMD (k8temp)"));
    assert_eq!(nama_chip("nct6775"), Some("Pemantau board Nuvoton (nct)"));
    assert_eq!(nama_chip("it8688"), Some("Pemantau board ITE (it87)"));
    assert!(nama_chip("acpitz").is_some_and(|l| l.contains("bukan pengganti suhu CPU")));
    assert_eq!(nama_chip("chip-aneh"), None);
    assert_eq!(nama_chip(""), None);
}

#[test]
fn chip_tak_dikenal_memakai_nama_apa_adanya() -> Result<(), Galat> {
    let fx = Pohon::baru("chip-aneh")?;
    fx.berkas("class/hwmon/hwmon0/name", "kustomchip\n")?;
    fx.berkas("class/hwmon/hwmon0/temp1_input", "30000\n")?;
    // Chip tanpa berkas name memakai nama folder hwmon-nya.
    fx.berkas("class/hwmon/hwmon1/temp1_input", "31000\n")?;

    let s = ambil_sensor(&fx.akar)?;
    let suhu = daftar(&s.temperatures, "suhu")?;
    assert_eq!(suhu.len(), 2);
    let a = ambil(suhu, 0, "suhu")?;
    assert_eq!(label(&a.label), Some("kustomchip: temp1"));
    assert_eq!(a.celsius.value().copied(), Some(30.0));
    let b = ambil(suhu, 1, "suhu")?;
    assert_eq!(label(&b.label), Some("hwmon1: temp1"));
    assert_eq!(b.celsius.value().copied(), Some(31.0));
    // Tidak ada pohon cpu: throttling tidak tersedia dengan alasan.
    let th = absen(&s.throttling);
    assert!(
        th.contains("throttling") || th.contains("thermal_throttle"),
        "{th}"
    );
    Ok(())
}

#[test]
fn nilai_mustahil_dibuang_dengan_alasan() -> Result<(), Galat> {
    let fx = Pohon::baru("mustahil")?;
    fx.berkas("class/hwmon/hwmon0/name", "coretemp\n")?;
    fx.berkas("class/hwmon/hwmon0/temp1_input", "300000\n")?; // 300 °C
    fx.berkas("class/hwmon/hwmon0/temp2_input", "-50000\n")?; // -50 °C
    fx.berkas("class/hwmon/hwmon0/temp3_input", "45000\n")?; // wajar
    fx.berkas("class/hwmon/hwmon0/fan1_input", "60000\n")?; // di atas 30000 rpm
    fx.berkas("class/hwmon/hwmon0/fan2_input", "-1\n")?; // negatif
    fx.berkas("class/hwmon/hwmon0/fan3_input", "1200\n")?; // wajar
    fx.berkas("class/hwmon/hwmon0/in0_input", "0\n")?; // nol
    fx.berkas("class/hwmon/hwmon0/in1_input", "30000\n")?; // 30 V
    fx.berkas("class/hwmon/hwmon0/in2_input", "12000\n")?; // wajar

    let s = ambil_sensor(&fx.akar)?;

    let suhu = daftar(&s.temperatures, "suhu")?;
    assert_eq!(suhu.len(), 3, "bacaan mustahil tetap tercatat");
    let t1 = absen(&ambil(suhu, 0, "suhu")?.celsius);
    assert!(t1.contains("mustahil"), "{t1}");
    assert!(t1.contains("300"), "{t1}");
    assert!(t1.contains("temp1_input"), "{t1}");
    let t2 = absen(&ambil(suhu, 1, "suhu")?.celsius);
    assert!(t2.contains("mustahil") && t2.contains("-50"), "{t2}");
    assert_eq!(ambil(suhu, 2, "suhu")?.celsius.value().copied(), Some(45.0));

    let kipas = daftar(&s.fans, "kipas")?;
    assert_eq!(kipas.len(), 3);
    let k1 = absen(&ambil(kipas, 0, "kipas")?.rpm);
    assert!(k1.contains("mustahil") && k1.contains("60000"), "{k1}");
    let k2 = absen(&ambil(kipas, 1, "kipas")?.rpm);
    assert!(k2.contains("mustahil") && k2.contains("-1"), "{k2}");
    assert_eq!(ambil(kipas, 2, "kipas")?.rpm.value().copied(), Some(1200));

    let tegangan = daftar(&s.voltages, "tegangan")?;
    assert_eq!(tegangan.len(), 3);
    let v1 = absen(&ambil(tegangan, 0, "tegangan")?.volts);
    assert!(v1.contains("mustahil") && v1.contains("0"), "{v1}");
    let v2 = absen(&ambil(tegangan, 1, "tegangan")?.volts);
    assert!(v2.contains("mustahil") && v2.contains("30"), "{v2}");
    assert_eq!(
        ambil(tegangan, 2, "tegangan")?.volts.value().copied(),
        Some(12.0)
    );
    Ok(())
}

#[test]
fn batas_rentang_diterima_dan_ditolak() -> Result<(), Galat> {
    let fx = Pohon::baru("batas")?;
    fx.berkas("class/hwmon/hwmon0/name", "coretemp\n")?;
    fx.berkas(
        "class/hwmon/hwmon0/temp1_input",
        &format!("{}\n", (SUHU_MIN_C * 1000.0) as i64),
    )?;
    fx.berkas(
        "class/hwmon/hwmon0/temp2_input",
        &format!("{}\n", (SUHU_MAKS_C * 1000.0) as i64),
    )?;
    fx.berkas(
        "class/hwmon/hwmon0/temp3_input",
        &format!("{}\n", (SUHU_MIN_C * 1000.0) as i64 - 1000),
    )?;
    fx.berkas(
        "class/hwmon/hwmon0/temp4_input",
        &format!("{}\n", (SUHU_MAKS_C * 1000.0) as i64 + 1000),
    )?;
    fx.berkas(
        "class/hwmon/hwmon0/fan1_input",
        &format!("{}\n", KIPAS_MAKS_RPM),
    )?;
    fx.berkas(
        "class/hwmon/hwmon0/fan2_input",
        &format!("{}\n", KIPAS_MAKS_RPM + 1),
    )?;
    fx.berkas(
        "class/hwmon/hwmon0/in0_input",
        &format!("{}\n", (TEGANGAN_MAKS_V * 1000.0) as i64),
    )?;
    fx.berkas(
        "class/hwmon/hwmon0/in1_input",
        &format!("{}\n", (TEGANGAN_MAKS_V * 1000.0) as i64 + 1),
    )?;

    let s = ambil_sensor(&fx.akar)?;
    let suhu = daftar(&s.temperatures, "suhu")?;
    assert_eq!(suhu.len(), 4);
    assert_eq!(
        ambil(suhu, 0, "suhu")?.celsius.value().copied(),
        Some(SUHU_MIN_C)
    );
    assert_eq!(
        ambil(suhu, 1, "suhu")?.celsius.value().copied(),
        Some(SUHU_MAKS_C)
    );
    assert!(absen(&ambil(suhu, 2, "suhu")?.celsius).contains("mustahil"));
    assert!(absen(&ambil(suhu, 3, "suhu")?.celsius).contains("mustahil"));

    let kipas = daftar(&s.fans, "kipas")?;
    assert_eq!(
        ambil(kipas, 0, "kipas")?.rpm.value().copied(),
        Some(KIPAS_MAKS_RPM)
    );
    assert!(absen(&ambil(kipas, 1, "kipas")?.rpm).contains("mustahil"));

    let tegangan = daftar(&s.voltages, "tegangan")?;
    assert_eq!(
        ambil(tegangan, 0, "tegangan")?.volts.value().copied(),
        Some(TEGANGAN_MAKS_V)
    );
    assert!(absen(&ambil(tegangan, 1, "tegangan")?.volts).contains("mustahil"));
    Ok(())
}

#[test]
fn berkas_rusak_tidak_panic() -> Result<(), Galat> {
    let fx = Pohon::baru("rusak")?;
    fx.berkas("class/hwmon/hwmon0/name", "coretemp\n")?;
    fx.berkas("class/hwmon/hwmon0/temp1_input", "bukan angka\n")?;
    fx.berkas("class/hwmon/hwmon0/temp2_input", "\n")?;
    fx.berkas("class/hwmon/hwmon0/fan1_input", "1e9\n")?;
    fx.berkas("class/hwmon/hwmon0/in0_input", "NaN\n")?;
    // Berkas yang bukan medan sensor diabaikan.
    fx.berkas("class/hwmon/hwmon0/temp1_max", "100000\n")?;
    fx.berkas("class/hwmon/hwmon0/uevent", "OF_NAME=coretemp\n")?;

    let s = ambil_sensor(&fx.akar)?;
    let suhu = daftar(&s.temperatures, "suhu")?;
    assert_eq!(suhu.len(), 2, "hanya temp*_input yang jadi bacaan");
    let t1 = absen(&ambil(suhu, 0, "suhu")?.celsius);
    assert!(t1.contains("bukan angka"), "{t1}");
    let t2 = absen(&ambil(suhu, 1, "suhu")?.celsius);
    assert!(t2.contains("kosong"), "{t2}");
    let k1 = absen(&ambil(daftar(&s.fans, "kipas")?, 0, "kipas")?.rpm);
    assert!(k1.contains("bukan bilangan bulat"), "{k1}");
    let v1 = absen(&ambil(daftar(&s.voltages, "tegangan")?, 0, "tegangan")?.volts);
    assert!(v1.contains("berhingga"), "{v1}");
    Ok(())
}

#[test]
fn throttling_thermal_dari_thermal_throttle() -> Result<(), Galat> {
    // Semua penghitung nol: bukan throttling, bukan tidak tersedia.
    let fx = Pohon::baru("throttle-nol")?;
    fx.berkas("class/hwmon/hwmon0/name", "coretemp\n")?;
    fx.berkas("class/hwmon/hwmon0/temp1_input", "40000\n")?;
    fx.berkas(
        "devices/system/cpu/cpu0/thermal_throttle/core_throttle_count",
        "0\n",
    )?;
    fx.berkas(
        "devices/system/cpu/cpu0/thermal_throttle/package_throttle_count",
        "0\n",
    )?;
    let s = ambil_sensor(&fx.akar)?;
    assert_eq!(s.throttling.value().copied(), Some(false));
    assert_eq!(s.throttling.quality(), Some(Quality::Reported));

    // package_throttle_count bukan nol: throttling.
    let fx = Pohon::baru("throttle-ya")?;
    fx.berkas("class/hwmon/hwmon0/name", "coretemp\n")?;
    fx.berkas("class/hwmon/hwmon0/temp1_input", "40000\n")?;
    fx.berkas(
        "devices/system/cpu/cpu0/thermal_throttle/core_throttle_count",
        "0\n",
    )?;
    fx.berkas(
        "devices/system/cpu/cpu0/thermal_throttle/package_throttle_count",
        "2\n",
    )?;
    let s = ambil_sensor(&fx.akar)?;
    assert_eq!(s.throttling.value().copied(), Some(true));

    // Folder thermal_throttle tidak ada: tidak tersedia dengan alasan.
    let fx = Pohon::baru("throttle-tidak-ada")?;
    fx.berkas("class/hwmon/hwmon0/name", "coretemp\n")?;
    fx.berkas("class/hwmon/hwmon0/temp1_input", "40000\n")?;
    fx.folder("devices/system/cpu/cpu0")?;
    let s = ambil_sensor(&fx.akar)?;
    let alasan = absen(&s.throttling);
    assert!(alasan.contains("thermal_throttle"), "{alasan}");

    // Berkas ada tetapi isinya rusak: tidak tersedia dengan alasan.
    let fx = Pohon::baru("throttle-rusak")?;
    fx.berkas("class/hwmon/hwmon0/name", "coretemp\n")?;
    fx.berkas("class/hwmon/hwmon0/temp1_input", "40000\n")?;
    fx.berkas(
        "devices/system/cpu/cpu0/thermal_throttle/core_throttle_count",
        "bukan angka\n",
    )?;
    let s = ambil_sensor(&fx.akar)?;
    assert!(absen(&s.throttling).contains("tidak terbaca"));
    Ok(())
}

#[test]
fn tanpa_hwmon_menjadi_galat() {
    let Ok(fx) = Pohon::baru("kosong") else {
        panic!("pohon sementara gagal dibuat");
    };
    let Err(galat) = cadiag_sensors::sysfs(&fx.akar) else {
        panic!("tanpa /sys/class/hwmon harus galat");
    };
    assert!(galat.as_str().contains("hwmon"), "{}", galat.as_str());

    // Folder hwmon ada tetapi tanpa satu pun chip.
    let fx2 = Pohon::baru("hwmon-kosong");
    let Ok(fx2) = fx2 else {
        panic!("pohon sementara gagal dibuat");
    };
    let Ok(()) = std::fs::create_dir_all(fx2.akar.join("class/hwmon")) else {
        panic!("folder hwmon gagal dibuat");
    };
    let Err(galat) = cadiag_sensors::sysfs(&fx2.akar) else {
        panic!("hwmon tanpa chip harus galat");
    };
    assert!(
        galat.as_str().contains("tidak ada chip hwmon"),
        "{}",
        galat.as_str()
    );
}

#[test]
fn chip_tanpa_berkas_sensor_tidak_mengarang() -> Result<(), Galat> {
    let fx = Pohon::baru("tanpa-sensor")?;
    fx.berkas("class/hwmon/hwmon0/name", "nvme\n")?;
    fx.berkas("class/hwmon/hwmon0/uevent", "DRIVER=nvme\n")?;

    let s = ambil_sensor(&fx.akar)?;
    let suhu = absen(&s.temperatures);
    assert!(suhu.contains("temp*_input"), "{suhu}");
    let kipas = absen(&s.fans);
    assert!(kipas.contains("fan*_input"), "{kipas}");
    let tegangan = absen(&s.voltages);
    assert!(tegangan.contains("in*_input"), "{tegangan}");
    let th = absen(&s.throttling);
    assert!(
        th.contains("throttling") || th.contains("thermal_throttle"),
        "{th}"
    );
    Ok(())
}

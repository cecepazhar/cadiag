//! Bagian baterai dan daya (FR-05): kapasitas desain dan penuh, keausan,
//! siklus, nama, dan laju daya.
//!
//! Nilai mentah berasal dari platform: `IOCTL_BATTERY_*` di Windows dan
//! `/sys/class/power_supply` di Linux. Semua bacaan hanya membaca.
//!
//! Aturan yang dijaga modul ini:
//!
//! - Keausan `(1 - penuh / desain) * 100` boleh negatif bila kapasitas penuh
//!   melebihi kapasitas desain; nilainya tidak dipotong ke nol.
//! - Siklus `0` berarti firmware tidak melaporkan jumlah siklus, jadi medan
//!   itu `tidak tersedia`, bukan nol.
//! - PC tanpa baterai dilaporkan `tidak ada baterai` (bagian tetap terbaca),
//!   bukan kegagalan probe.
//! - Bila ada lebih dari satu baterai, dilaporkan baterai dengan keausan
//!   tertinggi; lihat `docs/CATATAN-KEPUTUSAN.md` di repo privat.

use std::path::Path;

use cadiag_model::{Battery, Reason, Value};

use crate::nilai::{alasan, sumber};

/// Alasan baku saat PC tidak punya baterai.
pub const ALASAN_TIDAK_ADA: &str = "tidak ada baterai pada PC ini";

/// Sumber medan keausan (turunan).
pub const SUMBER_KEAUSAN: &str = "turunan (1 - kapasitas penuh / kapasitas desain) x 100";

/// Bacaan mentah satu baterai dari platform.
///
/// Semua medan opsional; yang tidak dilaporkan perangkat tetap `None` dan
/// disusun menjadi [`Value::Absent`] dengan alasan.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MentahBaterai {
    /// Nama perangkat baterai.
    pub nama: Option<String>,
    /// Kapasitas desain seperti dilaporkan (mWh, atau satuan relatif bila
    /// `kapasitas_relatif` benar).
    pub design: Option<u64>,
    /// Kapasitas penuh sekarang (mWh, atau satuan relatif).
    pub full: Option<u64>,
    /// Jumlah siklus; 0 dianggap tidak dilaporkan.
    pub cycles: Option<u32>,
    /// Laju daya dalam mW; positif mengisi, negatif mengosongkan.
    pub power_rate_mw: Option<i64>,
    /// Benar bila firmware menyatakan kapasitas relatif, bukan mWh.
    pub kapasitas_relatif: bool,
    /// Alasan kueri informasi gagal, bila ada.
    pub alasan_info: Option<String>,
    /// Alasan laju daya tidak tersedia, bila ada.
    pub alasan_laju: Option<String>,
}

/// Keausan persen: `(1 - penuh / desain) * 100`, dibulatkan dua desimal.
///
/// Negatif bila kapasitas penuh melebihi kapasitas desain. `None` bila
/// kapasitas desain nol (tidak bisa dibagi).
pub fn keausan(design: u64, full: u64) -> Option<f64> {
    if design == 0 {
        return None;
    }
    let mentah = (1.0 - full as f64 / design as f64) * 100.0;
    Some((mentah * 100.0).round() / 100.0)
}

/// Laju daya (mW) dari medan `BATTERY_STATUS`.
///
/// `BATTERY_UNKNOWN_RATE` (`i32::MIN`), buffer nol seluruhnya, atau nilai di
/// luar jangkauan dilaporkan sebagai alasan, bukan angka.
pub fn laju_dari_status(
    power_state: u32,
    capacity: u32,
    voltage: u32,
    rate: i32,
) -> Result<i64, &'static str> {
    if rate == i32::MIN {
        return Err("driver tidak melaporkan laju daya (BATTERY_UNKNOWN_RATE)");
    }
    if power_state == 0 && capacity == 0 && voltage == 0 && rate == 0 {
        return Err("driver mengembalikan status daya kosong (nol semua); laju tidak dilaporkan");
    }
    Ok(i64::from(rate))
}

/// Jumlah medan yang terisi; dipakai memilih baterai bila tidak ada keausan.
fn terisi(m: &MentahBaterai) -> u8 {
    let mut n = 0;
    if m.nama.is_some() {
        n += 1;
    }
    if m.design.is_some() {
        n += 1;
    }
    if m.full.is_some() {
        n += 1;
    }
    if m.cycles.is_some() {
        n += 1;
    }
    if m.power_rate_mw.is_some() {
        n += 1;
    }
    n
}

/// Keausan mentah satu baterai, bila kedua kapasitas ada dan bermakna.
fn keausan_mentah(m: &MentahBaterai) -> Option<f64> {
    match (m.design, m.full) {
        (Some(d), Some(f)) if d > 0 && f > 0 => keausan(d, f),
        _ => None,
    }
}

/// Benar bila `a` lebih layak dilaporkan daripada `b`: keausan tertinggi
/// lebih dulu; bila keduanya tanpa keausan, medan terbanyak; seri: yang awal.
fn lebih_berat(a: &MentahBaterai, b: &MentahBaterai) -> bool {
    match (keausan_mentah(a), keausan_mentah(b)) {
        (Some(x), Some(y)) => x.total_cmp(&y) == std::cmp::Ordering::Greater,
        (Some(_), None) => true,
        (None, Some(_)) => false,
        (None, None) => terisi(a) > terisi(b),
    }
}

/// Baterai tanpa medan terbaca: PC tidak punya baterai.
fn tanpa_baterai() -> Battery {
    let reason = alasan(ALASAN_TIDAK_ADA);
    Battery {
        name: Value::absent(reason.clone()),
        design_mwh: Value::absent(reason.clone()),
        full_mwh: Value::absent(reason.clone()),
        wear_percent: Value::absent(reason.clone()),
        cycles: Value::absent(reason.clone()),
        power_rate_mw: Value::absent(reason),
    }
}

/// Sumber nama baterai menurut platform.
fn sumber_nama() -> &'static str {
    if cfg!(windows) {
        "IOCTL_BATTERY_QUERY_INFORMATION (BatteryDeviceName)"
    } else if cfg!(target_os = "linux") {
        "sysfs power_supply model_name"
    } else {
        "platform belum didukung"
    }
}

/// Sumber kapasitas dan siklus menurut platform.
fn sumber_info() -> &'static str {
    if cfg!(windows) {
        "IOCTL_BATTERY_QUERY_INFORMATION (BATTERY_INFORMATION)"
    } else if cfg!(target_os = "linux") {
        "sysfs power_supply energy_* / charge_*"
    } else {
        "platform belum didukung"
    }
}

/// Sumber laju daya menurut platform.
fn sumber_laju() -> &'static str {
    if cfg!(windows) {
        "IOCTL_BATTERY_QUERY_STATUS (BATTERY_STATUS.Rate)"
    } else if cfg!(target_os = "linux") {
        "sysfs power_supply power_now / current_now"
    } else {
        "platform belum didukung"
    }
}

/// Alasan baku medan yang tidak dilaporkan perangkat.
fn alasan_info(m: &MentahBaterai, bawaan: &str) -> Reason {
    match &m.alasan_info {
        Some(teks) => alasan(format!("{bawaan}: {teks}")),
        None => alasan(bawaan),
    }
}

/// Menyusun satu [`Battery`] dari bacaan mentah satu baterai.
fn ke_battery(m: &MentahBaterai) -> Battery {
    let name = match m.nama.as_deref().map(str::trim) {
        Some(n) if !n.is_empty() => Value::reported(n.to_string(), sumber(sumber_nama())),
        _ => Value::absent(alasan_info(m, "perangkat baterai tidak melaporkan nama")),
    };

    let design_mwh = if m.kapasitas_relatif {
        Value::absent(alasan(
            "kapasitas baterai dilaporkan relatif oleh firmware, bukan mWh",
        ))
    } else {
        match m.design {
            Some(d) if d > 0 => Value::reported(d, sumber(sumber_info())),
            Some(_) => Value::absent(alasan_info(
                m,
                "kapasitas desain dilaporkan 0 oleh firmware",
            )),
            None => Value::absent(alasan_info(
                m,
                "kapasitas desain tidak dilaporkan perangkat baterai",
            )),
        }
    };

    let full_mwh = if m.kapasitas_relatif {
        Value::absent(alasan(
            "kapasitas baterai dilaporkan relatif oleh firmware, bukan mWh",
        ))
    } else {
        match m.full {
            Some(f) if f > 0 => Value::reported(f, sumber(sumber_info())),
            Some(_) => Value::absent(alasan_info(m, "kapasitas penuh dilaporkan 0 oleh firmware")),
            None => Value::absent(alasan_info(
                m,
                "kapasitas penuh tidak dilaporkan perangkat baterai",
            )),
        }
    };

    // Keausan tetap bisa dihitung dalam satuan relatif karena rasionya tanpa
    // dimensi; asal kedua kapasitas > 0.
    let wear_percent = match keausan_mentah(m) {
        Some(w) => Value::estimated(w, sumber(SUMBER_KEAUSAN)),
        None => Value::absent(alasan_info(
            m,
            "keausan butuh kapasitas desain dan kapasitas penuh yang bukan nol",
        )),
    };

    let cycles = match m.cycles {
        Some(c) if c > 0 => Value::reported(c, sumber(sumber_info())),
        Some(_) => Value::absent(alasan("siklus 0 dianggap tidak dilaporkan oleh firmware")),
        None => Value::absent(alasan_info(
            m,
            "jumlah siklus tidak dilaporkan perangkat baterai",
        )),
    };

    let power_rate_mw = match m.power_rate_mw {
        Some(rate) => Value::reported(rate, sumber(sumber_laju())),
        None => match &m.alasan_laju {
            Some(teks) => Value::absent(alasan(teks.clone())),
            None => Value::absent(alasan_info(
                m,
                "laju daya tidak dilaporkan perangkat baterai",
            )),
        },
    };

    Battery {
        name,
        design_mwh,
        full_mwh,
        wear_percent,
        cycles,
        power_rate_mw,
    }
}

/// Memilih baterai yang dilaporkan dari daftar mentah.
fn pilih(daftar: &[MentahBaterai]) -> Option<&MentahBaterai> {
    let mut terbaik: Option<&MentahBaterai> = None;
    for m in daftar {
        match terbaik {
            Some(t) if !lebih_berat(m, t) => {}
            _ => terbaik = Some(m),
        }
    }
    terbaik
}

/// Menyusun bagian baterai dari semua bacaan mentah platform.
///
/// Daftar kosong berarti PC tidak punya baterai: semua medan `Absent` dengan
/// alasan [`ALASAN_TIDAK_ADA`], bukan galat. Lebih dari satu baterai: dipilih
/// yang keausannya tertinggi.
pub fn dari_daftar(daftar: &[MentahBaterai]) -> Battery {
    match pilih(daftar) {
        Some(m) => ke_battery(m),
        None => tanpa_baterai(),
    }
}

/// Membaca bagian baterai dari platform.
pub fn baca_baterai() -> Result<Battery, Reason> {
    let daftar = crate::plat::baterai()?;
    Ok(dari_daftar(&daftar))
}

// ---------------------------------------------------------------------------
// Pohon sysfs `power_supply` (dipakai backend Linux, bisa diuji lewat fixture)
// ---------------------------------------------------------------------------

/// Mengubah muatan (µAh) dan tegangan (µV) menjadi mWh, dibulatkan terdekat.
fn mwh_dari_muatan(ua: u64, uv: u64) -> u64 {
    let p = u128::from(ua) * u128::from(uv);
    let mwh = (p + 500_000_000) / 1_000_000_000;
    u64::try_from(mwh).unwrap_or(u64::MAX)
}

/// Laju daya (mW) dari arus (µA, bertanda) dan tegangan (µV).
fn mw_dari_arus(ua: i64, uv: u64) -> i64 {
    let p = i128::from(ua) * i128::from(uv) / 1_000_000_000;
    i64::try_from(p).unwrap_or(if p < 0 { i64::MIN } else { i64::MAX })
}

/// Isi teks satu berkas sysfs tanpa spasi tepi.
fn baca_teks(path: &Path) -> Option<String> {
    let teks = std::fs::read_to_string(path).ok()?;
    let teks = teks.trim().to_string();
    (!teks.is_empty()).then_some(teks)
}

/// Isi angka satu berkas sysfs.
fn baca_angka<T: std::str::FromStr>(path: &Path) -> Option<T> {
    baca_teks(path)?.parse().ok()
}

/// Kapasitas mWh dari `energy_*` (µWh) atau `charge_*` (µAh) x tegangan (µV).
fn energi_mwh(energi: &Path, muatan: &Path, voltase: Option<u64>) -> Option<u64> {
    if let Some(uw) = baca_angka::<u64>(energi) {
        return Some(uw / 1000);
    }
    let ua = baca_angka::<u64>(muatan)?;
    let uv = voltase?;
    Some(mwh_dari_muatan(ua, uv))
}

/// Satu baterai dari satu folder `/sys/class/power_supply/<nama>`.
fn baterai_sysfs(dir: &Path) -> MentahBaterai {
    let nama = baca_teks(&dir.join("model_name")).or_else(|| {
        dir.file_name()
            .map(|n| n.to_string_lossy().to_string())
            .filter(|n| !n.trim().is_empty())
    });
    let voltase_desain = baca_angka::<u64>(&dir.join("voltage_min_design"));
    let voltase_sekarang = baca_angka::<u64>(&dir.join("voltage_now"));

    let design = energi_mwh(
        &dir.join("energy_full_design"),
        &dir.join("charge_full_design"),
        voltase_desain.or(voltase_sekarang),
    );
    let full = energi_mwh(
        &dir.join("energy_full"),
        &dir.join("charge_full"),
        voltase_desain.or(voltase_sekarang),
    );
    let cycles = baca_angka::<u32>(&dir.join("cycle_count"));

    let (power_rate_mw, alasan_laju) = match baca_angka::<i64>(&dir.join("power_now")) {
        Some(uw) => (Some(uw / 1000), None),
        None => match (
            baca_angka::<i64>(&dir.join("current_now")),
            voltase_sekarang,
        ) {
            (Some(ua), Some(uv)) => (Some(mw_dari_arus(ua, uv)), None),
            _ => (
                None,
                Some(
                    "berkas power_now maupun current_now (dengan voltage_now) tidak tersedia"
                        .to_string(),
                ),
            ),
        },
    };

    MentahBaterai {
        nama,
        design,
        full,
        cycles,
        power_rate_mw,
        kapasitas_relatif: false,
        alasan_info: None,
        alasan_laju,
    }
}

/// Semua baterai di bawah satu pohon `power_supply` (`type` = `Battery`).
///
/// Dipakai backend Linux dengan `/sys/class/power_supply` dan uji fixture
/// dengan folder tiruan. Folder yang tidak terbaca menjadi galat; folder tanpa
/// entri baterai menjadi daftar kosong (PC tanpa baterai).
pub fn sysfs(akar: &Path) -> Result<Vec<MentahBaterai>, Reason> {
    let entri = std::fs::read_dir(akar)
        .map_err(|e| alasan(format!("{} tidak terbaca: {e}", akar.display())))?;
    let mut folder: Vec<std::path::PathBuf> = entri
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    folder.sort();
    let mut hasil = Vec::new();
    for dir in folder {
        let tipe = match baca_teks(&dir.join("type")) {
            Some(t) => t,
            None => {
                return Err(alasan(format!(
                    "berkas type di {} tidak terbaca; jenis power_supply tidak bisa dikenali",
                    dir.display()
                )));
            }
        };
        if !tipe.eq_ignore_ascii_case("battery") {
            continue;
        }
        hasil.push(baterai_sysfs(&dir));
    }
    Ok(hasil)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mentah(nama: &str, design: u64, full: u64, cycles: u32) -> MentahBaterai {
        MentahBaterai {
            nama: Some(nama.to_string()),
            design: Some(design),
            full: Some(full),
            cycles: Some(cycles),
            power_rate_mw: Some(-12_000),
            ..MentahBaterai::default()
        }
    }

    #[test]
    fn keausan_negatif_bila_penuh_melebihi_desain() {
        let w = keausan(50_000, 52_500).unwrap_or_else(|| panic!("keausan harus terhitung"));
        assert!((w - (-5.0)).abs() < 1e-9, "keausan: {w}");
        let b = dari_daftar(&[mentah("UJI", 50_000, 52_500, 10)]);
        let nilai = b.wear_percent.value().copied().unwrap_or(0.0);
        assert!(nilai < 0.0, "keausan negatif harus dipertahankan: {nilai}");
        assert!(b.wear_percent.value().is_some());
    }

    #[test]
    fn keausan_desain_nol_tidak_terhitung() {
        assert_eq!(keausan(0, 50_000), None);
        let b = dari_daftar(&[mentah("UJI", 0, 50_000, 10)]);
        assert!(b.wear_percent.value().is_none());
        assert!(b.design_mwh.value().is_none());
    }

    #[test]
    fn siklus_nol_dianggap_tidak_dilaporkan() {
        let b = dari_daftar(&[mentah("UJI", 50_000, 45_000, 0)]);
        assert!(b.cycles.value().is_none());
        let alasan_teks = match &b.cycles {
            Value::Absent { reason } => reason.as_str().to_string(),
            Value::Present { .. } => String::new(),
        };
        assert!(alasan_teks.contains("siklus 0"), "{alasan_teks}");
        // Siklus yang dilaporkan tetap muncul.
        let c = dari_daftar(&[mentah("UJI", 50_000, 45_000, 719)]);
        assert_eq!(c.cycles.value().copied(), Some(719));
    }

    #[test]
    fn dua_baterai_dilaporkan_yang_keausannya_tertinggi() {
        let a = mentah("BAT0", 24_000, 22_800, 50); // aus 5%
        let b = mentah("BAT1", 72_000, 43_200, 300); // aus 40%
        for urutan in [vec![a.clone(), b.clone()], vec![b.clone(), a.clone()]] {
            let hasil = dari_daftar(&urutan);
            assert_eq!(
                hasil.name.value().map(String::as_str),
                Some("BAT1"),
                "baterai paling aus yang dilaporkan"
            );
            let w = hasil.wear_percent.value().copied().unwrap_or(0.0);
            assert!((w - 40.0).abs() < 1e-9, "keausan: {w}");
        }
    }

    #[test]
    fn tanpa_baterai_bukan_galat() {
        let b = dari_daftar(&[]);
        assert!(b.name.value().is_none());
        assert!(b.design_mwh.value().is_none());
        assert!(b.wear_percent.value().is_none());
        let alasan_teks = match &b.wear_percent {
            Value::Absent { reason } => reason.as_str().to_string(),
            Value::Present { .. } => String::new(),
        };
        assert!(alasan_teks.contains("tidak ada baterai"), "{alasan_teks}");
        assert_eq!(ALASAN_TIDAK_ADA, "tidak ada baterai pada PC ini");
    }

    #[test]
    fn kapasitas_relatif_tidak_disebut_mwh_tapi_keausan_tetap_dihitung() {
        let m = MentahBaterai {
            nama: Some("REL".to_string()),
            design: Some(100),
            full: Some(80),
            kapasitas_relatif: true,
            ..MentahBaterai::default()
        };
        let b = dari_daftar(&[m]);
        assert!(b.design_mwh.value().is_none());
        assert!(b.full_mwh.value().is_none());
        let w = b.wear_percent.value().copied().unwrap_or(0.0);
        assert!((w - 20.0).abs() < 1e-9, "keausan relatif: {w}");
    }

    #[test]
    fn laju_daya_dari_status_menolak_buffer_nol_dan_tak_diketahui() {
        assert_eq!(laju_dari_status(1, 35_700, 16_855, 0), Ok(0));
        assert_eq!(laju_dari_status(2, 30_000, 15_000, -8_500), Ok(-8_500));
        assert!(laju_dari_status(0, 0, 0, 0).is_err());
        assert!(laju_dari_status(1, 30_000, 15_000, i32::MIN).is_err());
        let b = dari_daftar(&[MentahBaterai {
            nama: Some("UJI".to_string()),
            power_rate_mw: None,
            alasan_laju: Some("driver mengembalikan status daya kosong".to_string()),
            ..MentahBaterai::default()
        }]);
        assert!(b.power_rate_mw.value().is_none());
    }

    /// Folder fixture sementara; dihapus di akhir uji.
    struct Fixture {
        akar: std::path::PathBuf,
    }

    impl Fixture {
        fn baru(nama: &str) -> Result<Self, std::io::Error> {
            let akar = std::env::temp_dir().join(format!(
                "cadiag-baterai-{}-{}",
                std::process::id(),
                nama
            ));
            let _ = std::fs::remove_dir_all(&akar);
            std::fs::create_dir_all(&akar)?;
            Ok(Fixture { akar })
        }

        fn baterai(&self, nama: &str, berkas: &[(&str, &str)]) -> Result<(), std::io::Error> {
            let dir = self.akar.join(nama);
            std::fs::create_dir_all(&dir)?;
            for (berkas_nama, isi) in berkas {
                std::fs::write(dir.join(berkas_nama), isi)?;
            }
            Ok(())
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.akar);
        }
    }

    #[test]
    fn sysfs_fixture_dua_baterai_dan_adaptor_listrik() -> Result<(), Box<dyn std::error::Error>> {
        let fx = Fixture::baru("dua")?;
        // Adaptor listrik bukan baterai; harus dilewati.
        fx.baterai("AC", &[("type", "Mains\n"), ("online", "1\n")])?;
        // BAT0: energi langsung (µWh), siklus 0, laju negatif.
        fx.baterai(
            "BAT0",
            &[
                ("type", "Battery\n"),
                ("model_name", "UJI-ENERGI\n"),
                ("energy_full_design", "50000000\n"),
                ("energy_full", "47500000\n"),
                ("power_now", "-9000000\n"),
                ("voltage_now", "16000000\n"),
                ("cycle_count", "0\n"),
            ],
        )?;
        // BAT1: muatan (µAh) x tegangan desain (µV), siklus dilaporkan.
        fx.baterai(
            "BAT1",
            &[
                ("type", "Battery\n"),
                ("model_name", "UJI-MUATAN\n"),
                ("charge_full_design", "3000000\n"),
                ("charge_full", "1800000\n"),
                ("voltage_min_design", "15000000\n"),
                ("current_now", "-1000000\n"),
                ("voltage_now", "15000000\n"),
                ("cycle_count", "12\n"),
            ],
        )?;

        let daftar = sysfs(&fx.akar).unwrap_or_else(|e| panic!("sysfs fixture: {e}"));
        assert_eq!(daftar.len(), 2, "hanya baterai yang diambil");
        let a = daftar.first().ok_or("BAT0 tidak ada")?;
        assert_eq!(a.nama.as_deref(), Some("UJI-ENERGI"));
        assert_eq!(a.design, Some(50_000));
        assert_eq!(a.full, Some(47_500));
        assert_eq!(a.cycles, Some(0));
        assert_eq!(a.power_rate_mw, Some(-9_000));
        let b = daftar.get(1).ok_or("BAT1 tidak ada")?;
        assert_eq!(b.nama.as_deref(), Some("UJI-MUATAN"));
        assert_eq!(b.design, Some(45_000));
        assert_eq!(b.full, Some(27_000));
        assert_eq!(b.power_rate_mw, Some(-15_000));

        let hasil = dari_daftar(&daftar);
        assert_eq!(hasil.name.value().map(String::as_str), Some("UJI-MUATAN"));
        assert_eq!(hasil.cycles.value().copied(), Some(12));
        let w = hasil.wear_percent.value().copied().unwrap_or(0.0);
        assert!((w - 40.0).abs() < 1e-9, "keausan BAT1: {w}");
        Ok(())
    }

    #[test]
    fn sysfs_fixture_tanpa_baterai_menjadi_daftar_kosong() -> Result<(), Box<dyn std::error::Error>>
    {
        let fx = Fixture::baru("kosong")?;
        fx.baterai("AC", &[("type", "Mains\n")])?;
        let daftar = sysfs(&fx.akar).unwrap_or_else(|e| panic!("sysfs fixture: {e}"));
        assert!(daftar.is_empty());
        let hasil = dari_daftar(&daftar);
        assert!(hasil.wear_percent.value().is_none());
        Ok(())
    }

    #[test]
    fn sysfs_fixture_baterai_rusak_tidak_panic() -> Result<(), Box<dyn std::error::Error>> {
        let fx = Fixture::baru("rusak")?;
        fx.baterai(
            "BAT0",
            &[
                ("type", "Battery\n"),
                ("energy_full_design", "bukan angka\n"),
                ("energy_full", "\n"),
                ("cycle_count", "-3\n"),
            ],
        )?;
        let daftar = sysfs(&fx.akar).unwrap_or_else(|e| panic!("sysfs fixture: {e}"));
        let m = daftar.first().ok_or("BAT0 tidak ada")?;
        assert!(m.design.is_none());
        assert!(m.full.is_none());
        assert!(m.cycles.is_none());
        assert!(m.power_rate_mw.is_none());
        let hasil = dari_daftar(&daftar);
        assert!(hasil.wear_percent.value().is_none());
        assert!(hasil.name.value().is_some(), "nama dari folder sysfs");
        Ok(())
    }

    #[test]
    fn sysfs_folder_tanpa_type_menjadi_galat() -> Result<(), Box<dyn std::error::Error>> {
        let fx = Fixture::baru("tanpa-type")?;
        fx.baterai("BAT0", &[])?;
        let hasil = sysfs(&fx.akar);
        let Err(galat) = hasil else {
            panic!("type tidak terbaca tidak boleh menjadi daftar kosong");
        };
        assert!(galat.as_str().contains("type"), "{}", galat.as_str());
        Ok(())
    }

    #[test]
    fn sysfs_folder_tidak_ada_menjadi_galat() {
        let hilang = std::env::temp_dir().join("cadiag-baterai-tidak-ada-xyz");
        let _ = std::fs::remove_dir_all(&hilang);
        assert!(sysfs(&hilang).is_err());
    }
}

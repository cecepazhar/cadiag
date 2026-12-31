//! Bagian software (FR-09): aplikasi terpasang, driver, dan update tertunda.
//!
//! Sumber data:
//!
//! - Windows: registry `Uninstall` 64-bit
//!   (`...\CurrentVersion\Uninstall`), 32-bit
//!   (`...\WOW6432Node\...\Uninstall`), dan per pengguna
//!   (`HKCU\...\Uninstall`); driver dari registry `Control\Class`; update
//!   tertunda berupa penanda restart Windows Update dan CBS.
//! - Linux: dpkg (`/var/lib/dpkg/status`) dan RPM (`rpmdb.sqlite`); driver
//!   berupa modul kernel (`/proc/modules` dan `/sys/module/<nama>/version`).
//!
//! Aturan yang dijaga modul ini:
//!
//! - `Win32_Product` tidak pernah dipakai: kelas WMI itu dapat memicu
//!   perbaikan MSI. Kunci produk (`DigitalProductId` dan sejenisnya) tidak
//!   pernah dibaca.
//! - Entri tanpa nama tidak dilaporkan. Entri komponen sistem
//!   (`SystemComponent` = 1), update/hotfix (`ReleaseType`), dan entri anak
//!   (`ParentKeyName`) bukan aplikasi terpasang sehingga disaring.
//! - Daftar aplikasi dan driver diurutkan menurut nama tanpa peka huruf besar,
//!   lalu versi, lalu pembuat.
//! - Daftar kosong aplikasi atau driver menjadi `tidak tersedia` dengan alasan.
//!   Daftar update tertunda kosong adalah keadaan sah: tidak ada penanda
//!   restart yang terbaca.

use cadiag_model::{PendingUpdate, Reason, Software, SoftwareEntry, Value};

use crate::nilai::{alasan, sumber};
use crate::plat;

/// Judul update tertunda: Windows Update menunggu restart.
pub const JUDUL_RESTART_WU: &str = "Restart tertunda: pembaruan Windows menunggu dipasang";
/// Judul update tertunda: konfigurasi komponen Windows (CBS) menunggu restart.
pub const JUDUL_RESTART_CBS: &str =
    "Restart tertunda: konfigurasi komponen Windows menunggu diselesaikan";
/// Jenis update untuk penanda restart.
pub const JENIS_RESTART: &str = "update";

/// Bacaan mentah satu aplikasi terpasang.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MentahAplikasi {
    /// Nama tampilan aplikasi.
    pub nama: String,
    /// Versi terpasang.
    pub versi: Option<String>,
    /// Pembuat.
    pub pembuat: Option<String>,
    /// `SystemComponent` bernilai 1 pada registry Windows.
    pub komponen_sistem: bool,
    /// `ReleaseType` registry Windows, misalnya `Update` atau `Hotfix`.
    pub release_type: Option<String>,
    /// `ParentKeyName` registry Windows untuk entri anak (patch).
    pub parent_key: Option<String>,
}

/// Bacaan mentah satu entri driver atau aplikasi tanpa penanda saringan.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MentahEntri {
    /// Nama entri.
    pub nama: Option<String>,
    /// Versi.
    pub versi: Option<String>,
    /// Pembuat.
    pub pembuat: Option<String>,
}

// ---------------------------------------------------------------------------
// Penyaring dan pengurai murni (diuji tanpa platform)
// ---------------------------------------------------------------------------

/// Benar bila entri registry `Uninstall` adalah aplikasi terpasang.
///
/// Entri bernama kosong, komponen sistem, update/hotfix, dan entri anak
/// (`ParentKeyName`) bukan aplikasi yang dipasang pengguna.
pub fn aplikasi_terpakai(m: &MentahAplikasi) -> bool {
    if m.nama.trim().is_empty() {
        return false;
    }
    if m.komponen_sistem {
        return false;
    }
    if let Some(rt) = &m.release_type {
        let kecil = rt.to_ascii_lowercase();
        if kecil.contains("update") || kecil.contains("hotfix") {
            return false;
        }
    }
    if let Some(pk) = &m.parent_key
        && !pk.trim().is_empty()
    {
        return false;
    }
    true
}

/// Kunci urut: nama tanpa peka huruf besar, lalu versi, lalu pembuat.
fn kunci_urut(nama: &str, versi: Option<&str>, pembuat: Option<&str>) -> (String, String, String) {
    (
        nama.trim().to_lowercase(),
        versi.unwrap_or("").trim().to_string(),
        pembuat.unwrap_or("").trim().to_string(),
    )
}

/// Saring lalu urutkan aplikasi terpasang.
pub fn saring_aplikasi(daftar: &[MentahAplikasi]) -> Vec<MentahAplikasi> {
    let mut hasil: Vec<MentahAplikasi> = daftar
        .iter()
        .filter(|m| aplikasi_terpakai(m))
        .cloned()
        .collect();
    hasil.sort_by(|a, b| {
        kunci_urut(&a.nama, a.versi.as_deref(), a.pembuat.as_deref()).cmp(&kunci_urut(
            &b.nama,
            b.versi.as_deref(),
            b.pembuat.as_deref(),
        ))
    });
    hasil
}

/// Urutkan entri driver atau paket menurut nama, versi, lalu pembuat.
pub fn urutkan_entri(daftar: &[MentahEntri]) -> Vec<MentahEntri> {
    let mut hasil = daftar.to_vec();
    hasil.sort_by(|a, b| {
        kunci_urut(
            a.nama.as_deref().unwrap_or(""),
            a.versi.as_deref(),
            a.pembuat.as_deref(),
        )
        .cmp(&kunci_urut(
            b.nama.as_deref().unwrap_or(""),
            b.versi.as_deref(),
            b.pembuat.as_deref(),
        ))
    });
    hasil
}

/// Nama pembuat dari medan `Maintainer` dpkg: `Nama <surel>` menjadi `Nama`.
pub fn pembuat_dari_maintainer(teks: &str) -> Option<String> {
    let nama = match teks.split_once('<') {
        Some((nama, _)) => nama.trim(),
        None => teks.trim(),
    };
    (!nama.is_empty()).then(|| nama.to_string())
}

/// Uraian isi berkas `/var/lib/dpkg/status` menjadi aplikasi terpasang.
///
/// Hanya paket berstatus `install ok installed` yang diambil. Baris lanjutan
/// (berawalan spasi atau tab) diabaikan karena bukan medan yang dibaca.
pub fn urai_dpkg(teks: &str) -> Vec<MentahAplikasi> {
    let mut hasil = Vec::new();
    let mut paket: Option<String> = None;
    let mut versi: Option<String> = None;
    let mut pembuat: Option<String> = None;
    let mut terpasang = false;

    fn selesai(
        hasil: &mut Vec<MentahAplikasi>,
        paket: &mut Option<String>,
        versi: &mut Option<String>,
        pembuat: &mut Option<String>,
        terpasang: &mut bool,
    ) {
        if *terpasang && let Some(nama) = paket.take() {
            hasil.push(MentahAplikasi {
                nama,
                versi: versi.take(),
                pembuat: pembuat.take(),
                komponen_sistem: false,
                release_type: None,
                parent_key: None,
            });
        }
        *paket = None;
        *versi = None;
        *pembuat = None;
        *terpasang = false;
    }

    for baris in teks.lines() {
        if baris.trim().is_empty() {
            selesai(
                &mut hasil,
                &mut paket,
                &mut versi,
                &mut pembuat,
                &mut terpasang,
            );
            continue;
        }
        if baris.starts_with(' ') || baris.starts_with('\t') {
            continue;
        }
        let Some((kunci, nilai)) = baris.split_once(':') else {
            continue;
        };
        let nilai = nilai.trim();
        match kunci {
            "Package" => paket = (!nilai.is_empty()).then(|| nilai.to_string()),
            "Status" => terpasang = nilai == "install ok installed",
            "Version" => versi = (!nilai.is_empty()).then(|| nilai.to_string()),
            "Maintainer" => pembuat = pembuat_dari_maintainer(nilai),
            _ => {}
        }
    }
    selesai(
        &mut hasil,
        &mut paket,
        &mut versi,
        &mut pembuat,
        &mut terpasang,
    );
    hasil
}

/// Update tertunda Windows dari penanda restart yang terbaca.
///
/// `tanda_wu`: kunci `WindowsUpdate\Auto Update\RebootRequired` ada.
/// `tanda_cbs`: kunci `Component Based Servicing\RebootPending` ada.
pub fn update_dari_tanda(tanda_wu: bool, tanda_cbs: bool) -> Vec<PendingUpdate> {
    let mut hasil = Vec::new();
    if tanda_wu {
        hasil.push(PendingUpdate {
            title: Value::reported(
                JUDUL_RESTART_WU.to_string(),
                sumber("registry WindowsUpdate\\Auto Update\\RebootRequired"),
            ),
            kind: Value::reported(
                JENIS_RESTART.to_string(),
                sumber("registry WindowsUpdate\\Auto Update\\RebootRequired"),
            ),
        });
    }
    if tanda_cbs {
        hasil.push(PendingUpdate {
            title: Value::reported(
                JUDUL_RESTART_CBS.to_string(),
                sumber("registry Component Based Servicing\\RebootPending"),
            ),
            kind: Value::reported(
                JENIS_RESTART.to_string(),
                sumber("registry Component Based Servicing\\RebootPending"),
            ),
        });
    }
    hasil
}

/// Gabungkan dua sumber daftar; gagal hanya bila keduanya gagal.
pub fn gabung_dua<T>(
    satu: Result<Vec<T>, Reason>,
    dua: Result<Vec<T>, Reason>,
) -> Result<Vec<T>, Reason> {
    match (satu, dua) {
        (Ok(mut a), Ok(b)) => {
            a.extend(b);
            Ok(a)
        }
        (Ok(a), Err(_)) => Ok(a),
        (Err(_), Ok(b)) => Ok(b),
        (Err(e), Err(_)) => Err(e),
    }
}

/// Aplikasi dari entri paket mentah (nama wajib ada).
pub fn aplikasi_dari_entri(e: MentahEntri) -> Option<MentahAplikasi> {
    let nama = e.nama?;
    Some(MentahAplikasi {
        nama,
        versi: e.versi,
        pembuat: e.pembuat,
        komponen_sistem: false,
        release_type: None,
        parent_key: None,
    })
}

// ---------------------------------------------------------------------------
// Penyusunan bagian
// ---------------------------------------------------------------------------

fn sumber_daftar_aplikasi() -> &'static str {
    if cfg!(windows) {
        "registry Uninstall 64-bit, WOW6432Node 32-bit, dan HKCU"
    } else if cfg!(target_os = "linux") {
        "dpkg (/var/lib/dpkg/status) dan RPM (rpmdb.sqlite)"
    } else {
        "platform belum didukung"
    }
}

fn sumber_versi_aplikasi() -> &'static str {
    if cfg!(windows) {
        "DisplayVersion registry Uninstall"
    } else if cfg!(target_os = "linux") {
        "Versi paket dari basis data paket OS"
    } else {
        "platform belum didukung"
    }
}

fn sumber_pembuat_aplikasi() -> &'static str {
    if cfg!(windows) {
        "Publisher registry Uninstall"
    } else if cfg!(target_os = "linux") {
        "Maintainer paket dpkg atau Vendor kepala RPM"
    } else {
        "platform belum didukung"
    }
}

fn sumber_daftar_driver() -> &'static str {
    if cfg!(windows) {
        "registry Control\\Class (DriverDesc)"
    } else if cfg!(target_os = "linux") {
        "/proc/modules"
    } else {
        "platform belum didukung"
    }
}

fn sumber_versi_driver() -> &'static str {
    if cfg!(windows) {
        "DriverVersion registry Control\\Class"
    } else if cfg!(target_os = "linux") {
        "/sys/module/<nama>/version"
    } else {
        "platform belum didukung"
    }
}

fn sumber_pembuat_driver() -> &'static str {
    if cfg!(windows) {
        "ProviderName registry Control\\Class"
    } else {
        "platform belum didukung"
    }
}

fn sumber_update() -> &'static str {
    if cfg!(windows) {
        "registry WindowsUpdate/Component Based Servicing (penanda restart)"
    } else {
        "platform belum didukung"
    }
}

/// Teks tidak kosong atau `None`.
fn teks_isi(nilai: Option<&str>) -> Option<&str> {
    let teks = nilai?.trim();
    (!teks.is_empty()).then_some(teks)
}

/// Satu entri aplikasi terpasang.
fn ke_aplikasi(m: &MentahAplikasi) -> SoftwareEntry {
    let name = Value::reported(m.nama.trim().to_string(), sumber(sumber_daftar_aplikasi()));
    let version = match teks_isi(m.versi.as_deref()) {
        Some(v) => Value::reported(v.to_string(), sumber(sumber_versi_aplikasi())),
        None => Value::absent(alasan("entri aplikasi tidak mencantumkan versi")),
    };
    let publisher = match teks_isi(m.pembuat.as_deref()) {
        Some(p) => Value::reported(p.to_string(), sumber(sumber_pembuat_aplikasi())),
        None => Value::absent(alasan("entri aplikasi tidak mencantumkan pembuat")),
    };
    SoftwareEntry {
        name,
        version,
        publisher,
    }
}

/// Satu entri driver.
fn ke_driver(m: &MentahEntri) -> SoftwareEntry {
    let name = match teks_isi(m.nama.as_deref()) {
        Some(n) => Value::reported(n.to_string(), sumber(sumber_daftar_driver())),
        None => Value::absent(alasan("entri driver tidak mencantumkan nama")),
    };
    let version = match teks_isi(m.versi.as_deref()) {
        Some(v) => Value::reported(v.to_string(), sumber(sumber_versi_driver())),
        None => Value::absent(alasan("entri driver tidak mencantumkan versi")),
    };
    let publisher = match teks_isi(m.pembuat.as_deref()) {
        Some(p) => Value::reported(p.to_string(), sumber(sumber_pembuat_driver())),
        None => Value::absent(alasan("entri driver tidak mencantumkan pembuat")),
    };
    SoftwareEntry {
        name,
        version,
        publisher,
    }
}

/// Daftar aplikasi terpasang; kosong atau galat menjadi alasan.
fn daftar_aplikasi(data: &Result<Vec<MentahAplikasi>, Reason>) -> Value<Vec<SoftwareEntry>> {
    match data {
        Ok(daftar) => {
            let terpakai = saring_aplikasi(daftar);
            if terpakai.is_empty() {
                Value::absent(alasan("tidak ada aplikasi terpasang yang terbaca"))
            } else {
                Value::reported(
                    terpakai.iter().map(ke_aplikasi).collect(),
                    sumber(sumber_daftar_aplikasi()),
                )
            }
        }
        Err(e) => Value::absent(e.clone()),
    }
}

/// Daftar driver; kosong atau galat menjadi alasan.
fn daftar_driver(data: &Result<Vec<MentahEntri>, Reason>) -> Value<Vec<SoftwareEntry>> {
    match data {
        Ok(daftar) => {
            let urut = urutkan_entri(daftar);
            if urut.is_empty() {
                Value::absent(alasan("tidak ada driver yang terbaca"))
            } else {
                Value::reported(
                    urut.iter().map(ke_driver).collect(),
                    sumber(sumber_daftar_driver()),
                )
            }
        }
        Err(e) => Value::absent(e.clone()),
    }
}

/// Daftar update tertunda; kosong tetap dilaporkan sebagai tidak ada update.
fn daftar_update(data: &Result<Vec<PendingUpdate>, Reason>) -> Value<Vec<PendingUpdate>> {
    match data {
        Ok(daftar) => Value::reported(daftar.clone(), sumber(sumber_update())),
        Err(e) => Value::absent(e.clone()),
    }
}

/// Menyusun bagian software dari bacaan mentah tiap platform.
pub fn dari_mentah(
    aplikasi: &Result<Vec<MentahAplikasi>, Reason>,
    driver: &Result<Vec<MentahEntri>, Reason>,
    update: &Result<Vec<PendingUpdate>, Reason>,
) -> Software {
    Software {
        installed: daftar_aplikasi(aplikasi),
        drivers: daftar_driver(driver),
        pending_updates: daftar_update(update),
    }
}

/// Membaca bagian software dari platform.
///
/// Gagal hanya bila ketiga daftar gagal terbaca (platform belum didukung);
/// bila satu gagal, bagian itu `Absent` dengan alasannya.
pub fn baca_software() -> Result<Software, Reason> {
    let aplikasi = plat::aplikasi_terpasang();
    let driver = plat::driver_terpasang();
    let update = plat::update_tertunda();
    if let Err(e) = &aplikasi
        && driver.is_err()
        && update.is_err()
    {
        return Err(e.clone());
    }
    Ok(dari_mentah(&aplikasi, &driver, &update))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn aplikasi(nama: &str, versi: Option<&str>, pembuat: Option<&str>) -> MentahAplikasi {
        MentahAplikasi {
            nama: nama.to_string(),
            versi: versi.map(str::to_string),
            pembuat: pembuat.map(str::to_string),
            komponen_sistem: false,
            release_type: None,
            parent_key: None,
        }
    }

    #[test]
    fn saringan_membuang_komponen_sistem_update_dan_anak() {
        let dasar = aplikasi("7-Zip", Some("23.01"), Some("Igor Pavlov"));
        let mut komponen = aplikasi("Komponen", None, None);
        komponen.komponen_sistem = true;
        let mut update = aplikasi("Update KB123", Some("1"), Some("Microsoft"));
        update.release_type = Some("Security Update".to_string());
        let mut hotfix = aplikasi("Hotfix 1", None, None);
        hotfix.release_type = Some("Hotfix".to_string());
        let mut anak = aplikasi("Patch anak", None, None);
        anak.parent_key = Some("Induk".to_string());
        let kosong = aplikasi("   ", Some("1"), None);

        assert!(aplikasi_terpakai(&dasar));
        assert!(!aplikasi_terpakai(&komponen));
        assert!(!aplikasi_terpakai(&update));
        assert!(!aplikasi_terpakai(&hotfix));
        assert!(!aplikasi_terpakai(&anak));
        assert!(!aplikasi_terpakai(&kosong));

        let mut semua = vec![dasar.clone(), komponen, update, hotfix, anak, kosong];
        let saring = saring_aplikasi(&semua);
        assert_eq!(saring.len(), 1);
        assert_eq!(saring.first().map(|m| m.nama.as_str()), Some("7-Zip"));

        // Entri dengan nama sama tetapi versi berbeda tetap keduanya sah.
        semua.push(aplikasi("7-Zip", Some("22.00"), Some("Igor Pavlov")));
        assert_eq!(saring_aplikasi(&semua).len(), 2);
    }

    #[test]
    fn urutan_aplikasi_tanpa_peka_huruf_dan_versi() {
        let daftar = vec![
            aplikasi("zoom", Some("5.0"), None),
            aplikasi("7-Zip", Some("23.01"), Some("Igor Pavlov")),
            aplikasi("7-Zip", Some("22.00"), Some("Igor Pavlov")),
            aplikasi("Alpha", None, Some("X")),
        ];
        let saring = saring_aplikasi(&daftar);
        let nama: Vec<(&str, Option<&str>)> = saring
            .iter()
            .map(|m| (m.nama.as_str(), m.versi.as_deref()))
            .collect();
        assert_eq!(
            nama,
            vec![
                ("7-Zip", Some("22.00")),
                ("7-Zip", Some("23.01")),
                ("Alpha", None),
                ("zoom", Some("5.0")),
            ]
        );
    }

    #[test]
    fn dpkg_diurai_hanya_yang_terpasang_penuh() {
        let teks = "\
Package: bash
Status: install ok installed
Maintainer: Ubuntu Developers <ubuntu-devel-discuss@lists.ubuntu.com>
Version: 5.1-6ubuntu1
Description: GNU Bourne Again SHell
 A shell.

Package: removed-pkg
Status: deinstall ok config-files
Maintainer: Seseorang <x@example.com>
Version: 1.0

Package: setengah
Status: install ok half-configured
Maintainer: Rusak <rusak@example.com>
Version: 2.0

Package: tanpa-pembuat
Status: install ok installed
Version: 3.1

Package: baris-lanjutan
Status: install ok installed
Version: 4.0
Maintainer: Nama
 Panjang <panjang@example.com>
Depends: bash
";
        let hasil = urai_dpkg(teks);
        let nama: Vec<&str> = hasil.iter().map(|m| m.nama.as_str()).collect();
        assert_eq!(nama, vec!["bash", "tanpa-pembuat", "baris-lanjutan"]);
        let bash = hasil.first().cloned().unwrap_or_default();
        assert_eq!(bash.versi.as_deref(), Some("5.1-6ubuntu1"));
        assert_eq!(bash.pembuat.as_deref(), Some("Ubuntu Developers"));
        assert!(bash.release_type.is_none() && !bash.komponen_sistem);
        let tanpa = hasil.get(1).cloned().unwrap_or_default();
        assert_eq!(tanpa.versi.as_deref(), Some("3.1"));
        assert!(tanpa.pembuat.is_none());
        let lanjut = hasil.get(2).cloned().unwrap_or_default();
        assert_eq!(lanjut.pembuat.as_deref(), Some("Nama"));
    }

    #[test]
    fn dpkg_rusak_dan_kosong_tidak_panik() {
        assert!(urai_dpkg("").is_empty());
        assert!(urai_dpkg("bukan medan sama sekali\n").is_empty());
        let potong = "Package: x\nStatus: install ok installed\nVersion: 1\n";
        let hasil = urai_dpkg(potong);
        assert_eq!(
            hasil.len(),
            1,
            "stanza tanpa baris kosong penutup tetap terbaca"
        );
        // Status terpotong tidak boleh dianggap terpasang.
        assert!(urai_dpkg("Package: x\nStatus: install ok\n").is_empty());
    }

    #[test]
    fn maintainer_dipisah_dari_surel() {
        assert_eq!(
            pembuat_dari_maintainer("Ubuntu Developers <a@b.c>").as_deref(),
            Some("Ubuntu Developers")
        );
        assert_eq!(
            pembuat_dari_maintainer("Tanpa Surel").as_deref(),
            Some("Tanpa Surel")
        );
        assert_eq!(pembuat_dari_maintainer(" <a@b.c>"), None);
        assert_eq!(pembuat_dari_maintainer("   "), None);
    }

    #[test]
    fn penanda_restart_menjadi_update_tertunda() {
        assert!(update_dari_tanda(false, false).is_empty());
        let satu = update_dari_tanda(true, false);
        assert_eq!(satu.len(), 1);
        let u = satu.first().cloned();
        assert_eq!(
            u.as_ref().and_then(|x| x.title.value().map(String::as_str)),
            Some(JUDUL_RESTART_WU)
        );
        assert_eq!(
            u.as_ref().and_then(|x| x.kind.value().map(String::as_str)),
            Some(JENIS_RESTART)
        );
        let dua = update_dari_tanda(true, true);
        assert_eq!(dua.len(), 2);
        assert_ne!(
            dua.first().and_then(|x| x.title.value().cloned()),
            dua.get(1).and_then(|x| x.title.value().cloned())
        );
    }

    #[test]
    fn daftar_update_kosong_tetap_dilaporkan() {
        let kosong: Result<Vec<PendingUpdate>, Reason> = Ok(Vec::new());
        let nilai = daftar_update(&kosong);
        match nilai {
            Value::Present { value, .. } => assert!(value.is_empty()),
            Value::Absent { .. } => panic!("daftar kosong harus tetap dilaporkan"),
        }
        let gagal: Result<Vec<PendingUpdate>, Reason> = Err(alasan("tidak ada sumber"));
        assert!(matches!(daftar_update(&gagal), Value::Absent { .. }));
    }

    #[test]
    fn aplikasi_dan_driver_kosong_menjadi_alasan() {
        let kosong_aplikasi: Result<Vec<MentahAplikasi>, Reason> = Ok(Vec::new());
        let kosong_driver: Result<Vec<MentahEntri>, Reason> = Ok(Vec::new());
        let kosong_update: Result<Vec<PendingUpdate>, Reason> = Ok(Vec::new());
        let software = dari_mentah(&kosong_aplikasi, &kosong_driver, &kosong_update);
        match &software.installed {
            Value::Absent { reason } => assert!(reason.as_str().contains("tidak ada aplikasi")),
            Value::Present { .. } => panic!("aplikasi kosong harus beralasan"),
        }
        match &software.drivers {
            Value::Absent { reason } => assert!(reason.as_str().contains("tidak ada driver")),
            Value::Present { .. } => panic!("driver kosong harus beralasan"),
        }
        assert!(matches!(software.pending_updates, Value::Present { .. }));
    }

    #[test]
    fn entri_tanpa_versi_dan_pembuat_membawa_alasan() {
        let aplikasi = vec![aplikasi("Tanpa Medan", None, None)];
        let driver = vec![MentahEntri {
            nama: Some("modul".to_string()),
            versi: None,
            pembuat: None,
        }];
        let update: Vec<PendingUpdate> = Vec::new();
        let software = dari_mentah(&Ok(aplikasi), &Ok(driver), &Ok(update));
        let daftar = match &software.installed {
            Value::Present { value, .. } => value.clone(),
            Value::Absent { .. } => panic!("aplikasi harus ada"),
        };
        let satu = daftar.first().cloned();
        assert!(matches!(
            satu.as_ref().map(|e| &e.version),
            Some(Value::Absent { .. })
        ));
        assert!(matches!(
            satu.as_ref().map(|e| &e.publisher),
            Some(Value::Absent { .. })
        ));
        let driver_daftar = match &software.drivers {
            Value::Present { value, .. } => value.clone(),
            Value::Absent { .. } => panic!("driver harus ada"),
        };
        assert!(matches!(
            driver_daftar.first().map(|e| &e.publisher),
            Some(Value::Absent { .. })
        ));
    }

    #[test]
    fn gabung_dua_memilih_yang_terbaca() {
        let satu: Result<Vec<u32>, Reason> = Err(alasan("gagal satu"));
        let dua: Result<Vec<u32>, Reason> = Ok(vec![1, 2]);
        assert_eq!(gabung_dua(satu, dua).unwrap_or_default(), vec![1, 2]);
        let satu: Result<Vec<u32>, Reason> = Ok(vec![1]);
        let dua: Result<Vec<u32>, Reason> = Ok(vec![2]);
        assert_eq!(gabung_dua(satu, dua).unwrap_or_default(), vec![1, 2]);
        let satu: Result<Vec<u32>, Reason> = Err(alasan("satu"));
        let dua: Result<Vec<u32>, Reason> = Err(alasan("dua"));
        assert!(gabung_dua(satu, dua).is_err());
    }

    #[cfg(windows)]
    #[test]
    fn aplikasi_terpasang_terbaca_di_windows() {
        let hasil = aplikasi_terpakai_dan_nyata();
        assert!(
            hasil > 1,
            "daftar aplikasi nyata harus berisi lebih dari satu"
        );
    }

    #[cfg(windows)]
    fn aplikasi_terpakai_dan_nyata() -> usize {
        let daftar = plat::aplikasi_terpasang().unwrap_or_else(|e| panic!("registry: {e}"));
        let terpakai = saring_aplikasi(&daftar);
        assert!(
            terpakai.iter().any(|m| m.nama.eq_ignore_ascii_case("7-Zip")
                || m.nama.to_lowercase().contains("visual c++")
                || m.nama.to_lowercase().contains("microsoft")),
            "satu aplikasi nyata harus terbaca: {:?}",
            terpakai.iter().take(5).map(|m| &m.nama).collect::<Vec<_>>()
        );
        terpakai.len()
    }

    #[cfg(windows)]
    #[test]
    fn driver_terpasang_terbaca_di_windows() {
        let daftar = plat::driver_terpasang().unwrap_or_else(|e| panic!("driver: {e}"));
        assert!(!daftar.is_empty());
        assert!(
            daftar
                .iter()
                .any(|m| m.versi.as_deref().is_some_and(|v| v.starts_with("10."))),
            "satu driver harus punya versi 10.x"
        );
    }

    #[cfg(windows)]
    #[test]
    fn update_tertunda_terbaca_tanpa_galat() {
        let daftar = plat::update_tertunda().unwrap_or_else(|e| panic!("update: {e}"));
        // Penanda restart boleh ada atau tidak; yang penting tidak gagal.
        assert!(daftar.len() <= 2);
    }
}

//! Backend Linux: `/dev/nvmeN` dibaca dengan `ioctl(NVME_IOCTL_ADMIN_CMD)`
//! (PRD CADisk v0.3 bagian 9.2.3).
//!
//! - Perangkat dibuka dengan `File::open`, yaitu `O_RDONLY`. Tidak ada jalur
//!   tulis ke disk.
//! - Identify Controller: opcode Admin `0x06`, CNS `0x01` di bit 7:0 `cdw10`,
//!   `data_len` 4096.
//! - SMART/Health log: opcode Admin `0x02`, LID `0x02` di bit 7:0 dan NUMDL
//!   (127) di bit 31:16 `cdw10`, NSID `0xFFFF_FFFF`, `data_len` 512.
//!
//! Daftar pengendali diambil dari `/sys/class/nvme/nvmeN`; nama itu sama
//! dengan simpul `/dev/nvmeN` untuk perintah Admin tingkat pengendali.

use std::ffi::{c_int, c_void};
use std::fs::File;
use std::os::fd::AsRawFd;
use std::os::raw::c_ulong;
use std::path::Path;
use std::ptr;

use crate::ata::{self, PANJANG_SMART};
use crate::nvme::{
    self, NSID_PENGENDALI, OPCODE_GET_LOG_PAGE, OPCODE_IDENTIFY, PANJANG_HEALTH, PANJANG_IDENTIFY,
    cdw10_identify, cdw10_log_health,
};
use crate::usb;
use crate::{Bacaan, Galat, PengendaliAta, PengendaliNvme, PengendaliUsb};

/// `_IOWR('N', 0x41, struct nvme_admin_cmd)`: `NVME_IOCTL_ADMIN_CMD` (linux/nvme_ioctl.h).
/// Nilainya `0xC0484E41` untuk struct 72 bita di jalur 64 bit.
const NVME_IOCTL_ADMIN_CMD: c_ulong = 0xC048_4E41;

/// `struct nvme_admin_cmd` (linux/nvme_ioctl.h), 72 bita.
#[repr(C)]
struct AdminCmd {
    opcode: u64,
    flags: u32,
    nsid: u32,
    cdw2: [u32; 2],
    metadata: u64,
    addr: u64,
    metadata_len: u32,
    data_len: u32,
    cdw10: [u32; 6],
}

// SAFETY: deklarasi FFI `ioctl` mengikuti tanda tangan libc Linux; panggilannya
// ada di pembungkus kecil berkomentar SAFETY dan diuji di modul ini.
unsafe extern "C" {
    fn ioctl(fd: c_int, permintaan: c_ulong, ...) -> c_int;
}

/// Folder sysfs pengendali NVMe.
const FOLDER_SYSFS: &str = "/sys/class/nvme";
/// Folder simpul perangkat.
const FOLDER_DEV: &str = "/dev";

/// Semua pengendali NVMe di PC ini.
///
/// PC tanpa `/sys/class/nvme` atau tanpa isinya bukan galat: daftar kosong.
pub fn semua() -> Result<Vec<PengendaliNvme>, Galat> {
    semua_di(Path::new(FOLDER_SYSFS), Path::new(FOLDER_DEV))
}

/// Satu pembacaan dengan folder sysfs dan folder perangkat yang bisa diganti
/// untuk uji.
fn semua_di(sysfs: &Path, dev: &Path) -> Result<Vec<PengendaliNvme>, Galat> {
    let isi = match std::fs::read_dir(sysfs) {
        Ok(isi) => isi,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => {
            return Err(Galat::Sistem(format!(
                "{} tidak terbaca: {e}",
                sysfs.display()
            )));
        }
    };
    let mut nomor: Vec<u32> = Vec::new();
    for entri in isi {
        let entri = entri
            .map_err(|e| Galat::Sistem(format!("isi {} tidak terbaca: {e}", sysfs.display())))?;
        if let Some(n) = nomor_dari_nama(&entri.file_name().to_string_lossy()) {
            nomor.push(n);
        }
    }
    nomor.sort_unstable();
    nomor.dedup();
    let mut hasil = Vec::new();
    for n in nomor {
        hasil.push(baca_satu(n, &dev.join(format!("nvme{n}"))));
    }
    Ok(hasil)
}

/// Nomor pengendali dari nama entri sysfs `nvmeN`.
fn nomor_dari_nama(nama: &str) -> Option<u32> {
    nama.strip_prefix("nvme")?.parse::<u32>().ok()
}

/// Satu perintah Admin pada handle yang sudah dibuka.
///
/// `buf` menjadi tujuan data; hanya `addr` dan `data_len` yang mengacu ke sana.
fn admin(file: &File, opcode: u64, nsid: u32, cdw10: u32, buf: &mut [u8]) -> Result<(), String> {
    let panjang = u32::try_from(buf.len()).map_err(|_| "buffer terlalu besar".to_string())?;
    let mut cmd = AdminCmd {
        opcode,
        flags: 0,
        nsid,
        cdw2: [0; 2],
        metadata: 0,
        addr: buf.as_mut_ptr() as u64,
        metadata_len: 0,
        data_len: panjang,
        cdw10: [cdw10, 0, 0, 0, 0, 0],
    };
    // SAFETY: `file` adalah deskriptor terbuka selama panggilan; `cmd` milik
    // kita dengan tata letak `struct nvme_admin_cmd`; `addr` menunjuk `buf`
    // yang hidup selama panggilan dan sepanjang `data_len`. Perintah ini hanya
    // membaca data pengendali.
    let rc = unsafe {
        ioctl(
            file.as_raw_fd(),
            NVME_IOCTL_ADMIN_CMD,
            &mut cmd as *mut AdminCmd,
        )
    };
    if rc != 0 {
        return Err(format!(
            "ioctl NVME_IOCTL_ADMIN_CMD (opcode {opcode:#04x}) gagal: {}",
            std::io::Error::last_os_error()
        ));
    }
    Ok(())
}

/// Identify Controller lewat satu perintah Admin.
fn baca_identitas(file: &File) -> Result<nvme::Identitas, String> {
    let mut buf = vec![0u8; PANJANG_IDENTIFY];
    admin(file, OPCODE_IDENTIFY, 0, cdw10_identify(), &mut buf)?;
    nvme::urai_identitas(&buf).map_err(|g| g.to_string())
}

/// SMART/Health log lewat satu perintah Admin.
fn baca_kesehatan(file: &File) -> Result<nvme::Kesehatan, String> {
    let mut buf = vec![0u8; PANJANG_HEALTH];
    admin(
        file,
        OPCODE_GET_LOG_PAGE,
        NSID_PENGENDALI,
        cdw10_log_health(),
        &mut buf,
    )?;
    nvme::urai_kesehatan(&buf).map_err(|g| g.to_string())
}

/// Membaca satu pengendali dari simpul perangkatnya.
fn baca_satu(nomor: u32, simpul: &Path) -> PengendaliNvme {
    let file = match File::open(simpul) {
        Ok(f) => f,
        Err(e) => {
            let alasan = format!("{} tidak bisa dibuka: {e}", simpul.display());
            return PengendaliNvme {
                nomor,
                identitas: Bacaan::Tiada(alasan.clone()),
                kesehatan: Bacaan::Tiada(alasan),
            };
        }
    };
    let identitas = match baca_identitas(&file) {
        Ok(i) => Bacaan::Ada(i),
        Err(sebab) => Bacaan::Tiada(sebab),
    };
    let kesehatan = match baca_kesehatan(&file) {
        Ok(k) => Bacaan::Ada(k),
        Err(sebab) => Bacaan::Tiada(sebab),
    };
    PengendaliNvme {
        nomor,
        identitas,
        kesehatan,
    }
}

// ---------------------------------------------------------------------------
// ATA/SATA
// ---------------------------------------------------------------------------

/// `SG_IO` (include/scsi/sg.h).
const SG_IO: c_ulong = 0x2285;
/// `SG_DXFER_FROM_DEV`: data mengalir dari perangkat ke host.
const SG_DXFER_FROM_DEV: c_int = -3;
/// `interface_id` untuk SCSI generic.
const INTERFACE_SG: c_int = 0x53;
/// Panjang CDB ATA PASS-THROUGH(16).
const PANJANG_CDB_ATA: u8 = 16;
/// Panjang buffer sense SCSI.
const PANJANG_SENSE: usize = 32;
/// Batas waktu SG_IO, milidetik.
const BATAS_WAKTU_SG: u32 = 10_000;
/// Folder sysfs untuk disk blok.
const FOLDER_BLOK: &str = "/sys/block";

/// `struct sg_io_hdr` (include/scsi/sg.h): 88 bita di jalur 64 bit, 64 bita
/// di jalur 32 bit.
#[repr(C)]
#[allow(dead_code)]
struct SgIoHdr {
    interface_id: c_int,
    dxfer_direction: c_int,
    cmd_len: u8,
    mx_sb_len: u8,
    iovec_count: u16,
    dxfer_len: u32,
    dxferp: *mut c_void,
    cmdp: *const u8,
    sbp: *mut u8,
    timeout: u32,
    flags: u32,
    pack_id: c_int,
    usr_ptr: *mut c_void,
    status: u8,
    masked_status: u8,
    msg_status: u8,
    sb_len_wr: u8,
    host_status: u16,
    driver_status: u16,
    resid: c_int,
    duration: u32,
    info: u32,
}

/// Satu perintah SCSI baca lewat `SG_IO` pada handle yang sudah dibuka.
///
/// Arah data hanya `SG_DXFER_FROM_DEV`; CDB 16 bita datang dari pemanggil
/// (`ata::cdb_sat16`, `usb::cdb_cypress_atacb`, atau `usb::cdb_inquiry`).
fn perintah_scsi(file: &File, cdb: &[u8; 16]) -> Result<[u8; PANJANG_SMART], String> {
    let mut data = [0u8; PANJANG_SMART];
    let mut sense = [0u8; PANJANG_SENSE];
    let dxfer_len = u32::try_from(data.len()).map_err(|_| "buffer terlalu besar".to_string())?;
    let mx_sb_len = u8::try_from(PANJANG_SENSE).unwrap_or(0);
    let mut hdr = SgIoHdr {
        interface_id: INTERFACE_SG,
        dxfer_direction: SG_DXFER_FROM_DEV,
        cmd_len: PANJANG_CDB_ATA,
        mx_sb_len,
        iovec_count: 0,
        dxfer_len,
        dxferp: data.as_mut_ptr().cast(),
        cmdp: cdb.as_ptr(),
        sbp: sense.as_mut_ptr(),
        timeout: BATAS_WAKTU_SG,
        flags: 0,
        pack_id: 0,
        usr_ptr: ptr::null_mut(),
        status: 0,
        masked_status: 0,
        msg_status: 0,
        sb_len_wr: 0,
        host_status: 0,
        driver_status: 0,
        resid: 0,
        duration: 0,
        info: 0,
    };
    // SAFETY: `file` adalah deskriptor terbuka selama panggilan; `hdr` milik
    // kita dengan tata letak `sg_io_hdr`; `dxferp`, `cmdp`, dan `sbp` menunjuk
    // buffer lokal yang hidup selama panggilan dan panjangnya sesuai
    // `dxfer_len`, `cmd_len`, dan `mx_sb_len`. Arah data hanya dari perangkat.
    let rc = unsafe { ioctl(file.as_raw_fd(), SG_IO, &mut hdr as *mut SgIoHdr) };
    if rc != 0 {
        return Err(format!("SG_IO gagal: {}", std::io::Error::last_os_error()));
    }
    if hdr.status != 0 || hdr.host_status != 0 || hdr.driver_status != 0 {
        return Err(format!(
            "perintah SCSI ditolak: status {:#04x}, host {:#06x}, driver {:#06x}",
            hdr.status, hdr.host_status, hdr.driver_status
        ));
    }
    if hdr.resid > 0 {
        return Err(format!("data SCSI kurang {} bita", hdr.resid));
    }
    Ok(data)
}

/// Satu perintah ATA baca lewat SAT (`SG_IO` dengan CDB ATA PASS-THROUGH(16)).
fn perintah_ata(file: &File, taskfile: &ata::Taskfile) -> Result<[u8; PANJANG_SMART], String> {
    perintah_scsi(file, &ata::cdb_sat16(taskfile))
}

/// Nama disk SCSI di `/sys/block`: `sd` diikuti satu atau lebih huruf kecil.
fn nama_sd(nama: &str) -> bool {
    nama.strip_prefix("sd")
        .is_some_and(|sisa| !sisa.is_empty() && sisa.chars().all(|c| c.is_ascii_lowercase()))
}

/// Apakah `<sysfs>/<disk>/device/vendor` menyebut `ATA` (libata).
fn vendor_ata(disk: &Path) -> bool {
    std::fs::read_to_string(disk.join("device/vendor"))
        .map(|v| v.trim() == "ATA")
        .unwrap_or(false)
}

/// Semua pengendali ATA/SATA di PC ini.
///
/// Daftar diambil dari `/sys/block/sd*` yang vendor SCSI-nya `ATA` (libata).
/// Pembaca kartu dan jembatan USB-SATA bukan bagian fungsi ini.
pub fn semua_ata() -> Result<Vec<PengendaliAta>, Galat> {
    semua_ata_di(Path::new(FOLDER_BLOK), Path::new(FOLDER_DEV))
}

/// Satu pembacaan dengan folder sysfs dan folder perangkat yang bisa diganti
/// untuk uji.
fn semua_ata_di(sysfs_blok: &Path, dev: &Path) -> Result<Vec<PengendaliAta>, Galat> {
    let isi = match std::fs::read_dir(sysfs_blok) {
        Ok(isi) => isi,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => {
            return Err(Galat::Sistem(format!(
                "{} tidak terbaca: {e}",
                sysfs_blok.display()
            )));
        }
    };
    let mut nama: Vec<String> = Vec::new();
    for entri in isi {
        let entri = entri.map_err(|e| {
            Galat::Sistem(format!("isi {} tidak terbaca: {e}", sysfs_blok.display()))
        })?;
        let nama_entri = entri.file_name().to_string_lossy().to_string();
        if nama_sd(&nama_entri) && vendor_ata(&sysfs_blok.join(&nama_entri)) {
            nama.push(nama_entri);
        }
    }
    nama.sort();
    let mut hasil = Vec::new();
    for n in nama {
        let simpul = dev.join(&n);
        hasil.push(baca_satu_ata(simpul.display().to_string(), &simpul));
    }
    Ok(hasil)
}

/// Membaca satu pengendali ATA dari simpul perangkatnya.
fn baca_satu_ata(nama: String, simpul: &Path) -> PengendaliAta {
    let file = match File::open(simpul) {
        Ok(f) => f,
        Err(e) => {
            let alasan = format!("{} tidak bisa dibuka: {e}", simpul.display());
            return PengendaliAta {
                perangkat: nama,
                identitas: Bacaan::Tiada(alasan.clone()),
                kesehatan: Bacaan::Tiada(alasan.clone()),
                ambang: Bacaan::Tiada(alasan),
            };
        }
    };
    let identitas = match perintah_ata(&file, &ata::taskfile_identitas()) {
        Ok(bit) => match ata::urai_identitas(&bit) {
            Ok(i) => Bacaan::Ada(i),
            Err(g) => Bacaan::Tiada(g.to_string()),
        },
        Err(sebab) => Bacaan::Tiada(sebab),
    };
    let kesehatan = match perintah_ata(&file, &ata::taskfile_smart_data()) {
        Ok(bit) => match ata::urai_kesehatan(&bit) {
            Ok(k) => Bacaan::Ada(k),
            Err(g) => Bacaan::Tiada(g.to_string()),
        },
        Err(sebab) => Bacaan::Tiada(sebab),
    };
    let ambang = match perintah_ata(&file, &ata::taskfile_smart_ambang()) {
        Ok(bit) => match ata::urai_ambang(&bit) {
            Ok(a) => Bacaan::Ada(a),
            Err(g) => Bacaan::Tiada(g.to_string()),
        },
        Err(sebab) => Bacaan::Tiada(sebab),
    };
    PengendaliAta {
        perangkat: nama,
        identitas,
        kesehatan,
        ambang,
    }
}

// ---------------------------------------------------------------------------
// USB bridge
// ---------------------------------------------------------------------------

/// Berkas sysfs yang berisi teks nama disk (`vendor`, `model`, `rev`), dipangkas
/// NUL dan spasi; kosong menjadi `None`.
fn teks_sysfs(jalur: &Path) -> Option<String> {
    let isi = std::fs::read_to_string(jalur).ok()?;
    let rapi = isi.trim_matches(|c: char| c == ' ' || c == '\0' || c == '\n' || c == '\r');
    (!rapi.is_empty()).then(|| rapi.to_string())
}

/// Jalur kanonis direktori `device` sebuah disk, atau `None` bila tidak ada.
fn kanonis_device(disk: &Path) -> Option<std::path::PathBuf> {
    std::fs::canonicalize(disk.join("device")).ok()
}

/// VID:PID USB induk dari pohon sysfs: naik dari direktori `device` sampai
/// delapan tingkat mencari berkas `idVendor` dan `idProduct`.
fn id_usb_dari(disk: &Path) -> Option<usb::IdUsb> {
    let mut sekarang = kanonis_device(disk);
    for _ in 0..8 {
        let p = sekarang?;
        let vid = std::fs::read_to_string(p.join("idVendor")).ok();
        let pid = std::fs::read_to_string(p.join("idProduct")).ok();
        if let (Some(v), Some(pi)) = (vid, pid) {
            let v = u16::from_str_radix(v.trim(), 16).ok();
            let pi = u16::from_str_radix(pi.trim(), 16).ok();
            if let (Some(v), Some(pi)) = (v, pi) {
                return Some(usb::IdUsb { vid: v, pid: pi });
            }
        }
        sekarang = p.parent().map(Path::to_path_buf);
    }
    None
}

/// Apakah disk ini di balik bus USB: ada `idVendor`/`idProduct` di pohon
/// induknya, atau jalur kanonisnya melewati simpul USB (`usbN`, `N-M`, atau
/// antarmuka `N-M:1.0`).
fn adalah_usb(disk: &Path) -> bool {
    if id_usb_dari(disk).is_some() {
        return true;
    }
    let Some(jalur) = kanonis_device(disk) else {
        return false;
    };
    jalur.components().any(|c| {
        c.as_os_str()
            .to_str()
            .is_some_and(|s| s.starts_with("usb") || (s.contains('-') && s.contains(':')))
    })
}

/// Jawaban INQUIRY dari berkas sysfs (`vendor`, `model`, `rev`).
fn inquiry_sysfs(disk: &Path) -> Bacaan<usb::IdentitasScsi> {
    let device = disk.join("device");
    let vendor = teks_sysfs(&device.join("vendor"));
    let produk = teks_sysfs(&device.join("model"));
    let revisi = teks_sysfs(&device.join("rev"));
    if vendor.is_none() && produk.is_none() && revisi.is_none() {
        return Bacaan::Tiada("berkas vendor/model/rev sysfs tidak terbaca".to_string());
    }
    Bacaan::Ada(usb::IdentitasScsi {
        vendor,
        produk,
        revisi,
    })
}

/// Tiga bacaan ATA lewat SG_IO memakai satu metode jembatan.
fn baca_tiga_usb(file: &File, metode: usb::Metode) -> usb::HasilBaca {
    let satu = |tf: &ata::Taskfile| {
        let cdb = usb::cdb_untuk(metode, tf);
        perintah_scsi(file, &cdb)
    };
    let identitas = match satu(&ata::taskfile_identitas()) {
        Ok(bit) => match ata::urai_identitas(&bit) {
            Ok(i) => Bacaan::Ada(i),
            Err(g) => Bacaan::Tiada(g.to_string()),
        },
        Err(sebab) => Bacaan::Tiada(sebab),
    };
    let kesehatan = match satu(&ata::taskfile_smart_data()) {
        Ok(bit) => match ata::urai_kesehatan(&bit) {
            Ok(k) => Bacaan::Ada(k),
            Err(g) => Bacaan::Tiada(g.to_string()),
        },
        Err(sebab) => Bacaan::Tiada(sebab),
    };
    let ambang = match satu(&ata::taskfile_smart_ambang()) {
        Ok(bit) => match ata::urai_ambang(&bit) {
            Ok(a) => Bacaan::Ada(a),
            Err(g) => Bacaan::Tiada(g.to_string()),
        },
        Err(sebab) => Bacaan::Tiada(sebab),
    };
    usb::HasilBaca {
        identitas,
        kesehatan,
        ambang,
    }
}

/// Semua pengendali di balik jembatan USB di PC ini.
///
/// Daftar diambil dari `/sys/block/sd*` yang berada di bus USB. SAT dicoba
/// lebih dulu; metode chip terdokumentasi hanya dipakai bila SAT gagal dan
/// VID:PID jembatan ada di tabel.
pub fn semua_usb() -> Result<Vec<PengendaliUsb>, Galat> {
    semua_usb_di(Path::new(FOLDER_BLOK), Path::new(FOLDER_DEV))
}

/// Satu pembacaan USB dengan folder sysfs dan folder perangkat yang bisa
/// diganti untuk uji.
fn semua_usb_di(sysfs_blok: &Path, dev: &Path) -> Result<Vec<PengendaliUsb>, Galat> {
    let isi = match std::fs::read_dir(sysfs_blok) {
        Ok(isi) => isi,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => {
            return Err(Galat::Sistem(format!(
                "{} tidak terbaca: {e}",
                sysfs_blok.display()
            )));
        }
    };
    let mut nama: Vec<String> = Vec::new();
    for entri in isi {
        let entri = entri.map_err(|e| {
            Galat::Sistem(format!("isi {} tidak terbaca: {e}", sysfs_blok.display()))
        })?;
        let nama_entri = entri.file_name().to_string_lossy().to_string();
        if nama_sd(&nama_entri) && adalah_usb(&sysfs_blok.join(&nama_entri)) {
            nama.push(nama_entri);
        }
    }
    nama.sort();
    Ok(nama
        .iter()
        .map(|n| baca_satu_usb(n, &sysfs_blok.join(n), dev))
        .collect())
}

/// Membaca satu pengendali USB dari sysfs dan simpul perangkatnya.
fn baca_satu_usb(nama: &str, disk: &Path, dev: &Path) -> PengendaliUsb {
    let inquiry = inquiry_sysfs(disk);
    let id = id_usb_dari(disk);
    let jembatan = usb::teks_jembatan(id);
    let tertunjuk = jembatan.nilai().copied();
    let simpul = dev.join(nama);
    let perangkat = simpul.display().to_string();
    let file = match File::open(&simpul) {
        Ok(f) => f,
        Err(e) => {
            let alasan = format!("{} tidak bisa dibuka: {e}", simpul.display());
            return PengendaliUsb {
                perangkat,
                inquiry,
                jembatan,
                metode: None,
                identitas: Bacaan::Tiada(alasan.clone()),
                kesehatan: Bacaan::Tiada(alasan.clone()),
                ambang: Bacaan::Tiada(alasan),
            };
        }
    };
    let (metode, baca) = usb::baca_usb(tertunjuk, |m| baca_tiga_usb(&file, m));
    PengendaliUsb {
        perangkat,
        inquiry,
        jembatan,
        metode,
        identitas: baca.identitas,
        kesehatan: baca.kesehatan,
        ambang: baca.ambang,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nvme::{CNS_CONTROLLER, LID_HEALTH};

    #[test]
    fn nomor_dari_nama_sysfs() {
        assert_eq!(nomor_dari_nama("nvme0"), Some(0));
        assert_eq!(nomor_dari_nama("nvme12"), Some(12));
        assert_eq!(nomor_dari_nama("nvme"), None);
        assert_eq!(nomor_dari_nama("nvmeX"), None);
        assert_eq!(nomor_dari_nama("sda"), None);
        assert_eq!(nomor_dari_nama("nvme0n1"), None);
    }

    #[test]
    fn syfs_tanpa_perangkat_menjadi_daftar_kosong() {
        let kosong = Path::new("/tidak-ada-ca-storage-uji");
        let hasil = semua_di(kosong, kosong).unwrap_or_else(|e| panic!("tidak boleh galat: {e}"));
        assert!(hasil.is_empty());
    }

    #[test]
    fn sysfs_tiruan_tanpa_simpul_menjadi_tidak_ada_dengan_alasan() {
        let akar = std::env::temp_dir().join(format!("ca-storage-sysfs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&akar);
        let sysfs = akar.join("class/nvme");
        let dev = akar.join("dev");
        if std::fs::create_dir_all(sysfs.join("nvme0")).is_err()
            || std::fs::create_dir_all(sysfs.join("nvme7")).is_err()
            || std::fs::create_dir_all(&dev).is_err()
        {
            panic!("folder uji harus bisa dibuat");
        }
        // Entri yang bukan pengendali harus dilewati.
        let _ = std::fs::create_dir_all(sysfs.join("nvme0n1"));
        let hasil = semua_di(&sysfs, &dev).unwrap_or_else(|e| panic!("tidak boleh galat: {e}"));
        assert_eq!(hasil.len(), 2);
        assert_eq!(hasil.first().map(|p| p.nomor), Some(0));
        assert_eq!(hasil.get(1).map(|p| p.nomor), Some(7));
        for p in &hasil {
            assert!(p.identitas.nilai().is_none());
            assert!(
                p.identitas
                    .alasan()
                    .is_some_and(|a| a.contains("tidak bisa dibuka")),
                "alasan: {:?}",
                p.identitas.alasan()
            );
        }
        let _ = std::fs::remove_dir_all(&akar);
    }

    #[test]
    fn perintah_admin_sesuai_header() {
        assert_eq!(std::mem::size_of::<AdminCmd>(), 72);
        assert_eq!(NVME_IOCTL_ADMIN_CMD, 0xC048_4E41);
        assert_eq!(
            Path::new("/dev").join("nvme3").as_path(),
            Path::new("/dev/nvme3")
        );
        assert_eq!(cdw10_identify(), 1);
        assert_eq!(cdw10_log_health(), 0x007F_0002);
        assert_eq!(LID_HEALTH, 2);
        assert_eq!(CNS_CONTROLLER, 1);
    }

    #[test]
    fn nvme_terbaca_di_linux() {
        // Di PC uji ini (tanpa NVMe) daftar kosong; di mesin ber-NVMe, isinya
        // harus terbaca lengkap. Keduanya sah, yang tidak sah adalah galat.
        let daftar = semua().unwrap_or_else(|e| panic!("tidak boleh galat: {e}"));
        for p in daftar {
            assert!(
                p.identitas.nilai().is_some() || p.identitas.alasan().is_some(),
                "alasan harus menyertai yang tidak tersedia"
            );
        }
    }

    #[test]
    fn ukuran_sg_io_hdr_sesuai_header() {
        // sg_io_hdr: 88 bita di jalur 64 bit, 64 bita di jalur 32 bit.
        let harus = if cfg!(target_pointer_width = "64") {
            88
        } else {
            64
        };
        assert_eq!(std::mem::size_of::<SgIoHdr>(), harus);
        assert_eq!(SG_IO, 0x2285);
        assert_eq!(SG_DXFER_FROM_DEV, -3);
        assert_eq!(INTERFACE_SG, i32::from(b'S'));
        assert_eq!(PANJANG_CDB_ATA, 16);
    }

    #[test]
    fn cdb_sat16_membawa_task_file_baca() {
        let cdb = ata::cdb_sat16(&ata::taskfile_smart_data());
        assert_eq!(cdb.first().copied(), Some(0x85));
        // PROTOCOL 4 (PIO data-in), EXTEND 0.
        assert_eq!(cdb.get(1).copied(), Some(4 << 1));
        // T_DIR = 1 (dari perangkat), BYT_BLOK = 1, T_LENGTH = 2.
        assert_eq!(cdb.get(2).copied(), Some(0x0E));
        // Fitur 0xD0, jumlah sektor 1, LBA rendah 0, tengah 0x4F, tinggi 0xC2.
        assert_eq!(cdb.get(4).copied(), Some(0xD0));
        assert_eq!(cdb.get(6).copied(), Some(1));
        assert_eq!(cdb.get(8).copied(), Some(0));
        assert_eq!(cdb.get(10).copied(), Some(0x4F));
        assert_eq!(cdb.get(12).copied(), Some(0xC2));
        assert_eq!(cdb.get(13).copied(), Some(0xA0));
        assert_eq!(cdb.get(14).copied(), Some(0xB0));
        // Bita tinggi register tidak dipakai (EXTEND 0).
        for posisi in [3usize, 5, 7, 9, 11] {
            assert_eq!(cdb.get(posisi).copied(), Some(0), "bita {posisi}");
        }
        let cdb = ata::cdb_sat16(&ata::taskfile_identitas());
        assert_eq!(cdb.get(4).copied(), Some(0));
        assert_eq!(cdb.get(6).copied(), Some(1));
        assert_eq!(cdb.get(8).copied(), Some(0));
        assert_eq!(cdb.get(10).copied(), Some(0));
        assert_eq!(cdb.get(12).copied(), Some(0));
        assert_eq!(cdb.get(14).copied(), Some(0xEC));
        let cdb = ata::cdb_sat16(&ata::taskfile_smart_ambang());
        assert_eq!(cdb.get(4).copied(), Some(0xD1));
        assert_eq!(cdb.get(14).copied(), Some(0xB0));
    }

    #[test]
    fn nama_sd_hanya_disk_scsi() {
        assert!(nama_sd("sda"));
        assert!(nama_sd("sdz"));
        assert!(nama_sd("sdaa"));
        assert!(!nama_sd("sd"));
        assert!(!nama_sd("sda1"));
        assert!(!nama_sd("nvme0n1"));
        assert!(!nama_sd("sr0"));
        assert!(!nama_sd("SDA"));
    }

    #[test]
    fn sysfs_ata_tiruan_hanya_vendor_ata() {
        let akar = std::env::temp_dir().join(format!("ca-storage-ata-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&akar);
        let blok = akar.join("block");
        let dev = akar.join("dev");
        let buat_vendor = |nama: &str, isi: &str| {
            let device = blok.join(nama).join("device");
            std::fs::create_dir_all(&device).is_ok()
                && std::fs::write(device.join("vendor"), isi).is_ok()
        };
        if !buat_vendor("sda", "ATA     \n")
            || !std::fs::create_dir_all(blok.join("sdb").join("device")).is_ok()
            || !std::fs::write(blok.join("sdb").join("device/vendor"), "USB     \n").is_ok()
            || !std::fs::create_dir_all(&dev).is_ok()
        {
            panic!("folder uji harus bisa dibuat");
        }
        // Entri tanpa berkas vendor dan entri non-sd harus dilewati.
        let _ = std::fs::create_dir_all(blok.join("sdc"));
        let _ = std::fs::create_dir_all(blok.join("nvme0n1"));
        let hasil = semua_ata_di(&blok, &dev).unwrap_or_else(|e| panic!("tidak boleh galat: {e}"));
        assert_eq!(hasil.len(), 1);
        let p = hasil.first().unwrap_or_else(|| panic!("satu entri"));
        assert!(p.perangkat.ends_with("/sda"), "perangkat: {}", p.perangkat);
        assert!(p.identitas.nilai().is_none());
        assert!(
            p.identitas
                .alasan()
                .is_some_and(|a| a.contains("tidak bisa dibuka")),
            "alasan: {:?}",
            p.identitas.alasan()
        );
        assert!(p.kesehatan.alasan().is_some());
        assert!(p.ambang.alasan().is_some());
        let _ = std::fs::remove_dir_all(&akar);
    }

    #[test]
    fn syfs_ata_tanpa_disk_menjadi_daftar_kosong() {
        let kosong = Path::new("/tidak-ada-ca-storage-ata-uji");
        let hasil =
            semua_ata_di(kosong, kosong).unwrap_or_else(|e| panic!("tidak boleh galat: {e}"));
        assert!(hasil.is_empty());
    }

    #[test]
    fn ata_terbaca_di_linux() {
        // Daftar kosong sah di mesin tanpa SATA (PC uji ini); yang tidak sah
        // adalah galat atau bacaan tanpa nilai/alasan.
        let daftar = semua_ata().unwrap_or_else(|e| panic!("tidak boleh galat: {e}"));
        for p in daftar {
            assert!(
                p.identitas.nilai().is_some() || p.identitas.alasan().is_some(),
                "alasan harus menyertai yang tidak tersedia"
            );
        }
    }

    /// Pohon sysfs tiruan satu disk: `block/<nama>/device` berisi vendor/model/
    /// rev, dan VID:PID USB bila diminta. Kembalikan (akar, block, dev).
    fn pohon_usb(
        nama_folder: &str,
        disk: &str,
        vid_pid: Option<(&str, &str)>,
    ) -> (std::path::PathBuf, std::path::PathBuf, std::path::PathBuf) {
        let akar =
            std::env::temp_dir().join(format!("ca-storage-{nama_folder}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&akar);
        let blok = akar.join("block");
        let dev = akar.join("dev");
        let device = blok.join(disk).join("device");
        if std::fs::create_dir_all(&device).is_err() || std::fs::create_dir_all(&dev).is_err() {
            panic!("folder uji harus bisa dibuat");
        }
        for (berkas, isi) in [
            ("vendor", "Generic-"),
            ("model", "SD/MMC CRW"),
            ("rev", "1.00"),
        ] {
            if std::fs::write(device.join(berkas), isi).is_err() {
                panic!("berkas {berkas} harus bisa ditulis");
            }
        }
        if let Some((vid, pid)) = vid_pid {
            if std::fs::write(device.join("idVendor"), vid).is_err()
                || std::fs::write(device.join("idProduct"), pid).is_err()
            {
                panic!("idVendor/idProduct harus bisa ditulis");
            }
        }
        (akar, blok, dev)
    }

    #[test]
    fn usb_tak_dikenal_menjadi_tidak_tersedia_dan_tidak_sehat() {
        // Pembaca kartu: VID:PID tidak ada di tabel jembatan.
        let (akar, blok, dev) = pohon_usb("usb-asing", "sdb", Some(("0bda", "0129")));
        // Disk non-USB di pohon yang sama harus dilewati.
        let sda = blok.join("sda").join("device");
        if std::fs::create_dir_all(&sda).is_err()
            || std::fs::write(sda.join("vendor"), "ATA").is_err()
        {
            panic!("pohon sda harus bisa dibuat");
        }
        let hasil = semua_usb_di(&blok, &dev).unwrap_or_else(|e| panic!("tidak boleh galat: {e}"));
        assert_eq!(hasil.len(), 1, "hanya sdb yang USB");
        let p = hasil.first().unwrap_or_else(|| panic!("satu entri"));
        assert!(p.perangkat.ends_with("sdb"), "perangkat: {}", p.perangkat);
        assert!(
            p.jembatan.nilai().is_none(),
            "jembatan asing tidak boleh dikenali"
        );
        let alasan = p.jembatan.alasan().unwrap_or("");
        assert!(
            alasan.contains("tidak dikenal") && alasan.contains("0BDA") && alasan.contains("0129"),
            "alasan: {alasan}"
        );
        // Simpul /dev tidak ada: semua bacaan tidak tersedia dengan alasan.
        assert!(p.metode.is_none());
        assert!(p.identitas.nilai().is_none());
        assert!(p.kesehatan.nilai().is_none());
        assert!(p.ambang.nilai().is_none());
        assert!(
            p.identitas
                .alasan()
                .is_some_and(|a| a.contains("tidak bisa dibuka")),
            "alasan: {:?}",
            p.identitas.alasan()
        );
        assert!(!p.sehat(), "jembatan tak dikenal tidak pernah sehat");
        match &p.inquiry {
            Bacaan::Ada(i) => {
                assert_eq!(i.vendor.as_deref(), Some("Generic-"));
                assert_eq!(i.produk.as_deref(), Some("SD/MMC CRW"));
            }
            Bacaan::Tiada(a) => panic!("inquiry harus terbaca: {a}"),
        }
        let _ = std::fs::remove_dir_all(&akar);
    }

    #[test]
    fn usb_dikenal_membawa_metode_chip_tetapi_tetap_tidak_sehat_tanpa_bacaan() {
        // 0bc2:0503 ada di tabel: Cypress ATACB.
        let (akar, blok, dev) = pohon_usb("usb-cypress", "sdc", Some(("0bc2", "0503")));
        let hasil = semua_usb_di(&blok, &dev).unwrap_or_else(|e| panic!("tidak boleh galat: {e}"));
        assert_eq!(hasil.len(), 1);
        let p = hasil.first().unwrap_or_else(|| panic!("satu entri"));
        let jembatan = p
            .jembatan
            .nilai()
            .unwrap_or_else(|| panic!("jembatan harus dikenali: {:?}", p.jembatan.alasan()));
        assert_eq!(jembatan.metode, usb::Metode::Chip(usb::Chip::CypressAtacb));
        assert!(p.metode.is_none(), "belum ada metode yang berhasil");
        assert!(p.kesehatan.nilai().is_none());
        assert!(!p.sehat());
        let _ = std::fs::remove_dir_all(&akar);
    }

    #[test]
    fn usb_tanpa_tabel_menjadi_daftar_kosong() {
        let kosong = Path::new("/tidak-ada-ca-storage-usb-uji");
        let hasil =
            semua_usb_di(kosong, kosong).unwrap_or_else(|e| panic!("tidak boleh galat: {e}"));
        assert!(hasil.is_empty());
    }
}

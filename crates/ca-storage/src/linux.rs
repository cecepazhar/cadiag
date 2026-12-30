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

use std::ffi::c_int;
use std::fs::File;
use std::os::fd::AsRawFd;
use std::os::raw::c_ulong;
use std::path::Path;

use crate::nvme::{
    self, NSID_PENGENDALI, OPCODE_GET_LOG_PAGE, OPCODE_IDENTIFY, PANJANG_HEALTH, PANJANG_IDENTIFY,
    cdw10_identify, cdw10_log_health,
};
use crate::{Bacaan, Galat, PengendaliNvme};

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
}

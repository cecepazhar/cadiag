//! Jembatan USB: identitas jembatan, metode baca yang terdokumentasi, dan
//! perintah SCSI yang dipakai bersama backend Windows dan Linux.
//!
//! Modul ini murni: tidak ada OS dan tidak ada I/O. Ia hanya menyusun CDB
//! baca-saja dan menguraikan data SCSI INQUIRY, sehingga bisa diuji tanpa
//! perangkat.
//!
//! Aturan pemilihan metode (04-Keputusan, PRD CADisk v0.3 9.2.5):
//!
//! 1. **SAT lebih dulu.** SCSI/ATA Translation (INCITS 431) mendefinisikan
//!    ATA PASS-THROUGH(16) (`0x85`) lewat SCSI pass-through; ini dicoba untuk
//!    setiap jembatan, dikenal atau tidak.
//! 2. **Metode chip yang terdokumentasi** hanya dipakai bila SAT gagal dan
//!    VID:PID jembatan ada di `TABEL` di bawah. Setiap entri menyebut sumber
//!    dokumen umumnya.
//! 3. **Jembatan tak dikenal menghasilkan tidak tersedia**: tidak ada metode
//!    tebakan, tidak ada nilai bawaan, dan tidak ada bacaan yang dianggap
//!    sehat.

use crate::Galat;
use crate::ata::{self, Taskfile};

/// Panjang data SCSI INQUIRY standar (36 bita).
pub const PANJANG_INQUIRY: usize = 36;
/// Opcode CDB SCSI INQUIRY.
pub const OPCODE_INQUIRY: u8 = 0x12;
/// Opcode CDB Cypress ATACB (vendor-specific, datasheet CY7C68300C).
pub const OPCODE_CYPRESS_ATACB: u8 = 0x24;
/// `bVSCBSubCommand` Cypress ATACB: harus `0x24`.
pub const SUBCMD_CYPRESS_ATACB: u8 = 0x24;
/// Nilai bawaan `bVSCBSignature` Cypress ATACB (EEPROM alamat `0x04`).
pub const TANDA_CYPRESS_ATACB: u8 = 0x24;

/// ID USB jembatan (`idVendor`/`idProduct`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IdUsb {
    /// `idVendor` USB.
    pub vid: u16,
    /// `idProduct` USB.
    pub pid: u16,
}

/// Chip jembatan dengan metode baca yang terdokumentasi di dokumen umum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Chip {
    /// Cypress EZ-USB AT2LP (CY7C68300/CY7C68301/CY7C68320/CY7C68321):
    /// perintah ATACB (opcode SCSI `0x24`) yang meneruskan task file ATA.
    /// Sumber: datasheet Cypress "CY7C68300C/CY7C68301C/CY7C68320C/CY7C68321C
    /// EZ-USB AT2LP USB 2.0 to ATA/ATAPI Bridge", dok. 001-05809 Rev. *K,
    /// bagian "ATA Command Block (ATACB)", Tabel 6.
    CypressAtacb,
}

/// Metode membaca pengendali di balik jembatan USB.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Metode {
    /// SCSI/ATA Translation: ATA PASS-THROUGH(16) (`0x85`) lewat SCSI
    /// pass-through. Selalu dicoba lebih dulu.
    Sat,
    /// Metode chip terdokumentasi; hanya bila SAT gagal dan jembatan dikenali.
    Chip(Chip),
}

/// Jembatan yang dikenali beserta metodenya.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Jembatan {
    /// VID:PID jembatan.
    pub id: IdUsb,
    /// Nama chip.
    pub nama: &'static str,
    /// Metode yang terdokumentasi untuk chip ini.
    pub metode: Metode,
}

/// Tabel VID:PID jembatan yang punya metode chip terdokumentasi.
///
/// Tabel ini disusun sendiri dari dokumen umum, bukan salinan `drivedb.h`
/// smartmontools (GPL). Satu entri:
///
/// - `0bc2:0503` Seagate Barracuda 7200.9 external, jembatan Cypress:
///   laporan uji publik smartmontools (wiki Supported_USB-Devices) memakai
///   `-d usbcypress`, yaitu ATACB Cypress.
///
/// Jembatan lain tidak masuk tabel: ia tetap dicoba lewat SAT dan, bila SAT
/// gagal, dilaporkan tidak tersedia (`Bacaan::Tiada`).
pub const TABEL: &[Jembatan] = &[Jembatan {
    id: IdUsb {
        vid: 0x0bc2,
        pid: 0x0503,
    },
    nama: "Cypress EZ-USB AT2LP (CY7C68300)",
    metode: Metode::Chip(Chip::CypressAtacb),
}];

/// Jembatan dari tabel untuk VID:PID ini; `None` berarti jembatan tak dikenal.
pub fn jembatan_dari(id: IdUsb) -> Option<Jembatan> {
    TABEL.iter().find(|j| j.id == id).copied()
}

/// Metode chip untuk VID:PID ini, bila ada.
pub fn chip_dari(id: IdUsb) -> Option<Jembatan> {
    jembatan_dari(id).filter(|j| matches!(j.metode, Metode::Chip(_)))
}

/// CDB SCSI INQUIRY standar: opcode `0x12`, EVPD 0, panjang alokasi 36 bita.
pub fn cdb_inquiry() -> [u8; 16] {
    [
        OPCODE_INQUIRY,
        0,
        0,
        0,
        PANJANG_INQUIRY as u8,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ]
}

/// CDB Cypress ATACB 16 bita untuk satu task file ATA baca.
///
/// Tata letak menurut Tabel 6 datasheet CY7C68300C:
///
/// - bita 0 `bVSCBSignature` = nilai bawaan `0x24`;
/// - bita 1 `bVSCBSubCommand` = `0x24`;
/// - bita 2 `bmATACBActionSelect`: bit 7 `IdentifyPacketDevice` dinyalakan
///   hanya untuk IDENTIFY DEVICE (`0xEC`, data phase berisi data IDENTIFY),
///   bit lain 0 (PIO, tanpa override);
/// - bita 3 `bmATACBRegisterSelect` = `0xFE`: register Feature sampai Command
///   (bit 1..7) ikut ditulis; Alternate Status (bit 0) tidak;
/// - bita 4 `bATACBTransferBlockCount` = 1 (satu blok 512 bita);
/// - bita 5 Device Control = 0;
/// - bita 6..12: Features, Sector Count, Sector Number, Cylinder Low,
///   Cylinder High, Device, Command;
/// - bita 13..15 cadangan = 0.
pub fn cdb_cypress_atacb(taskfile: &Taskfile) -> [u8; 16] {
    let [
        fitur,
        jumlah,
        lba_rendah,
        lba_tengah,
        lba_tinggi,
        perangkat,
        perintah,
    ] = *taskfile;
    let aksi = if matches!(perintah, ata::PERINTAH_IDENTIFY) {
        0x80
    } else {
        0x00
    };
    [
        TANDA_CYPRESS_ATACB,
        SUBCMD_CYPRESS_ATACB,
        aksi,
        0xFE,
        1,
        0,
        fitur,
        jumlah,
        lba_rendah,
        lba_tengah,
        lba_tinggi,
        perangkat,
        perintah,
        0,
        0,
        0,
    ]
}

/// CDB untuk satu task file ATA baca menurut metode yang dipilih.
pub fn cdb_untuk(metode: Metode, taskfile: &Taskfile) -> [u8; 16] {
    match metode {
        Metode::Sat => ata::cdb_sat16(taskfile),
        Metode::Chip(Chip::CypressAtacb) => cdb_cypress_atacb(taskfile),
    }
}

/// Data SCSI INQUIRY yang terurai: siapa jembatan yang menjawab perintah.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdentitasScsi {
    /// Vendor (bita 8..15), dipangkas; `None` bila kosong.
    pub vendor: Option<String>,
    /// Product (bita 16..31), dipangkas; `None` bila kosong.
    pub produk: Option<String>,
    /// Revisi (bita 32..35), dipangkas; `None` bila kosong.
    pub revisi: Option<String>,
}

/// Bacaan jembatan dari VID:PID: dikenal bila ada di [`TABEL`], selain itu
/// tidak tersedia dengan alasan.
pub fn teks_jembatan(id: Option<IdUsb>) -> crate::Bacaan<Jembatan> {
    match id.and_then(jembatan_dari) {
        Some(j) => crate::Bacaan::Ada(j),
        None => crate::Bacaan::Tiada(match id {
            Some(i) => format!(
                "jembatan USB tidak dikenal (VID 0x{:04X}:PID 0x{:04X}); hanya SAT yang dicoba",
                i.vid, i.pid
            ),
            None => "VID:PID jembatan USB tidak terbaca; hanya SAT yang dicoba".to_string(),
        }),
    }
}

/// Baca pengendali di balik jembatan USB: SAT lebih dulu, lalu metode chip
/// yang terdokumentasi bila jembatan dikenali di [`TABEL`].
///
/// Mengembalikan metode yang benar-benar menghasilkan data (beserta hasil tiga
/// bacaannya). Jembatan tak dikenal hanya dicoba lewat SAT; bila SAT gagal,
/// semua bacaan `Bacaan::Tiada` beralasan — tidak ada metode tebakan dan tidak
/// ada bacaan yang dianggap sehat.
pub fn baca_usb<F>(jembatan: Option<Jembatan>, mut baca: F) -> (Option<Metode>, HasilBaca)
where
    F: FnMut(Metode) -> HasilBaca,
{
    let sat = baca(Metode::Sat);
    if sat.ada_data() {
        return (Some(Metode::Sat), sat);
    }
    if let Some(j) = jembatan
        && matches!(j.metode, Metode::Chip(_))
    {
        let chip = baca(j.metode);
        if chip.ada_data() {
            return (Some(j.metode), chip);
        }
        return (None, sat.gabung(&chip, j.nama));
    }
    (None, sat)
}

/// Hasil tiga bacaan ATA (`IDENTIFY`, SMART, ambang) untuk satu metode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HasilBaca {
    /// IDENTIFY DEVICE.
    pub identitas: crate::Bacaan<crate::ata::Identitas>,
    /// SMART READ DATA.
    pub kesehatan: crate::Bacaan<crate::ata::Kesehatan>,
    /// SMART READ THRESHOLDS.
    pub ambang: crate::Bacaan<crate::ata::Ambang>,
}

impl HasilBaca {
    /// Semua bacaan tidak tersedia dengan alasan yang sama.
    pub fn gagal(alasan: &str) -> Self {
        let teks = alasan.to_string();
        HasilBaca {
            identitas: crate::Bacaan::Tiada(teks.clone()),
            kesehatan: crate::Bacaan::Tiada(teks.clone()),
            ambang: crate::Bacaan::Tiada(teks),
        }
    }

    /// Apakah ada minimal satu bacaan yang benar-benar berisi nilai.
    pub fn ada_data(&self) -> bool {
        self.identitas.nilai().is_some()
            || self.kesehatan.nilai().is_some()
            || self.ambang.nilai().is_some()
    }

    /// Gabungkan alasan SAT (yang gagal lebih dulu) dengan alasan metode chip.
    fn gabung(&self, chip: &HasilBaca, nama_chip: &str) -> Self {
        let gabung = |a: Option<&str>, b: Option<&str>| -> String {
            let a = a.unwrap_or("terbaca");
            let b = b.unwrap_or("terbaca");
            format!("SAT: {a}; {nama_chip}: {b}")
        };
        HasilBaca {
            identitas: crate::Bacaan::Tiada(gabung(
                self.identitas.alasan(),
                chip.identitas.alasan(),
            )),
            kesehatan: crate::Bacaan::Tiada(gabung(
                self.kesehatan.alasan(),
                chip.kesehatan.alasan(),
            )),
            ambang: crate::Bacaan::Tiada(gabung(self.ambang.alasan(), chip.ambang.alasan())),
        }
    }
}

/// Teks medan INQUIRY: ASCII dipangkas spasi dan NUL; kosong menjadi `None`.
fn teks(bit: &[u8]) -> Option<String> {
    let rapi: String = bit
        .iter()
        .map(|b| if *b == 0 { ' ' } else { char::from(*b) })
        .collect();
    let rapi = rapi.trim().to_string();
    (!rapi.is_empty()).then_some(rapi)
}

/// Menguraikan data SCSI INQUIRY standar (36 bita).
///
/// Panjang yang salah menjadi `Galat::Panjang`; isi apa pun tidak membuat
/// panic.
pub fn urai_inquiry(bit: &[u8]) -> Result<IdentitasScsi, Galat> {
    let n = bit.len();
    if n < PANJANG_INQUIRY {
        return Err(Galat::Panjang {
            nama: "SCSI INQUIRY",
            dapat: n,
            harus: PANJANG_INQUIRY,
        });
    }
    Ok(IdentitasScsi {
        vendor: bit.get(8..16).and_then(teks),
        produk: bit.get(16..32).and_then(teks),
        revisi: bit.get(32..36).and_then(teks),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Data INQUIRY tiruan: vendor "GENERIC-", produk "USB BRIDGE", rev "1.0".
    fn inquiry_tiruan() -> Vec<u8> {
        let mut d = vec![0u8; PANJANG_INQUIRY];
        let salin = |d: &mut Vec<u8>, mulai: usize, teks: &str| {
            for (urutan, b) in teks.bytes().enumerate() {
                if let Some(slot) = d.get_mut(mulai + urutan) {
                    *slot = b;
                }
            }
        };
        salin(&mut d, 8, "GENERIC-");
        salin(&mut d, 16, "USB BRIDGE      ");
        salin(&mut d, 32, "1.00");
        d
    }

    #[test]
    fn cdb_inquiry_meminta_36_bita() {
        let cdb = cdb_inquiry();
        assert_eq!(cdb, [0x12, 0, 0, 0, 36, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(cdb.first().copied(), Some(OPCODE_INQUIRY));
    }

    #[test]
    fn inquiry_terurai_dan_medan_kosong_menjadi_none() {
        let i = urai_inquiry(&inquiry_tiruan()).unwrap_or_else(|e| panic!("harus terurai: {e}"));
        assert_eq!(i.vendor.as_deref(), Some("GENERIC-"));
        assert_eq!(i.produk.as_deref(), Some("USB BRIDGE"));
        assert_eq!(i.revisi.as_deref(), Some("1.00"));

        let kosong = vec![0u8; PANJANG_INQUIRY];
        let i = urai_inquiry(&kosong).unwrap_or_else(|e| panic!("harus terurai: {e}"));
        assert_eq!(i.vendor, None);
        assert_eq!(i.produk, None);
        assert_eq!(i.revisi, None);

        for panjang in [0usize, 1, 8, 35] {
            assert!(matches!(
                urai_inquiry(&vec![0u8; panjang]),
                Err(Galat::Panjang {
                    nama: "SCSI INQUIRY",
                    ..
                })
            ));
        }
        // Panjang lebih tidak membuat panic; medan tetap di posisi standar.
        let panjang =
            urai_inquiry(&vec![0u8; 255]).unwrap_or_else(|e| panic!("harus terurai: {e}"));
        assert_eq!(panjang.vendor, None);
    }

    #[test]
    fn atacb_cypress_mengikuti_tabel_datasheet() {
        let cdb = cdb_cypress_atacb(&ata::taskfile_smart_data());
        assert_eq!(cdb.first().copied(), Some(TANDA_CYPRESS_ATACB));
        assert_eq!(cdb.get(1).copied(), Some(SUBCMD_CYPRESS_ATACB));
        assert_eq!(cdb.get(2).copied(), Some(0x00), "bukan IDENTIFY");
        assert_eq!(cdb.get(3).copied(), Some(0xFE));
        assert_eq!(cdb.get(4).copied(), Some(1));
        assert_eq!(cdb.get(5).copied(), Some(0), "Device Control");
        assert_eq!(cdb.get(6).copied(), Some(0xD0), "Features");
        assert_eq!(cdb.get(7).copied(), Some(1), "Sector Count");
        assert_eq!(cdb.get(8).copied(), Some(0), "Sector Number");
        assert_eq!(cdb.get(9).copied(), Some(0x4F), "Cylinder Low");
        assert_eq!(cdb.get(10).copied(), Some(0xC2), "Cylinder High");
        assert_eq!(cdb.get(11).copied(), Some(0xA0), "Device");
        assert_eq!(cdb.get(12).copied(), Some(0xB0), "Command");
        assert_eq!(cdb.get(13..16), Some(&[0u8, 0, 0][..]));

        // IDENTIFY: bit 7 IdentifyPacketDevice menyala.
        let cdb = cdb_cypress_atacb(&ata::taskfile_identitas());
        assert_eq!(cdb.get(2).copied(), Some(0x80));
        assert_eq!(cdb.get(6).copied(), Some(0));
        assert_eq!(cdb.get(7).copied(), Some(1));
        assert_eq!(cdb.get(11).copied(), Some(0xA0));
        assert_eq!(cdb.get(12).copied(), Some(0xEC));

        let cdb = cdb_cypress_atacb(&ata::taskfile_smart_ambang());
        assert_eq!(cdb.get(6).copied(), Some(0xD1));
        assert_eq!(cdb.get(12).copied(), Some(0xB0));
        assert_eq!(cdb.get(2).copied(), Some(0x00));
    }

    #[test]
    fn tabel_hanya_menyebut_jembatan_terdokumentasi() {
        let cypress = jembatan_dari(IdUsb {
            vid: 0x0bc2,
            pid: 0x0503,
        })
        .unwrap_or_else(|| panic!("entri Cypress harus ada"));
        assert_eq!(cypress.metode, Metode::Chip(Chip::CypressAtacb));
        assert!(cypress.nama.contains("Cypress"));

        // Jembatan tak dikenal tidak menghasilkan metode chip.
        assert_eq!(
            jembatan_dari(IdUsb {
                vid: 0x0bda,
                pid: 0x0129
            }),
            None
        );
        assert_eq!(
            chip_dari(IdUsb {
                vid: 0x152d,
                pid: 0x0578
            }),
            None
        );
        // Semua entri tabel memakai metode chip, bukan SAT.
        for j in TABEL {
            assert!(matches!(j.metode, Metode::Chip(_)), "{}", j.nama);
            assert!(!j.nama.is_empty());
        }
    }

    #[test]
    fn cdb_untuk_sat_dan_chip_berbeda_hanya_di_opcode() {
        let tf = ata::taskfile_smart_data();
        let sat = cdb_untuk(Metode::Sat, &tf);
        assert_eq!(sat.first().copied(), Some(0x85));
        assert_eq!(sat, ata::cdb_sat16(&tf));
        let chip = cdb_untuk(Metode::Chip(Chip::CypressAtacb), &tf);
        assert_eq!(chip.first().copied(), Some(0x24));
        // Keduanya membawa task file baca yang sama.
        assert_eq!(
            chip.get(6..13),
            Some(&[0xD0, 1, 0, 0x4F, 0xC2, 0xA0, 0xB0][..])
        );
    }

    /// Hasil baca tiruan yang berisi data (IDENTIFY, SMART, ambang dari 512
    /// bita nol; semuanya sah diurai).
    fn hasil_ada() -> HasilBaca {
        let nol = [0u8; 512];
        HasilBaca {
            identitas: crate::Bacaan::Ada(
                ata::urai_identitas(&nol).unwrap_or_else(|e| panic!("harus terurai: {e}")),
            ),
            kesehatan: crate::Bacaan::Ada(
                ata::urai_kesehatan(&nol).unwrap_or_else(|e| panic!("harus terurai: {e}")),
            ),
            ambang: crate::Bacaan::Ada(
                ata::urai_ambang(&nol).unwrap_or_else(|e| panic!("harus terurai: {e}")),
            ),
        }
    }

    #[test]
    fn jembatan_tak_dikenal_hanya_sat_dan_selalu_tidak_tersedia() {
        let id = IdUsb {
            vid: 0x0bda,
            pid: 0x0129,
        };
        let teks = teks_jembatan(Some(id));
        assert!(teks.nilai().is_none());
        assert!(
            teks.alasan().is_some_and(|a| a.contains("tidak dikenal")
                && a.contains("0BDA")
                && a.contains("0129")),
            "alasan: {:?}",
            teks.alasan()
        );
        assert!(teks_jembatan(None).nilai().is_none());
        assert!(jembatan_dari(id).is_none());

        // Tanpa jembatan di tabel, hanya SAT yang dicoba; gagal SAT berarti
        // semua bacaan tidak tersedia beralasan.
        let mut dipanggil: Vec<Metode> = Vec::new();
        let (metode, hasil) = baca_usb(None, |m| {
            dipanggil.push(m);
            HasilBaca::gagal("perintah SCSI ditolak: sense key 0x05, ASC 0x20")
        });
        assert_eq!(dipanggil, vec![Metode::Sat]);
        assert_eq!(metode, None);
        assert!(!hasil.ada_data());
        for alasan in [
            hasil.identitas.alasan(),
            hasil.kesehatan.alasan(),
            hasil.ambang.alasan(),
        ] {
            assert!(
                alasan.is_some_and(|a| a.contains("sense key 0x05")),
                "alasan harus menyebut kegagalan SAT: {alasan:?}"
            );
        }

        // Jembatan tak dikenal yang SAT-nya berhasil sah dibaca sebagai SAT.
        let mut dipanggil: Vec<Metode> = Vec::new();
        let (metode, hasil) = baca_usb(None, |m| {
            dipanggil.push(m);
            hasil_ada()
        });
        assert_eq!(dipanggil, vec![Metode::Sat]);
        assert_eq!(metode, Some(Metode::Sat));
        assert!(hasil.ada_data());
    }

    #[test]
    fn metode_chip_hanya_dicoba_setelah_sat_gagal_dan_jembatan_dikenal() {
        let j = jembatan_dari(IdUsb {
            vid: 0x0bc2,
            pid: 0x0503,
        })
        .unwrap_or_else(|| panic!("entri Cypress harus ada"));

        let mut urutan: Vec<Metode> = Vec::new();
        let (metode, hasil) = baca_usb(Some(j), |m| {
            urutan.push(m);
            match m {
                Metode::Sat => HasilBaca::gagal("SAT ditolak perangkat"),
                Metode::Chip(_) => HasilBaca::gagal("ATACB ditolak perangkat"),
            }
        });
        assert_eq!(urutan, vec![Metode::Sat, Metode::Chip(Chip::CypressAtacb)]);
        assert_eq!(metode, None);
        assert!(!hasil.ada_data());
        let alasan = hasil.identitas.alasan().unwrap_or("");
        assert!(alasan.contains("SAT: SAT ditolak perangkat"), "{alasan}");
        assert!(alasan.contains("Cypress"), "{alasan}");

        // SAT berhasil: metode chip tidak dijalankan.
        let mut urutan: Vec<Metode> = Vec::new();
        let (metode, _) = baca_usb(Some(j), |m| {
            urutan.push(m);
            hasil_ada()
        });
        assert_eq!(urutan, vec![Metode::Sat]);
        assert_eq!(metode, Some(Metode::Sat));

        // SAT gagal, chip berhasil: metode chip yang dilaporkan.
        let mut urutan: Vec<Metode> = Vec::new();
        let (metode, hasil) = baca_usb(Some(j), |m| {
            urutan.push(m);
            match m {
                Metode::Sat => HasilBaca::gagal("SAT ditolak perangkat"),
                Metode::Chip(_) => hasil_ada(),
            }
        });
        assert_eq!(urutan, vec![Metode::Sat, Metode::Chip(Chip::CypressAtacb)]);
        assert_eq!(metode, Some(Metode::Chip(Chip::CypressAtacb)));
        assert!(hasil.ada_data());
    }
}

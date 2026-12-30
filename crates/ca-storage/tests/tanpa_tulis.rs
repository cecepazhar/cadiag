//! Penjaga "tidak ada jalur tulis" dan "tidak bergantung pada crate CADiag".
//!
//! Uji ini membaca sumber crate sendiri. Ia bukan pengganti tinjauan kode,
//! tetapi ikut gagal bila seseorang menambahkan panggilan atau modus buka
//! untuk menulis.

/// Seluruh sumber crate.
const SUMBER: [(&str, &str); 9] = [
    ("src/lib.rs", include_str!("../src/lib.rs")),
    ("src/galat.rs", include_str!("../src/galat.rs")),
    ("src/ata.rs", include_str!("../src/ata.rs")),
    ("src/atribut.rs", include_str!("../src/atribut.rs")),
    ("src/nvme.rs", include_str!("../src/nvme.rs")),
    ("src/usb.rs", include_str!("../src/usb.rs")),
    ("src/win.rs", include_str!("../src/win.rs")),
    ("src/linux.rs", include_str!("../src/linux.rs")),
    ("src/lain.rs", include_str!("../src/lain.rs")),
];

/// Nama API atau modus buka yang hanya ada di jalur tulis.
const TERLARANG: [&str; 12] = [
    "WriteFile",
    "GENERIC_WRITE",
    "FILE_WRITE",
    "FILE_APPEND_DATA",
    "SetFilePointer",
    "SetEndOfFile",
    "FSCTL_",
    "O_WRONLY",
    "O_RDWR",
    "O_CREAT",
    "OpenOptions",
    "write_all",
];

#[test]
fn tidak_ada_api_atau_modus_tulis_di_sumber() {
    for (nama, isi) in SUMBER {
        for larangan in TERLARANG {
            assert!(
                !isi.contains(larangan),
                "{nama} memuat {larangan:?} yang hanya ada di jalur tulis"
            );
        }
    }
}

#[test]
fn sumber_masih_memakai_buka_baca_saja() {
    // Windows: CreateFileW dengan akses 0 atau GENERIC_READ.
    let win = include_str!("../src/win.rs");
    assert!(win.contains("CreateFileW"));
    assert!(win.contains("AKSES_TANPA_HAK"));
    assert!(win.contains("AKSES_BACA"));
    assert!(win.contains("AKSES_BACA: u32 = 0x8000_0000"));
    // Linux: File::open berarti O_RDONLY.
    let linux = include_str!("../src/linux.rs");
    assert!(linux.contains("File::open"));
    assert!(!linux.contains("File::create"));
}

#[test]
fn perintah_ata_hanya_baca() {
    let win = include_str!("../src/win.rs");
    let linux = include_str!("../src/linux.rs");
    let ata = include_str!("../src/ata.rs");

    // Satu-satunya IOCTL ATA adalah IOCTL_ATA_PASS_THROUGH (buffered), bukan
    // versi DIRECT, dan tidak ada SMART tulis. Jalur USB menambah satu IOCTL
    // baca saja, IOCTL_SCSI_PASS_THROUGH (buffered), yang CDB-nya dibatasi
    // uji `jembatan_usb_hanya_baca`.
    assert!(win.contains("IOCTL_ATA_PASS_THROUGH"));
    for larangan in [
        "IOCTL_ATA_PASS_THROUGH_DIRECT",
        "IOCTL_SCSI_PASS_THROUGH_DIRECT",
        "SMART_SEND_DRIVE_COMMAND",
        "SMART_RCV_DRIVE_DATA",
        "BENDERA_DATA_OUT",
        "BENDERA_DMA",
        "BENDERA_48BIT",
    ] {
        assert!(!win.contains(larangan), "win.rs memuat {larangan:?}");
    }
    // Handle SMART meminta hak tulis karena CTL_CODE ioctl-nya menuntutnya;
    // hanya fungsi buka_smart yang memakai konstanta itu.
    assert!(win.contains("AKSES_SMART: u32 = 0x8000_0000 | 0x4000_0000"));
    assert!(win.contains("fn buka_smart("));
    let sebelum_uji = win.split("#[cfg(test)]").next().unwrap_or("");
    assert_eq!(
        sebelum_uji.matches("AKSES_SMART").count(),
        3,
        "AKSES_SMART hanya boleh muncul di deklarasi, dokumennya, dan buka_smart"
    );

    // Modul ata hanya bisa membentuk dua perintah ATA, keduanya baca.
    assert!(ata.contains("PERINTAH_IDENTIFY: u8 = 0xEC"));
    assert!(ata.contains("PERINTAH_SMART: u8 = 0xB0"));
    for larangan in [
        "DOWNLOAD_MICROCODE",
        "SECURITY_ERASE",
        "SANITIZE",
        "SET_FEATURES",
        "DATA_OUT",
    ] {
        assert!(!ata.contains(larangan), "ata.rs memuat {larangan:?}");
    }

    // Linux: SG_IO hanya arah dari perangkat, CDB hanya ATA PASS-THROUGH(16)
    // PIO data-in.
    assert!(linux.contains("SG_DXFER_FROM_DEV"));
    assert!(!linux.contains("SG_DXFER_TO_DEV"));
    assert!(linux.contains("fn perintah_scsi("));
    assert!(linux.contains("ata::cdb_sat16"));
    assert!(!linux.contains("fn cdb_ata16("), "CDB dibangun di ata.rs");
}

#[test]
fn jembatan_usb_hanya_baca() {
    let win = include_str!("../src/win.rs");
    let usb = include_str!("../src/usb.rs");
    let ata = include_str!("../src/ata.rs");

    // Windows: satu IOCTL SCSI baca, arah data hanya dari perangkat.
    assert!(win.contains("IOCTL_SCSI_PASS_THROUGH: u32 = 0x0004_D004"));
    assert!(win.contains("fn kirim_scsi("));
    assert!(win.contains("data_masuk: 1"));
    assert!(win.contains("usb::cdb_inquiry()"));
    assert!(win.contains("usb::cdb_untuk("));
    // Tidak ada IOCTL tulis/reset atau bendera data ke perangkat.
    for larangan in [
        "IOCTL_SCSI_PASS_THROUGH_DIRECT",
        "IOCTL_SCSI_MINIPORT",
        "IOCTL_SCSI_GET_INQUIRY",
        "SCSIOP_",
        "data_masuk: 0",
    ] {
        assert!(!win.contains(larangan), "win.rs memuat {larangan:?}");
    }

    // Modul usb hanya membentuk tiga CDB baca: INQUIRY 0x12, SAT 0x85 (di
    // ata.rs), dan Cypress ATACB 0x24. Tidak ada opcode SCSI tulis.
    assert!(usb.contains("OPCODE_INQUIRY: u8 = 0x12"));
    assert!(usb.contains("OPCODE_CYPRESS_ATACB: u8 = 0x24"));
    assert!(usb.contains("SUBCMD_CYPRESS_ATACB: u8 = 0x24"));
    assert!(ata.contains("pub fn cdb_sat16("));
    assert!(ata.contains("0x85,"));
    for larangan in ["WRITE", "0x0A", "0x2A", "0x8A", "0x55", "0xEA"] {
        assert!(!usb.contains(larangan), "usb.rs memuat {larangan:?}");
    }

    // Modul usb murni: tanpa OS, tanpa I/O, tanpa unsafe.
    for larangan in [
        "std::fs",
        "std::process",
        "unsafe",
        "DeviceIoControl",
        "ioctl",
    ] {
        assert!(!usb.contains(larangan), "usb.rs memuat {larangan:?}");
    }
    // Hanya SAT dan satu metode chip terdokumentasi yang dibentuk.
    assert!(usb.contains("Metode::Sat"));
    assert!(usb.contains("Chip::CypressAtacb"));
}

#[test]
fn tidak_bergantung_pada_crate_cadiag() {
    let cargo = include_str!("../Cargo.toml");
    assert!(
        !cargo.contains("cadiag-"),
        "ca-storage tidak boleh bergantung pada crate CADiag"
    );
    assert!(cargo.contains("name = \"ca-storage\""));
    // Bagian [dependencies] harus kosong: crate ini hanya memakai std.
    let dependensi = cargo.split("[dependencies]").nth(1).unwrap_or("");
    let isi: Vec<&str> = dependensi
        .lines()
        .map(str::trim)
        .filter(|b| !b.is_empty() && !b.starts_with('#'))
        .collect();
    assert!(
        isi.is_empty(),
        "ca-storage hanya boleh memakai std, dapat: {isi:?}"
    );
}

//! Penjaga "tidak ada jalur tulis" dan "tidak bergantung pada crate CADiag".
//!
//! Uji ini membaca sumber crate sendiri. Ia bukan pengganti tinjauan kode,
//! tetapi ikut gagal bila seseorang menambahkan panggilan atau modus buka
//! untuk menulis.

/// Seluruh sumber crate.
const SUMBER: [(&str, &str); 6] = [
    ("src/lib.rs", include_str!("../src/lib.rs")),
    ("src/galat.rs", include_str!("../src/galat.rs")),
    ("src/nvme.rs", include_str!("../src/nvme.rs")),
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
    // IOCTL yang dipakai hanya pembacaan.
    for (nama, isi) in SUMBER {
        assert!(
            !isi.contains("IOCTL_ATA_PASS_THROUGH"),
            "{nama} memuat IOCTL tulis/perintah passthrough ATA"
        );
    }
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

//! Penjaga: luas sumber `cadiag-tests` tidak memuat penulisan MSR/register
//! atau API tulis.
//!
//! Uji ini membaca sumber crate sendiri. `unsafe` hanya boleh ada di
//! pembungkus kecil `frekuensi_windows.rs` yang punya komentar SAFETY.

const SUMBER: [(&str, &str); 6] = [
    ("src/lib.rs", include_str!("../src/lib.rs")),
    ("src/stres.rs", include_str!("../src/stres.rs")),
    ("src/sumber.rs", include_str!("../src/sumber.rs")),
    (
        "src/frekuensi_windows.rs",
        include_str!("../src/frekuensi_windows.rs"),
    ),
    (
        "src/frekuensi_linux.rs",
        include_str!("../src/frekuensi_linux.rs"),
    ),
    ("Cargo.toml", include_str!("../Cargo.toml")),
];

/// API tulis yang tidak boleh ada di crate tes.
const TERLARANG: [&str; 14] = [
    "wrmsr",
    "write_msr",
    "WriteMsr",
    "ioctl_write",
    "MSR_WRITE",
    "outb",
    "outw",
    "outl",
    "WriteFile",
    "DeviceIoControl",
    "std::fs::write",
    "File::create",
    "OpenOptions",
    "write_all",
];

#[test]
fn tidak_ada_penulisan_msr_register_atau_berkas() {
    let mut semua = String::new();
    for (nama, isi) in SUMBER {
        for larangan in TERLARANG {
            assert!(
                !isi.contains(larangan),
                "{nama} memuat {larangan:?} yang dilarang"
            );
        }
        semua.push_str(isi);
    }
    assert!(
        !semua.contains("unsafe fn") && !semua.contains("asm!"),
        "tidak boleh ada fungsi unsafe atau assembly baru"
    );
}

#[test]
fn unsafe_hanya_di_pembungkus_frekuensi_windows() {
    let frekuensi = include_str!("../src/frekuensi_windows.rs");
    let lain = [
        include_str!("../src/lib.rs"),
        include_str!("../src/stres.rs"),
        include_str!("../src/sumber.rs"),
        include_str!("../src/frekuensi_linux.rs"),
    ];
    for isi in lain {
        for pola in ["unsafe {", "unsafe fn", "unsafe extern"] {
            assert!(
                !isi.contains(pola),
                "unsafe hanya boleh di frekuensi_windows.rs (ditemukan {pola:?})"
            );
        }
    }
    assert!(frekuensi.contains("SAFETY:"));
    assert!(frekuensi.contains("CallNtPowerInformation"));
}

#[test]
fn jumlah_thread_terbatas_dan_batas_suhu_tidak_bisa_diubah() {
    let stres = include_str!("../src/stres.rs");
    assert!(stres.contains("pub const BATAS_SUHU_C: f64 = 95.0"));
    assert!(stres.contains("pub const SELISIH_BATAS_CPU_C: f64 = 5.0"));
    assert!(stres.contains("pub const BATAS_WAKTU_TANPA_SUHU: Duration = Duration::from_secs(60)"));
    assert!(stres.contains("THREAD_MAKS: usize = 256"));
    assert!(
        !stres.contains("pub batas_suhu"),
        "batas suhu tidak boleh bisa diatur pemanggil"
    );
}

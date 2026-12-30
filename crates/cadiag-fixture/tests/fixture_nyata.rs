//! Pemeriksaan fixture PC yang tersimpan di repositori.
//!
//! Fixture asli sudah disamarkan, jadi pengenal aslinya memang tidak ada lagi
//! di sini. Yang diperiksa: strukturnya utuh, semua checksum sah, dan setiap
//! medan pengenal bertanda sintetis (`CADX`, `0xCA`, `0xCA 0xDA`).

use std::path::PathBuf;

use cadiag_fixture::anon::{AWALAN_SERIAL, UUID_TANDA};
use cadiag_fixture::bundle;
use cadiag_fixture::smbios;

fn folder_fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("fixtures")
        .join("pc-2026-12-30")
}

#[test]
fn fixture_pc_lengkap_utuh_dan_bersih() {
    let Ok(berkas) = bundle::baca_kumpulan(&folder_fixture()) else {
        panic!("folder fixture harus terbaca");
    };
    let nama: Vec<String> = berkas.iter().map(|b| b.nama.clone()).collect();
    assert_eq!(nama.len(), 11, "daftar berkas: {nama:?}");
    for harus in [
        "smbios.bin",
        "edid-00.bin",
        "edid-07.bin",
        "nvme0-identify.bin",
        "nvme0-health.bin",
    ] {
        assert!(nama.iter().any(|n| n == harus), "{harus} harus ada");
    }

    let Ok(hasil) = bundle::periksa_kumpulan(&berkas) else {
        panic!("fixture harus lolos pemeriksaan");
    };
    assert_eq!(hasil.berkas, 11);
    assert_eq!(hasil.blok_edid, 8, "delapan blok EDID");
    assert!(
        hasil.serial >= 14,
        "medan serial bertanda sintetis: {}",
        hasil.serial
    );

    let Some(smbios_isi) = berkas
        .iter()
        .find(|b| b.nama == "smbios.bin")
        .map(|b| b.isi.clone())
    else {
        panic!("smbios.bin harus ada");
    };
    let Ok(daftar) = smbios::struktur(&smbios_isi) else {
        panic!("tabel SMBIOS harus terbaca");
    };
    assert_eq!(daftar.len(), 64, "jumlah struktur SMBIOS");
    for jenis in [1u8, 2, 3, 17, 127] {
        assert!(
            daftar.iter().any(|s| s.jenis == jenis),
            "struktur jenis {jenis} harus ada"
        );
    }
}

#[test]
fn fixture_pc_memuat_penanda_sintetis() {
    let dir = folder_fixture();
    let Ok(smbios_isi) = std::fs::read(dir.join("smbios.bin")) else {
        panic!("smbios.bin harus terbaca");
    };
    let teks = String::from_utf8_lossy(&smbios_isi).to_string();
    assert!(teks.contains(AWALAN_SERIAL), "serial sintetis SMBIOS");

    let Ok(daftar) = smbios::struktur(&smbios_isi) else {
        panic!("tabel SMBIOS harus terbaca");
    };
    let Some(tipe1) = daftar.iter().find(|s| s.jenis == 1) else {
        panic!("struktur tipe 1 harus ada");
    };
    let Some(uuid) = smbios_isi.get(tipe1.awal + 8..tipe1.awal + 24) else {
        panic!("UUID tipe 1 harus ada");
    };
    assert_eq!(uuid.get(0..2), Some(UUID_TANDA.as_slice()), "tanda UUID");
    assert_eq!(
        uuid.get(6).map(|b| b >> 4),
        Some(4),
        "UUID sintetis berversi 4"
    );

    let Ok(nvme) = std::fs::read(dir.join("nvme0-identify.bin")) else {
        panic!("nvme0-identify.bin harus terbaca");
    };
    let sn = nvme
        .get(4..24)
        .map(|x| String::from_utf8_lossy(x).to_string())
        .unwrap_or_default();
    assert!(
        sn.trim().starts_with(AWALAN_SERIAL),
        "nomor seri NVMe harus sintetis: {sn:?}"
    );
    let model = nvme
        .get(24..64)
        .map(|x| String::from_utf8_lossy(x).to_string())
        .unwrap_or_default();
    assert!(
        model.starts_with("ADATA"),
        "model NVMe tidak boleh ikut diganti: {model:?}"
    );
}

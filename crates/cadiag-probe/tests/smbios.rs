//! Uji parser SMBIOS: tabel tiruan, tabel fixture PC nyata, data terpotong,
//! dan fuzz singkat.

use std::path::PathBuf;

use cadiag_probe::smbios::{
    self, ArrayMemori, Bios, Memori, Papan, Prosesor, SmbiosError, Struktur, Tabel,
};

fn tulis(buf: &mut [u8], offset: usize, isi: &[u8]) {
    if let Some(b) = buf.get_mut(offset..offset + isi.len()) {
        b.copy_from_slice(isi);
    }
}

fn tulis16(buf: &mut [u8], offset: usize, nilai: u16) {
    tulis(buf, offset, &nilai.to_le_bytes());
}

fn tulis32(buf: &mut [u8], offset: usize, nilai: u32) {
    tulis(buf, offset, &nilai.to_le_bytes());
}

/// Menyusun satu struktur: jenis, isi tetap setelah 4 bita kepala, strings.
fn struktur(jenis: u8, handle: u16, isi: &[u8], strings: &[&str]) -> Vec<u8> {
    let panjang = 4 + isi.len();
    let mut keluar = vec![jenis, panjang as u8];
    keluar.extend_from_slice(&handle.to_le_bytes());
    keluar.extend_from_slice(isi);
    if strings.is_empty() {
        keluar.extend_from_slice(&[0, 0]);
    } else {
        for teks in strings {
            keluar.extend_from_slice(teks.as_bytes());
            keluar.push(0);
        }
        keluar.push(0);
    }
    keluar
}

/// Tabel tiruan berisi tipe 0, 2, 4, 16, 17 (dua modul), dan 127.
fn tabel_contoh() -> Vec<u8> {
    let mut tabel = Vec::new();

    // Tipe 0 (BIOS): 16 bita isi.
    let mut bios = vec![0u8; 16];
    tulis(&mut bios, 0, &[1, 2]);
    tulis(&mut bios, 4, &[3]);
    tabel.extend(struktur(
        0,
        0x0000,
        &bios,
        &["VEKTOR", "1.2.3", "10/07/2025"],
    ));

    // Tipe 2 (papan): 11 bita isi.
    let mut papan = vec![0u8; 11];
    tulis(&mut papan, 0, &[1, 2, 3, 4]);
    tabel.extend(struktur(
        2,
        0x0001,
        &papan,
        &["VEKTOR", "PAPAN-X", "REV 1", "SERIAL", "ASSET", "Lokasi"],
    ));

    // Tipe 4 (prosesor): 40 bita isi.
    let mut cpu = vec![0u8; 40];
    tulis(&mut cpu, 0, &[1]);
    tulis(&mut cpu, 3, &[2]);
    tulis(&mut cpu, 12, &[3]);
    tulis16(&mut cpu, 16, 3000);
    tulis16(&mut cpu, 18, 2500);
    tulis(&mut cpu, 31, &[6, 6, 12]);
    tabel.extend(struktur(
        4,
        0x0002,
        &cpu,
        &["SOCKET 0", "VEKTOR CPU", "Contoh CPU @ 2.5GHz"],
    ));

    // Tipe 16 (array memori): 19 bita isi.
    let mut array = vec![0u8; 19];
    tulis(&mut array, 0, &[3, 3, 3]);
    tulis32(&mut array, 3, 16_777_216);
    tulis16(&mut array, 9, 2);
    tabel.extend(struktur(16, 0x0010, &array, &[]));

    // Dua modul tipe 17: 36 bita isi (panjang struktur 40).
    // Offset isi = offset struktur - 4.
    for (handle, lokasi, kecepatan) in [
        (0x0011u16, "ChannelA-DIMM0", 2133u16),
        (0x0012, "ChannelB-DIMM0", 2400),
    ] {
        let mut m = vec![0u8; 36];
        tulis16(&mut m, 0, 0x0010); // array handle (0x04)
        tulis16(&mut m, 2, 0xFFFE); // error info handle (0x06)
        tulis16(&mut m, 4, 64); // total width (0x08)
        tulis16(&mut m, 6, 64); // data width (0x0A)
        tulis16(&mut m, 8, 8192); // size MB (0x0C)
        tulis(&mut m, 10, &[0x0B]); // form factor (0x0E)
        tulis(&mut m, 12, &[1]); // device locator idx (0x10)
        tulis(&mut m, 13, &[2]); // bank locator idx (0x11)
        tulis(&mut m, 14, &[0x1D]); // memory type LPDDR3 (0x12)
        tulis16(&mut m, 17, kecepatan); // speed (0x15)
        tulis(&mut m, 19, &[3]); // manufacturer idx (0x17)
        tulis(&mut m, 22, &[4]); // part number idx (0x1A)
        tulis16(&mut m, 28, kecepatan); // configured speed (0x20)
        tabel.extend(struktur(
            17,
            handle,
            &m,
            &[lokasi, "BANK 0", "Samsung", "PN-CONTOH"],
        ));
    }

    // Penutup.
    tabel.extend(struktur(127, 0x00FF, &[], &[]));
    tabel
}

fn raw_dari(tabel: &[u8], mayor: u8, minor: u8) -> Vec<u8> {
    let mut raw = vec![0u8, mayor, minor, 0];
    raw.extend_from_slice(&(tabel.len() as u32).to_le_bytes());
    raw.extend_from_slice(tabel);
    raw
}

fn folder_fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("fixtures")
        .join("pc-2026-12-30")
}

fn tabel_fixture() -> Tabel {
    let path = folder_fixture().join("smbios.bin");
    let Ok(isi) = std::fs::read(&path) else {
        panic!("fixture {} harus terbaca", path.display());
    };
    let Ok(tabel) = smbios::urai_raw(&isi) else {
        panic!("fixture SMBIOS harus terurai");
    };
    tabel
}

#[test]
fn tabel_contoh_terbaca_utuh() {
    let tabel = smbios::urai_raw(&raw_dari(&tabel_contoh(), 3, 2)).unwrap_or_default();
    assert!(tabel.berakhir);
    assert!(!tabel.terpotong);
    assert_eq!(tabel.versi, Some((3, 2)));
    assert_eq!(tabel.struktur.len(), 7);
    let jenis: Vec<u8> = tabel.struktur.iter().map(|s| s.jenis).collect();
    assert_eq!(jenis, vec![0, 2, 4, 16, 17, 17, 127]);
}

#[test]
fn string_dan_medan_tabel_contoh_terbaca() {
    let tabel = smbios::urai_raw(&raw_dari(&tabel_contoh(), 3, 0)).unwrap_or_default();
    let b: Bios = smbios::bios(&tabel).unwrap_or(Bios {
        pembuat: None,
        versi: None,
        tanggal: None,
    });
    assert_eq!(b.pembuat.as_deref(), Some("VEKTOR"));
    assert_eq!(b.versi.as_deref(), Some("1.2.3"));
    assert_eq!(b.tanggal.as_deref(), Some("10/07/2025"));

    let p: Papan = smbios::papan(&tabel).unwrap_or(Papan {
        pembuat: None,
        produk: None,
        versi: None,
    });
    assert_eq!(p.pembuat.as_deref(), Some("VEKTOR"));
    assert_eq!(p.produk.as_deref(), Some("PAPAN-X"));
    assert_eq!(p.versi.as_deref(), Some("REV 1"));

    let c: Prosesor = smbios::prosesor(&tabel).unwrap_or(Prosesor {
        soket: None,
        pembuat: None,
        versi: None,
        maks_mhz: None,
        kini_mhz: None,
        inti: None,
        thread: None,
    });
    assert_eq!(c.soket.as_deref(), Some("SOCKET 0"));
    assert_eq!(c.versi.as_deref(), Some("Contoh CPU @ 2.5GHz"));
    assert_eq!(c.maks_mhz, Some(3000));
    assert_eq!(c.kini_mhz, Some(2500));
    assert_eq!(c.inti, Some(6));
    assert_eq!(c.thread, Some(12));

    let m: Vec<Memori> = smbios::memori(&tabel);
    assert_eq!(m.len(), 2);
    let pertama = m.first();
    assert_eq!(
        pertama.and_then(|x| x.lokasi.as_deref()),
        Some("ChannelA-DIMM0")
    );
    assert_eq!(
        pertama.and_then(|x| x.kapasitas_byte),
        Some(8 * 1024 * 1024 * 1024)
    );
    assert_eq!(pertama.and_then(|x| x.kecepatan_mts), Some(2133));
    assert_eq!(pertama.and_then(|x| x.kecepatan_terpasang_mts), Some(2133));
    assert_eq!(pertama.and_then(|x| x.jenis.as_deref()), Some("LPDDR3"));
    assert_eq!(
        pertama.and_then(|x| x.nomor_bagian.as_deref()),
        Some("PN-CONTOH")
    );

    let a: Vec<ArrayMemori> = smbios::array_memori(&tabel);
    assert_eq!(a.len(), 1);
    assert_eq!(a.first().and_then(|x| x.jumlah_slot), Some(2));
}

#[test]
fn slot_kosong_dan_ukuran_diperluas_dibaca_benar() {
    // Tipe 17 dengan Size 0 (slot kosong) tidak masuk daftar; Size 0x7FFF
    // memakai Extended Size di 0x1C.
    let mut tabel_buf = Vec::new();
    let kosong = vec![0u8; 36];
    tabel_buf.extend(struktur(17, 0x0001, &kosong, &["DIMM 0"]));
    let mut besar = vec![0u8; 36];
    tulis16(&mut besar, 8, 0x7FFF); // size (0x0C): pakai Extended Size
    tulis32(&mut besar, 24, 32768); // extended size (0x1C) dalam MB
    tulis(&mut besar, 10, &[0]);
    tulis(&mut besar, 12, &[1]);
    tulis(&mut besar, 14, &[0x1A]);
    tabel_buf.extend(struktur(17, 0x0002, &besar, &["DIMM 1", "Bank 1"]));
    tabel_buf.extend(struktur(127, 0x00FF, &[], &[]));

    let tabel = smbios::urai_tabel(&tabel_buf);
    let m = smbios::memori(&tabel);
    assert_eq!(m.len(), 1, "slot kosong tidak dicantumkan");
    assert_eq!(
        m.first().and_then(|x| x.kapasitas_byte),
        Some(32768 * 1024 * 1024)
    );
    assert_eq!(m.first().and_then(|x| x.jenis.as_deref()), Some("DDR4"));
    assert_eq!(m.first().and_then(|x| x.lokasi.as_deref()), Some("DIMM 1"));
}

#[test]
fn terpotong_di_tengah_struktur_menyisakan_yang_utuh() {
    let tabel = tabel_contoh();
    let utuh = smbios::urai_tabel(&tabel);
    assert!(utuh.berakhir);
    assert!(!utuh.terpotong);

    for potong in [1usize, 3, 20, 41, 60, 90, 180, 300] {
        let sebagian = tabel.get(..potong).unwrap_or(&[]);
        let hasil: Tabel = smbios::urai_tabel(sebagian);
        assert!(hasil.terpotong || !hasil.berakhir, "potong {potong}");
        assert!(
            hasil.struktur.len() < utuh.struktur.len(),
            "potong {potong} harus kehilangan struktur"
        );
        for s in &hasil.struktur {
            assert!(s.data.len() >= 4);
        }
    }
    // Satu bita terakhir dibuang: struktur terakhir masih lengkap bagian
    // tetapnya, tetapi tabel tidak boleh dianggap berakhir.
    let ujung = tabel.get(..tabel.len() - 1).unwrap_or(&[]);
    let hasil = smbios::urai_tabel(ujung);
    assert!(hasil.terpotong);
    assert!(!hasil.berakhir);
}

#[test]
fn setiap_awalan_tabel_tidak_pernah_panic() {
    let tabel = tabel_contoh();
    for panjang in 0..=tabel.len() {
        let sebagian = tabel.get(..panjang).unwrap_or(&[]);
        let hasil = smbios::urai_tabel(sebagian);
        // Tidak boleh ada struktur yang melampaui data.
        for s in &hasil.struktur {
            assert!(s.data.len() >= 4);
        }
    }
}

#[test]
fn tabel_kosong_dan_rusak_tidak_panic() {
    let kosong = smbios::urai_tabel(&[]);
    assert!(kosong.terpotong);
    assert!(kosong.struktur.is_empty());
    assert!(!kosong.berakhir);

    let rusak = [0u8, 0, 0, 0, 0, 0, 0, 0];
    let hasil = smbios::urai_tabel(&rusak);
    assert!(hasil.terpotong);
    assert!(hasil.struktur.is_empty());

    let acak: Vec<u8> = (0..512u32).map(|i| (i * 73 + 11) as u8).collect();
    let hasil = smbios::urai_tabel(&acak);
    assert!(hasil.struktur.len() <= acak.len());
}

#[test]
fn kepala_raw_rusak_ditolak() {
    assert_eq!(smbios::urai_raw(&[0u8; 7]), Err(SmbiosError::TerlaluPendek));
    let mut pendek = vec![0u8; 8];
    tulis32(&mut pendek, 4, 3);
    assert_eq!(smbios::urai_raw(&pendek), Err(SmbiosError::PanjangTidakSah));
}

#[test]
fn panjang_dinyatakan_lebih_panjang_dari_data_ditandai_terpotong() {
    let tabel = tabel_contoh();
    let mut raw = raw_dari(&tabel, 3, 0);
    let lebih = (tabel.len() as u32) + 100;
    tulis32(&mut raw, 4, lebih);
    let hasil = smbios::urai_raw(&raw).unwrap_or_default();
    assert!(hasil.terpotong);
    assert!(hasil.berakhir);
}

#[test]
fn penanda_kosong_firmware_dilewati() {
    assert!(smbios::penanda_kosong("None"));
    assert!(smbios::penanda_kosong("Not Available"));
    assert!(smbios::penanda_kosong("To Be Filled By O.E.M."));
    assert!(!smbios::penanda_kosong("Samsung"));
    assert!(!smbios::penanda_kosong("10/07/2025"));
}

#[test]
fn nama_jenis_memori_mengenali_ddr_dan_lpddr() {
    assert_eq!(smbios::nama_jenis_memori(0x1D), Some("LPDDR3"));
    assert_eq!(smbios::nama_jenis_memori(0x1A), Some("DDR4"));
    assert_eq!(smbios::nama_jenis_memori(0x22), Some("DDR5"));
    assert_eq!(smbios::nama_jenis_memori(0x00), None);
}

#[test]
fn fuzz_singkat_tanpa_panic() {
    let mut keadaan = 0x1234_5678_u32;
    for panjang in [0usize, 1, 7, 8, 9, 16, 64, 257] {
        let mut buf = Vec::with_capacity(panjang);
        for _ in 0..panjang {
            keadaan = keadaan.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            buf.push((keadaan >> 16) as u8);
        }
        let _ = smbios::urai_tabel(&buf);
        let _ = smbios::urai_raw(&buf);
    }
}

#[test]
fn fixture_pc_terbaca_utuh() {
    let tabel = tabel_fixture();
    assert!(
        tabel.berakhir,
        "tabel fixture harus berakhir dengan tipe 127"
    );
    assert!(!tabel.terpotong, "tabel fixture tidak boleh terpotong");
    assert_eq!(tabel.versi, Some((3, 0)));
    assert_eq!(tabel.struktur.len(), 64, "jumlah struktur SMBIOS fixture");
    assert!(smbios::semua(&tabel, 0).count() >= 1);
    assert!(smbios::semua(&tabel, 2).count() >= 1);
    assert!(smbios::semua(&tabel, 4).count() >= 1);
    assert_eq!(smbios::semua(&tabel, 17).count(), 2);
}

#[test]
fn fixture_pc_bios_papan_prosesor_memori() {
    let tabel = tabel_fixture();

    let bios: Bios = smbios::bios(&tabel).unwrap_or(Bios {
        pembuat: None,
        versi: None,
        tanggal: None,
    });
    assert!(!bios.pembuat.clone().unwrap_or_default().is_empty());
    assert!(
        bios.versi.clone().unwrap_or_default().contains("N25ET"),
        "versi BIOS fixture: {:?}",
        bios.versi
    );
    assert_eq!(bios.tanggal.as_deref(), Some("10/07/2025"));

    let papan: Papan = smbios::papan(&tabel).unwrap_or(Papan {
        pembuat: None,
        produk: None,
        versi: None,
    });
    assert_eq!(papan.pembuat.as_deref(), Some("LENOVO"));
    assert_eq!(papan.produk.as_deref(), Some("20LES30000"));
    assert_eq!(papan.versi.as_deref(), Some("SDK0J40697 WIN"));

    let cpu: Prosesor = smbios::prosesor(&tabel).unwrap_or(Prosesor {
        soket: None,
        pembuat: None,
        versi: None,
        maks_mhz: None,
        kini_mhz: None,
        inti: None,
        thread: None,
    });
    assert_eq!(cpu.soket.as_deref(), Some("U3E1"));
    assert_eq!(cpu.inti, Some(4));
    assert_eq!(cpu.thread, Some(8));
    assert_eq!(cpu.maks_mhz, Some(2100));
    assert_eq!(cpu.kini_mhz, Some(1900));

    let m: Vec<Memori> = smbios::memori(&tabel);
    assert_eq!(m.len(), 2, "dua modul terpasang");
    for (modul, lokasi) in m.iter().zip(["ChannelA-DIMM0", "ChannelB-DIMM0"]) {
        assert_eq!(modul.lokasi.as_deref(), Some(lokasi));
        assert_eq!(modul.kapasitas_byte, Some(8 * 1024 * 1024 * 1024));
        assert_eq!(modul.kecepatan_mts, Some(2133));
        assert_eq!(modul.kecepatan_terpasang_mts, Some(2133));
        assert_eq!(modul.jenis.as_deref(), Some("LPDDR3"));
        assert_eq!(modul.pembuat.as_deref(), Some("Samsung"));
        assert_eq!(modul.nomor_bagian.as_deref(), Some("K4EBE304EB-EGCG"));
    }

    let a = smbios::array_memori(&tabel);
    assert_eq!(a.first().and_then(|x| x.jumlah_slot), Some(2));
}

#[test]
fn fixture_pc_terpotong_tetap_terbaca_sebagian() {
    let path = folder_fixture().join("smbios.bin");
    let Ok(isi) = std::fs::read(&path) else {
        panic!("fixture harus terbaca");
    };
    let utuh = tabel_fixture();
    for potong in [10usize, 100, 400, 800, 1200, 1600, 2400] {
        let sebagian = isi.get(..potong).unwrap_or(&[]);
        let Ok(tabel) = smbios::urai_raw(sebagian) else {
            panic!("kepala fixture harus tetap terbaca pada potong {potong}");
        };
        assert!(tabel.terpotong, "potong {potong} harus ditandai terpotong");
        assert!(
            tabel.struktur.len() < utuh.struktur.len(),
            "potong {potong} harus kehilangan struktur"
        );
        // Semua struktur yang tersisa tetap bisa diakses tanpa panic.
        for s in &tabel.struktur {
            let _ = s.teks(4);
            let _ = s.kata(4);
        }
    }
    // Potong satu bita di ujung: semua bagian tetap utuh, tetapi penanda
    // string-set penutup ikut hilang sehingga tabel tidak boleh dianggap lengkap.
    let ujung = isi.get(..isi.len() - 1).unwrap_or(&[]);
    let tabel = smbios::urai_raw(ujung).unwrap_or_default();
    assert!(tabel.terpotong);
    assert!(
        !tabel.berakhir,
        "tabel tanpa NUL penutup tidak boleh dianggap berakhir"
    );
    assert_eq!(tabel.struktur.len(), utuh.struktur.len());
}

#[test]
fn versi_smbios_nol_dianggap_tidak_tersedia() {
    let mut raw = vec![0u8; 8 + 4];
    // Kepala: dipakai 0, versi 0.0, panjang tabel 4.
    if let Some(panjang) = raw.get_mut(4..8) {
        panjang.copy_from_slice(&4u32.to_le_bytes());
    }
    let tabel = smbios::urai_raw(&raw).unwrap_or_else(|e| panic!("kepala harus sah: {e}"));
    assert_eq!(
        tabel.versi, None,
        "versi 0.0 tidak boleh menjadi nomor versi"
    );
}

#[test]
fn struktur_aksesor_offset_aman() {
    let s = Struktur {
        jenis: 1,
        handle: 0,
        data: vec![1, 4, 0, 0],
        string: vec!["Satu".to_string()],
    };
    assert_eq!(s.bita(0), Some(1));
    assert_eq!(s.bita(99), None);
    assert_eq!(s.kata(0), Some(0x0401));
    assert_eq!(s.kata(99), None);
    assert_eq!(s.kata32(99), None);
    assert_eq!(s.teks(0).as_deref(), Some("Satu"));
    assert_eq!(s.string_ke(0), None);
    assert_eq!(s.string_ke(9), None);
    assert!(s.cukup(4));
    assert!(!s.cukup(5));
}

//! Uji integrasi RAM: batas memori dipatuhi pada alokasi nyata dan kesalahan
//! buatan terdeteksi dengan offset tepat (CD-020, FR-14).

use cadiag_tests::{
    GIB, SISA_MINIMAL_BYTES, batas_uji_ram, isi_pola, periksa_pola, pola_baku, status_memori,
    suntik_kesalahan_bita, uji_ram,
};

type Galat = Box<dyn std::error::Error>;

#[test]
fn ram_kosong_nyata_terbaca_dan_memenuhi_batas() -> Result<(), Galat> {
    let status = status_memori()?;
    assert!(status.total_bytes > 0, "total RAM harus positif");
    assert!(status.tersedia_bytes > 0, "RAM kosong harus positif");
    assert!(status.tersedia_bytes <= status.total_bytes);

    let batas = batas_uji_ram(status.tersedia_bytes);
    assert!(
        u128::from(batas.batas_bytes) * 100 <= u128::from(status.tersedia_bytes) * 70,
        "batas melebihi 70% RAM kosong"
    );
    if status.tersedia_bytes > GIB {
        assert!(status.tersedia_bytes - batas.batas_bytes >= SISA_MINIMAL_BYTES);
    }
    Ok(())
}

#[test]
fn uji_ram_nyata_mematuhi_batas_dan_melaporkan_gb() -> Result<(), Galat> {
    let status = status_memori()?;
    let batas = batas_uji_ram(status.tersedia_bytes);
    if batas.batas_bytes < 4 * 1024 * 1024 {
        // Mesin dengan RAM kosong nyaris 1 GiB: uji harus menolak berjalan.
        assert!(cadiag_tests::uji_ram(4 * 1024 * 1024).is_err());
        return Ok(());
    }

    let laporan = uji_ram(4 * 1024 * 1024)?;
    assert_eq!(laporan.bytes_diuji, 4 * 1024 * 1024);
    assert!(laporan.bytes_diuji <= laporan.batas_bytes);
    assert!(laporan.tersedia_bytes - laporan.bytes_diuji >= SISA_MINIMAL_BYTES);
    assert!(u128::from(laporan.batas_bytes) * 100 <= u128::from(laporan.tersedia_bytes) * 70);
    assert!(laporan.gb_diuji() > 0.0);
    assert!((laporan.gb_diuji() - laporan.bytes_diuji as f64 / 1e9).abs() < 1e-9);
    assert!(laporan.lulus(), "RAM bersih harus lulus: {laporan:?}");
    assert_eq!(laporan.hasil.len(), 3);
    assert_eq!(laporan.total_kesalahan(), 0);
    for hasil in &laporan.hasil {
        assert_eq!(hasil.bytes_diuji, laporan.bytes_diuji);
        assert!(hasil.lulus());
    }
    Ok(())
}

#[test]
fn permintaan_melebihi_batas_dipotong_tanpa_melewati_70_persen() -> Result<(), Galat> {
    let status = status_memori()?;
    let batas = batas_uji_ram(status.tersedia_bytes);
    if batas.batas_bytes == 0 {
        assert!(uji_ram(1).is_err());
        return Ok(());
    }
    if batas.batas_bytes > 64 * 1024 * 1024 {
        // Batas nyata bisa ratusan MB; uji potong memakai nilai simulasi kecil
        // di uji unit. Di sini cukup pastikan permintaan kecil tidak melewati batas.
        let laporan = uji_ram(1)?;
        assert_eq!(laporan.bytes_diuji, 1);
        assert!(laporan.bytes_diuji <= laporan.batas_bytes);
        assert!(laporan.lulus());
        return Ok(());
    }
    let diminta = batas.batas_bytes + 1;
    let laporan = uji_ram(diminta)?;
    assert!(laporan.bytes_diuji <= batas.batas_bytes);
    assert!(laporan.bytes_diuji <= laporan.batas_bytes);
    Ok(())
}

#[test]
fn kesalahan_buatan_terdeteksi_di_semua_pola_pada_penyangga_nyata() {
    let ukuran = 64 * 1024 + 5;
    let mut penyangga = vec![0u8; ukuran];
    let offsets = [
        0u64,
        1,
        4095,
        4096,
        65_535,
        65_536,
        65_537,
        ukuran as u64 - 1,
    ];
    for pola in pola_baku() {
        isi_pola(&mut penyangga, pola);
        assert!(
            periksa_pola(&penyangga, pola).lulus(),
            "pola {pola:?} bersih"
        );
        for offset in offsets {
            isi_pola(&mut penyangga, pola);
            assert!(suntik_kesalahan_bita(&mut penyangga, offset));
            let hasil = periksa_pola(&penyangga, pola);
            assert!(
                !hasil.lulus(),
                "pola {pola:?} offset {offset} tidak terdeteksi"
            );
            assert_eq!(hasil.jumlah_kesalahan, 1);
            let contoh = hasil.kesalahan.first();
            assert!(contoh.is_some(), "contoh kesalahan hilang");
            if let Some(k) = contoh {
                assert_eq!(k.lebar, if offset >= 65_536 { 1 } else { 8 });
            }
        }
    }
}

#[test]
fn uji_nyata_suntik_kesalahan_satu_bita_terdeteksi() -> Result<(), Galat> {
    // Jalankan uji pada penyangga milik sendiri, lalu suntik setelah pola
    // terpasang untuk meniru RAM yang membalik satu bit.
    let mut penyangga = vec![0u8; 256 * 1024];
    for pola in pola_baku() {
        isi_pola(&mut penyangga, pola);
        let offset = 123_457u64;
        assert!(suntik_kesalahan_bita(&mut penyangga, offset));
        let hasil = periksa_pola(&penyangga, pola);
        assert!(!hasil.lulus());
        let contoh = hasil.kesalahan.first();
        assert!(contoh.is_some());
        if let Some(k) = contoh {
            assert!(k.offset <= offset);
            assert!(offset - k.offset < 8);
        }
    }
    Ok(())
}

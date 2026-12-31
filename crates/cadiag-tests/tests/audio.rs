//! Uji sinyal digital mesin audio CD-021 (FR-11).
//!
//! Semua uji di sini berjalan tanpa perangkat audio: generator murni, pengukur
//! frekuensi/level di memori, dan penjaga batas keselamatan.

use cadiag_tests::audio::sinyal::AMPLITUDO_PENUH;
use cadiag_tests::audio::teks::{
    self, AMPLITUDO_TIDAK_VALID, Bahasa, DATA_KOSONG, DURASI_TIDAK_VALID, FREKUENSI_TIDAK_VALID,
    LAJU_SAMPEL_TIDAK_VALID, SAMPEL_TIDAK_VALID, SAPUAN_TIDAK_VALID, VOLUME_TIDAK_VALID,
};
use cadiag_tests::audio::{
    AkumulatorLevel, BacaanLevel, BingkaiStereo, FaseAudio, GalatAudio, GeneratorNada,
    GeneratorSapuan, HITUNG_MUNDUR_MS, Kanal, PenjagaAudio, Teks, VOLUME_MULAI_PERSEN,
    faktor_volume, hitung_level_mikrofon, ukur_frekuensi, ukur_puncak, ukur_rms,
};

fn dekat(nilai: f32, target: f32, toleransi: f32) {
    assert!(
        (nilai - target).abs() <= toleransi,
        "nilai {nilai} di luar target {target} ± {toleransi}"
    );
}

fn nada(
    sample_rate: u32,
    frekuensi_hz: f32,
    kanal: Kanal,
    amplitudo: f32,
    jumlah: usize,
) -> Vec<BingkaiStereo> {
    match GeneratorNada::baru(sample_rate, frekuensi_hz, kanal, amplitudo) {
        Ok(generator) => generator.take(jumlah).collect(),
        Err(galat) => panic!("generator nada gagal: {}", galat.pesan().id),
    }
}

fn sampel_kiri(bingkai: &[BingkaiStereo]) -> Vec<f32> {
    bingkai.iter().map(|b| b.kiri).collect()
}

#[test]
fn kanal_kiri_hanya_membunyikan_kanal_kiri() {
    let bingkai = nada(48_000, 440.0, Kanal::Kiri, AMPLITUDO_PENUH, 48_000);
    assert!(bingkai.iter().all(|b| b.kanan == 0.0));
    assert!(bingkai.iter().any(|b| b.kiri > 0.9));
    match ukur_rms(&bingkai, Kanal::Kiri) {
        Some(rms) => dekat(rms, std::f32::consts::FRAC_1_SQRT_2, 0.002),
        None => panic!("RMS kiri tidak terbaca"),
    }
    match ukur_rms(&bingkai, Kanal::Kanan) {
        Some(rms) => dekat(rms, 0.0, 1e-7),
        None => panic!("RMS kanan tidak terbaca"),
    }
    assert!(ukur_frekuensi(&bingkai, Kanal::Kanan, 48_000).is_none());
    match ukur_frekuensi(&bingkai, Kanal::Kiri, 48_000) {
        Some(frekuensi) => dekat(frekuensi, 440.0, 2.0),
        None => panic!("frekuensi kiri tidak terbaca"),
    }
}

#[test]
fn kanal_kanan_hanya_membunyikan_kanal_kanan() {
    let bingkai = nada(48_000, 1000.0, Kanal::Kanan, AMPLITUDO_PENUH, 48_000);
    assert!(bingkai.iter().all(|b| b.kiri == 0.0));
    assert!(bingkai.iter().any(|b| b.kanan > 0.9));
    match ukur_rms(&bingkai, Kanal::Kanan) {
        Some(rms) => dekat(rms, std::f32::consts::FRAC_1_SQRT_2, 0.002),
        None => panic!("RMS kanan tidak terbaca"),
    }
    match ukur_rms(&bingkai, Kanal::Kiri) {
        Some(rms) => dekat(rms, 0.0, 1e-7),
        None => panic!("RMS kiri tidak terbaca"),
    }
    assert!(ukur_frekuensi(&bingkai, Kanal::Kiri, 48_000).is_none());
}

#[test]
fn kanal_keduanya_sama_di_kiri_dan_kanan() {
    let bingkai = nada(48_000, 440.0, Kanal::Keduanya, AMPLITUDO_PENUH, 4800);
    assert!(bingkai.iter().all(|b| b.kiri == b.kanan));
    match ukur_rms(&bingkai, Kanal::Keduanya) {
        Some(rms) => dekat(rms, std::f32::consts::FRAC_1_SQRT_2, 0.003),
        None => panic!("RMS kedua kanal tidak terbaca"),
    }
}

#[test]
fn frekuensi_nada_tepat_untuk_beberapa_nilai() {
    for frekuensi in [220.0f32, 440.0, 1000.0, 4000.0] {
        let bingkai = nada(48_000, frekuensi, Kanal::Kiri, 0.5, 48_000);
        match ukur_frekuensi(&bingkai, Kanal::Kiri, 48_000) {
            Some(terukur) => {
                let toleransi = (frekuensi * 0.005).max(1.0);
                dekat(terukur, frekuensi, toleransi);
            }
            None => panic!("frekuensi {frekuensi} tidak terbaca"),
        }
    }
}

#[test]
fn sapuan_nada_naik_dan_panjangnya_tepat() {
    let generator = match GeneratorSapuan::baru(
        48_000,
        200.0,
        2000.0,
        1000,
        Kanal::Keduanya,
        AMPLITUDO_PENUH,
    ) {
        Ok(g) => g,
        Err(galat) => panic!("generator sapuan gagal: {}", galat.pesan().id),
    };
    let bingkai: Vec<BingkaiStereo> = generator.collect();
    assert_eq!(bingkai.len(), 48_000);
    assert!(bingkai.iter().all(|b| b.kiri == b.kanan));

    let potong = |awal: usize, akhir: usize| -> Vec<BingkaiStereo> {
        bingkai.get(awal..akhir).unwrap_or(&[]).to_vec()
    };
    let ukur = |awal: usize, akhir: usize| -> f32 {
        match ukur_frekuensi(&potong(awal, akhir), Kanal::Kiri, 48_000) {
            Some(f) => f,
            None => panic!("frekuensi potongan {awal}..{akhir} tidak terbaca"),
        }
    };
    let f_awal = ukur(0, 4800);
    let f_tengah = ukur(21_600, 26_400);
    let f_akhir = ukur(43_200, 48_000);
    assert!(
        f_awal < f_tengah,
        "awal {f_awal} harus di bawah tengah {f_tengah}"
    );
    assert!(
        f_tengah < f_akhir,
        "tengah {f_tengah} harus di bawah akhir {f_akhir}"
    );
    dekat(f_awal, 290.0, 25.0);
    dekat(f_tengah, 1100.0, 25.0);
    dekat(f_akhir, 1910.0, 30.0);
}

#[test]
fn batas_keselamatan_mulai_30_persen_dan_hitung_mundur_3_detik() {
    let penjaga = PenjagaAudio::baru();
    assert_eq!(penjaga.volume_persen(), 30);
    assert_eq!(penjaga.volume_persen(), VOLUME_MULAI_PERSEN);
    assert_eq!(penjaga.sisa_hitung_mundur_ms(), HITUNG_MUNDUR_MS);
    assert_eq!(penjaga.fase(), FaseAudio::HitungMundur);
    assert_eq!(HITUNG_MUNDUR_MS, 3000);
    dekat(penjaga.faktor_volume(), 0.30, 1e-6);
}

#[test]
fn hitung_mundur_selesai_tepat_setelah_3000_ms() {
    let mut penjaga = PenjagaAudio::baru();
    assert_eq!(penjaga.maju(2999), FaseAudio::HitungMundur);
    assert_eq!(penjaga.sisa_hitung_mundur_ms(), 1);
    assert_eq!(penjaga.maju(1), FaseAudio::Memutar);
    assert_eq!(penjaga.sisa_hitung_mundur_ms(), 0);
    penjaga.selesaikan();
    assert_eq!(penjaga.fase(), FaseAudio::Selesai);
    penjaga.batalkan();
    assert_eq!(penjaga.fase(), FaseAudio::Selesai);
}

#[test]
fn pembatalan_dari_memutar_dan_volume_tidak_valid() {
    let mut penjaga = PenjagaAudio::baru();
    penjaga.maju(3000);
    assert_eq!(penjaga.fase(), FaseAudio::Memutar);
    assert!(penjaga.atur_volume(101).is_err());
    assert_eq!(penjaga.volume_persen(), 30);
    assert!(penjaga.atur_volume(80).is_ok());
    assert_eq!(penjaga.volume_persen(), 80);
    penjaga.batalkan();
    assert_eq!(penjaga.fase(), FaseAudio::Dibatalkan);
}

#[test]
fn nada_dengan_volume_30_persen_beramplitudo_0_30() {
    let penjaga = PenjagaAudio::baru();
    let generator =
        match GeneratorNada::dengan_volume(48_000, 440.0, Kanal::Kiri, penjaga.volume_persen()) {
            Ok(g) => g,
            Err(galat) => panic!("generator bervolume gagal: {}", galat.pesan().id),
        };
    let bingkai: Vec<BingkaiStereo> = generator.take(48_000).collect();
    match ukur_puncak(&bingkai, Kanal::Kiri) {
        Some(puncak) => dekat(puncak, 0.30, 0.005),
        None => panic!("puncak tidak terbaca"),
    }
    match ukur_rms(&bingkai, Kanal::Kiri) {
        Some(rms) => dekat(rms, 0.30 / std::f32::consts::SQRT_2, 0.003),
        None => panic!("RMS tidak terbaca"),
    }
}

#[test]
fn level_mikrofon_sinus_setengah_skala() {
    let bingkai = nada(48_000, 1000.0, Kanal::Kiri, 0.5, 48_000);
    let sampel = sampel_kiri(&bingkai);
    match hitung_level_mikrofon(&sampel) {
        BacaanLevel::Ada(level) => {
            dekat(level.rms, 0.353_553_4, 0.004);
            dekat(level.puncak, 0.5, 0.004);
            match level.rms_dbfs {
                Some(dbfs) => dekat(dbfs, -9.030_9, 0.1),
                None => panic!("dBFS RMS tidak terbaca"),
            }
            match level.puncak_dbfs {
                Some(dbfs) => dekat(dbfs, -6.020_6, 0.1),
                None => panic!("dBFS puncak tidak terbaca"),
            }
        }
        BacaanLevel::TidakTersedia { alasan } => {
            panic!("level mikrofon tidak tersedia: {}", alasan.id)
        }
    }
}

#[test]
fn level_mikrofon_kosong_hening_dan_tidak_hingga() {
    assert_eq!(
        hitung_level_mikrofon(&[]),
        BacaanLevel::TidakTersedia {
            alasan: DATA_KOSONG
        }
    );
    assert_eq!(
        hitung_level_mikrofon(&[0.25, f32::NAN]),
        BacaanLevel::TidakTersedia {
            alasan: SAMPEL_TIDAK_VALID
        }
    );
    let hening = vec![0.0f32; 1000];
    match hitung_level_mikrofon(&hening) {
        BacaanLevel::Ada(level) => {
            dekat(level.rms, 0.0, 1e-9);
            dekat(level.puncak, 0.0, 1e-9);
            assert!(level.rms_dbfs.is_none());
            assert!(level.puncak_dbfs.is_none());
        }
        BacaanLevel::TidakTersedia { alasan } => {
            panic!("sinyal hening seharusnya terukur: {}", alasan.id)
        }
    }
}

#[test]
fn akumulator_streaming_sama_dengan_slice() {
    let bingkai = nada(48_000, 777.0, Kanal::Kiri, 0.7, 24_000);
    let sampel = sampel_kiri(&bingkai);
    let langsung = hitung_level_mikrofon(&sampel);
    let mut akumulator = AkumulatorLevel::baru();
    for potongan in sampel.chunks(137) {
        for &nilai in potongan {
            akumulator.tambah(nilai);
        }
    }
    let berdampingan = akumulator.selesai();
    match (langsung, berdampingan) {
        (BacaanLevel::Ada(a), BacaanLevel::Ada(b)) => {
            dekat(a.rms, b.rms, 1e-6);
            dekat(a.puncak, b.puncak, 1e-6);
        }
        _ => panic!("hasil akumulator harus sama dengan pengukuran slice"),
    }
}

#[test]
fn parameter_generator_tidak_valid_ditolak() {
    assert!(matches!(
        GeneratorNada::baru(0, 440.0, Kanal::Kiri, 0.5),
        Err(GalatAudio { .. })
    ));
    assert_eq!(
        GeneratorNada::baru(48_000, 0.0, Kanal::Kiri, 0.5).err(),
        Some(GalatAudio::new(FREKUENSI_TIDAK_VALID))
    );
    assert_eq!(
        GeneratorNada::baru(48_000, 48_000.0, Kanal::Kiri, 0.5).err(),
        Some(GalatAudio::new(FREKUENSI_TIDAK_VALID))
    );
    assert_eq!(
        GeneratorNada::baru(48_000, 440.0, Kanal::Kiri, 1.5).err(),
        Some(GalatAudio::new(AMPLITUDO_TIDAK_VALID))
    );
    assert_eq!(
        faktor_volume(101).err(),
        Some(GalatAudio::new(VOLUME_TIDAK_VALID))
    );
    dekat(
        match faktor_volume(100) {
            Ok(v) => v,
            Err(_) => panic!("volume 100 harus sah"),
        },
        1.0,
        1e-6,
    );
    assert_eq!(
        GeneratorSapuan::baru(48_000, 0.0, 1000.0, 100, Kanal::Keduanya, 0.5).err(),
        Some(GalatAudio::new(SAPUAN_TIDAK_VALID))
    );
    assert_eq!(
        GeneratorSapuan::baru(48_000, 100.0, 24_000.0, 100, Kanal::Keduanya, 0.5).err(),
        Some(GalatAudio::new(SAPUAN_TIDAK_VALID))
    );
    assert_eq!(
        GeneratorSapuan::baru(48_000, 100.0, 1000.0, 0, Kanal::Keduanya, 0.5).err(),
        Some(GalatAudio::new(DURASI_TIDAK_VALID))
    );
    assert!(GeneratorSapuan::baru(0, 100.0, 1000.0, 100, Kanal::Keduanya, 0.5).is_err());
}

#[test]
fn galat_punya_pesan_dua_bahasa() {
    let galat = GalatAudio::new(LAJU_SAMPEL_TIDAK_VALID);
    assert_eq!(galat.pilih(Bahasa::Indonesia), LAJU_SAMPEL_TIDAK_VALID.id);
    assert_eq!(galat.pilih(Bahasa::Inggris), LAJU_SAMPEL_TIDAK_VALID.en);
    assert_eq!(Bahasa::Indonesia.kode(), "id");
    assert_eq!(Bahasa::Inggris.kode(), "en");
}

#[test]
fn semua_teks_tersedia_dalam_dua_bahasa() {
    let semua: [Teks; 27] = [
        teks::HITUNG_MUNDUR_3,
        teks::HITUNG_MUNDUR_2,
        teks::HITUNG_MUNDUR_1,
        teks::HITUNG_MUNDUR,
        teks::MULAI_KIRI,
        teks::MULAI_KANAN,
        teks::MULAI_KEDUANYA,
        teks::SAPUAN,
        teks::MIKROFON,
        teks::SELESAI,
        teks::DIBATALKAN,
        teks::TANPA_PERANGKAT,
        teks::MIKROFON_TANPA_PERANGKAT,
        teks::KANAL_TIDAK_DIDUKUNG,
        teks::FORMAT_TIDAK_DIDUKUNG,
        teks::GAGAL_STREAM,
        teks::FREKUENSI_TIDAK_VALID,
        teks::SAPUAN_TIDAK_VALID,
        teks::DURASI_TIDAK_VALID,
        teks::AMPLITUDO_TIDAK_VALID,
        teks::LAJU_SAMPEL_TIDAK_VALID,
        teks::VOLUME_TIDAK_VALID,
        teks::DATA_KOSONG,
        teks::SAMPEL_TIDAK_VALID,
        teks::SINYAL_HENING,
        teks::teks_hitung_mundur(3),
        teks::teks_hitung_mundur(0),
    ];
    for teks in semua {
        assert!(!teks.id.is_empty());
        assert!(!teks.en.is_empty());
        assert_ne!(teks.id, teks.en);
        assert_eq!(teks.pilih(Bahasa::Indonesia), teks.id);
        assert_eq!(teks.pilih(Bahasa::Inggris), teks.en);
    }
}

#[test]
fn suara_tidak_pernah_disimpan_ke_disk() {
    let sumber: [(&str, &str); 6] = [
        ("lib.rs", include_str!("../src/lib.rs")),
        ("audio/mod.rs", include_str!("../src/audio/mod.rs")),
        ("audio/teks.rs", include_str!("../src/audio/teks.rs")),
        ("audio/sinyal.rs", include_str!("../src/audio/sinyal.rs")),
        ("audio/penjaga.rs", include_str!("../src/audio/penjaga.rs")),
        (
            "audio/perangkat.rs",
            include_str!("../src/audio/perangkat.rs"),
        ),
    ];
    let terlarang = [
        "std::fs",
        "fs::",
        "File::",
        "OpenOptions",
        "BufWriter",
        "write_all",
        "hound",
        ".wav",
    ];
    for (nama, isi) in sumber {
        for token in terlarang {
            assert!(
                !isi.contains(token),
                "berkas {nama} memuat {token}; suara tidak boleh ditulis ke disk"
            );
        }
    }
}

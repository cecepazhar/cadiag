//! Uji parser EDID: blok tiruan, blok ekstensi CEA-861, fixture PC nyata,
//! data rusak dan terpotong, serta fuzz singkat tanpa panic.

use std::path::PathBuf;

use cadiag_probe::edid::{self, GalatEdid, Kromatisitas};

const KEPALA: [u8; 8] = [0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x00];

const SRGB: Kromatisitas = Kromatisitas {
    rx: 655,
    ry: 338,
    gx: 307,
    gy: 614,
    bx: 154,
    by: 61,
    wx: 320,
    wy: 337,
};

fn tulis(buf: &mut [u8], offset: usize, isi: &[u8]) {
    if let Some(b) = buf.get_mut(offset..offset + isi.len()) {
        b.copy_from_slice(isi);
    }
}

fn perbaiki_checksum(blok: &mut [u8]) {
    if blok.len() != edid::BLOK {
        return;
    }
    let mut jumlah: u8 = 0;
    if let Some(isi) = blok.get(..edid::BLOK - 1) {
        for b in isi {
            jumlah = jumlah.wrapping_add(*b);
        }
    }
    if let Some(last) = blok.get_mut(edid::BLOK - 1) {
        *last = jumlah.wrapping_neg();
    }
}

/// Menulis koordinat kromatisitas ke bita 25..35 blok dasar.
fn tulis_kromatisitas(buf: &mut [u8], k: &Kromatisitas) {
    let tinggi = |v: u16| (v & 0x03) as u8;
    let rendah = |v: u16| ((v >> 2) & 0xFF) as u8;
    let b25 = (tinggi(k.rx) << 6) | (tinggi(k.ry) << 4) | (tinggi(k.gx) << 2) | tinggi(k.gy);
    let b26 = (tinggi(k.bx) << 6) | (tinggi(k.by) << 4) | (tinggi(k.wx) << 2) | tinggi(k.wy);
    tulis(
        buf,
        25,
        &[
            b25,
            b26,
            rendah(k.rx),
            rendah(k.ry),
            rendah(k.gx),
            rendah(k.gy),
            rendah(k.bx),
            rendah(k.by),
            rendah(k.wx),
            rendah(k.wy),
        ],
    );
}

/// Satu DTD 18 bita untuk lebar x tinggi pada jam piksel tertentu.
fn dtd(lebar: u32, tinggi: u32, jam_khz: u32) -> [u8; 18] {
    let mut d = [0u8; 18];
    let jam = (jam_khz / 10) as u16;
    tulis(&mut d, 0, &jam.to_le_bytes());
    tulis(&mut d, 2, &[(lebar & 0xFF) as u8]);
    tulis(&mut d, 4, &[(((lebar >> 8) & 0x0F) as u8) << 4]);
    tulis(&mut d, 5, &[(tinggi & 0xFF) as u8]);
    tulis(&mut d, 7, &[(((tinggi >> 8) & 0x0F) as u8) << 4]);
    d
}

/// Deskriptor tampilan 18 bita dengan tag tertentu dan isi 13 bita.
fn deskriptor(tag: u8, isi: &[u8]) -> [u8; 18] {
    let mut d = [0u8; 18];
    tulis(&mut d, 3, &[tag]);
    let n = isi.len().min(13);
    tulis(&mut d, 5, isi.get(..n).unwrap_or(&[]));
    d
}

/// Blok dasar 128 bita tiruan tanpa ekstensi dan tanpa timing terperinci.
fn blok_dasar(
    pabrikan: [u8; 2],
    kode: u16,
    versi: (u8, u8),
    cm: (u8, u8),
    kroma: Option<&Kromatisitas>,
    nama: Option<&str>,
) -> Vec<u8> {
    let mut b = vec![0u8; edid::BLOK];
    tulis(&mut b, 0, &KEPALA);
    tulis(&mut b, 8, &pabrikan);
    tulis(&mut b, 10, &kode.to_le_bytes());
    tulis(&mut b, 18, &[versi.0, versi.1, 0x80, cm.0, cm.1, 120, 0x0A]);
    if let Some(k) = kroma {
        tulis_kromatisitas(&mut b, k);
    }
    // Slot 0: DTD atau deskriptor dummy (0x10).
    tulis(&mut b, 54, &deskriptor(0x10, &[]));
    // Slot 1: nama 0xFC atau deskriptor dummy.
    let slot1 = match nama {
        Some(n) => deskriptor(0xFC, format!("{n}\n").as_bytes()),
        None => deskriptor(0x10, &[]),
    };
    tulis(&mut b, 54 + 18, &slot1);
    // Slot 2: nomor seri 0xFF yang tidak boleh ikut tersimpan parser.
    tulis(&mut b, 54 + 36, &deskriptor(0xFF, b"SN1234567890\n"));
    // Slot 3: batas rentang 0xFD.
    tulis(&mut b, 54 + 54, &deskriptor(0xFD, &[0x30, 0x4B, 0x1E]));
    perbaiki_checksum(&mut b);
    b
}

/// Mengganti slot DTD pertama lalu menghitung ulang checksum.
fn dengan_timing(mut b: Vec<u8>, timing: [u8; 18]) -> Vec<u8> {
    tulis(&mut b, 54, &timing);
    perbaiki_checksum(&mut b);
    b
}

/// Menyatakan jumlah blok ekstensi di bita 126 lalu menghitung ulang checksum.
fn dengan_ekstensi(mut b: Vec<u8>, jumlah: u8) -> Vec<u8> {
    tulis(&mut b, 126, &[jumlah]);
    perbaiki_checksum(&mut b);
    b
}

/// Satu blok ekstensi CEA-861 128 bita dengan blok data dan DTD.
fn ekstensi_cea(blok_data: &[u8], dtd_ekstensi: &[[u8; 18]]) -> Vec<u8> {
    let mut blk = vec![0u8; edid::BLOK];
    tulis(
        &mut blk,
        0,
        &[0x02, 0x03, (4 + blok_data.len()) as u8, 0x00],
    );
    tulis(&mut blk, 4, blok_data);
    let mut pos = 4 + blok_data.len();
    for t in dtd_ekstensi {
        tulis(&mut blk, pos, t);
        pos += 18;
    }
    perbaiki_checksum(&mut blk);
    blk
}

/// Blok ekstensi dengan isi bebas (tag dan bita lain sudah diisi pemanggil).
fn blok_ekstensi(isi: &[u8]) -> Vec<u8> {
    let mut blk = vec![0u8; edid::BLOK];
    tulis(&mut blk, 0, isi);
    perbaiki_checksum(&mut blk);
    blk
}

fn folder_fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("fixtures")
        .join("pc-2026-12-30")
}

#[test]
fn edid_tiruan_srgb_terurai() {
    let dasar = dengan_timing(
        blok_dasar(
            [0x30, 0xAE],
            0x40AF,
            (1, 4),
            (31, 17),
            Some(&SRGB),
            Some("TEST PANEL"),
        ),
        dtd(1920, 1080, 148_500),
    );
    let e = edid::urai(&dasar).unwrap_or_else(|g| panic!("EDID tiruan harus terurai: {g}"));
    assert_eq!(e.pabrikan.as_deref(), Some("LEN"));
    assert_eq!(e.kode_produk, 0x40AF);
    assert_eq!(e.versi, (1, 4));
    assert_eq!((e.lebar_cm, e.tinggi_cm), (31, 17));
    assert_eq!(e.nama.as_deref(), Some("TEST PANEL"));
    assert_eq!(e.ekstensi_dinyatakan, 0);
    assert!(e.ekstensi.is_empty());
    assert!(e.catatan.is_empty(), "catatan: {:?}", e.catatan);
    let (t, asal) = e.resolusi().unwrap_or_else(|| panic!("timing harus ada"));
    assert_eq!((t.lebar, t.tinggi), (1920, 1080));
    assert_eq!(t.jam_piksel_khz, 148_500);
    assert!(!t.interlaced);
    assert_eq!(asal, "EDID DTD blok dasar");
    assert_eq!(e.diagonal_mm(), Some(354));
    assert_eq!(e.klaim_gamut().as_deref(), Some("sRGB"));
    // Nomor seri deskriptor 0xFF tidak boleh ikut tersimpan.
    let debug = format!("{e:?}");
    assert!(
        !debug.contains("SN1234567890"),
        "nomor seri tersimpan: {debug}"
    );
}

#[test]
fn edid_tanpa_nama_kroma_dan_timing_menjadi_kosong() {
    let dasar = blok_dasar([0x30, 0xAE], 0x0001, (1, 3), (0, 0), None, None);
    let e = edid::urai(&dasar).unwrap_or_else(|g| panic!("EDID harus terurai: {g}"));
    assert!(e.nama.is_none());
    assert!(e.kromatisitas.is_none());
    assert!(e.timing_dasar.is_empty());
    assert!(e.resolusi().is_none());
    assert!(e.diagonal_mm().is_none());
    assert!(e.klaim_gamut().is_none());
}

#[test]
fn gamut_mengenali_primaries_baku_dan_kustom() {
    let baku: [(&str, Kromatisitas); 4] = [
        ("sRGB", SRGB),
        (
            "Adobe RGB (1998)",
            Kromatisitas {
                rx: 655,
                ry: 338,
                gx: 215,
                gy: 727,
                bx: 154,
                by: 61,
                wx: 320,
                wy: 337,
            },
        ),
        (
            "DCI-P3 (D65)",
            Kromatisitas {
                rx: 696,
                ry: 328,
                gx: 271,
                gy: 707,
                bx: 154,
                by: 61,
                wx: 320,
                wy: 337,
            },
        ),
        (
            "BT.2020",
            Kromatisitas {
                rx: 725,
                ry: 299,
                gx: 174,
                gy: 816,
                bx: 134,
                by: 47,
                wx: 320,
                wy: 337,
            },
        ),
    ];
    for (nama, k) in baku {
        let dasar = blok_dasar([0x30, 0xAE], 1, (1, 4), (30, 17), Some(&k), None);
        let e = edid::urai(&dasar).unwrap_or_else(|g| panic!("EDID harus terurai: {g}"));
        assert_eq!(e.klaim_gamut().as_deref(), Some(nama), "gamut {nama}");
    }
    let kustom = Kromatisitas {
        rx: 600,
        ry: 350,
        gx: 250,
        gy: 700,
        bx: 150,
        by: 80,
        wx: 320,
        wy: 337,
    };
    let dasar = blok_dasar([0x30, 0xAE], 1, (1, 4), (30, 17), Some(&kustom), None);
    let e = edid::urai(&dasar).unwrap_or_else(|g| panic!("EDID harus terurai: {g}"));
    let gamut = e.klaim_gamut().unwrap_or_default();
    assert!(
        gamut.starts_with("primer kustom R 0.586,0.342"),
        "gamut kustom: {gamut}"
    );
}

#[test]
fn ekstensi_cea861_membawa_colorimetry_dan_dtd() {
    // Blok video (tag 2, 2 bita) lalu Colorimetry Data Block (tag 7, tag
    // lanjutan 0x05) dengan opRGB dan BT.2020 RGB.
    let data_blocks = [0x42, 16, 31, 0xE3, 0x05, 0x90, 0x00];
    let ext = ekstensi_cea(&data_blocks, &[dtd(1280, 720, 74_250)]);
    let mut penuh = dengan_ekstensi(
        blok_dasar([0x30, 0xAE], 0x0002, (1, 4), (53, 30), Some(&SRGB), None),
        1,
    );
    penuh.extend_from_slice(&ext);

    let e = edid::urai(&penuh).unwrap_or_else(|g| panic!("EDID ber-ekstensi harus terurai: {g}"));
    assert!(e.catatan.is_empty(), "catatan: {:?}", e.catatan);
    assert_eq!(e.ekstensi_dinyatakan, 1);
    assert_eq!(e.ekstensi.len(), 1);
    let cea = e.ekstensi.first().unwrap_or_else(|| panic!("ekstensi"));
    assert_eq!(cea.tag, 0x02);
    assert_eq!(cea.revisi, 3);
    assert_eq!(cea.jumlah_blok_data, 2);
    assert!(cea.warna.oprgb);
    assert!(cea.warna.bt2020rgb);
    assert!(!cea.warna.sycc601);
    assert_eq!(cea.timing.len(), 1);
    assert_eq!(
        (
            cea.timing.first().map(|t| t.lebar),
            cea.timing.first().map(|t| t.tinggi)
        ),
        (Some(1280), Some(720))
    );
    // Klaim eksplisit CTA-861 dipakai lebih dulu daripada koordinat primer.
    assert_eq!(
        e.klaim_gamut().as_deref(),
        Some("opRGB (Adobe RGB), BT.2020 RGB")
    );
    // Tanpa DTD di blok dasar, timing pilihan berasal dari blok ekstensi.
    let (t, asal) = e.resolusi().unwrap_or_else(|| panic!("timing ekstensi"));
    assert_eq!((t.lebar, t.tinggi), (1280, 720));
    assert_eq!(asal, "EDID DTD blok ekstensi");
}

#[test]
fn ekstensi_tag_lain_dihitung_tanpa_diurai() {
    let display_id = blok_ekstensi(&[0x70, 0x12, 0x03]);
    let mut penuh = dengan_ekstensi(
        blok_dasar([0x30, 0xAE], 3, (1, 3), (30, 17), Some(&SRGB), None),
        1,
    );
    penuh.extend_from_slice(&display_id);
    let e = edid::urai(&penuh).unwrap_or_else(|g| panic!("EDID harus terurai: {g}"));
    let ext = e.ekstensi.first().unwrap_or_else(|| panic!("ekstensi"));
    assert_eq!(ext.tag, 0x70);
    assert_eq!(ext.jumlah_blok_data, 0);
    assert!(ext.timing.is_empty());
    assert_eq!(e.klaim_gamut().as_deref(), Some("sRGB"));
}

#[test]
fn fixture_pc_edid_terurai_semua() {
    let folder = folder_fixture();
    let mut terbaca = 0usize;
    let mut panel_dalam = None;
    let mut monitor_luar = None;
    for i in 0..8 {
        let path = folder.join(format!("edid-{i:02}.bin"));
        let isi = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let e =
            edid::urai(&isi).unwrap_or_else(|g| panic!("{} harus terurai: {g}", path.display()));
        assert_eq!(e.versi.0, 1, "versi EDID fixture");
        terbaca += 1;
        match (e.pabrikan.as_deref(), e.kode_produk) {
            (Some("LEN"), 0x40AF) => panel_dalam = Some(e),
            (Some("LEN"), 0x67A2) => monitor_luar = Some(e),
            _ => {}
        }
    }
    assert_eq!(terbaca, 8, "delapan EDID fixture terbaca");

    let dalam = panel_dalam.unwrap_or_else(|| panic!("fixture LEN 40AF harus ada"));
    assert_eq!((dalam.lebar_cm, dalam.tinggi_cm), (31, 17));
    assert!(dalam.nama.is_none(), "panel dalam tanpa deskriptor 0xFC");
    let (t, _) = dalam
        .resolusi()
        .unwrap_or_else(|| panic!("DTD panel dalam"));
    assert_eq!((t.lebar, t.tinggi), (2560, 1440));
    assert_eq!(dalam.diagonal_mm(), Some(354));
    assert_eq!(dalam.klaim_gamut().as_deref(), Some("Adobe RGB (1998)"));
    assert_eq!(dalam.ekstensi_dinyatakan, 0);
    assert!(dalam.catatan.is_empty(), "catatan: {:?}", dalam.catatan);

    let luar = monitor_luar.unwrap_or_else(|| panic!("fixture LEN 67A2 harus ada"));
    assert_eq!(luar.nama.as_deref(), Some("D24-40"));
    assert_eq!((luar.lebar_cm, luar.tinggi_cm), (53, 30));
    let (t, _) = luar
        .resolusi()
        .unwrap_or_else(|| panic!("DTD monitor luar"));
    assert_eq!((t.lebar, t.tinggi), (1920, 1080));
    assert_eq!(luar.diagonal_mm(), Some(609));
    assert_eq!(luar.klaim_gamut().as_deref(), Some("sRGB"));
    // Registry hanya menyimpan 128 bita, padahal EDID menyatakan 1 ekstensi.
    assert_eq!(luar.ekstensi_dinyatakan, 1);
    assert!(luar.ekstensi.is_empty());
    assert!(
        luar.catatan.iter().any(|c| c.contains("blok ekstensi")),
        "catatan: {:?}",
        luar.catatan
    );
}

#[test]
fn edid_rusak_menjadi_galat_bukan_panic() {
    let dasar = blok_dasar(
        [0x30, 0xAE],
        1,
        (1, 4),
        (30, 17),
        Some(&SRGB),
        Some("RUSAK"),
    );
    assert_eq!(edid::urai(&[]), Err(GalatEdid::TerlaluPendek(0)));
    let pendek = vec![0u8; edid::BLOK - 1];
    assert_eq!(edid::urai(&pendek), Err(GalatEdid::TerlaluPendek(127)));

    let mut kepala_salah = dasar.clone();
    tulis(&mut kepala_salah, 0, &[0x01]);
    assert_eq!(
        edid::urai(&kepala_salah),
        Err(GalatEdid::KepalaTidakDikenal)
    );

    let mut checksum_salah = dasar.clone();
    tulis(&mut checksum_salah, 20, &[0xFF]);
    assert_eq!(
        edid::urai(&checksum_salah),
        Err(GalatEdid::ChecksumTidakSah(0))
    );

    // Semua awalan tetap aman: tidak panic.
    let mut penuh = dasar.clone();
    penuh.extend_from_slice(&ekstensi_cea(&[0x42, 16, 31], &[dtd(1920, 1080, 148_500)]));
    for n in 0..=penuh.len() {
        let _ = edid::urai(penuh.get(..n).unwrap_or(&[]));
    }
}

#[test]
fn ekstensi_checksum_rusak_dilewati_dengan_catatan() {
    let mut ext = ekstensi_cea(&[0x42, 16, 31], &[]);
    let byte = ext.get(5).copied().unwrap_or(0) ^ 0x01;
    tulis(&mut ext, 5, &[byte]);
    let mut penuh = dengan_ekstensi(
        blok_dasar([0x30, 0xAE], 4, (1, 4), (53, 30), Some(&SRGB), None),
        1,
    );
    penuh.extend_from_slice(&ext);
    let e = edid::urai(&penuh).unwrap_or_else(|g| panic!("blok dasar tetap terbaca: {g}"));
    assert!(e.ekstensi.is_empty());
    assert!(
        e.catatan
            .iter()
            .any(|c| c.contains("checksum blok ekstensi")),
        "catatan: {:?}",
        e.catatan
    );
    assert_eq!(e.klaim_gamut().as_deref(), Some("sRGB"));
}

#[test]
fn ekstensi_terpotong_dicatat() {
    let mut penuh = dengan_ekstensi(
        blok_dasar([0x30, 0xAE], 5, (1, 4), (53, 30), Some(&SRGB), None),
        1,
    );
    penuh.extend_from_slice(&ekstensi_cea(&[0x42, 16, 31], &[]));
    let potong = penuh.get(..200).unwrap_or(&[]).to_vec();
    let e = edid::urai(&potong).unwrap_or_else(|g| panic!("blok dasar tetap terbaca: {g}"));
    assert!(e.ekstensi.is_empty());
    assert!(
        e.catatan.iter().any(|c| c.contains("hanya 0 yang ada")),
        "catatan: {:?}",
        e.catatan
    );
    assert!(
        e.catatan.iter().any(|c| c.contains("bukan kelipatan")),
        "catatan: {:?}",
        e.catatan
    );
}

#[test]
fn blok_data_cta_melampaui_batas_tidak_panic() {
    // d = 5 → area data hanya bita 4; blok data menyatakan panjang 31.
    let ext = blok_ekstensi(&[0x02, 0x03, 5, 0x00, 0x5F, 0x10]);
    let mut penuh = dengan_ekstensi(
        blok_dasar([0x30, 0xAE], 6, (1, 4), (53, 30), Some(&SRGB), None),
        1,
    );
    penuh.extend_from_slice(&ext);
    let e = edid::urai(&penuh).unwrap_or_else(|g| panic!("blok dasar tetap terbaca: {g}"));
    let cea = e.ekstensi.first().unwrap_or_else(|| panic!("ekstensi"));
    assert_eq!(cea.jumlah_blok_data, 0);
    assert!(
        e.catatan.iter().any(|c| c.contains("melewati batas")),
        "catatan: {:?}",
        e.catatan
    );

    // d menyatakan awal DTD di luar 4..127.
    let ext = blok_ekstensi(&[0x02, 0x03, 200, 0x00]);
    let mut penuh = dengan_ekstensi(
        blok_dasar([0x30, 0xAE], 7, (1, 4), (53, 30), Some(&SRGB), None),
        1,
    );
    penuh.extend_from_slice(&ext);
    let e = edid::urai(&penuh).unwrap_or_else(|g| panic!("blok dasar tetap terbaca: {g}"));
    assert_eq!(e.ekstensi.len(), 1);
    assert!(
        e.catatan.iter().any(|c| c.contains("di luar 4..127")),
        "catatan: {:?}",
        e.catatan
    );
}

#[test]
fn blok_dasar_dengan_d_di_luar_batas_tetap_terbaca() {
    // Blok ekstensi CEA-861 kosong (d=0): tanpa area data dan tanpa DTD.
    let ext = blok_ekstensi(&[0x02, 0x03, 0x00, 0x00]);
    let mut penuh = dengan_ekstensi(
        blok_dasar([0x30, 0xAE], 8, (1, 4), (53, 30), Some(&SRGB), None),
        1,
    );
    penuh.extend_from_slice(&ext);
    let e = edid::urai(&penuh).unwrap_or_else(|g| panic!("EDID harus terurai: {g}"));
    let cea = e.ekstensi.first().unwrap_or_else(|| panic!("ekstensi"));
    assert_eq!(cea.jumlah_blok_data, 0);
    assert!(cea.timing.is_empty());
}

#[test]
fn fuzz_singkat_edid_tanpa_panic() {
    let mut penuh = dengan_ekstensi(
        dengan_timing(
            blok_dasar([0x30, 0xAE], 9, (1, 4), (53, 30), Some(&SRGB), Some("FUZZ")),
            dtd(1920, 1080, 148_500),
        ),
        2,
    );
    penuh.extend_from_slice(&ekstensi_cea(
        &[0x42, 16, 31, 0xE3, 0x05, 0x90, 0x00],
        &[dtd(1280, 720, 74_250)],
    ));
    penuh.extend_from_slice(&blok_ekstensi(&[0x70, 0x12, 0x03]));

    let mut keadaan: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut acak = move || {
        keadaan ^= keadaan << 13;
        keadaan ^= keadaan >> 7;
        keadaan ^= keadaan << 17;
        keadaan
    };

    for _ in 0..3000 {
        let mut salinan = penuh.clone();
        let mutasi = ((acak() % 4) + 1) as usize;
        for _ in 0..mutasi {
            let posisi = (acak() as usize) % salinan.len();
            let nilai = (acak() & 0xFF) as u8;
            tulis(&mut salinan, posisi, &[nilai]);
        }
        let potong = (acak() as usize) % (salinan.len() + 1);
        let masukan = salinan.get(..potong).unwrap_or(&[]);
        if let Ok(e) = edid::urai(masukan) {
            let _ = e.klaim_gamut();
            let _ = e.diagonal_mm();
            let _ = e.resolusi();
        }
    }

    for panjang in 0..=300usize {
        let sampah: Vec<u8> = (0..panjang).map(|_| (acak() & 0xFF) as u8).collect();
        if let Ok(e) = edid::urai(&sampah) {
            let _ = e.klaim_gamut();
        }
    }
}

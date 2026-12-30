//! Uji parser NVMe dengan fixture PC uji (30 Desember 2026, NVMe ADATA
//! SX8200PNP) dan dengan data rusak.

use std::path::PathBuf;

use ca_storage::Galat;
use ca_storage::nvme::{PANJANG_HEALTH, PANJANG_IDENTIFY, urai_identitas, urai_kesehatan};

fn folder_fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("fixtures")
        .join("pc-2026-12-30")
}

fn baca_fixture(nama: &str) -> Vec<u8> {
    let path = folder_fixture().join(nama);
    match std::fs::read(&path) {
        Ok(isi) => isi,
        Err(e) => panic!("fixture {} harus terbaca: {e}", path.display()),
    }
}

#[test]
fn identify_controller_fixture_terurai() {
    let data = baca_fixture("nvme0-identify.bin");
    assert_eq!(data.len(), PANJANG_IDENTIFY);
    let i = urai_identitas(&data).unwrap_or_else(|e| panic!("fixture harus terurai: {e}"));
    assert_eq!(i.vendor_id, 0x1CC1);
    assert_eq!(i.sub_vendor_id, 0x1CC1);
    assert_eq!(i.model.as_deref(), Some("ADATA SX8200PNP"));
    assert_eq!(i.firmware.as_deref(), Some("S0118C"));
    let serial = i.serial.as_deref().unwrap_or_default();
    assert_eq!(serial.len(), 12, "serial fixture harus 12 karakter");
    assert!(
        serial.starts_with("CADX"),
        "serial fixture harus sudah disamarkan, dapat {serial:?}"
    );
    assert_eq!(i.versi, (1, 3, 0));
    assert_eq!(i.suhu_peringatan_k, Some(348));
    assert_eq!(i.suhu_kritis_k, Some(353));
    assert_eq!(i.suhu_peringatan_c(), Some(75));
    assert_eq!(i.suhu_kritis_c(), Some(80));
}

#[test]
fn smart_health_fixture_terurai() {
    let data = baca_fixture("nvme0-health.bin");
    assert_eq!(data.len(), PANJANG_HEALTH);
    let k = urai_kesehatan(&data).unwrap_or_else(|e| panic!("fixture harus terurai: {e}"));
    assert_eq!(k.peringatan_kritis, 0);
    assert_eq!(k.suhu_k, Some(310));
    assert_eq!(k.suhu_c(), Some(37));
    assert_eq!(k.cadangan_tersedia, 100);
    assert_eq!(k.ambang_cadangan, 10);
    assert_eq!(k.persentase_terpakai, 36);
    assert_eq!(k.unit_baca, 361_779_109);
    assert_eq!(k.unit_tulis, 221_502_239);
    assert_eq!(k.perintah_baca, 6_800_015_658);
    assert_eq!(k.perintah_tulis, 2_850_798_209);
    assert_eq!(k.menit_sibuk, 111_618);
    assert_eq!(k.siklus_daya, 4_779);
    assert_eq!(k.jam_nyala, 26_413);
    assert_eq!(k.mati_tak_aman, 77);
    assert_eq!(k.galat_media, 0);
    assert_eq!(k.entri_galat, 0);
    assert_eq!(k.menit_suhu_peringatan, 0);
    assert_eq!(k.menit_suhu_kritis, 0);
    assert!(
        k.sensor_k.is_empty(),
        "fixture tidak melaporkan sensor tambahan"
    );
    // 1 unit = 1000 × 512 bita.
    assert_eq!(k.bita_terbaca(), 185_230_903_808_000);
    assert_eq!(k.bita_tertulis(), 113_409_146_368_000);
}

#[test]
fn fixture_terpotong_ditolak_dengan_alasan_panjang() {
    let id = baca_fixture("nvme0-identify.bin");
    let h = baca_fixture("nvme0-health.bin");

    for potong in [0usize, 1, 511, 4095] {
        let hasil = urai_identitas(id.get(..potong).unwrap_or_default());
        match hasil {
            Err(Galat::Panjang { nama, dapat, harus }) => {
                assert_eq!(nama, "Identify Controller");
                assert_eq!(dapat, potong);
                assert_eq!(harus, PANJANG_IDENTIFY);
            }
            lain => panic!("Identify {potong} bita harus galat panjang, dapat {lain:?}"),
        }
    }
    for potong in [0usize, 1, 256, 511] {
        let hasil = urai_kesehatan(h.get(..potong).unwrap_or_default());
        match hasil {
            Err(Galat::Panjang { nama, dapat, harus }) => {
                assert_eq!(nama, "SMART/Health log");
                assert_eq!(dapat, potong);
                assert_eq!(harus, PANJANG_HEALTH);
            }
            lain => panic!("Health {potong} bita harus galat panjang, dapat {lain:?}"),
        }
    }
}

#[test]
fn fixture_rusak_satu_bita_tidak_panic() {
    let id = baca_fixture("nvme0-identify.bin");
    let h = baca_fixture("nvme0-health.bin");
    // Balik setiap bita pada posisi kelipatan 97: parser harus tetap
    // mengembalikan nilai atau galat, tidak pernah panic.
    let mut id_rusak = id.clone();
    let mut h_rusak = h.clone();
    for posisi in (0..id_rusak.len()).step_by(97) {
        if let Some(b) = id_rusak.get_mut(posisi) {
            *b = !*b;
        }
    }
    for posisi in (0..h_rusak.len()).step_by(13) {
        if let Some(b) = h_rusak.get_mut(posisi) {
            *b = !*b;
        }
    }
    let _ = urai_identitas(&id_rusak);
    let _ = urai_kesehatan(&h_rusak);
    // Panjang benar tetapi isi seluruhnya nol: terurai, tanpa nilai karangan.
    let nol_id = vec![0u8; PANJANG_IDENTIFY];
    let i = urai_identitas(&nol_id).unwrap_or_else(|e| panic!("nol harus terurai: {e}"));
    assert_eq!(i.serial, None);
    assert_eq!(i.model, None);
    assert_eq!(i.firmware, None);
    assert_eq!(i.versi, (0, 0, 0));
    assert_eq!(i.vendor_id, 0);
    let nol_h = vec![0u8; PANJANG_HEALTH];
    let k = urai_kesehatan(&nol_h).unwrap_or_else(|e| panic!("nol harus terurai: {e}"));
    assert_eq!(k.suhu_k, None);
    assert_eq!(k.peringatan_kritis, 0);
    assert_eq!(k.jam_nyala, 0);
    assert!(k.sensor_k.is_empty());
}

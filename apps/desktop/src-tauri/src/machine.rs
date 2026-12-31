//! ID mesin menurut 03-Data-Protokol-Keamanan bagian 1:
//! SHA-256 dari `"cadiag-machine-v1\0" + UUID SMBIOS + "\0" + serial board`.
//! Bila keduanya kosong atau bernilai umum, ID acak dibuat sekali lalu disimpan
//! di folder data pengguna.
//!
//! Modul ini tidak menulis apa pun kecuali berkas ID cadangan itu.

use std::fmt::Write as _;
use std::path::PathBuf;

use cadiag_model::MachineId;

/// Konstanta SHA-256 (FIPS 180-4).
const K: [u32; 64] = [
    0x428a_2f98,
    0x7137_4491,
    0xb5c0_fbcf,
    0xe9b5_dba5,
    0x3956_c25b,
    0x59f1_11f1,
    0x923f_82a4,
    0xab1c_5ed5,
    0xd807_aa98,
    0x1283_5b01,
    0x2431_85be,
    0x550c_7dc3,
    0x72be_5d74,
    0x80de_b1fe,
    0x9bdc_06a7,
    0xc19b_f174,
    0xe49b_69c1,
    0xefbe_4786,
    0x0fc1_9dc6,
    0x240c_a1cc,
    0x2de9_2c6f,
    0x4a74_84aa,
    0x5cb0_a9dc,
    0x76f9_88da,
    0x983e_5152,
    0xa831_c66d,
    0xb003_27c8,
    0xbf59_7fc7,
    0xc6e0_0bf3,
    0xd5a7_9147,
    0x06ca_6351,
    0x1429_2967,
    0x27b7_0a85,
    0x2e1b_2138,
    0x4d2c_6dfc,
    0x5338_0d13,
    0x650a_7354,
    0x766a_0abb,
    0x81c2_c92e,
    0x9272_2c85,
    0xa2bf_e8a1,
    0xa81a_664b,
    0xc24b_8b70,
    0xc76c_51a3,
    0xd192_e819,
    0xd699_0624,
    0xf40e_3585,
    0x106a_a070,
    0x19a4_c116,
    0x1e37_6c08,
    0x2748_774c,
    0x34b0_bcb5,
    0x391c_0cb3,
    0x4ed8_aa4a,
    0x5b9c_ca4f,
    0x682e_6ff3,
    0x748f_82ee,
    0x78a5_636f,
    0x84c8_7814,
    0x8cc7_0208,
    0x90be_fffa,
    0xa450_6ceb,
    0xbef9_a3f7,
    0xc671_78f2,
];

/// SHA-256 dari bita apa pun.
pub fn sha256(data: &[u8]) -> [u8; 32] {
    let mut h: [u32; 8] = [
        0x6a09_e667,
        0xbb67_ae85,
        0x3c6e_f372,
        0xa54f_f53a,
        0x510e_527f,
        0x9b05_688c,
        0x1f83_d9ab,
        0x5be0_cd19,
    ];

    let mut pesan = data.to_vec();
    let bit_len = (data.len() as u64).wrapping_mul(8);
    pesan.push(0x80);
    while pesan.len() % 64 != 56 {
        pesan.push(0);
    }
    pesan.extend_from_slice(&bit_len.to_be_bytes());

    let (blok, _) = pesan.as_chunks::<64>();
    for chunk in blok {
        let mut w: Vec<u32> = Vec::with_capacity(64);
        let (kata, _) = chunk.as_chunks::<4>();
        for potongan in kata.iter().take(16) {
            w.push(u32::from_be_bytes(*potongan));
        }
        for i in 16..64 {
            let w15 = w.get(i - 15).copied().unwrap_or(0);
            let w2 = w.get(i - 2).copied().unwrap_or(0);
            let s0 = w15.rotate_right(7) ^ w15.rotate_right(18) ^ (w15 >> 3);
            let s1 = w2.rotate_right(17) ^ w2.rotate_right(19) ^ (w2 >> 10);
            let w16 = w.get(i - 16).copied().unwrap_or(0);
            let w7 = w.get(i - 7).copied().unwrap_or(0);
            w.push(w16.wrapping_add(s0).wrapping_add(w7).wrapping_add(s1));
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for (i, &k) in K.iter().enumerate() {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(k)
                .wrapping_add(w.get(i).copied().unwrap_or(0));
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        let [h0, h1, h2, h3, h4, h5, h6, h7] = h;
        h = [
            h0.wrapping_add(a),
            h1.wrapping_add(b),
            h2.wrapping_add(c),
            h3.wrapping_add(d),
            h4.wrapping_add(e),
            h5.wrapping_add(f),
            h6.wrapping_add(g),
            h7.wrapping_add(hh),
        ];
    }

    let mut keluar = [0u8; 32];
    let (slot, _) = keluar.as_chunks_mut::<4>();
    for (tujuan, kata) in slot.iter_mut().zip(h.iter()) {
        *tujuan = kata.to_be_bytes();
    }
    keluar
}

/// 32 bita sebagai 64 digit heksadesimal huruf kecil.
pub fn hex(b: &[u8; 32]) -> String {
    let mut s = String::with_capacity(64);
    for bita in b {
        let _ = write!(s, "{bita:02x}");
    }
    s
}

/// UUID 16 bita dalam bentuk 8-4-4-4-12 huruf kecil.
fn uuid_teks(b: &[u8; 16]) -> String {
    let mut s = String::with_capacity(36);
    for (i, bita) in b.iter().enumerate() {
        if matches!(i, 4 | 6 | 8 | 10) {
            s.push('-');
        }
        let _ = write!(s, "{bita:02x}");
    }
    s
}

/// Benar bila 16 bita UUID adalah nilai kosong/umum (semua 0 atau semua 0xFF).
fn uuid_kosong(b: &[u8; 16]) -> bool {
    b.iter().all(|x| *x == 0 || *x == 0xFF)
}

/// Identitas stabil: UUID dan serial board dari tabel SMBIOS mentah.
///
/// Mengembalikan `(uuid, serial)`; nilai kosong atau penanda umum menjadi `None`.
pub fn identitas_dari_smbios(raw: &[u8]) -> (Option<String>, Option<String>) {
    let Ok(tabel) = cadiag_probe::smbios::urai_raw(raw) else {
        return (None, None);
    };

    let uuid = cadiag_probe::smbios::pertama(&tabel, 1).and_then(|s| {
        let mut byte = [0u8; 16];
        for (i, slot) in byte.iter_mut().enumerate() {
            *slot = s.bita(8 + i)?;
        }
        (!uuid_kosong(&byte)).then(|| uuid_teks(&byte))
    });

    let serial = cadiag_probe::smbios::pertama(&tabel, 2).and_then(|s| {
        let indeks = s.bita(7)?;
        let teks = s.string_ke(indeks)?;
        let teks = teks.trim().to_string();
        (!teks.is_empty() && !cadiag_probe::smbios::penanda_kosong(&teks)).then_some(teks)
    });

    (uuid, serial)
}

/// Hash ID mesin dari UUID dan serial. `None` bila keduanya kosong.
pub fn id_dari_identitas(uuid: Option<&str>, serial: Option<&str>) -> Option<MachineId> {
    if uuid.is_none() && serial.is_none() {
        return None;
    }
    let mut data = Vec::new();
    data.extend_from_slice(b"cadiag-machine-v1\0");
    if let Some(u) = uuid {
        data.extend_from_slice(u.as_bytes());
    }
    data.push(0);
    if let Some(s) = serial {
        data.extend_from_slice(s.as_bytes());
    }
    MachineId::new(hex(&sha256(&data))).ok()
}

/// ID mesin untuk PC ini.
pub fn id_mesin() -> Result<MachineId, String> {
    let (uuid, serial) = identitas_platform();
    if let Some(id) = id_dari_identitas(
        uuid.as_deref().filter(|s| !s.is_empty()),
        serial.as_deref().filter(|s| !s.is_empty()),
    ) {
        return Ok(id);
    }
    id_cadangan()
}

fn berkas_cadangan() -> Option<PathBuf> {
    if let Ok(dir) = std::env::var("LOCALAPPDATA")
        && !dir.is_empty()
    {
        return Some(PathBuf::from(dir).join("CADiag").join("machine-id"));
    }
    if let Ok(dir) = std::env::var("XDG_DATA_HOME")
        && !dir.is_empty()
    {
        return Some(PathBuf::from(dir).join("cadiag").join("machine-id"));
    }
    std::env::var("HOME")
        .ok()
        .filter(|s| !s.is_empty())
        .map(|h| PathBuf::from(h).join(".local/share/cadiag/machine-id"))
}

fn id_sah(teks: &str) -> Option<MachineId> {
    let teks = teks.trim();
    (teks.len() == 64 && teks.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| MachineId::new(teks.to_ascii_lowercase()).ok())
        .flatten()
}

/// ID acak yang disimpan; dipakai hanya bila SMBIOS tidak memberi identitas.
fn id_cadangan() -> Result<MachineId, String> {
    let path = berkas_cadangan();
    if let Some(p) = &path
        && let Ok(isi) = std::fs::read_to_string(p)
        && let Some(id) = id_sah(&isi)
    {
        return Ok(id);
    }

    let mut benih = Vec::with_capacity(32);
    for _ in 0..4 {
        use std::hash::{BuildHasher, Hasher};
        let mut h = std::collections::hash_map::RandomState::new().build_hasher();
        h.write_u32(std::process::id());
        benih.extend_from_slice(&h.finish().to_le_bytes());
    }
    let teks = hex(&sha256(&benih));
    let id = MachineId::new(teks.clone()).map_err(|e| e.to_string())?;
    if let Some(p) = path {
        if let Some(induk) = p.parent() {
            let _ = std::fs::create_dir_all(induk);
        }
        let _ = std::fs::write(p, teks);
    }
    Ok(id)
}

#[cfg(windows)]
fn identitas_platform() -> (Option<String>, Option<String>) {
    match tabel_smbios() {
        Ok(raw) => identitas_dari_smbios(&raw),
        Err(_) => (None, None),
    }
}

#[cfg(windows)]
mod smbios_win {
    use std::ffi::c_void;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetSystemFirmwareTable(sig: u32, id: u32, buf: *mut c_void, ukuran: u32) -> u32;
    }

    const SIG_RSMB: u32 = u32::from_be_bytes(*b"RSMB");

    /// Baca tabel SMBIOS mentah (`RawSMBIOSData`) tanpa hak administrator.
    pub fn tabel_smbios() -> Result<Vec<u8>, String> {
        // SAFETY: panggilan baca murni ke GetSystemFirmwareTable dengan buffer
        // null dan ukuran 0 hanya menanyakan panjang yang dibutuhkan.
        let ukuran = unsafe { GetSystemFirmwareTable(SIG_RSMB, 0, std::ptr::null_mut(), 0) };
        if ukuran == 0 {
            return Err("GetSystemFirmwareTable('RSMB') tidak mengembalikan panjang".to_string());
        }
        let mut buf = vec![0u8; ukuran as usize];
        // SAFETY: buffer berukuran `ukuran` bita sesuai jawaban panggilan pertama;
        // API menulis paling banyak `ukuran` bita ke buffer yang masih hidup.
        let dapat = unsafe { GetSystemFirmwareTable(SIG_RSMB, 0, buf.as_mut_ptr().cast(), ukuran) };
        if dapat == 0 || dapat > ukuran {
            return Err(format!(
                "GetSystemFirmwareTable('RSMB') mengembalikan panjang tidak sah ({dapat} dari {ukuran})"
            ));
        }
        buf.truncate(dapat as usize);
        Ok(buf)
    }
}

#[cfg(windows)]
fn tabel_smbios() -> Result<Vec<u8>, String> {
    smbios_win::tabel_smbios()
}

#[cfg(target_os = "linux")]
fn identitas_platform() -> (Option<String>, Option<String>) {
    let baca = |jalur: &str| {
        std::fs::read_to_string(jalur)
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    };
    let uuid = baca("/sys/class/dmi/id/product_uuid").map(|s| s.to_ascii_lowercase());
    let serial =
        baca("/sys/class/dmi/id/board_serial").filter(|s| !cadiag_probe::smbios::penanda_kosong(s));
    (uuid, serial)
}

#[cfg(not(any(windows, target_os = "linux")))]
fn identitas_platform() -> (Option<String>, Option<String>) {
    (None, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_sesuai_vektor_fips() {
        assert_eq!(
            hex(&sha256(b"")),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            hex(&sha256(b"abc")),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            hex(&sha256(
                b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"
            )),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
    }

    #[test]
    fn uuid_diformat_8_4_4_4_12() {
        let b = [
            0x12, 0x34, 0x56, 0x78, 0x9a, 0xbc, 0xde, 0xf0, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66,
            0x77, 0x88,
        ];
        assert_eq!(uuid_teks(&b), "12345678-9abc-def0-1122-334455667788");
        assert!(uuid_kosong(&[0u8; 16]));
        assert!(uuid_kosong(&[0xFFu8; 16]));
        assert!(!uuid_kosong(&b));
    }

    #[test]
    fn id_dari_identitas_mengikuti_rumus_dokumen() {
        let id = id_dari_identitas(Some("uuid-uji"), Some("serial-uji"));
        let id = match id {
            Some(v) => v,
            None => panic!("identitas harus menghasilkan id"),
        };
        let mut data = Vec::new();
        data.extend_from_slice(b"cadiag-machine-v1\0uuid-uji\0serial-uji");
        assert_eq!(id.as_str(), hex(&sha256(&data)));

        assert!(id_dari_identitas(None, None).is_none());
        assert!(id_dari_identitas(Some(""), Some("")).is_some());
    }

    #[test]
    fn id_sah_menolak_bentuk_lain() {
        assert!(id_sah("bukan-id").is_none());
        assert!(id_sah("zzzz").is_none());
        let id = id_sah("00000000000000000000000000000000000000000000000000000000000000AB");
        assert_eq!(
            id.map(|v| v.as_str().to_string()).as_deref(),
            Some("00000000000000000000000000000000000000000000000000000000000000ab")
        );
    }

    #[test]
    fn smbios_fixture_memberi_uuid_dan_serial() {
        let raw: &[u8] = include_bytes!("../../../../fixtures/pc-2026-12-30/smbios.bin");
        let (uuid, serial) = identitas_dari_smbios(raw);
        assert!(uuid.is_some(), "fixture punya struktur tipe 1 dengan UUID");
        assert!(
            serial.is_some(),
            "fixture punya struktur tipe 2 dengan serial board"
        );
        let id = id_dari_identitas(uuid.as_deref(), serial.as_deref());
        assert!(id.is_some());
    }

    #[test]
    fn data_rusak_tidak_panic() {
        let (uuid, serial) = identitas_dari_smbios(&[0u8; 3]);
        assert!(uuid.is_none() && serial.is_none());
    }

    #[cfg(windows)]
    #[test]
    fn tabel_smbios_windows_terbaca() {
        let raw = tabel_smbios();
        match raw {
            Ok(r) => {
                assert!(r.len() > 8, "tabel SMBIOS harus lebih panjang dari kepala");
                assert!(cadiag_probe::smbios::urai_raw(&r).is_ok());
            }
            Err(e) => panic!("GetSystemFirmwareTable harus jalan: {e}"),
        }
    }
}

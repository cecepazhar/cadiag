//! Pesan protokol, perintah tertutup, dan pengurai skema ketat.
//!
//! Amplop JSON selalu berbentuk:
//!
//! ```json
//! {"protocol":1,"id":"<id unik>","message":{"type":"...", ...}}
//! ```
//!
//! Semua medan berskema tertutup: medan asing, kunci ganda, tipe yang salah,
//! angka di luar batas, dan perintah asing ditolak dengan [`Galat`] beralasan.
//! Perintah server hanya lima nama yang dikenal (lihat [`Perintah`]); tidak ada
//! perintah yang membawa teks bebas, path berkas, atau URL.

use std::collections::BTreeMap;
use std::fmt;

use cadiag_model::{MachineId, Snapshot};

use crate::bingkai::{self, BATAS_PESAN_BITA, VERSI_PROTOKOL, periksa_versi, versi_didukung};
use crate::galat::Galat;
use crate::json::{self, Nilai, Simpul};

/// Lama tes CPU singkat yang dijanjikan perintah `CpuTestShort`, dalam detik.
pub const CPU_TEST_SHORT_DETIK: u32 = 60;

/// Interval sampel paling cepat yang boleh diminta lewat `SetInterval`, detik.
pub const INTERVAL_DETIK_MIN: u32 = 30;

/// Interval sampel paling lambat yang boleh diminta lewat `SetInterval`, detik.
pub const INTERVAL_DETIK_MAKS: u32 = 3600;

/// Arah pengiriman sebuah pesan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Arah {
    /// Dari agen menuju server.
    AgenKeServer,
    /// Dari server menuju agen.
    ServerKeAgen,
}

impl fmt::Display for Arah {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Arah::AgenKeServer => f.write_str("agen ke server"),
            Arah::ServerKeAgen => f.write_str("server ke agen"),
        }
    }
}

fn nilai_salah(medan: &str, alasan: impl Into<String>) -> Galat {
    Galat::NilaiTidakValid {
        medan: medan.to_string(),
        alasan: alasan.into(),
    }
}

fn potong_teks(teks: &str) -> String {
    let mut hasil: String = teks.chars().take(160).collect();
    if teks.chars().count() > 160 {
        hasil.push('…');
    }
    hasil
}

// ---------------------------------------------------------------------------
// Tipe bernilai tervalidasi
// ---------------------------------------------------------------------------

/// ID unik pesan untuk pencegahan kiriman ganda.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct IdPesan(String);

impl IdPesan {
    /// Membentuk ID pesan; 1 sampai 64 karakter `A-Z`, `a-z`, `0-9`, `-`, `_`.
    pub fn new(teks: impl Into<String>) -> Result<Self, Galat> {
        let teks = teks.into();
        buat_id(&teks, "id")
    }

    /// Isi ID sebagai teks.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for IdPesan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

fn buat_id(teks: &str, medan: &str) -> Result<IdPesan, Galat> {
    let sah = !teks.is_empty()
        && teks.len() <= 64
        && teks
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    if !sah {
        return Err(nilai_salah(
            medan,
            "harus 1 sampai 64 karakter A-Z, a-z, 0-9, tanda hubung, atau garis bawah",
        ));
    }
    Ok(IdPesan(teks.to_string()))
}

/// Token pendaftaran sekali pakai yang diterbitkan server.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TokenPendaftaran(String);

impl TokenPendaftaran {
    /// Membentuk token; 1 sampai 512 karakter ASCII tercetak tanpa spasi.
    pub fn new(teks: impl Into<String>) -> Result<Self, Galat> {
        let teks = teks.into();
        buat_token(&teks, "token")
    }

    /// Isi token.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn buat_token(teks: &str, medan: &str) -> Result<TokenPendaftaran, Galat> {
    let sah =
        !teks.is_empty() && teks.len() <= 512 && teks.bytes().all(|b| (0x21..=0x7E).contains(&b));
    if !sah {
        return Err(nilai_salah(
            medan,
            "harus 1 sampai 512 karakter ASCII tercetak tanpa spasi",
        ));
    }
    Ok(TokenPendaftaran(teks.to_string()))
}

fn digit_hex(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        _ => None,
    }
}

fn baca_hex<const N: usize>(teks: &str, medan: &str) -> Result<[u8; N], Galat> {
    let bita = teks.as_bytes();
    if bita.len() != N.saturating_mul(2) {
        return Err(nilai_salah(
            medan,
            format!(
                "harus {} digit heksadesimal huruf kecil",
                N.saturating_mul(2)
            ),
        ));
    }
    let mut hasil = [0_u8; N];
    let (pasangan, _) = bita.as_chunks::<2>();
    for (keluaran, pasangan) in hasil.iter_mut().zip(pasangan.iter()) {
        let [bit_tinggi, bit_rendah] = *pasangan;
        let tinggi = digit_hex(bit_tinggi)
            .ok_or_else(|| nilai_salah(medan, "harus digit heksadesimal huruf kecil"))?;
        let rendah = digit_hex(bit_rendah)
            .ok_or_else(|| nilai_salah(medan, "harus digit heksadesimal huruf kecil"))?;
        *keluaran = (tinggi << 4) | rendah;
    }
    Ok(hasil)
}

fn tulis_hex(bita: &[u8]) -> String {
    const ANGKA: &[u8; 16] = b"0123456789abcdef";
    let mut hasil = String::with_capacity(bita.len().saturating_mul(2));
    for b in bita {
        let tinggi = ANGKA.get(usize::from(b >> 4)).copied().unwrap_or(b'0') as char;
        let rendah = ANGKA.get(usize::from(b & 0x0F)).copied().unwrap_or(b'0') as char;
        hasil.push(tinggi);
        hasil.push(rendah);
    }
    hasil
}

/// Nilai heksadesimal tetap `N` bita, disimpan sebagai bita aslinya.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Heksadesimal<const N: usize>([u8; N]);

impl<const N: usize> Heksadesimal<N> {
    /// Membaca `2N` digit heksadesimal huruf kecil.
    pub fn dari_hex(teks: &str) -> Result<Self, Galat> {
        baca_hex(teks, "heksadesimal").map(Self)
    }

    /// Membentuk dari bita yang sudah ada.
    pub fn dari_bytes(bita: [u8; N]) -> Self {
        Self(bita)
    }

    /// Bita asli.
    pub fn as_bytes(&self) -> &[u8; N] {
        &self.0
    }

    /// Bentuk heksadesimal huruf kecil.
    pub fn ke_hex(&self) -> String {
        tulis_hex(&self.0)
    }
}

/// ID agen: 16 bita.
pub type IdAgen = Heksadesimal<16>;

/// Kunci publik Ed25519: 32 bita. Kunci privat tidak pernah ada di pesan.
pub type KunciPublik = Heksadesimal<32>;

/// Nonce tantangan: 32 bita.
pub type Nonce = Heksadesimal<32>;

/// Tanda tangan Ed25519: 64 bita.
pub type TandaTangan = Heksadesimal<64>;

// ---------------------------------------------------------------------------
// Isi pesan
// ---------------------------------------------------------------------------

/// Pendaftaran agen dengan token sekali pakai (agen ke server).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pendaftaran {
    /// Token pendaftaran dari admin.
    pub token: TokenPendaftaran,
    /// ID mesin yang dihitung agen.
    pub machine_id: MachineId,
    /// Kunci publik agen; kunci privat tidak pernah keluar dari PC.
    pub public_key: KunciPublik,
}

/// Tantangan nonce dari server (server ke agen).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tantangan {
    /// Nonce acak 32 bita.
    pub nonce: Nonce,
}

/// Tanda tangan tantangan oleh agen (agen ke server).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Autentikasi {
    /// ID agen yang diberikan server saat pendaftaran.
    pub agent_id: IdAgen,
    /// Nonce yang ditandatangani.
    pub nonce: Nonce,
    /// Tanda tangan Ed25519 atas nonce, sidik jari server, dan ID agen.
    pub signature: TandaTangan,
}

/// Status hasil perintah.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StatusKonfirmasi {
    /// Selesai dikerjakan.
    Ok,
    /// Ditolak, misalnya karena batas keselamatan belum terpenuhi.
    Ditolak,
    /// Gagal saat dikerjakan.
    Gagal,
}

impl StatusKonfirmasi {
    fn nama(self) -> &'static str {
        match self {
            StatusKonfirmasi::Ok => "ok",
            StatusKonfirmasi::Ditolak => "rejected",
            StatusKonfirmasi::Gagal => "failed",
        }
    }
}

/// Konfirmasi agen atas sebuah pesan atau perintah (agen ke server).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Konfirmasi {
    /// ID pesan yang dikonfirmasi.
    pub merujuk: IdPesan,
    /// Hasilnya.
    pub status: StatusKonfirmasi,
}

/// Perintah server yang tertutup.
///
/// Hanya lima nama di 03-Data-Protokol-Keamanan bagian 3. Tidak ada varian yang
/// membawa teks untuk dijalankan, path berkas, atau URL.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Perintah {
    /// Pindai ulang semua komponen.
    RescanAll,
    /// Segarkan data SMART.
    SmartRefresh,
    /// Tes CPU singkat, 60 detik.
    CpuTestShort,
    /// Uji RAM cepat.
    RamTestQuick,
    /// Atur interval pengiriman sampel.
    SetInterval {
        /// Interval baru dalam detik; 30 sampai 3600.
        detik: u32,
    },
}

impl Perintah {
    /// Nama perintah seperti di JSON dan 03 bagian 3.
    pub fn nama(&self) -> &'static str {
        match self {
            Perintah::RescanAll => "RescanAll",
            Perintah::SmartRefresh => "SmartRefresh",
            Perintah::CpuTestShort => "CpuTestShort",
            Perintah::RamTestQuick => "RamTestQuick",
            Perintah::SetInterval { .. } => "SetInterval",
        }
    }

    /// Membentuk `SetInterval` dengan memeriksa batas interval.
    pub fn set_interval(detik: u32) -> Result<Self, Galat> {
        let perintah = Perintah::SetInterval { detik };
        perintah.periksa_batas()?;
        Ok(perintah)
    }

    /// Memeriksa parameter perintah terhadap batas protokol.
    ///
    /// Saat ini hanya `SetInterval` yang membawa parameter (`seconds` 30 sampai
    /// 3600 detik). Varian perintah lain tidak membawa parameter apa pun;
    /// variasi yang dibuat langsung lewat enum tetap ditolak di sini.
    pub fn periksa_batas(&self) -> Result<(), Galat> {
        match self {
            Perintah::SetInterval { detik }
                if !(INTERVAL_DETIK_MIN..=INTERVAL_DETIK_MAKS).contains(detik) =>
            {
                Err(nilai_salah(
                    "message.seconds",
                    format!("harus {INTERVAL_DETIK_MIN} sampai {INTERVAL_DETIK_MAKS} detik"),
                ))
            }
            _ => Ok(()),
        }
    }
}

/// Isi pesan sesuai jenisnya.
#[derive(Debug, Clone, PartialEq)]
pub enum IsiPesan {
    /// Pendaftaran dengan token.
    Daftar(Pendaftaran),
    /// Tantangan nonce dari server.
    Tantangan(Tantangan),
    /// Bukti kepemilikan kunci.
    Autentikasi(Autentikasi),
    /// Snapshot mesin.
    Snapshot(Box<Snapshot>),
    /// Perintah tertutup dari server.
    Perintah(Perintah),
    /// Konfirmasi hasil.
    Konfirmasi(Konfirmasi),
}

impl IsiPesan {
    /// Nama jenis pesan di JSON.
    pub fn jenis(&self) -> &'static str {
        match self {
            IsiPesan::Daftar(_) => "enroll",
            IsiPesan::Tantangan(_) => "challenge",
            IsiPesan::Autentikasi(_) => "auth",
            IsiPesan::Snapshot(_) => "snapshot",
            IsiPesan::Perintah(_) => "command",
            IsiPesan::Konfirmasi(_) => "ack",
        }
    }

    /// Arah yang sah untuk pesan ini.
    pub fn arah(&self) -> Arah {
        match self {
            IsiPesan::Daftar(_)
            | IsiPesan::Autentikasi(_)
            | IsiPesan::Snapshot(_)
            | IsiPesan::Konfirmasi(_) => Arah::AgenKeServer,
            IsiPesan::Tantangan(_) | IsiPesan::Perintah(_) => Arah::ServerKeAgen,
        }
    }
}

/// Satu pesan protokol yang lengkap.
#[derive(Debug, Clone, PartialEq)]
pub struct Pesan {
    /// ID unik untuk pencegahan kiriman ganda.
    pub id: IdPesan,
    /// Isi pesan.
    pub isi: IsiPesan,
}

impl Pesan {
    /// Membentuk pesan baru.
    pub fn new(id: IdPesan, isi: IsiPesan) -> Self {
        Self { id, isi }
    }

    /// Arah yang sah untuk pesan ini.
    pub fn arah(&self) -> Arah {
        self.isi.arah()
    }

    /// Menulis pesan menjadi JSON ringkas yang sah.
    pub fn ke_json(&self) -> Result<String, Galat> {
        let mut keluaran = String::from("{\"protocol\":");
        keluaran.push_str(&VERSI_PROTOKOL.to_string());
        keluaran.push_str(",\"id\":");
        tulis_teks(&mut keluaran, self.id.as_str());
        keluaran.push_str(",\"message\":");
        tulis_isi(&mut keluaran, &self.isi)?;
        keluaran.push('}');
        if keluaran.len() > BATAS_PESAN_BITA {
            return Err(Galat::PesanTerlaluBesar {
                panjang: keluaran.len(),
                batas: BATAS_PESAN_BITA,
            });
        }
        Ok(keluaran)
    }

    /// Membaca pesan dari JSON dengan skema ketat.
    pub fn dari_json(teks: &str) -> Result<Self, Galat> {
        if teks.len() > BATAS_PESAN_BITA {
            return Err(Galat::PesanTerlaluBesar {
                panjang: teks.len(),
                batas: BATAS_PESAN_BITA,
            });
        }
        uraikan(teks).map(|(_, pesan)| pesan)
    }

    /// Menyusun bingkai terkompresi yang siap dikirim.
    pub fn ke_bingkai(&self) -> Result<Vec<u8>, Galat> {
        let json = self.ke_json()?;
        bingkai::bungkus(&json)
    }

    /// Membuka bingkai terkompresi lalu memeriksa pesannya.
    pub fn dari_bingkai(data: &[u8]) -> Result<Self, Galat> {
        let (versi_bingkai, json) = bingkai::buka(data)?;
        let (versi_json, pesan) = uraikan(&json)?;
        if versi_bingkai != versi_json {
            return Err(Galat::VersiTidakCocok {
                bingkai: versi_bingkai,
                json: versi_json,
            });
        }
        Ok(pesan)
    }

    /// Membuka bingkai yang wajib berasal dari agen.
    pub fn dari_bingkai_agen(data: &[u8]) -> Result<Self, Galat> {
        let pesan = Self::dari_bingkai(data)?;
        pesan.periksa_arah(Arah::AgenKeServer)?;
        Ok(pesan)
    }

    /// Membuka bingkai yang wajib berasal dari server.
    pub fn dari_bingkai_server(data: &[u8]) -> Result<Self, Galat> {
        let pesan = Self::dari_bingkai(data)?;
        pesan.periksa_arah(Arah::ServerKeAgen)?;
        Ok(pesan)
    }

    fn periksa_arah(&self, diharapkan: Arah) -> Result<(), Galat> {
        let arah = self.arah();
        if arah != diharapkan {
            return Err(Galat::ArahSalah {
                pesan: self.isi.jenis(),
                arah: diharapkan,
            });
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Penulis JSON
// ---------------------------------------------------------------------------

fn tulis_teks(keluaran: &mut String, teks: &str) {
    keluaran.push('"');
    for c in teks.chars() {
        match c {
            '"' => keluaran.push_str("\\\""),
            '\\' => keluaran.push_str("\\\\"),
            '\u{08}' => keluaran.push_str("\\b"),
            '\u{0C}' => keluaran.push_str("\\f"),
            '\n' => keluaran.push_str("\\n"),
            '\r' => keluaran.push_str("\\r"),
            '\t' => keluaran.push_str("\\t"),
            c if u32::from(c) < 0x20 => {
                keluaran.push_str(&format!("\\u{:04x}", u32::from(c)));
            }
            c => keluaran.push(c),
        }
    }
    keluaran.push('"');
}

fn tulis_isi(keluaran: &mut String, isi: &IsiPesan) -> Result<(), Galat> {
    match isi {
        IsiPesan::Daftar(pendaftaran) => {
            keluaran.push_str("{\"type\":\"enroll\",\"token\":");
            tulis_teks(keluaran, pendaftaran.token.as_str());
            keluaran.push_str(",\"machine_id\":");
            tulis_teks(keluaran, pendaftaran.machine_id.as_str());
            keluaran.push_str(",\"public_key\":");
            tulis_teks(keluaran, &pendaftaran.public_key.ke_hex());
            keluaran.push('}');
        }
        IsiPesan::Tantangan(tantangan) => {
            keluaran.push_str("{\"type\":\"challenge\",\"nonce\":");
            tulis_teks(keluaran, &tantangan.nonce.ke_hex());
            keluaran.push('}');
        }
        IsiPesan::Autentikasi(autentikasi) => {
            keluaran.push_str("{\"type\":\"auth\",\"agent_id\":");
            tulis_teks(keluaran, &autentikasi.agent_id.ke_hex());
            keluaran.push_str(",\"nonce\":");
            tulis_teks(keluaran, &autentikasi.nonce.ke_hex());
            keluaran.push_str(",\"signature\":");
            tulis_teks(keluaran, &autentikasi.signature.ke_hex());
            keluaran.push('}');
        }
        IsiPesan::Snapshot(snapshot) => {
            let teks = serde_json::to_string(snapshot.as_ref()).map_err(|e| {
                Galat::SnapshotTidakValid {
                    alasan: potong_teks(&e.to_string()),
                }
            })?;
            keluaran.push_str("{\"type\":\"snapshot\",\"snapshot\":");
            keluaran.push_str(&teks);
            keluaran.push('}');
        }
        IsiPesan::Perintah(perintah) => {
            perintah.periksa_batas()?;
            keluaran.push_str("{\"type\":\"command\",\"command\":");
            tulis_teks(keluaran, perintah.nama());
            if let Perintah::SetInterval { detik } = perintah {
                keluaran.push_str(",\"seconds\":");
                keluaran.push_str(&detik.to_string());
            }
            keluaran.push('}');
        }
        IsiPesan::Konfirmasi(konfirmasi) => {
            keluaran.push_str("{\"type\":\"ack\",\"ref\":");
            tulis_teks(keluaran, konfirmasi.merujuk.as_str());
            keluaran.push_str(",\"status\":");
            tulis_teks(keluaran, konfirmasi.status.nama());
            keluaran.push('}');
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Pembaca JSON ketat
// ---------------------------------------------------------------------------

fn objek<'a>(simpul: &'a Simpul, medan: &str) -> Result<&'a BTreeMap<String, Simpul>, Galat> {
    match simpul.nilai() {
        Nilai::Objek(peta) => Ok(peta),
        _ => Err(Galat::TipeSalah {
            medan: medan.to_string(),
            diharapkan: "objek",
        }),
    }
}

fn teks<'a>(simpul: &'a Simpul, medan: &str) -> Result<&'a str, Galat> {
    match simpul.nilai() {
        Nilai::Teks(teks) => Ok(teks),
        _ => Err(Galat::TipeSalah {
            medan: medan.to_string(),
            diharapkan: "teks",
        }),
    }
}

fn bulat_u32(simpul: &Simpul, medan: &str) -> Result<u32, Galat> {
    match simpul.nilai() {
        Nilai::Angka(mentah) => mentah.parse::<u32>().map_err(|_| {
            nilai_salah(
                medan,
                "harus bilangan bulat 0 sampai 4294967295 tanpa pecahan atau eksponen",
            )
        }),
        _ => Err(Galat::TipeSalah {
            medan: medan.to_string(),
            diharapkan: "bilangan bulat",
        }),
    }
}

fn ambil<'a>(
    peta: &'a BTreeMap<String, Simpul>,
    objek: &str,
    kunci: &str,
) -> Result<&'a Simpul, Galat> {
    peta.get(kunci).ok_or_else(|| Galat::MedanHilang {
        medan: format!("{objek}.{kunci}"),
    })
}

fn periksa_kunci(
    peta: &BTreeMap<String, Simpul>,
    objek: &str,
    diizinkan: &[&str],
) -> Result<(), Galat> {
    for kunci in peta.keys() {
        if !diizinkan.contains(&kunci.as_str()) {
            return Err(Galat::MedanTidakDikenal {
                medan: format!("{objek}.{kunci}"),
            });
        }
    }
    Ok(())
}

fn uraikan(teks_json: &str) -> Result<(u32, Pesan), Galat> {
    let akar = json::urai(teks_json)?;
    let peta = objek(&akar, "pesan")?;
    periksa_kunci(peta, "pesan", &["protocol", "id", "message"])?;
    let versi = bulat_u32(ambil(peta, "pesan", "protocol")?, "pesan.protocol")?;
    periksa_versi(versi)?;
    if !versi_didukung(versi) {
        return Err(Galat::VersiTidakDidukung { versi });
    }
    let id_teks = teks(ambil(peta, "pesan", "id")?, "pesan.id")?;
    let id = buat_id(id_teks, "pesan.id")?;
    let isi = uraikan_isi(ambil(peta, "pesan", "message")?, teks_json)?;
    Ok((versi, Pesan { id, isi }))
}

fn uraikan_isi(simpul: &Simpul, sumber: &str) -> Result<IsiPesan, Galat> {
    let peta = objek(simpul, "message")?;
    let jenis = teks(ambil(peta, "message", "type")?, "message.type")?;
    match jenis {
        "enroll" => {
            periksa_kunci(
                peta,
                "message",
                &["type", "token", "machine_id", "public_key"],
            )?;
            let token_teks = teks(ambil(peta, "message", "token")?, "message.token")?;
            let token = buat_token(token_teks, "message.token")?;
            let id_teks = teks(ambil(peta, "message", "machine_id")?, "message.machine_id")?;
            let machine_id = MachineId::new(id_teks)
                .map_err(|e| nilai_salah("message.machine_id", e.to_string()))?;
            let kunci_teks = teks(ambil(peta, "message", "public_key")?, "message.public_key")?;
            let public_key =
                KunciPublik::dari_bytes(baca_hex::<32>(kunci_teks, "message.public_key")?);
            Ok(IsiPesan::Daftar(Pendaftaran {
                token,
                machine_id,
                public_key,
            }))
        }
        "challenge" => {
            periksa_kunci(peta, "message", &["type", "nonce"])?;
            let nonce_teks = teks(ambil(peta, "message", "nonce")?, "message.nonce")?;
            let nonce = Nonce::dari_bytes(baca_hex::<32>(nonce_teks, "message.nonce")?);
            Ok(IsiPesan::Tantangan(Tantangan { nonce }))
        }
        "auth" => {
            periksa_kunci(peta, "message", &["type", "agent_id", "nonce", "signature"])?;
            let agen_teks = teks(ambil(peta, "message", "agent_id")?, "message.agent_id")?;
            let agent_id = IdAgen::dari_bytes(baca_hex::<16>(agen_teks, "message.agent_id")?);
            let nonce_teks = teks(ambil(peta, "message", "nonce")?, "message.nonce")?;
            let nonce = Nonce::dari_bytes(baca_hex::<32>(nonce_teks, "message.nonce")?);
            let tanda_teks = teks(ambil(peta, "message", "signature")?, "message.signature")?;
            let signature =
                TandaTangan::dari_bytes(baca_hex::<64>(tanda_teks, "message.signature")?);
            Ok(IsiPesan::Autentikasi(Autentikasi {
                agent_id,
                nonce,
                signature,
            }))
        }
        "snapshot" => {
            periksa_kunci(peta, "message", &["type", "snapshot"])?;
            let simpul_snap = ambil(peta, "message", "snapshot")?;
            let snapshot = snapshot_dari(simpul_snap, sumber, "message.snapshot")?;
            Ok(IsiPesan::Snapshot(Box::new(snapshot)))
        }
        "command" => uraikan_perintah(peta).map(IsiPesan::Perintah),
        "ack" => {
            periksa_kunci(peta, "message", &["type", "ref", "status"])?;
            let rujuk_teks = teks(ambil(peta, "message", "ref")?, "message.ref")?;
            let merujuk = buat_id(rujuk_teks, "message.ref")?;
            let status_teks = teks(ambil(peta, "message", "status")?, "message.status")?;
            let status = match status_teks {
                "ok" => StatusKonfirmasi::Ok,
                "rejected" => StatusKonfirmasi::Ditolak,
                "failed" => StatusKonfirmasi::Gagal,
                _ => {
                    return Err(nilai_salah(
                        "message.status",
                        "harus ok, rejected, atau failed",
                    ));
                }
            };
            Ok(IsiPesan::Konfirmasi(Konfirmasi { merujuk, status }))
        }
        lain => Err(Galat::TipePesanTidakDikenal {
            tipe: potong_teks(lain),
        }),
    }
}

fn uraikan_perintah(peta: &BTreeMap<String, Simpul>) -> Result<Perintah, Galat> {
    let nama_teks = teks(ambil(peta, "message", "command")?, "message.command")?;
    match nama_teks {
        "RescanAll" => {
            periksa_kunci(peta, "message", &["type", "command"])?;
            Ok(Perintah::RescanAll)
        }
        "SmartRefresh" => {
            periksa_kunci(peta, "message", &["type", "command"])?;
            Ok(Perintah::SmartRefresh)
        }
        "CpuTestShort" => {
            periksa_kunci(peta, "message", &["type", "command"])?;
            Ok(Perintah::CpuTestShort)
        }
        "RamTestQuick" => {
            periksa_kunci(peta, "message", &["type", "command"])?;
            Ok(Perintah::RamTestQuick)
        }
        "SetInterval" => {
            periksa_kunci(peta, "message", &["type", "command", "seconds"])?;
            let detik = bulat_u32(ambil(peta, "message", "seconds")?, "message.seconds")?;
            Perintah::set_interval(detik)
        }
        lain => Err(Galat::PerintahTidakDikenal {
            perintah: potong_teks(lain),
        }),
    }
}

fn snapshot_dari(simpul: &Simpul, sumber: &str, medan: &str) -> Result<Snapshot, Galat> {
    if !matches!(simpul.nilai(), Nilai::Objek(_)) {
        return Err(Galat::TipeSalah {
            medan: medan.to_string(),
            diharapkan: "objek",
        });
    }
    let (mulai, akhir) = simpul.rentang();
    let mentah = sumber
        .get(mulai..akhir)
        .ok_or_else(|| nilai_salah(medan, "rentang snapshot tidak ditemukan"))?;
    serde_json::from_str::<Snapshot>(mentah).map_err(|e| Galat::SnapshotTidakValid {
        alasan: potong_teks(&e.to_string()),
    })
}

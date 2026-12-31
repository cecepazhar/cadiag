//! Klien agen: TLS dengan pin sidik jari, pendaftaran token, tantangan Ed25519,
//! sesi, dan pengiriman pesan/antrean (03 bagian 3).
//!
//! Transport tahap ini adalah HTTPS request/response berbingkai CDGP di atas
//! TLS 1.2/1.3 (rustls + ring). Semua permintaan dimulai agen; agen tidak
//! membuka port. Sertifikat server selalu dicocokkan dengan sidik jari token
//! sebelum bytes permintaan pertama ditulis.

use std::fmt;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::Arc;
use std::time::Duration;

use cadiag_model::MachineId;
use cadiag_proto::{
    Autentikasi, IdAgen, IdPesan, IsiPesan, Nonce, Pendaftaran, Perintah, Pesan, SidikJari,
    TokenServer, pesan_autentikasi,
};
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::WebPkiSupportedAlgorithms;
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{
    ClientConfig, ClientConnection, DigitallySignedStruct, Error as TlsError, SignatureScheme,
    StreamOwned,
};

use crate::galat::GalatAgen;
use crate::identitas::IdentitasAgen;
use crate::perintah::{PerintahServer, pesan_perintah_dari_bingkai_server};
use crate::pin::sidik_jari_dari_der;

const BATAS_WAKTU_DETIK: u64 = 15;

/// Hasil pendaftaran agen: ID agen dari server dan tantangan nonce.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HasilDaftar {
    /// ID agen 16 bita yang diberikan server.
    pub agent_id: IdAgen,
    /// Tantangan nonce yang harus ditandatangani agen.
    pub nonce: Nonce,
}

/// Hasil pengiriman satu pesan ke server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HasilKirim {
    /// Kode status HTTP server (200 diterima, 409 duplikat, dan seterusnya).
    pub status: u16,
}

/// Jawaban HTTP sederhana.
#[derive(Debug, Clone)]
pub struct JawabanHttp {
    /// Kode status.
    pub status: u16,
    /// Header dengan nama huruf kecil.
    pub headers: Vec<(String, String)>,
    /// Badan jawaban mentah.
    pub body: Vec<u8>,
}

impl JawabanHttp {
    /// Nilai header pertama dengan nama tertentu.
    pub fn header(&self, nama: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(kunci, _)| kunci == nama)
            .map(|(_, nilai)| nilai.as_str())
    }
}

#[allow(deprecated)]
fn penyedia_ring() -> Arc<rustls::crypto::CryptoProvider> {
    Arc::new(rustls::crypto::ring::default_provider())
}

#[derive(Clone)]
struct PinServer {
    sidik: SidikJari,
    algoritma: WebPkiSupportedAlgorithms,
}

impl fmt::Debug for PinServer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PinServer")
    }
}

impl ServerCertVerifier for PinServer {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, TlsError> {
        let nyata = sidik_jari_dari_der(end_entity.as_ref());
        if nyata == self.sidik {
            Ok(ServerCertVerified::assertion())
        } else {
            Err(TlsError::InvalidCertificate(
                rustls::CertificateError::UnknownIssuer,
            ))
        }
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, TlsError> {
        rustls::crypto::verify_tls12_signature(message, cert, dss, &self.algoritma)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, TlsError> {
        rustls::crypto::verify_tls13_signature(message, cert, dss, &self.algoritma)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.algoritma.supported_schemes()
    }
}

fn konfigurasi_pin(sidik: &SidikJari) -> Result<Arc<ClientConfig>, GalatAgen> {
    let penyedia = penyedia_ring();
    let algoritma = penyedia.signature_verification_algorithms;
    let verifikator = Arc::new(PinServer {
        sidik: sidik.clone(),
        algoritma,
    });
    let konfigurasi = ClientConfig::builder_with_provider(penyedia)
        .with_safe_default_protocol_versions()
        .map_err(|e| GalatAgen::Tls(format!("versi TLS: {e}")))?
        .dangerous()
        .with_custom_certificate_verifier(verifikator)
        .with_no_client_auth();
    Ok(Arc::new(konfigurasi))
}

fn acak_bita(jumlah: usize) -> Result<Vec<u8>, GalatAgen> {
    let mut bita = vec![0_u8; jumlah];
    getrandom::getrandom(&mut bita)
        .map_err(|e| GalatAgen::Acak(format!("getrandom gagal: {e}")))?;
    Ok(bita)
}

fn hex(data: &[u8]) -> String {
    use std::fmt::Write;
    let mut hasil = String::with_capacity(data.len().saturating_mul(2));
    for bita in data {
        let _ = write!(hasil, "{bita:02x}");
    }
    hasil
}

fn potong(teks: &str) -> String {
    teks.chars().take(160).collect()
}

fn ditolak(status: u16, body: &[u8]) -> GalatAgen {
    if let Ok(nilai) = serde_json::from_slice::<serde_json::Value>(body) {
        let galat = nilai.get("galat");
        let pesan_id = galat
            .and_then(|g| g.get("id"))
            .and_then(serde_json::Value::as_str)
            .map(str::to_string);
        let pesan_en = galat
            .and_then(|g| g.get("en"))
            .and_then(serde_json::Value::as_str)
            .map(str::to_string);
        if let (Some(pesan_id), Some(pesan_en)) = (pesan_id, pesan_en) {
            return GalatAgen::Ditolak {
                status,
                pesan_id,
                pesan_en,
            };
        }
    }
    let teks = potong(&String::from_utf8_lossy(body));
    GalatAgen::Ditolak {
        status,
        pesan_id: teks.clone(),
        pesan_en: teks,
    }
}

fn id_acak(awalan: &str) -> Result<IdPesan, GalatAgen> {
    let bita = acak_bita(8)?;
    IdPesan::new(format!("{awalan}-{}", hex(&bita))).map_err(GalatAgen::Protokol)
}

/// Membuat ID pesan unik untuk pesan agen (snapshot atau ack).
pub fn id_pesan_baru(awalan: &str) -> Result<IdPesan, GalatAgen> {
    id_acak(awalan)
}

fn urai_chunked(badan: &[u8]) -> Result<Vec<u8>, GalatAgen> {
    let mut sisa = badan;
    let mut hasil = Vec::new();
    loop {
        let Some(posisi) = sisa.windows(2).position(|w| w == b"\r\n") else {
            return Err(GalatAgen::Data("chunked tanpa akhir baris".to_string()));
        };
        let baris = sisa
            .get(..posisi)
            .ok_or_else(|| GalatAgen::Data("chunked rusak".to_string()))?;
        let teks = std::str::from_utf8(baris)
            .map_err(|_| GalatAgen::Data("ukuran chunk bukan UTF-8".to_string()))?;
        let ukuran_teks = teks.split(';').next().unwrap_or(teks).trim();
        let ukuran = usize::from_str_radix(ukuran_teks, 16)
            .map_err(|_| GalatAgen::Data(format!("ukuran chunk tidak sah: {ukuran_teks}")))?;
        let setelah = sisa
            .get(posisi.saturating_add(2)..)
            .ok_or_else(|| GalatAgen::Data("chunked terpotong".to_string()))?;
        if ukuran == 0 {
            return Ok(hasil);
        }
        let potongan = setelah
            .get(..ukuran)
            .ok_or_else(|| GalatAgen::Data("chunk terpotong".to_string()))?;
        hasil.extend_from_slice(potongan);
        let sisa_baris = setelah
            .get(ukuran..)
            .ok_or_else(|| GalatAgen::Data("chunk terpotong".to_string()))?;
        sisa = sisa_baris.strip_prefix(b"\r\n").unwrap_or(sisa_baris);
    }
}

fn urai_http(bita: &[u8]) -> Result<JawabanHttp, GalatAgen> {
    let pemisah = bita
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or_else(|| GalatAgen::Http("jawaban HTTP tanpa pemisah kepala".to_string()))?;
    let kepala_bita = bita
        .get(..pemisah)
        .ok_or_else(|| GalatAgen::Http("kepala HTTP rusak".to_string()))?;
    let badan = bita
        .get(pemisah.saturating_add(4)..)
        .ok_or_else(|| GalatAgen::Http("badan HTTP rusak".to_string()))?;
    let kepala = std::str::from_utf8(kepala_bita)
        .map_err(|_| GalatAgen::Http("kepala HTTP bukan UTF-8".to_string()))?;
    let mut baris = kepala.split("\r\n");
    let baris_status = baris
        .next()
        .ok_or_else(|| GalatAgen::Http("baris status kosong".to_string()))?;
    let status = baris_status
        .split_whitespace()
        .nth(1)
        .ok_or_else(|| GalatAgen::Http("baris status tidak lengkap".to_string()))?
        .parse::<u16>()
        .map_err(|_| GalatAgen::Http("kode status tidak sah".to_string()))?;
    let headers: Vec<(String, String)> = baris
        .filter_map(|baris| {
            baris
                .split_once(':')
                .map(|(kunci, nilai)| (kunci.trim().to_ascii_lowercase(), nilai.trim().to_string()))
        })
        .collect();
    let chunked = headers.iter().any(|(kunci, nilai)| {
        kunci == "transfer-encoding" && nilai.to_ascii_lowercase().contains("chunked")
    });
    let body = if chunked {
        urai_chunked(badan)?
    } else {
        badan.to_vec()
    };
    Ok(JawabanHttp {
        status,
        headers,
        body,
    })
}

/// Klien agen dengan pin sidik jari server.
pub struct KlienAgen {
    token: TokenServer,
    identitas: IdentitasAgen,
    agent_id: Option<IdAgen>,
    sesi: Option<String>,
    konfigurasi: Arc<ClientConfig>,
}

impl KlienAgen {
    /// Membuat klien dari teks token pendaftaran dan identitas Ed25519 baru.
    pub fn dari_token(teks_token: &str) -> Result<Self, GalatAgen> {
        let token = TokenServer::urai(teks_token).map_err(|e| GalatAgen::Token(e.pesan_id()))?;
        Self::dari_token_server(token)
    }

    /// Membuat klien dari token yang sudah diurai dan identitas baru.
    pub fn dari_token_server(token: TokenServer) -> Result<Self, GalatAgen> {
        let identitas = IdentitasAgen::baru()?;
        Self::dengan_identitas(token, identitas)
    }

    /// Membuat klien dari konfigurasi tersimpan (pascapendaftaran).
    ///
    /// Token pendaftaran tidak dipakai lagi; rahasia pengganti hanya memenuhi
    /// bentuk `TokenServer` karena alamat dan sidik jari sudah tersimpan.
    pub fn dari_tersimpan(
        alamat: &str,
        sidik_jari: &SidikJari,
        identitas: IdentitasAgen,
        agent_id: IdAgen,
    ) -> Result<Self, GalatAgen> {
        let token = TokenServer::baru(alamat, sidik_jari, "0000000000000000")
            .map_err(GalatAgen::Protokol)?;
        let konfigurasi = konfigurasi_pin(token.sidik_jari())?;
        Ok(Self {
            token,
            identitas,
            agent_id: Some(agent_id),
            sesi: None,
            konfigurasi,
        })
    }

    /// Membuat klien dengan identitas tertentu (misalnya identitas yang
    /// tersimpan di PC agen).
    pub fn dengan_identitas(
        token: TokenServer,
        identitas: IdentitasAgen,
    ) -> Result<Self, GalatAgen> {
        let konfigurasi = konfigurasi_pin(token.sidik_jari())?;
        Ok(Self {
            token,
            identitas,
            agent_id: None,
            sesi: None,
            konfigurasi,
        })
    }

    /// Token server yang dipakai klien.
    pub fn token(&self) -> &TokenServer {
        &self.token
    }

    /// Kunci publik identitas agen.
    pub fn kunci_publik(&self) -> cadiag_proto::KunciPublik {
        self.identitas.kunci_publik()
    }

    /// ID agen setelah pendaftaran berhasil.
    pub fn agent_id(&self) -> Option<&IdAgen> {
        self.agent_id.as_ref()
    }

    /// Apakah sesi hasil autentikasi tersedia.
    pub fn sesi_ada(&self) -> bool {
        self.sesi.is_some()
    }

    fn kirim_http(
        &self,
        metode: &str,
        jalur: &str,
        header: &[(&str, &str)],
        badan: &[u8],
    ) -> Result<JawabanHttp, GalatAgen> {
        let durasi = Duration::from_secs(BATAS_WAKTU_DETIK);
        let tcp = TcpStream::connect(self.token.alamat())
            .map_err(|e| GalatAgen::Jaringan(format!("{}: {e}", self.token.alamat())))?;
        let _ = tcp.set_read_timeout(Some(durasi));
        let _ = tcp.set_write_timeout(Some(durasi));
        let nama = ServerName::try_from(self.token.host().to_string())
            .map_err(|_| GalatAgen::Tls(format!("nama server tidak sah: {}", self.token.host())))?;
        let koneksi = ClientConnection::new(Arc::clone(&self.konfigurasi), nama)
            .map_err(|e| GalatAgen::Tls(format!("koneksi TLS: {e}")))?;
        let mut aliran = StreamOwned::new(koneksi, tcp);
        let mut kepala = format!(
            "{metode} {jalur} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\nContent-Length: {}\r\n",
            self.token.alamat(),
            badan.len()
        );
        for (kunci, nilai) in header {
            kepala.push_str(&format!("{kunci}: {nilai}\r\n"));
        }
        if !badan.is_empty() {
            kepala.push_str("Content-Type: application/octet-stream\r\n");
        }
        kepala.push_str("\r\n");
        aliran
            .write_all(kepala.as_bytes())
            .map_err(|e| GalatAgen::Tls(format!("tulis kepala HTTP: {e}")))?;
        if !badan.is_empty() {
            aliran
                .write_all(badan)
                .map_err(|e| GalatAgen::Tls(format!("tulis badan HTTP: {e}")))?;
        }
        aliran
            .flush()
            .map_err(|e| GalatAgen::Tls(format!("flush HTTP: {e}")))?;
        let mut bita = Vec::new();
        aliran
            .read_to_end(&mut bita)
            .map_err(|e| GalatAgen::Tls(format!("baca jawaban HTTP: {e}")))?;
        urai_http(&bita)
    }

    /// Mendaftarkan agen dengan token sekali pakai; menerima ID agen dan
    /// tantangan nonce dari server.
    pub fn daftar(&mut self, machine_id: &MachineId) -> Result<HasilDaftar, GalatAgen> {
        let token = self.token.ke_token().map_err(GalatAgen::Protokol)?;
        let pesan = Pesan::new(
            id_acak("enroll")?,
            IsiPesan::Daftar(Pendaftaran {
                token,
                machine_id: machine_id.clone(),
                public_key: self.identitas.kunci_publik(),
            }),
        );
        let bingkai = pesan.ke_bingkai().map_err(GalatAgen::Protokol)?;
        let jawaban = self.kirim_http("POST", "/api/agent/enroll", &[], &bingkai)?;
        if jawaban.status != 200 {
            return Err(ditolak(jawaban.status, &jawaban.body));
        }
        let id_teks = jawaban.header("x-cadiag-agent-id").ok_or_else(|| {
            GalatAgen::Data("server tidak mengirim X-Cadiag-Agent-Id".to_string())
        })?;
        let agent_id = IdAgen::dari_hex(id_teks).map_err(GalatAgen::Protokol)?;
        let balasan = Pesan::dari_bingkai_server(&jawaban.body).map_err(GalatAgen::Protokol)?;
        let nonce = match balasan.isi {
            IsiPesan::Tantangan(tantangan) => tantangan.nonce,
            lain => {
                return Err(GalatAgen::Data(format!(
                    "balasan pendaftaran bukan challenge melainkan {}",
                    lain.jenis()
                )));
            }
        };
        self.agent_id = Some(agent_id.clone());
        self.sesi = None;
        Ok(HasilDaftar { agent_id, nonce })
    }

    /// Menandatangani tantangan nonce dengan Ed25519 lalu meminta sesi agen.
    pub fn autentikasi(&mut self, nonce: &Nonce) -> Result<(), GalatAgen> {
        let agent_id = self.agent_id.clone().ok_or(GalatAgen::SesiBelumAda)?;
        let bytes = pesan_autentikasi(nonce, self.token.sidik_jari(), &agent_id);
        let signature = self.identitas.tanda_tangan(&bytes);
        let pesan = Pesan::new(
            id_acak("auth")?,
            IsiPesan::Autentikasi(Autentikasi {
                agent_id,
                nonce: nonce.clone(),
                signature,
            }),
        );
        let bingkai = pesan.ke_bingkai().map_err(GalatAgen::Protokol)?;
        let jawaban = self.kirim_http("POST", "/api/agent/auth", &[], &bingkai)?;
        if jawaban.status != 200 {
            return Err(ditolak(jawaban.status, &jawaban.body));
        }
        let sesi = jawaban
            .header("x-cadiag-sesi")
            .ok_or_else(|| GalatAgen::Data("server tidak mengirim X-Cadiag-Sesi".to_string()))?
            .to_string();
        self.sesi = Some(sesi);
        Ok(())
    }

    /// Meminta tantangan nonce baru bagi agen yang sudah terdaftar (misalnya
    /// setelah proses agen atau server dimulai ulang).
    pub fn minta_tantangan(&mut self) -> Result<Nonce, GalatAgen> {
        let agent_id = self.agent_id.clone().ok_or(GalatAgen::SesiBelumAda)?;
        let id_agen = agent_id.ke_hex();
        let jawaban = self.kirim_http(
            "POST",
            "/api/agent/challenge",
            &[("X-Cadiag-Agent-Id", id_agen.as_str())],
            &[],
        )?;
        if jawaban.status != 200 {
            return Err(ditolak(jawaban.status, &jawaban.body));
        }
        let pesan = Pesan::dari_bingkai_server(&jawaban.body).map_err(GalatAgen::Protokol)?;
        match pesan.isi {
            IsiPesan::Tantangan(tantangan) => Ok(tantangan.nonce),
            lain => Err(GalatAgen::Data(format!(
                "balasan tantangan bukan challenge melainkan {}",
                lain.jenis()
            ))),
        }
    }

    /// Mengirim bingkai CDGP mentah (misalnya dari antrean) memakai sesi
    /// terautentikasi. Status 200 dan 409 (duplikat) dianggap berhasil.
    pub fn kirim_bingkai_mentah(&mut self, bingkai: &[u8]) -> Result<HasilKirim, GalatAgen> {
        let agent_id = self.agent_id.clone().ok_or(GalatAgen::SesiBelumAda)?;
        let sesi = self.sesi.clone().ok_or(GalatAgen::SesiBelumAda)?;
        let id_agen = agent_id.ke_hex();
        let jawaban = self.kirim_http(
            "POST",
            "/api/agent/messages",
            &[
                ("X-Cadiag-Agent-Id", id_agen.as_str()),
                ("X-Cadiag-Sesi", sesi.as_str()),
            ],
            bingkai,
        )?;
        if jawaban.status == 200 || jawaban.status == 409 {
            Ok(HasilKirim {
                status: jawaban.status,
            })
        } else {
            Err(ditolak(jawaban.status, &jawaban.body))
        }
    }

    /// Mengirim pesan agen (snapshot atau ack) memakai sesi terautentikasi.
    pub fn kirim_pesan(&mut self, pesan: &Pesan) -> Result<HasilKirim, GalatAgen> {
        let bingkai = pesan.ke_bingkai().map_err(GalatAgen::Protokol)?;
        self.kirim_bingkai_mentah(&bingkai)
    }

    /// Mengambil satu bingkai perintah mentah dari server, bila ada.
    ///
    /// Pemanggil memprosesnya lewat [`crate::proses_perintah`] agar batas
    /// keselamatan, pemberitahuan lokal, dan audit agen ikut berlaku.
    pub fn ambil_bingkai_perintah(&mut self) -> Result<Option<Vec<u8>>, GalatAgen> {
        let agent_id = self.agent_id.clone().ok_or(GalatAgen::SesiBelumAda)?;
        let sesi = self.sesi.clone().ok_or(GalatAgen::SesiBelumAda)?;
        let id_agen = agent_id.ke_hex();
        let jawaban = self.kirim_http(
            "GET",
            "/api/agent/commands",
            &[
                ("X-Cadiag-Agent-Id", id_agen.as_str()),
                ("X-Cadiag-Sesi", sesi.as_str()),
            ],
            &[],
        )?;
        if jawaban.status == 204 {
            return Ok(None);
        }
        if jawaban.status != 200 {
            return Err(ditolak(jawaban.status, &jawaban.body));
        }
        Ok(Some(jawaban.body))
    }

    /// Mengambil satu perintah tertutup beserta ID pesannya dari server, bila
    /// ada. Perintah asing ditolak sebelum dikembalikan.
    pub fn ambil_perintah_dengan_id(&mut self) -> Result<Option<PerintahServer>, GalatAgen> {
        match self.ambil_bingkai_perintah()? {
            Some(bingkai) => pesan_perintah_dari_bingkai_server(true, &bingkai).map(Some),
            None => Ok(None),
        }
    }

    /// Mengambil satu perintah tertutup beserta ID pesannya dari server.
    pub fn ambil_perintah_penuh(&mut self) -> Result<Option<(IdPesan, Perintah)>, GalatAgen> {
        Ok(self
            .ambil_perintah_dengan_id()?
            .map(|server| (server.id, server.perintah)))
    }

    /// Mengambil satu perintah tertutup dari server, bila ada.
    pub fn ambil_perintah(&mut self) -> Result<Option<Perintah>, GalatAgen> {
        Ok(self
            .ambil_perintah_dengan_id()?
            .map(|server| server.perintah))
    }
}

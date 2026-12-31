//! Token pendaftaran server dan pesan yang ditandatangani agen (03 bagian 3).
//!
//! Token pendaftaran membawa alamat server, sidik jari sertifikat TLS server
//! (SHA-256, 32 bita), dan rahasia sekali pakai. Bentuk teksnya:
//!
//! ```text
//! cad1.<sidik jari 64 hex>.<rahasia 16-128 hex>.<host:port>
//! ```
//!
//! Alamat diletakkan di bagian akhir dengan pemisah `splitn(4, '.')` agar
//! titik pada alamat IP atau nama host tidak memotong medan lain. Semua
//! karakter token adalah ASCII tercetak tanpa spasi sehingga lolos
//! [`TokenPendaftaran`].
//!
//! Saat autentikasi, agen menandatangani bytes yang dihasilkan
//! [`pesan_autentikasi`]: awalan domain, nonce 32 bita, sidik jari server 32
//! bita, dan ID agen 16 bita. Server memakai fungsi yang sama untuk
//! memverifikasi tanda tangan Ed25519.

use crate::galat::Galat;
use crate::pesan::{Heksadesimal, IdAgen, Nonce, TokenPendaftaran};

/// Panjang sidik jari sertifikat (SHA-256) dalam bita.
pub const PANJANG_SIDIK_JARI: usize = 32;

/// Sidik jari sertifikat TLS SHA-256, 32 bita.
pub type SidikJari = Heksadesimal<32>;

/// Awalan token pendaftaran yang memuat alamat dan sidik jari.
pub const AWALAN_TOKEN_PENDAFTARAN: &str = "cad1";

const PANJANG_RAHASIA_MIN: usize = 16;
const PANJANG_RAHASIA_MAKS: usize = 128;
const PANJANG_ALAMAT_MAKS: usize = 128;
const AWALAN_PESAN_AUTENTIKASI: &[u8] = b"cadiag-auth-v1\0";

fn tidak_sah(medan: &str, alasan: impl Into<String>) -> Galat {
    Galat::NilaiTidakValid {
        medan: medan.to_string(),
        alasan: alasan.into(),
    }
}

/// Benar bila teks rahasia token berupa heksadesimal huruf kecil yang genap
/// panjangnya dan berukuran 16 sampai 128 karakter.
pub fn rahasia_sah(teks: &str) -> bool {
    teks.len() >= PANJANG_RAHASIA_MIN
        && teks.len() <= PANJANG_RAHASIA_MAKS
        && teks.len().is_multiple_of(2)
        && teks
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Benar bila alamat berbentuk `host:port` tanpa skema URL dan port 1-65535.
pub fn alamat_sah(alamat: &str) -> bool {
    if alamat.is_empty()
        || alamat.len() > PANJANG_ALAMAT_MAKS
        || !alamat.bytes().all(|b| b.is_ascii_graphic())
        || alamat.contains('/')
        || alamat.contains('@')
        || alamat.contains('?')
        || alamat.contains('#')
    {
        return false;
    }
    let Some((host, port_teks)) = alamat.rsplit_once(':') else {
        return false;
    };
    if host.is_empty() || port_teks.is_empty() {
        return false;
    }
    let Ok(port) = port_teks.parse::<u16>() else {
        return false;
    };
    if port == 0 {
        return false;
    }
    let berkurung = host.starts_with('[') && host.ends_with(']');
    if host.starts_with('[') != host.ends_with(']') {
        return false;
    }
    if !berkurung && host.contains(':') {
        return false;
    }
    let host_inti = if berkurung {
        match host.strip_prefix('[').and_then(|h| h.strip_suffix(']')) {
            Some(isi) => isi,
            None => return false,
        }
    } else {
        host
    };
    !host_inti.is_empty()
        && host_inti
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_' | b':'))
}

/// Token pendaftaran yang sudah diurai: alamat, sidik jari, dan rahasia.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenServer {
    alamat: String,
    sidik_jari: SidikJari,
    rahasia: String,
}

impl TokenServer {
    /// Menyusun token dari bagian-bagiannya sambil memvalidasi bentuknya.
    pub fn baru(alamat: &str, sidik_jari: &SidikJari, rahasia: &str) -> Result<Self, Galat> {
        if !alamat_sah(alamat) {
            return Err(tidak_sah(
                "token.alamat",
                "harus host:port tanpa skema URL, port 1 sampai 65535",
            ));
        }
        if !rahasia_sah(rahasia) {
            return Err(tidak_sah(
                "token.rahasia",
                "harus heksadesimal huruf kecil genap sepanjang 16 sampai 128 karakter",
            ));
        }
        let token = Self {
            alamat: alamat.to_string(),
            sidik_jari: sidik_jari.clone(),
            rahasia: rahasia.to_string(),
        };
        if token.ke_teks().len() > 512 {
            return Err(tidak_sah("token", "melebihi 512 karakter"));
        }
        Ok(token)
    }

    /// Mengurai teks token pendaftaran `cad1.<sidik>.<rahasia>.<alamat>`.
    pub fn urai(teks: &str) -> Result<Self, Galat> {
        if teks.len() > 512 {
            return Err(tidak_sah("token", "melebihi 512 karakter"));
        }
        let mut bagian = teks.splitn(4, '.');
        let awalan = bagian.next().unwrap_or_default();
        let sidik_teks = bagian.next().unwrap_or_default();
        let rahasia = bagian.next().unwrap_or_default();
        let alamat = bagian.next().unwrap_or_default();
        if awalan != AWALAN_TOKEN_PENDAFTARAN || alamat.is_empty() {
            return Err(tidak_sah(
                "token",
                "harus berbentuk cad1.<sidik>.<rahasia>.<alamat>",
            ));
        }
        let sidik_jari = SidikJari::dari_hex(sidik_teks).map_err(|_| {
            tidak_sah(
                "token.sidik_jari",
                "harus 64 digit heksadesimal huruf kecil",
            )
        })?;
        if !rahasia_sah(rahasia) {
            return Err(tidak_sah(
                "token.rahasia",
                "harus heksadesimal huruf kecil genap sepanjang 16 sampai 128 karakter",
            ));
        }
        if !alamat_sah(alamat) {
            return Err(tidak_sah(
                "token.alamat",
                "harus host:port tanpa skema URL, port 1 sampai 65535",
            ));
        }
        Ok(Self {
            alamat: alamat.to_string(),
            sidik_jari,
            rahasia: rahasia.to_string(),
        })
    }

    /// Alamat `host:port` server.
    pub fn alamat(&self) -> &str {
        &self.alamat
    }

    /// Nama host tanpa port dan tanpa kurung siku IPv6.
    pub fn host(&self) -> &str {
        let host = match self.alamat.rsplit_once(':') {
            Some((host, _)) => host,
            None => self.alamat.as_str(),
        };
        match host.strip_prefix('[').and_then(|h| h.strip_suffix(']')) {
            Some(isi) => isi,
            None => host,
        }
    }

    /// Sidik jari SHA-256 sertifikat TLS server yang wajib dicocokkan agen.
    pub fn sidik_jari(&self) -> &SidikJari {
        &self.sidik_jari
    }

    /// Rahasia token sekali pakai.
    pub fn rahasia(&self) -> &str {
        &self.rahasia
    }

    /// Bentuk teks kanonik token.
    pub fn ke_teks(&self) -> String {
        format!(
            "{}.{}.{}.{}",
            AWALAN_TOKEN_PENDAFTARAN,
            self.sidik_jari.ke_hex(),
            self.rahasia,
            self.alamat
        )
    }

    /// Token sebagai tipe pesan [`TokenPendaftaran`].
    pub fn ke_token(&self) -> Result<TokenPendaftaran, Galat> {
        TokenPendaftaran::new(self.ke_teks())
    }
}

/// Panjang bytes yang ditandatangani agen pada pesan `auth`.
pub const PANJANG_PESAN_AUTENTIKASI: usize =
    AWALAN_PESAN_AUTENTIKASI.len() + 32 + PANJANG_SIDIK_JARI + 16;

/// Bytes kanonik yang ditandatangani agen: awalan domain, nonce, sidik jari
/// server, lalu ID agen (03 bagian 3).
pub fn pesan_autentikasi(nonce: &Nonce, sidik_jari: &SidikJari, agent_id: &IdAgen) -> Vec<u8> {
    let mut pesan = Vec::with_capacity(PANJANG_PESAN_AUTENTIKASI);
    pesan.extend_from_slice(AWALAN_PESAN_AUTENTIKASI);
    pesan.extend_from_slice(nonce.as_bytes());
    pesan.extend_from_slice(sidik_jari.as_bytes());
    pesan.extend_from_slice(agent_id.as_bytes());
    pesan
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_server_bolak_balik() {
        let sidik = match SidikJari::dari_hex(&"ab".repeat(32)) {
            Ok(s) => s,
            Err(e) => panic!("sidik gagal: {e}"),
        };
        let rahasia = "0123456789abcdef0123456789abcdef";
        let token = match TokenServer::baru("127.0.0.1:7443", &sidik, rahasia) {
            Ok(t) => t,
            Err(e) => panic!("token gagal: {e}"),
        };
        assert_eq!(token.alamat(), "127.0.0.1:7443");
        assert_eq!(token.host(), "127.0.0.1");
        assert_eq!(token.sidik_jari(), &sidik);
        let teks = token.ke_teks();
        let lagi = match TokenServer::urai(&teks) {
            Ok(t) => t,
            Err(e) => panic!("urai gagal: {e}"),
        };
        assert_eq!(lagi, token);
        assert!(token.ke_token().is_ok());
    }

    #[test]
    fn token_server_menolak_bentuk_salah() {
        let sidik = "ab".repeat(32);
        let rahasia = "0123456789abcdef";
        for teks in [
            String::new(),
            format!("cad2.{sidik}.{rahasia}.127.0.0.1:7443"),
            format!("cad1.{}.{rahasia}.127.0.0.1:7443", "AB".repeat(32)),
            format!("cad1.{sidik}.pendek.127.0.0.1:7443"),
            format!("cad1.{sidik}.{rahasia}.127.0.0.1"),
            format!("cad1.{sidik}.{rahasia}.127.0.0.1:0"),
            format!("cad1.{sidik}.{rahasia}.https://127.0.0.1:7443"),
            format!("cad1.{sidik}.{rahasia}.127.0.0.1:70000"),
            format!("cad1.{sidik}.{rahasia}.host dengan spasi:7443"),
        ] {
            assert!(TokenServer::urai(&teks).is_err(), "harus ditolak: {teks}");
        }
    }

    #[test]
    fn alamat_ipv6_dan_port_dipahami() {
        assert!(alamat_sah("[::1]:7443"));
        assert!(!alamat_sah("::1:7443"));
        let sidik = match SidikJari::dari_hex(&"cd".repeat(32)) {
            Ok(s) => s,
            Err(e) => panic!("sidik gagal: {e}"),
        };
        let token = match TokenServer::baru("[::1]:7443", &sidik, &"01".repeat(16)) {
            Ok(t) => t,
            Err(e) => panic!("token gagal: {e}"),
        };
        assert_eq!(token.host(), "::1");
        assert!(TokenServer::urai(&token.ke_teks()).is_ok());
    }

    #[test]
    fn pesan_autentikasi_panjang_dan_urutan_tetap() {
        let nonce = match Nonce::dari_hex(&"11".repeat(32)) {
            Ok(n) => n,
            Err(e) => panic!("nonce gagal: {e}"),
        };
        let sidik = match SidikJari::dari_hex(&"22".repeat(32)) {
            Ok(s) => s,
            Err(e) => panic!("sidik gagal: {e}"),
        };
        let agen = match IdAgen::dari_hex(&"33".repeat(16)) {
            Ok(a) => a,
            Err(e) => panic!("agen gagal: {e}"),
        };
        let pesan = pesan_autentikasi(&nonce, &sidik, &agen);
        assert_eq!(pesan.len(), PANJANG_PESAN_AUTENTIKASI);
        assert!(pesan.starts_with(b"cadiag-auth-v1\0"));
        assert_eq!(pesan.get(15..47), Some(nonce.as_bytes().as_slice()));
        assert_eq!(pesan.get(47..79), Some(sidik.as_bytes().as_slice()));
        assert_eq!(pesan.get(79..), Some(agen.as_bytes().as_slice()));
    }
}

//! Penyimpanan konfigurasi, kunci privat, dan antrean agen di folder data.
//!
//! Tata letak (03 bagian 2 dan 4):
//!
//! - Windows: `%ProgramData%\CADiag\agent` (dapat diubah lewat `CADIAG_AGENT_DIR`)
//! - Linux: `/var/lib/cadiag/agent` (dapat diubah lewat `CADIAG_AGENT_DIR`)
//! - `agent.json`: konfigurasi alamat server, sidik jari, ID agen, ID mesin,
//!   dan interval (tanpa kunci privat).
//! - `agent.key`: benih kunci privat Ed25519 (heksadesimal 64 karakter). Di
//!   Unix dibuat dengan mode 0600; di Windows hak baca/tulis folder diatur oleh
//!   skrip pemasangan service (Administrators dan akun service saja).
//! - `agent-antrean.json`: antrean pesan keluar 24 jam / 50 MB.
//!
//! Semua teks galat dua bahasa tersedia lewat [`crate::GalatAgen`].

use std::fs;
use std::path::{Path, PathBuf};

use cadiag_model::MachineId;
use cadiag_proto::{IdAgen, SidikJari, alamat_sah};

use crate::antrean::Antrean;
use crate::galat::GalatAgen;
use crate::identitas::IdentitasAgen;

/// Interval bawaan pengiriman snapshot agen, detik.
pub const INTERVAL_BAWAAN_DETIK: u32 = 300;

/// Nama berkas konfigurasi agen.
pub const NAMA_BERKAS_KONFIGURASI: &str = "agent.json";
/// Nama berkas benih kunci privat agen.
pub const NAMA_BERKAS_KUNCI: &str = "agent.key";
/// Nama berkas antrean pesan keluar agen.
pub const NAMA_BERKAS_ANTREAN: &str = "agent-antrean.json";

const SKEMA_KONFIGURASI: &str = "cadiag.agent.config/1";
const INTERVAL_MIN_DETIK: u32 = 30;
const INTERVAL_MAKS_DETIK: u32 = 3600;

/// Folder data bawaan agen.
pub fn folder_data_baku() -> PathBuf {
    if let Some(dir) = std::env::var_os("CADIAG_AGENT_DIR")
        && !dir.is_empty()
    {
        return PathBuf::from(dir);
    }
    #[cfg(windows)]
    {
        let dasar = std::env::var_os("ProgramData")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("C:/ProgramData"));
        dasar.join("CADiag").join("agent")
    }
    #[cfg(not(windows))]
    {
        PathBuf::from("/var/lib/cadiag/agent")
    }
}

/// Konfigurasi agen yang tersimpan (tanpa kunci privat).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KonfigurasiAgen {
    /// Alamat server `host:port`.
    pub alamat: String,
    /// Sidik jari SHA-256 sertifikat TLS server.
    pub sidik_jari: SidikJari,
    /// ID agen yang diberikan server saat pendaftaran.
    pub agent_id: IdAgen,
    /// ID mesin agen.
    pub machine_id: MachineId,
    /// Interval pengiriman snapshot, detik (30-3600).
    pub interval_detik: u32,
}

impl KonfigurasiAgen {
    /// Menyusun konfigurasi menjadi JSON.
    pub fn ke_json(&self) -> Result<String, GalatAgen> {
        let isi = serde_json::json!({
            "schema": SKEMA_KONFIGURASI,
            "alamat": self.alamat,
            "sidik_jari": self.sidik_jari.ke_hex(),
            "agent_id": self.agent_id.ke_hex(),
            "machine_id": self.machine_id.as_str(),
            "interval_detik": self.interval_detik,
        });
        serde_json::to_string_pretty(&isi)
            .map_err(|e| GalatAgen::Data(format!("konfigurasi gagal diserialkan: {e}")))
    }

    /// Mengurai konfigurasi dari JSON dengan validasi ketat.
    pub fn dari_json(teks: &str) -> Result<Self, GalatAgen> {
        let nilai: serde_json::Value = serde_json::from_str(teks)
            .map_err(|e| GalatAgen::Data(format!("konfigurasi bukan JSON sah: {e}")))?;
        let skema = nilai
            .get("schema")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| GalatAgen::Data("konfigurasi tanpa schema".to_string()))?;
        if skema != SKEMA_KONFIGURASI {
            return Err(GalatAgen::Data(format!(
                "schema konfigurasi tidak dikenal: {skema}"
            )));
        }
        let alamat = nilai
            .get("alamat")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| GalatAgen::Data("konfigurasi tanpa alamat".to_string()))?;
        if !alamat_sah(alamat) {
            return Err(GalatAgen::Data(
                "alamat server di konfigurasi tidak sah".to_string(),
            ));
        }
        let sidik_teks = nilai
            .get("sidik_jari")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| GalatAgen::Data("konfigurasi tanpa sidik jari".to_string()))?;
        let sidik_jari = SidikJari::dari_hex(sidik_teks).map_err(|_| {
            GalatAgen::Data("sidik jari server di konfigurasi tidak sah".to_string())
        })?;
        let agent_teks = nilai
            .get("agent_id")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| GalatAgen::Data("konfigurasi tanpa agent_id".to_string()))?;
        let agent_id = IdAgen::dari_hex(agent_teks)
            .map_err(|_| GalatAgen::Data("ID agen di konfigurasi tidak sah".to_string()))?;
        let machine_teks = nilai
            .get("machine_id")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| GalatAgen::Data("konfigurasi tanpa machine_id".to_string()))?;
        let machine_id = MachineId::new(machine_teks)
            .map_err(|e| GalatAgen::Data(format!("ID mesin di konfigurasi tidak sah: {e}")))?;
        let interval = nilai
            .get("interval_detik")
            .and_then(serde_json::Value::as_u64)
            .ok_or_else(|| GalatAgen::Data("konfigurasi tanpa interval_detik".to_string()))?;
        let interval_detik = u32::try_from(interval)
            .map_err(|_| GalatAgen::Data("interval_detik di luar jangkauan".to_string()))?;
        if !(INTERVAL_MIN_DETIK..=INTERVAL_MAKS_DETIK).contains(&interval_detik) {
            return Err(GalatAgen::Data(format!(
                "interval_detik harus {INTERVAL_MIN_DETIK} sampai {INTERVAL_MAKS_DETIK}"
            )));
        }
        Ok(Self {
            alamat: alamat.to_string(),
            sidik_jari,
            agent_id,
            machine_id,
            interval_detik,
        })
    }
}

/// Akses berkas agen di satu folder data.
#[derive(Debug, Clone)]
pub struct SimpananAgen {
    folder: PathBuf,
}

impl SimpananAgen {
    /// Membuat akses penyimpanan pada folder tertentu.
    pub fn baru(folder: impl Into<PathBuf>) -> Self {
        Self {
            folder: folder.into(),
        }
    }

    /// Folder data agen.
    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// Jalur berkas konfigurasi.
    pub fn jalur_konfigurasi(&self) -> PathBuf {
        self.folder.join(NAMA_BERKAS_KONFIGURASI)
    }

    /// Jalur berkas kunci privat.
    pub fn jalur_kunci(&self) -> PathBuf {
        self.folder.join(NAMA_BERKAS_KUNCI)
    }

    /// Jalur berkas antrean.
    pub fn jalur_antrean(&self) -> PathBuf {
        self.folder.join(NAMA_BERKAS_ANTREAN)
    }

    /// Benar bila konfigurasi dan kunci privat sudah ada.
    pub fn sudah_terdaftar(&self) -> bool {
        self.jalur_konfigurasi().is_file() && self.jalur_kunci().is_file()
    }

    /// Benar bila berkas kunci privat ada.
    pub fn kunci_ada(&self) -> bool {
        self.jalur_kunci().is_file()
    }

    /// Menyimpan konfigurasi dan benih kunci privat.
    pub fn simpan(
        &self,
        konfigurasi: &KonfigurasiAgen,
        identitas: &IdentitasAgen,
    ) -> Result<(), GalatAgen> {
        fs::create_dir_all(&self.folder)
            .map_err(|e| GalatAgen::Data(format!("folder data agen gagal dibuat: {e}")))?;
        let benih = identitas.ke_benih();
        tulis_terbatas(&self.jalur_kunci(), crate::heks::ke_hex(&benih).as_bytes())?;
        self.simpan_konfigurasi(konfigurasi)
    }

    /// Menyimpan konfigurasi saja (kunci privat tidak diubah).
    pub fn simpan_konfigurasi(&self, konfigurasi: &KonfigurasiAgen) -> Result<(), GalatAgen> {
        fs::create_dir_all(&self.folder)
            .map_err(|e| GalatAgen::Data(format!("folder data agen gagal dibuat: {e}")))?;
        let teks = konfigurasi.ke_json()?;
        tulis_terbatas(&self.jalur_konfigurasi(), teks.as_bytes())
    }

    /// Memuat konfigurasi saja.
    pub fn muat_konfigurasi(&self) -> Result<KonfigurasiAgen, GalatAgen> {
        let teks = fs::read_to_string(self.jalur_konfigurasi()).map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                GalatAgen::BelumTerdaftar
            } else {
                GalatAgen::Data(format!("konfigurasi agen gagal dibaca: {e}"))
            }
        })?;
        KonfigurasiAgen::dari_json(&teks)
    }

    /// Memuat konfigurasi dan identitas (kunci privat) agen.
    pub fn muat(&self) -> Result<(KonfigurasiAgen, IdentitasAgen), GalatAgen> {
        let konfigurasi = self.muat_konfigurasi()?;
        let teks = fs::read_to_string(self.jalur_kunci()).map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                GalatAgen::BelumTerdaftar
            } else {
                GalatAgen::Data(format!("kunci privat agen gagal dibaca: {e}"))
            }
        })?;
        let bita = crate::heks::dari_hex(teks.trim())?;
        let benih: [u8; 32] = bita
            .try_into()
            .map_err(|_| GalatAgen::Data("kunci privat agen harus 32 bita".to_string()))?;
        Ok((konfigurasi, IdentitasAgen::dari_benih(benih)))
    }

    /// Menyimpan antrean pesan keluar.
    pub fn simpan_antrean(&self, antrean: &Antrean) -> Result<(), GalatAgen> {
        fs::create_dir_all(&self.folder)
            .map_err(|e| GalatAgen::Data(format!("folder data agen gagal dibuat: {e}")))?;
        let teks = antrean.ke_json()?;
        tulis_terbatas(&self.jalur_antrean(), teks.as_bytes())
    }

    /// Memuat antrean pesan keluar; berkas tidak ada berarti antrean kosong.
    pub fn muat_antrean(&self, sekarang: u64) -> Result<Antrean, GalatAgen> {
        let jalur = self.jalur_antrean();
        match fs::read_to_string(&jalur) {
            Ok(teks) => Antrean::dari_json(&teks, sekarang),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Antrean::baru()),
            Err(e) => Err(GalatAgen::Data(format!("antrean agen gagal dibaca: {e}"))),
        }
    }
}

/// Menulis berkas dengan hak ketat: 0600 di Unix, mewarisi ACL folder di
/// Windows (folder diatur skrip pemasangan service).
fn tulis_terbatas(jalur: &Path, isi: &[u8]) -> Result<(), GalatAgen> {
    #[cfg(unix)]
    {
        use std::io::Write;
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        let mut berkas = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(jalur)
            .map_err(|e| GalatAgen::Data(format!("berkas agen gagal ditulis: {e}")))?;
        berkas
            .write_all(isi)
            .map_err(|e| GalatAgen::Data(format!("berkas agen gagal ditulis: {e}")))?;
        fs::set_permissions(jalur, fs::Permissions::from_mode(0o600))
            .map_err(|e| GalatAgen::Data(format!("hak berkas agen gagal diatur: {e}")))?;
        Ok(())
    }
    #[cfg(not(unix))]
    {
        fs::write(jalur, isi)
            .map_err(|e| GalatAgen::Data(format!("berkas agen gagal ditulis: {e}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn konfigurasi_contoh() -> Result<KonfigurasiAgen, GalatAgen> {
        let sidik = SidikJari::dari_hex(&"ab".repeat(32))
            .map_err(|_| GalatAgen::Data("sidik uji tidak sah".to_string()))?;
        let agent_id = IdAgen::dari_hex(&"cd".repeat(16))
            .map_err(|_| GalatAgen::Data("id agen uji tidak sah".to_string()))?;
        let machine_id = MachineId::new("a".repeat(64))
            .map_err(|e| GalatAgen::Data(format!("id mesin uji tidak sah: {e}")))?;
        Ok(KonfigurasiAgen {
            alamat: "127.0.0.1:7443".to_string(),
            sidik_jari: sidik,
            agent_id,
            machine_id,
            interval_detik: INTERVAL_BAWAAN_DETIK,
        })
    }

    fn folder_uji(nama: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "cadiag-agen-simpanan-{nama}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ))
    }

    #[test]
    fn konfigurasi_bolak_balik_dan_menolak_medan_salah() {
        let k = match konfigurasi_contoh() {
            Ok(k) => k,
            Err(e) => panic!("konfigurasi uji gagal: {e}"),
        };
        let teks = match k.ke_json() {
            Ok(t) => t,
            Err(e) => panic!("serialisasi gagal: {e}"),
        };
        let lagi = match KonfigurasiAgen::dari_json(&teks) {
            Ok(k) => k,
            Err(e) => panic!("urai gagal: {e}"),
        };
        assert_eq!(lagi, k);
        let rusak = teks.replace("cadiag.agent.config/1", "cadiag.agent.config/9");
        assert!(KonfigurasiAgen::dari_json(&rusak).is_err());
        let interval_salah = teks.replace("\"interval_detik\": 300", "\"interval_detik\": 5");
        assert!(KonfigurasiAgen::dari_json(&interval_salah).is_err());
        assert!(KonfigurasiAgen::dari_json("{}").is_err());
    }

    #[test]
    fn simpan_muat_dan_antrean_di_folder_uji() {
        let folder = folder_uji("simpan");
        if let Err(e) = fs::create_dir_all(&folder) {
            panic!("folder uji gagal dibuat: {e}");
        }
        let simpanan = SimpananAgen::baru(&folder);
        assert!(!simpanan.sudah_terdaftar());
        assert!(matches!(simpanan.muat(), Err(GalatAgen::BelumTerdaftar)));

        let konfigurasi = match konfigurasi_contoh() {
            Ok(k) => k,
            Err(e) => panic!("konfigurasi uji gagal: {e}"),
        };
        let identitas = match IdentitasAgen::baru() {
            Ok(i) => i,
            Err(e) => panic!("identitas gagal: {e}"),
        };
        let publik = identitas.kunci_publik();
        if let Err(e) = simpanan.simpan(&konfigurasi, &identitas) {
            panic!("simpan gagal: {e}");
        }
        assert!(simpanan.sudah_terdaftar());
        match simpanan.muat() {
            Ok((k, i)) => {
                assert_eq!(k, konfigurasi);
                assert_eq!(i.kunci_publik(), publik);
            }
            Err(e) => panic!("muat gagal: {e}"),
        }

        let mut antrean = Antrean::baru();
        let id = match cadiag_proto::IdPesan::new("uji-1") {
            Ok(v) => v,
            Err(e) => panic!("id gagal: {e}"),
        };
        if let Err(e) = antrean.masukkan(id.clone(), vec![1, 2, 3], 100) {
            panic!("masukkan gagal: {e}");
        }
        if let Err(e) = simpanan.simpan_antrean(&antrean) {
            panic!("simpan antrean gagal: {e}");
        }
        match simpanan.muat_antrean(200) {
            Ok(a) => {
                assert_eq!(a.jumlah(), 1);
                assert!(a.ambil(&id).is_some());
            }
            Err(e) => panic!("muat antrean gagal: {e}"),
        }

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let hak = fs::metadata(simpanan.jalur_kunci())
                .map(|m| m.permissions().mode() & 0o777)
                .unwrap_or(0);
            assert_eq!(hak, 0o600, "kunci privat harus 0600 di Unix");
            let hak_konfig = fs::metadata(simpanan.jalur_konfigurasi())
                .map(|m| m.permissions().mode() & 0o777)
                .unwrap_or(0);
            assert_eq!(hak_konfig, 0o600);
        }

        let _ = fs::remove_dir_all(&folder);
    }
}

//! Engine CADiag: merangkai probe, menilai kesehatan snapshot, dan memanggil
//! fitur tambahan.
//!
//! Alur satu kali jalan ([`Engine::jalankan`]):
//!
//! 1. Status hak administrator dideteksi lewat
//!    [`adalah_admin`](cadiag_probe::adalah_admin), kecuali ditetapkan
//!    pemanggil dengan [`Engine::dengan_admin`].
//! 2. Semua probe berjalan serentak, masing-masing dengan batas waktu 5 detik
//!    ([`BATAS_BAKU`](cadiag_probe::BATAS_BAKU)). Probe yang macet, panic,
//!    mengembalikan galat, atau butuh hak administrator tanpa izin menjadi
//!    bagian `unavailable` dengan alasan; probe lain tetap jalan.
//! 3. Snapshot disusun dari bagian yang terbaca; bagian yang gagal terisi
//!    `Section::Unavailable` dengan alasan.
//! 4. Penilaian kesehatan dihitung dengan aturan tetap (`cadiag-rules`).
//! 5. Setiap [`FiturTambahan`] yang terdaftar dipanggil dengan snapshot dan
//!    penilaian; kegagalan fitur dicatat tanpa menggagalkan hasil.
//!
//! ```no_run
//! use cadiag_engine::{Engine, Sampul};
//! use cadiag_model::{MachineId, Timestamp};
//!
//! let sampul = Sampul {
//!     machine_id: MachineId::new("0000000000000000000000000000000000000000000000000000000000000001")?,
//!     taken_at: Timestamp::new("2026-12-30T08:00:00Z")?,
//!     tool_version: "0.1.0".to_string(),
//! };
//! let hasil = Engine::baru().jalankan(&sampul)?;
//! assert_eq!(hasil.penilaian.nilai.as_str(), "?");
//! # Ok::<(), cadiag_model::ModelError>(())
//! ```

#![forbid(unsafe_code)]

mod engine;
mod fitur;
mod sampul;

pub use engine::Engine;
pub use fitur::FiturTambahan;
pub use sampul::{Hasil, HasilFitur, Sampul};

pub use cadiag_probe::{Gagal, SebabGagal};

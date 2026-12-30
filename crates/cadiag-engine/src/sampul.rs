//! Bentuk data masukan dan keluaran [`Engine`](crate::Engine).

use cadiag_model::{MachineId, Reason, Snapshot, Timestamp};
use cadiag_rules::Penilaian;

use crate::Gagal;

/// Sampul snapshot yang diberikan pemanggil: ID mesin, waktu, dan versi alat.
///
/// Engine tidak membaca jam dan tidak menghitung ID mesin; keduanya urusan
/// pemanggil (CLI, agen, atau desktop).
#[derive(Debug, Clone, PartialEq)]
pub struct Sampul {
    /// ID mesin; bukan `device_id` lisensi.
    pub machine_id: MachineId,
    /// Waktu snapshot diambil.
    pub taken_at: Timestamp,
    /// Versi alat yang mengambil snapshot.
    pub tool_version: String,
}

/// Hasil satu fitur tambahan dalam satu kali jalan engine.
#[derive(Debug, Clone, PartialEq)]
pub struct HasilFitur {
    /// Nama fitur, dari [`FiturTambahan::nama`](crate::FiturTambahan::nama).
    pub nama: &'static str,
    /// Benar bila fitur selesai tanpa galat.
    pub berhasil: bool,
    /// Alasan kegagalan fitur, bila ada.
    pub alasan: Option<Reason>,
}

/// Hasil lengkap satu kali jalan engine.
#[derive(Debug, Clone, PartialEq)]
pub struct Hasil {
    /// Snapshot yang terkumpul dari semua probe.
    pub snapshot: Snapshot,
    /// Penilaian kesehatan snapshot.
    pub penilaian: Penilaian,
    /// Bagian yang gagal diisi, dengan sebabnya.
    pub gagal: Vec<Gagal>,
    /// Hasil tiap fitur tambahan, urut sesuai pendaftaran.
    pub fitur: Vec<HasilFitur>,
}

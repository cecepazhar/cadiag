//! Model data CADiag: nilai, mutu, sumber, alasan, dan semua bagian snapshot.
//!
//! Crate ini murni: tanpa OS, jam, atau I/O. Waktu, ID mesin, dan seluruh bacaan
//! diberikan pemanggil; crate ini hanya menjaga bentuk data dan kewajibannya.
//!
//! Aturan yang dijaga tipe data:
//!
//! - Nilai yang tidak terbaca selalu membawa alasan; tidak ada nilai kosong tanpa alasan.
//! - Nilai yang terbaca selalu membawa mutu (`terukur`, `dilaporkan`, `perkiraan`) dan sumber.
//! - Kegagalan satu bagian tidak menggagalkan snapshot; bagian yang gagal berstatus
//!   `unavailable` dengan alasan.
//! - Kegagalan satu medan tidak menggagalkan bagian; medan itu bernilai
//!   [`Value::Absent`] dengan alasan.
//!
//! Skema JSON mengikuti 03-Data-Protokol-Keamanan bagian 1 (`cadiag.snapshot/1`).
//! Kolom baru boleh ditambah; pembaca mengabaikan kolom yang tidak dikenal.
//! Mengubah arti atau menghapus kolom menaikkan versi skema.
//!
//! ```
//! use cadiag_model::{Quality, Source, Value};
//!
//! let sumber = Source::new("IOCTL_BATTERY_QUERY_INFORMATION")?;
//! let desain = Value::reported(50_000_u64, sumber);
//! assert_eq!(desain.quality(), Some(Quality::Reported));
//! # Ok::<(), cadiag_model::ModelError>(())
//! ```

#![forbid(unsafe_code)]

mod error;
mod sections;
mod snapshot;
#[cfg(feature = "ts")]
mod ts_impl;
mod value;

pub use error::ModelError;
pub use sections::{
    Battery, Board, Cpu, Crash, CrashEvent, Disk, FanReading, Gpu, GpuAdapter, MemorySlot, Monitor,
    NetworkAdapter, Os, PciDevice, PendingUpdate, Ports, Ram, Sensors, Software, SoftwareEntry,
    Storage, TemperatureReading, UsbDevice, VoltageReading,
};
pub use snapshot::{MachineId, SCHEMA, Section, Sections, Snapshot, Timestamp, VERSI_SKEMA};
pub use value::{Quality, Reason, Source, Value};

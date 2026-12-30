//! Tabel SMBIOS yang sudah diurai dari platform.

use cadiag_model::Reason;

use crate::nilai::alasan;
use crate::plat;
use crate::smbios::{self, Tabel};

/// Tabel SMBIOS dari platform; galat berupa alasan yang bisa dibaca.
///
/// Tabel yang terpotong tetap dipakai selama ada struktur utuh; strukturnya
/// sendiri yang menentukan medan mana yang tersedia.
pub fn smbios() -> Result<Tabel, Reason> {
    let raw = plat::tabel_smbios()?;
    let tabel =
        smbios::urai_raw(&raw).map_err(|e| alasan(format!("kepala SMBIOS tidak sah: {e}")))?;
    if tabel.struktur.is_empty() {
        return Err(alasan("tabel SMBIOS tidak memuat satu pun struktur utuh"));
    }
    Ok(tabel)
}

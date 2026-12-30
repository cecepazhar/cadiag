//! Bagian RAM (FR-03): total, slot, kecepatan terpasang dan terdaftar, dugaan
//! jumlah channel.
//!
//! - Total dari OS (`GlobalMemoryStatusEx` di Windows, `/proc/meminfo` di
//!   Linux), bermutu `terukur`.
//! - Slot, kapasitas, kecepatan, jenis, dan pembuat dari tabel SMBIOS tipe 17
//!   yang dibaca sendiri (`smbios.rs`), bermutu `dilaporkan`.
//! - Jumlah channel **selalu** `perkiraan`: diturunkan dari pola penanda
//!   lokasi slot (misalnya `ChannelA-DIMM0` dan `ChannelB-DIMM0` → 2). Bila
//!   polanya tidak dikenali, nilainya tidak tersedia dengan alasan.

use cadiag_model::{MemorySlot, Ram, Reason, Value};

use crate::nilai::{alasan, sumber};
use crate::plat;
use crate::smbios::{self, Memori, Tabel};
use crate::tabel;

/// Sumber slot memori.
const SUMBER_SLOT: &str = "SMBIOS tipe 17 (Memory Device)";
/// Sumber kecepatan terpasang.
const SUMBER_TERPASANG: &str = "SMBIOS tipe 17 (Configured Memory Speed, 0x20)";
/// Sumber kecepatan terdaftar.
const SUMBER_TERDAFTAR: &str = "SMBIOS tipe 17 (Speed, 0x15)";
/// Sumber dugaan channel.
const SUMBER_CHANNEL: &str = "turunan SMBIOS tipe 17 (pola lokasi slot)";

/// Membaca bagian RAM.
pub fn baca_ram() -> Result<Ram, Reason> {
    let tabel_smbios = tabel::smbios();
    let total = plat::memori_total();

    if let (Err(a), Err(b)) = (&tabel_smbios, &total) {
        return Err(alasan(format!(
            "RAM tidak terbaca: SMBIOS: {a}; total memori: {b}"
        )));
    }

    let (slots, slot_err) = match &tabel_smbios {
        Ok(tabel) => (Some(slots_dari(tabel)), None),
        Err(e) => (None, Some(e.clone())),
    };

    // "Total RAM terpasang": jumlah kapasitas modul SMBIOS lebih dulu (sama
    // dengan jumlah modul yang dilaporkan alat OS), lalu total dari OS.
    let total_bytes = match &slots {
        Some(daftar) => {
            let jumlah: u64 = daftar
                .iter()
                .filter_map(|s| s.size_bytes.value().copied())
                .sum();
            if jumlah > 0 {
                Value::reported(jumlah, sumber("jumlah kapasitas modul SMBIOS tipe 17"))
            } else {
                match total {
                    Ok(byte) => Value::measured(byte, sumber(plat::SUMBER_MEMORI_TOTAL)),
                    Err(e) => Value::absent(e),
                }
            }
        }
        None => match total {
            Ok(byte) => Value::measured(byte, sumber(plat::SUMBER_MEMORI_TOTAL)),
            Err(e) => Value::absent(e),
        },
    };

    let slots_nilai = match &slots {
        Some(daftar) => Value::reported(daftar.clone(), sumber(SUMBER_SLOT)),
        None => Value::absent(
            slot_err
                .clone()
                .unwrap_or_else(|| alasan("SMBIOS tidak terbaca")),
        ),
    };

    let kecepatan = |terpasang: bool| -> Value<u32> {
        match &slots {
            None => Value::absent(
                slot_err
                    .clone()
                    .unwrap_or_else(|| alasan("tabel SMBIOS tidak terbaca")),
            ),
            Some(daftar) => match kecepatan_seragam(daftar, terpasang) {
                Ok(mts) => Value::reported(
                    mts,
                    sumber(if terpasang {
                        SUMBER_TERPASANG
                    } else {
                        SUMBER_TERDAFTAR
                    }),
                ),
                Err(e) => Value::absent(e),
            },
        }
    };
    let installed_speed_mts = kecepatan(true);
    let rated_speed_mts = kecepatan(false);

    let channels_estimated = match &slots {
        None => Value::absent(alasan(
            "jumlah channel tidak bisa diperkirakan karena SMBIOS tidak terbaca",
        )),
        Some(daftar) => {
            let lokasi: Vec<String> = daftar
                .iter()
                .filter_map(|s| s.locator.value().cloned())
                .collect();
            if lokasi.is_empty() {
                Value::absent(alasan("SMBIOS tidak melaporkan modul memori terpasang"))
            } else {
                match perkiraan_channel(&lokasi) {
                    Some(n) => Value::estimated(n, sumber(SUMBER_CHANNEL)),
                    None => {
                        Value::absent(alasan("pola lokasi slot SMBIOS tidak menunjukkan channel"))
                    }
                }
            }
        }
    };

    Ok(Ram {
        total_bytes,
        slots: slots_nilai,
        installed_speed_mts,
        rated_speed_mts,
        channels_estimated,
    })
}

/// Mengubah modul SMBIOS menjadi slot model.
fn slots_dari(tabel: &Tabel) -> Vec<MemorySlot> {
    smbios::memori(tabel).iter().map(slot_dari).collect()
}

fn slot_dari(m: &Memori) -> MemorySlot {
    MemorySlot {
        locator: optional(m.lokasi.clone(), SUMBER_SLOT, "lokasi slot"),
        size_bytes: optional(m.kapasitas_byte, SUMBER_SLOT, "kapasitas"),
        installed_speed_mts: optional(
            m.kecepatan_terpasang_mts,
            SUMBER_TERPASANG,
            "kecepatan terpasang",
        ),
        rated_speed_mts: optional(m.kecepatan_mts, SUMBER_TERDAFTAR, "kecepatan terdaftar"),
        memory_type: optional(m.jenis.clone(), SUMBER_SLOT, "jenis memori"),
        manufacturer: optional(m.pembuat.clone(), SUMBER_SLOT, "pembuat modul"),
        part_number: optional(m.nomor_bagian.clone(), SUMBER_SLOT, "nomor bagian"),
    }
}

/// Nilai dari SMBIOS atau tidak tersedia dengan alasan yang menyebut medannya.
fn optional<T>(nilai: Option<T>, sumber_teks: &str, medan: &str) -> Value<T> {
    match nilai {
        Some(v) => Value::reported(v, sumber(sumber_teks)),
        None => Value::absent(alasan(format!("SMBIOS tidak melaporkan {medan}"))),
    }
}

/// Kecepatan yang sama di semua modul, atau alasan bila kosong/berbeda.
fn kecepatan_seragam(slots: &[MemorySlot], terpasang: bool) -> Result<u32, Reason> {
    let mut nilai: Vec<u32> = Vec::new();
    for s in slots {
        let v = if terpasang {
            s.installed_speed_mts.value()
        } else {
            s.rated_speed_mts.value()
        };
        if let Some(x) = v
            && !nilai.contains(x)
        {
            nilai.push(*x);
        }
    }
    let nama = if terpasang {
        "kecepatan terpasang"
    } else {
        "kecepatan terdaftar"
    };
    match nilai.len() {
        0 => Err(alasan(format!(
            "SMBIOS tidak melaporkan {nama} satu modul pun"
        ))),
        1 => Ok(nilai.first().copied().unwrap_or(0)),
        _ => {
            let daftar: Vec<String> = nilai.iter().map(u32::to_string).collect();
            Err(alasan(format!(
                "modul memori tidak seragam ({nama}: {} MT/s)",
                daftar.join(", ")
            )))
        }
    }
}

/// Perkiraan jumlah channel dari penanda lokasi slot.
///
/// Mengenali dua pola penanda:
///
/// - `CHANNEL` lalu penanda kanal: `ChannelA-DIMM0`, `CHANNEL 1`, `Channel B`.
/// - token `CH` diikuti angka: `CH0-0`, `CH1-DIMM`.
///
/// `None` bila tidak ada satu pun lokasi yang cocok pola, atau jumlahnya tidak
/// wajar (lebih dari 16).
pub fn perkiraan_channel(lokasi: &[String]) -> Option<u8> {
    if lokasi.is_empty() {
        return None;
    }
    let mut kanal: Vec<String> = Vec::new();
    for teks in lokasi {
        let satu = kanal_dari_lokasi(teks)?;
        if !kanal.contains(&satu) {
            kanal.push(satu);
        }
    }
    if kanal.is_empty() || kanal.len() > 16 {
        return None;
    }
    u8::try_from(kanal.len()).ok()
}

/// Penanda kanal dari satu lokasi slot.
fn kanal_dari_lokasi(teks: &str) -> Option<String> {
    let besar = teks.trim().to_ascii_uppercase();
    if let Some(pos) = besar.find("CHANNEL")
        && let Some(sisa) = besar.get(pos.checked_add("CHANNEL".len())?..)
    {
        let sisa = sisa.trim_start_matches([' ', '-', '_', ':']);
        let token = sisa
            .split(|c: char| !c.is_ascii_alphanumeric())
            .next()
            .unwrap_or("");
        if !token.is_empty() {
            return Some(token.to_string());
        }
    }
    for token in besar.split(|c: char| !c.is_ascii_alphanumeric()) {
        if let Some(angka) = token.strip_prefix("CH")
            && !angka.is_empty()
            && angka.chars().all(|c| c.is_ascii_digit())
        {
            return Some(token.to_string());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn daftar(lokasi: &[&str]) -> Vec<String> {
        lokasi.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn channel_dari_pola_umum() {
        assert_eq!(
            perkiraan_channel(&daftar(&["ChannelA-DIMM0", "ChannelB-DIMM0"])),
            Some(2)
        );
        assert_eq!(perkiraan_channel(&daftar(&["ChannelA-DIMM0"])), Some(1));
        assert_eq!(
            perkiraan_channel(&daftar(&[
                "ChannelA-DIMM0",
                "ChannelA-DIMM1",
                "ChannelB-DIMM0"
            ])),
            Some(2)
        );
        assert_eq!(
            perkiraan_channel(&daftar(&["CHANNEL 1", "CHANNEL 2"])),
            Some(2)
        );
        assert_eq!(perkiraan_channel(&daftar(&["CH0-0", "CH1-0"])), Some(2));
        assert_eq!(perkiraan_channel(&daftar(&["ch0", "ch1"])), Some(2));
    }

    #[test]
    fn channel_tidak_dikenal_menjadi_none() {
        assert_eq!(perkiraan_channel(&[]), None);
        assert_eq!(perkiraan_channel(&daftar(&["DIMM0", "DIMM1"])), None);
        assert_eq!(perkiraan_channel(&daftar(&["Slot 1"])), None);
        assert_eq!(perkiraan_channel(&daftar(&["CHANNEL"])), None);
        assert_eq!(perkiraan_channel(&daftar(&["CHASSIS 1"])), None);
        // Satu lokasi yang tidak dikenali membatalkan keseluruhan perkiraan:
        // menebak sebagian kanal lebih buruk daripada tidak tahu.
        assert_eq!(
            perkiraan_channel(&daftar(&["ChannelA-DIMM0", "DIMM1"])),
            None
        );
    }

    #[test]
    fn ram_terbaca_dan_channel_selalu_perkiraan() {
        let ram = baca_ram().unwrap_or_else(|e| panic!("RAM harus terbaca: {e}"));
        assert!(ram.total_bytes.value().copied().unwrap_or(0) >= 512 * 1024 * 1024);
        if let Some(ch) = ram.channels_estimated.value() {
            assert_eq!(
                ram.channels_estimated.quality(),
                Some(cadiag_model::Quality::Estimated),
                "jumlah channel harus selalu perkiraan"
            );
            assert!(*ch >= 1);
        }
    }
}

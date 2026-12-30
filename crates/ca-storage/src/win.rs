//! Backend Windows: `IOCTL_STORAGE_QUERY_PROPERTY` dengan
//! `StorageAdapterProtocolSpecificProperty` dan `STORAGE_PROTOCOL_SPECIFIC_DATA`
//! untuk NVMe (PRD CADisk v0.3 bagian 9.2.4).
//!
//! Semua `unsafe` ada di berkas ini, di pembungkus kecil dengan komentar
//! `SAFETY`. Perangkat dibuka tanpa hak tulis:
//!
//! - `CreateFileW` dipanggil dengan `dwDesiredAccess = 0` lebih dulu, lalu
//!   `GENERIC_READ` bila yang pertama ditolak. Tidak ada bit hak tulis yang
//!   pernah diminta.
//! - Satu-satunya IOCTL adalah `IOCTL_STORAGE_QUERY_PROPERTY`, yang membaca
//!   properti dan log. Tidak ada perintah tulis, reset, atau format.
//!
//! Data yang diminta:
//!
//! - Identify Controller: `NVMeDataTypeIdentify`, `ProtocolDataRequestValue`
//!   = CNS `0x01`, 4096 bita.
//! - SMART/Health log: `NVMeDataTypeLogPage`, `ProtocolDataRequestValue` =
//!   LID `0x02`, 512 bita.

use std::ffi::c_void;
use std::ptr;

use crate::nvme::{self, CNS_CONTROLLER, LID_HEALTH, PANJANG_HEALTH, PANJANG_IDENTIFY};
use crate::{Bacaan, Galat, PengendaliNvme};

type Handle = *mut c_void;

/// `CTL_CODE(IOCTL_STORAGE_BASE=0x2d, 0x0500, METHOD_BUFFERED, FILE_ANY_ACCESS)`.
const IOCTL_STORAGE_QUERY_PROPERTY: u32 = 0x002D_1400;
/// `StorageDeviceProperty`: jenis bus drive ada di `STORAGE_DEVICE_DESCRIPTOR`.
const PROPERTI_PERANGKAT: u32 = 0;
/// `StorageAdapterProtocolSpecificProperty` (winioctl.h).
const PROPERTI_PROTOKOL_ADAPTER: u32 = 49;
/// `ProtocolTypeNvme` (`STORAGE_PROTOCOL_TYPE`).
const TIPE_PROTOKOL_NVME: u32 = 3;
/// `NVMeDataTypeIdentify` (`STORAGE_PROTOCOL_NVME_DATA_TYPE`).
const TIPE_DATA_IDENTIFY: u32 = 1;
/// `NVMeDataTypeLogPage`.
const TIPE_DATA_LOG_PAGE: u32 = 2;
/// `BusTypeNvme`.
const BUS_NVME: u32 = 17;
/// Ukuran `STORAGE_PROTOCOL_SPECIFIC_DATA`.
const UKURAN_PROTOCOL_DATA: u32 = 40;
/// Ukuran kepala `STORAGE_PROPERTY_QUERY` (PropertyId, QueryType).
const UKURAN_KEPALA: usize = 8;
/// Batas nomor `PhysicalDrive` yang diperiksa.
const BATAS_DRIVE: u32 = 32;
/// Jumlah bita `STORAGE_DEVICE_DESCRIPTOR` yang dibaca; BusType ada di bita 28.
const PANJANG_DESKRIPSI: usize = 1024;
/// `FILE_SHARE_READ | FILE_SHARE_WRITE`: drive boleh dipakai proses lain.
const BAGI_BACA_TULIS: u32 = 0x0000_0007;
/// `OPEN_EXISTING`.
const BUKA_YANG_ADA: u32 = 3;
/// Tidak meminta hak akses apa pun.
pub const AKSES_TANPA_HAK: u32 = 0;
/// `GENERIC_READ`: hak baca saja.
pub const AKSES_BACA: u32 = 0x8000_0000;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateFileW(
        nama: *const u16,
        akses: u32,
        bagi: u32,
        keamanan: *mut c_void,
        buat: u32,
        atribut: u32,
        templat: Handle,
    ) -> Handle;
    fn DeviceIoControl(
        h: Handle,
        kode: u32,
        masuk: *mut c_void,
        ukuran_masuk: u32,
        keluar: *mut c_void,
        ukuran_keluar: u32,
        kembali: *mut u32,
        tumpang: *mut c_void,
    ) -> i32;
    fn CloseHandle(h: Handle) -> i32;
}

/// Teks UTF-16 berakhiran nol.
fn lebar(teks: &str) -> Vec<u16> {
    teks.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Angka 32 bit little-endian dari bita ke-`posisi`.
fn baca_u32(buf: &[u8], posisi: usize) -> Option<u32> {
    let potong = buf.get(posisi..posisi.checked_add(4)?)?;
    let kotak: [u8; 4] = potong.try_into().ok()?;
    Some(u32::from_le_bytes(kotak))
}

/// Menulis angka 32 bit little-endian pada bita ke-`posisi`.
fn tulis_u32(buf: &mut [u8], posisi: usize, nilai: u32) {
    if let Some(bagian) = buf.get_mut(posisi..posisi.saturating_add(4)) {
        bagian.copy_from_slice(&nilai.to_le_bytes());
    }
}

/// Pesan galat Windows apa adanya; kode 5 (akses ditolak) diberi catatan hak
/// administrator karena itu penyebab yang paling mungkin.
fn pesan_galat(apa: &str, e: std::io::Error) -> String {
    match e.raw_os_error() {
        Some(5) => format!("{apa}: {e} (perlu hak administrator)"),
        _ => format!("{apa}: {e}"),
    }
}

/// Membuka `\\.\PhysicalDriveN` tanpa hak tulis.
///
/// Percobaan pertama tanpa hak akses apa pun (cukup untuk IOCTL properti di
/// PC uji), lalu `GENERIC_READ` bila ditolak. Tidak pernah meminta hak tulis.
fn buka(nomor: u32) -> Option<Handle> {
    let nama = lebar(&format!("\\\\.\\PhysicalDrive{nomor}"));
    for akses in [AKSES_TANPA_HAK, AKSES_BACA] {
        // SAFETY: `nama` berakhiran nol dan hidup selama panggilan. `akses`
        // hanya berisi 0 atau `GENERIC_READ`; tidak ada bit hak tulis.
        let h = unsafe {
            CreateFileW(
                nama.as_ptr(),
                akses,
                BAGI_BACA_TULIS,
                ptr::null_mut(),
                BUKA_YANG_ADA,
                0,
                ptr::null_mut(),
            )
        };
        if !h.is_null() && h as isize != -1 {
            return Some(h);
        }
    }
    None
}

/// Menutup handle yang dibuka `buka`.
fn tutup(h: Handle) {
    // SAFETY: `h` berasal dari CreateFileW yang berhasil dan belum ditutup.
    unsafe {
        CloseHandle(h);
    }
}

/// Jenis bus drive dari `STORAGE_DEVICE_DESCRIPTOR`.
///
/// `BusType` adalah medan `ULONG` di bita 28 (winioctl.h).
fn jenis_bus(h: Handle) -> Option<u32> {
    let mut masuk = [0u8; 12];
    tulis_u32(&mut masuk, 0, PROPERTI_PERANGKAT);
    let mut keluar = vec![0u8; PANJANG_DESKRIPSI];
    let mut kembali = 0u32;
    // SAFETY: dua buffer milik kita dengan ukuran yang dikirim benar. IOCTL
    // ini hanya membaca properti perangkat.
    let ok = unsafe {
        DeviceIoControl(
            h,
            IOCTL_STORAGE_QUERY_PROPERTY,
            masuk.as_mut_ptr().cast(),
            u32::try_from(masuk.len()).unwrap_or(12),
            keluar.as_mut_ptr().cast(),
            u32::try_from(keluar.len()).unwrap_or(0),
            &mut kembali,
            ptr::null_mut(),
        )
    };
    if ok == 0 {
        return None;
    }
    baca_u32(&keluar, 28)
}

/// Menyusun buffer masuk `STORAGE_PROPERTY_QUERY` + `STORAGE_PROTOCOL_SPECIFIC_DATA`
/// + ruang data untuk satu kueri protokol NVMe.
///
/// Tata letak (winioctl.h): bita 0 PropertyId, 4 QueryType, 8 ProtocolType, 12
/// DataType, 16 ProtocolDataRequestValue, 20 ProtocolDataRequestSubValue, 24
/// ProtocolDataOffset (40 = ukuran struct itu sendiri), 28 ProtocolDataLength,
/// lalu 32 FixedProtocolReturnData, 36 ProtocolDataRequestSubValue2.
fn buffer_kueri(tipe_data: u32, nilai: u32, panjang: u32) -> Vec<u8> {
    let total = UKURAN_KEPALA + UKURAN_PROTOCOL_DATA as usize + panjang as usize;
    let mut buf = vec![0u8; total];
    tulis_u32(&mut buf, 0, PROPERTI_PROTOKOL_ADAPTER);
    tulis_u32(&mut buf, 4, 0); // PropertyStandardQuery
    tulis_u32(&mut buf, 8, TIPE_PROTOKOL_NVME);
    tulis_u32(&mut buf, 12, tipe_data);
    tulis_u32(&mut buf, 16, nilai);
    tulis_u32(&mut buf, 20, 0); // ProtocolDataRequestSubValue (NSID 0)
    tulis_u32(&mut buf, 24, UKURAN_PROTOCOL_DATA);
    tulis_u32(&mut buf, 28, panjang);
    buf
}

/// Data hasil dari buffer keluaran `kueri`.
///
/// `ProtocolDataOffset` (bita 24) dihitung dari awal `STORAGE_PROTOCOL_SPECIFIC_DATA`,
/// yang mulai di bita 8 buffer, sehingga data mulai di `8 + offset`.
fn ambil_data(buf: &[u8], panjang: u32) -> Option<Vec<u8>> {
    let offset = baca_u32(buf, 24).unwrap_or(UKURAN_PROTOCOL_DATA) as usize;
    let mulai = UKURAN_KEPALA.checked_add(offset)?;
    let akhir = mulai.checked_add(panjang as usize)?;
    buf.get(mulai..akhir).map(|x| x.to_vec())
}

/// Satu kueri protokol NVMe pada handle yang sudah dibuka.
///
/// Hanya membaca: satu-satunya IOCTL adalah `IOCTL_STORAGE_QUERY_PROPERTY`.
fn kueri(h: Handle, tipe_data: u32, nilai: u32, panjang: u32) -> Result<Vec<u8>, String> {
    let mut buf = buffer_kueri(tipe_data, nilai, panjang);
    let total = u32::try_from(buf.len()).map_err(|_| "buffer kueri terlalu besar".to_string())?;
    let mut kembali = 0u32;
    // SAFETY: satu buffer dipakai masuk dan keluar dengan ukuran `total`, seperti
    // contoh resmi Microsoft. Buffer milik kita dan cukup panjang; IOCTL ini
    // hanya membaca. Penunjuk `masuk` dan `keluar` menunjuk buffer yang sama,
    // yang diizinkan untuk METHOD_BUFFERED.
    let ok = unsafe {
        DeviceIoControl(
            h,
            IOCTL_STORAGE_QUERY_PROPERTY,
            buf.as_mut_ptr().cast(),
            total,
            buf.as_mut_ptr().cast(),
            total,
            &mut kembali,
            ptr::null_mut(),
        )
    };
    if ok == 0 {
        return Err(pesan_galat(
            "IOCTL_STORAGE_QUERY_PROPERTY",
            std::io::Error::last_os_error(),
        ));
    }
    ambil_data(&buf, panjang).ok_or_else(|| {
        format!(
            "IOCTL_STORAGE_QUERY_PROPERTY mengembalikan {} bita, data NVMe tidak lengkap",
            kembali
        )
    })
}

/// Identify Controller satu pengendali.
fn baca_identitas(h: Handle) -> Bacaan<nvme::Identitas> {
    let panjang = u32::try_from(PANJANG_IDENTIFY).unwrap_or(0);
    match kueri(h, TIPE_DATA_IDENTIFY, CNS_CONTROLLER, panjang) {
        Ok(bit) => match nvme::urai_identitas(&bit) {
            Ok(i) => Bacaan::Ada(i),
            Err(g) => Bacaan::Tiada(g.to_string()),
        },
        Err(sebab) => Bacaan::Tiada(sebab),
    }
}

/// SMART/Health log satu pengendali.
fn baca_kesehatan(h: Handle) -> Bacaan<nvme::Kesehatan> {
    let panjang = u32::try_from(PANJANG_HEALTH).unwrap_or(0);
    match kueri(h, TIPE_DATA_LOG_PAGE, LID_HEALTH, panjang) {
        Ok(bit) => match nvme::urai_kesehatan(&bit) {
            Ok(k) => Bacaan::Ada(k),
            Err(g) => Bacaan::Tiada(g.to_string()),
        },
        Err(sebab) => Bacaan::Tiada(sebab),
    }
}

/// Semua `PhysicalDrive` berjenis bus NVMe di PC ini.
///
/// Drive yang tidak bisa dibuka atau bukan NVMe dilewati. Daftar kosong berarti
/// tidak ada NVMe. Setiap pengendali membawa Identify dan SMART/Health
/// masing-masing, sehingga satu yang gagal tidak menghapus yang lain.
pub fn semua() -> Result<Vec<PengendaliNvme>, Galat> {
    let mut hasil = Vec::new();
    for nomor in 0..BATAS_DRIVE {
        let Some(h) = buka(nomor) else {
            continue;
        };
        if jenis_bus(h) == Some(BUS_NVME) {
            let identitas = baca_identitas(h);
            let kesehatan = baca_kesehatan(h);
            hasil.push(PengendaliNvme {
                nomor,
                identitas,
                kesehatan,
            });
        }
        tutup(h);
    }
    Ok(hasil)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ukuran_struktur_protokol_sesuai_header() {
        // STORAGE_PROTOCOL_SPECIFIC_DATA: 10 medan ULONG = 40 bita.
        assert_eq!(UKURAN_PROTOCOL_DATA, 40);
        // Kepala STORAGE_PROPERTY_QUERY: PropertyId + QueryType = 8 bita.
        assert_eq!(UKURAN_KEPALA, 8);
    }

    #[test]
    fn hak_tulis_tidak_pernah_diminta() {
        // Bit hak tulis Windows (0x4000_0000) tidak boleh ada di nilai akses.
        const BIT_TULIS: u32 = 0x4000_0000;
        assert_eq!(AKSES_TANPA_HAK & BIT_TULIS, 0);
        assert_eq!(AKSES_BACA & BIT_TULIS, 0);
        assert_eq!(AKSES_BACA, 0x8000_0000);
        // BIT_TULIS memang bit yang benar: 0xC000_0000 = baca + tulis.
        assert_eq!(0xC000_0000 & BIT_TULIS, BIT_TULIS);
    }

    #[test]
    fn buffer_kueri_identify_dan_health_sesuai_tata_letak() {
        let b = buffer_kueri(TIPE_DATA_IDENTIFY, CNS_CONTROLLER, 4096);
        assert_eq!(b.len(), 8 + 40 + 4096);
        assert_eq!(baca_u32(&b, 0), Some(49));
        assert_eq!(baca_u32(&b, 4), Some(0));
        assert_eq!(baca_u32(&b, 8), Some(3));
        assert_eq!(baca_u32(&b, 12), Some(1));
        assert_eq!(baca_u32(&b, 16), Some(1));
        assert_eq!(baca_u32(&b, 20), Some(0));
        assert_eq!(baca_u32(&b, 24), Some(40));
        assert_eq!(baca_u32(&b, 28), Some(4096));

        let h = buffer_kueri(TIPE_DATA_LOG_PAGE, LID_HEALTH, 512);
        assert_eq!(h.len(), 8 + 40 + 512);
        assert_eq!(baca_u32(&h, 12), Some(2));
        assert_eq!(baca_u32(&h, 16), Some(2));
        assert_eq!(baca_u32(&h, 28), Some(512));
    }

    #[test]
    fn ambil_data_mengikuti_offset_dari_perangkat() {
        // Buffer keluaran: offset 40 berarti data mulai di 8 + 40 = 48.
        let mut buf = vec![0u8; 8 + 40 + 16];
        tulis_u32(&mut buf, 24, 40);
        if let Some(d) = buf.get_mut(48..64) {
            d.copy_from_slice(&[7u8; 16]);
        }
        assert_eq!(ambil_data(&buf, 16), Some(vec![7u8; 16]));
        // Offset lain yang dilaporkan perangkat tetap diikuti: 48 membuat data
        // mulai di 8 + 48 = 56, jadi 8 bita masih masuk dan 16 bita tidak.
        tulis_u32(&mut buf, 24, 48);
        assert_eq!(ambil_data(&buf, 8), Some(vec![7u8; 8]));
        assert_eq!(ambil_data(&buf, 16), None);
        // Permintaan lebih panjang dari buffer: None, bukan panic.
        tulis_u32(&mut buf, 24, 40);
        assert_eq!(ambil_data(&buf, 1024), None);
        assert_eq!(ambil_data(&[], 16), None);
    }

    #[test]
    fn nvme_terbaca_di_windows() {
        let daftar = semua().unwrap_or_else(|e| panic!("NVMe harus terbaca: {e}"));
        if daftar.is_empty() {
            // PC tanpa NVMe sah; di PC uji harus ada.
            panic!("PC uji punya satu pengendali NVMe");
        }
        let p = daftar
            .first()
            .unwrap_or_else(|| panic!("daftar sudah diperiksa tidak kosong"));
        let i = p
            .identitas
            .nilai()
            .unwrap_or_else(|| panic!("Identify harus terbaca: {:?}", p.identitas.alasan()));
        assert!(
            i.model.as_deref().is_some_and(|m| !m.trim().is_empty()),
            "model harus terisi"
        );
        assert!(i.vendor_id != 0, "vendor id harus terisi");
        assert!(i.versi.0 >= 1, "versi NVMe minimal 1.x");
        if let Some(w) = i.suhu_peringatan_k {
            assert!((273..=400).contains(&w), "WCTEMP tidak wajar: {w} K");
        }
        let k = p
            .kesehatan
            .nilai()
            .unwrap_or_else(|| panic!("SMART/Health harus terbaca: {:?}", p.kesehatan.alasan()));
        let suhu = k
            .suhu_c()
            .unwrap_or_else(|| panic!("suhu komposit harus dilaporkan"));
        assert!((0..=120).contains(&suhu), "suhu tidak wajar: {suhu} C");
        assert!(k.cadangan_tersedia <= 100, "cadangan tersedia di atas 100%");
        if let Some(w) = i.suhu_peringatan_k {
            assert!(
                k.suhu_k.is_some_and(|s| s <= w + 40),
                "suhu jauh di atas WCTEMP"
            );
        }
    }
}

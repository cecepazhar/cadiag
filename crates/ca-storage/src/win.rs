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

use crate::ata::{self, PANJANG_SMART};
use crate::nvme::{self, CNS_CONTROLLER, LID_HEALTH, PANJANG_HEALTH, PANJANG_IDENTIFY};
use crate::usb;
use crate::{Bacaan, Galat, PengendaliAta, PengendaliNvme, PengendaliUsb};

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

/// `CTL_CODE(IOCTL_SCSI_BASE=0x04, fungsi 0x040B, METHOD_BUFFERED, akses baca|tulis)`:
/// `IOCTL_ATA_PASS_THROUGH` (ntddscsi.h).
const IOCTL_ATA_PASS_THROUGH: u32 = 0x0004_D02C;
/// `ATA_FLAGS_DRDY_REQUIRED`: tunggu DRDY sebelum perintah dikirim.
const BENDERA_DRDY: u16 = 0x0001;
/// `ATA_FLAGS_DATA_IN`: data mengalir dari perangkat ke host.
const BENDERA_DATA_IN: u16 = 0x0002;
/// `BusTypeAta` (STORAGE_BUS_TYPE).
const BUS_ATA: u32 = 3;
/// `BusTypeSata`.
const BUS_SATA: u32 = 11;
/// `BusTypeUsb`: perangkat penyimpanan di balik jembatan USB.
const BUS_USB: u32 = 7;
/// `CTL_CODE(IOCTL_SCSI_BASE=0x04, 0x0401, METHOD_BUFFERED, akses baca|tulis)`:
/// `IOCTL_SCSI_PASS_THROUGH` (ntddscsi.h).
const IOCTL_SCSI_PASS_THROUGH: u32 = 0x0004_D004;
/// Panjang buffer sense SCSI.
const PANJANG_SENSE: usize = 32;
/// Batas waktu satu perintah ATA, detik.
const BATAS_WAKTU_SMART: u32 = 10;
/// Hak baca + hak tulis. Menurut CTL_CODE-nya, `IOCTL_ATA_PASS_THROUGH`
/// mensyaratkan hak baca dan hak tulis pada handle.
/// Tidak ada data yang ditulis: perintah yang dikirim hanya task file baca
/// (`ata::taskfile_*`, semua DATA-IN) dan tidak ada API tulis di crate ini.
pub const AKSES_SMART: u32 = 0x8000_0000 | 0x4000_0000;

// SAFETY: deklarasi FFI ini mengikuti tanda tangan resmi kernel32 (winbase.h);
// semua panggilannya ada di pembungkus kecil berkomentar SAFETY dan diuji.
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

/// `ATA_PASS_THROUGH_EX` (ntddscsi.h). `path_id`, `target_id`, dan `lun`
/// diisi driver port. Ukuran 48 bita di x64 dan 40 bita di x86.
#[repr(C)]
#[allow(dead_code)]
struct AtaLewat {
    panjang: u16,
    bendera: u16,
    path_id: u8,
    target_id: u8,
    lun: u8,
    cadangan_uchar: u8,
    panjang_data: u32,
    batas_waktu: u32,
    cadangan_ulong: u32,
    offset_data: usize,
    task_file_sebelum: [u8; 8],
    task_file_kini: [u8; 8],
}

/// `ATA_PASS_THROUGH_EX` diikuti buffer data 512 bita.
///
/// `kepala.offset_data` diisi `offset_of!(PaketAta, data)` sehingga driver
/// menemukan buffer data di dalam SystemBuffer yang sama.
#[repr(C)]
struct PaketAta {
    kepala: AtaLewat,
    data: [u8; PANJANG_SMART],
}

/// Paket satu perintah ATA baca (DATA-IN, satu sektor).
fn paket_ata(taskfile: &ata::Taskfile) -> PaketAta {
    let [
        fitur,
        jumlah,
        lba_rendah,
        lba_tengah,
        lba_tinggi,
        perangkat,
        perintah,
    ] = *taskfile;
    PaketAta {
        kepala: AtaLewat {
            panjang: u16::try_from(std::mem::size_of::<AtaLewat>()).unwrap_or(0),
            bendera: BENDERA_DRDY | BENDERA_DATA_IN,
            path_id: 0,
            target_id: 0,
            lun: 0,
            cadangan_uchar: 0,
            panjang_data: u32::try_from(PANJANG_SMART).unwrap_or(0),
            batas_waktu: BATAS_WAKTU_SMART,
            cadangan_ulong: 0,
            offset_data: std::mem::offset_of!(PaketAta, data),
            task_file_sebelum: [0; 8],
            task_file_kini: [
                fitur, jumlah, lba_rendah, lba_tengah, lba_tinggi, perangkat, perintah, 0,
            ],
        },
        data: [0; PANJANG_SMART],
    }
}

/// Membuka `\\.\PhysicalDriveN` dengan `AKSES_SMART` untuk pass-through ATA.
///
/// Menurut CTL_CODE-nya, `IOCTL_ATA_PASS_THROUGH` mensyaratkan hak baca dan
/// hak tulis. Tidak ada data yang ditulis: satu-satunya perintah yang dikirim
/// adalah task file baca dari `ata::taskfile_*` (DATA-IN).
fn buka_smart(nomor: u32) -> Result<Handle, String> {
    let nama = lebar(&format!("\\\\.\\PhysicalDrive{nomor}"));
    // SAFETY: `nama` berakhiran nol dan hidup selama panggilan.
    let h = unsafe {
        CreateFileW(
            nama.as_ptr(),
            AKSES_SMART,
            BAGI_BACA_TULIS,
            ptr::null_mut(),
            BUKA_YANG_ADA,
            0,
            ptr::null_mut(),
        )
    };
    if !h.is_null() && h as isize != -1 {
        Ok(h)
    } else {
        Err(pesan_galat(
            &format!("PhysicalDrive{nomor} tidak bisa dibuka untuk SMART"),
            std::io::Error::last_os_error(),
        ))
    }
}

/// Menjalankan satu perintah ATA baca dan mengembalikan 512 bita datanya.
///
/// Hanya `IOCTL_ATA_PASS_THROUGH` (buffered) yang dipakai, dengan bendera
/// `DRDY` dan `DATA_IN`; tidak ada bendera DATA-OUT atau DMA.
fn kirim_ata(h: Handle, taskfile: &ata::Taskfile) -> Result<[u8; PANJANG_SMART], String> {
    let mut paket = paket_ata(taskfile);
    let total = u32::try_from(std::mem::size_of::<PaketAta>())
        .map_err(|_| "paket ATA terlalu besar".to_string())?;
    let mut kembali = 0u32;
    // SAFETY: `paket` milik kita, satu buffer untuk masuk dan keluar
    // (METHOD_BUFFERED) dengan ukuran yang dikirim benar. `offset_data`
    // menunjuk `data` di dalam buffer yang sama. Perintah yang dikirim hanya
    // task file baca DATA-IN.
    let ok = unsafe {
        DeviceIoControl(
            h,
            IOCTL_ATA_PASS_THROUGH,
            (&mut paket as *mut PaketAta).cast(),
            total,
            (&mut paket as *mut PaketAta).cast(),
            total,
            &mut kembali,
            ptr::null_mut(),
        )
    };
    if ok == 0 {
        return Err(pesan_galat(
            "IOCTL_ATA_PASS_THROUGH",
            std::io::Error::last_os_error(),
        ));
    }
    // CurrentTaskFile bita 6 = register status: bit 0 = galat.
    let status = paket.kepala.task_file_kini.get(6).copied().unwrap_or(0);
    if status & 0x01 != 0 {
        return Err(format!(
            "perintah ATA ditolak perangkat, status {status:#04x}"
        ));
    }
    let diterima = usize::try_from(paket.kepala.panjang_data).unwrap_or(0);
    if diterima < PANJANG_SMART {
        return Err(format!(
            "hanya {diterima} dari {PANJANG_SMART} bita data ATA yang kembali"
        ));
    }
    Ok(paket.data)
}

/// IDENTIFY DEVICE satu pengendali ATA.
fn baca_identitas_ata(h: Handle) -> Bacaan<ata::Identitas> {
    match kirim_ata(h, &ata::taskfile_identitas()) {
        Ok(bit) => match ata::urai_identitas(&bit) {
            Ok(i) => Bacaan::Ada(i),
            Err(g) => Bacaan::Tiada(g.to_string()),
        },
        Err(sebab) => Bacaan::Tiada(sebab),
    }
}

/// SMART READ DATA satu pengendali ATA.
fn baca_smart(h: Handle) -> Bacaan<ata::Kesehatan> {
    match kirim_ata(h, &ata::taskfile_smart_data()) {
        Ok(bit) => match ata::urai_kesehatan(&bit) {
            Ok(k) => Bacaan::Ada(k),
            Err(g) => Bacaan::Tiada(g.to_string()),
        },
        Err(sebab) => Bacaan::Tiada(sebab),
    }
}

/// SMART READ THRESHOLDS satu pengendali ATA.
fn baca_ambang(h: Handle) -> Bacaan<ata::Ambang> {
    match kirim_ata(h, &ata::taskfile_smart_ambang()) {
        Ok(bit) => match ata::urai_ambang(&bit) {
            Ok(a) => Bacaan::Ada(a),
            Err(g) => Bacaan::Tiada(g.to_string()),
        },
        Err(sebab) => Bacaan::Tiada(sebab),
    }
}

/// Semua `PhysicalDrive` berjenis bus ATA atau SATA di PC ini.
///
/// Drive yang tidak bisa dibuka atau bukan ATA/SATA dilewati. Bila handle
/// SMART tidak bisa dibuka (misalnya tanpa hak administrator), pengendali
/// tetap masuk daftar dengan alasan pada ketiga bacaannya.
pub fn semua_ata() -> Result<Vec<PengendaliAta>, Galat> {
    let mut hasil = Vec::new();
    for nomor in 0..BATAS_DRIVE {
        let Some(h) = buka(nomor) else {
            continue;
        };
        let bus = jenis_bus(h);
        tutup(h);
        if !matches!(bus, Some(BUS_ATA) | Some(BUS_SATA)) {
            continue;
        }
        let perangkat = format!("PhysicalDrive{nomor}");
        let h = match buka_smart(nomor) {
            Ok(h) => h,
            Err(sebab) => {
                hasil.push(PengendaliAta {
                    perangkat,
                    identitas: Bacaan::Tiada(sebab.clone()),
                    kesehatan: Bacaan::Tiada(sebab.clone()),
                    ambang: Bacaan::Tiada(sebab),
                });
                continue;
            }
        };
        let identitas = baca_identitas_ata(h);
        let kesehatan = baca_smart(h);
        let ambang = baca_ambang(h);
        tutup(h);
        hasil.push(PengendaliAta {
            perangkat,
            identitas,
            kesehatan,
            ambang,
        });
    }
    Ok(hasil)
}

// ---------------------------------------------------------------------------
// USB bridge: SCSI pass-through (SAT dan metode chip terdokumentasi)
// ---------------------------------------------------------------------------

/// `SCSI_PASS_THROUGH` (ntddscsi.h): 56 bita di x64, 44 bita di x86.
///
/// `data_masuk` = 1 berarti data mengalir dari perangkat ke host; crate ini
/// tidak pernah meminta arah sebaliknya.
#[repr(C)]
#[allow(dead_code)]
struct ScsiLewat {
    panjang: u16,
    status: u8,
    path_id: u8,
    target_id: u8,
    lun: u8,
    panjang_cdb: u8,
    panjang_sense: u8,
    data_masuk: u8,
    panjang_data: u32,
    batas_waktu: u32,
    offset_data: usize,
    offset_sense: usize,
    cdb: [u8; 16],
}

/// `SCSI_PASS_THROUGH` diikuti data 512 bita dan buffer sense 32 bita dalam
/// satu SystemBuffer (METHOD_BUFFERED).
#[repr(C)]
struct PaketScsi {
    kepala: ScsiLewat,
    data: [u8; PANJANG_SMART],
    sense: [u8; PANJANG_SENSE],
}

/// Paket satu perintah SCSI baca. `panjang_data` adalah jumlah bita yang
/// diminta dari perangkat (512 untuk data ATA, 36 untuk INQUIRY).
fn paket_scsi(cdb: &[u8; 16], panjang_data: u32) -> PaketScsi {
    PaketScsi {
        kepala: ScsiLewat {
            panjang: u16::try_from(std::mem::size_of::<ScsiLewat>()).unwrap_or(0),
            status: 0,
            path_id: 0,
            target_id: 0,
            lun: 0,
            panjang_cdb: 16,
            panjang_sense: u8::try_from(PANJANG_SENSE).unwrap_or(0),
            data_masuk: 1,
            panjang_data,
            batas_waktu: BATAS_WAKTU_SMART,
            offset_data: std::mem::offset_of!(PaketScsi, data),
            offset_sense: std::mem::offset_of!(PaketScsi, sense),
            cdb: *cdb,
        },
        data: [0; PANJANG_SMART],
        sense: [0; PANJANG_SENSE],
    }
}

/// Pesan penolakan SCSI: status dan sense key/ASC/ASCQ bila sense berformat
/// tetap (`0x70`).
fn pesan_status_scsi(status: u8, sense: &[u8]) -> String {
    let kode = sense.first().copied().unwrap_or(0);
    if kode & 0x7F != 0x70 {
        return format!("perintah SCSI ditolak: status {status:#04x}, sense tidak berformat tetap");
    }
    let key = sense.get(2).copied().unwrap_or(0) & 0x0F;
    let asc = sense.get(12).copied().unwrap_or(0);
    let ascq = sense.get(13).copied().unwrap_or(0);
    format!(
        "perintah SCSI ditolak: status {status:#04x}, sense key {key:#04x}, ASC {asc:#04x}, ASCQ {ascq:#04x}"
    )
}

/// Satu perintah SCSI baca lewat `IOCTL_SCSI_PASS_THROUGH` (buffered).
///
/// Hanya CDB 16 bita dari `usb::cdb_inquiry`, `ata::cdb_sat16`, atau
/// `usb::cdb_cypress_atacb` yang dipakai pemanggil; tidak ada arah data ke
/// perangkat (`data_masuk` = 1) dan tidak ada CDB tulis.
fn kirim_scsi(h: Handle, cdb: &[u8; 16], panjang_data: u32) -> Result<[u8; PANJANG_SMART], String> {
    let mut paket = paket_scsi(cdb, panjang_data);
    let total = u32::try_from(std::mem::size_of::<PaketScsi>())
        .map_err(|_| "paket SCSI terlalu besar".to_string())?;
    let mut kembali = 0u32;
    // SAFETY: `paket` milik kita; satu buffer untuk masuk dan keluar
    // (METHOD_BUFFERED) dengan ukuran yang dikirim benar. `offset_data` dan
    // `offset_sense` menunjuk buffer di dalam paket yang sama. Arah data
    // hanya dari perangkat.
    let ok = unsafe {
        DeviceIoControl(
            h,
            IOCTL_SCSI_PASS_THROUGH,
            (&mut paket as *mut PaketScsi).cast(),
            total,
            (&mut paket as *mut PaketScsi).cast(),
            total,
            &mut kembali,
            ptr::null_mut(),
        )
    };
    if ok == 0 {
        return Err(pesan_galat(
            "IOCTL_SCSI_PASS_THROUGH",
            std::io::Error::last_os_error(),
        ));
    }
    if paket.kepala.status != 0 {
        return Err(pesan_status_scsi(paket.kepala.status, &paket.sense));
    }
    let diterima = usize::try_from(kembali).unwrap_or(0);
    let wajib = std::mem::size_of::<PaketScsi>()
        .saturating_sub(PANJANG_SMART)
        .saturating_add(usize::try_from(panjang_data).unwrap_or(0));
    if diterima < wajib {
        return Err(format!(
            "hanya {diterima} dari {wajib} bita buffer SCSI yang kembali"
        ));
    }
    Ok(paket.data)
}

/// Jawaban SCSI INQUIRY jembatan (vendor, produk, revisi).
fn baca_inquiry(h: Handle) -> Bacaan<usb::IdentitasScsi> {
    let panjang = u32::try_from(usb::PANJANG_INQUIRY).unwrap_or(0);
    match kirim_scsi(h, &usb::cdb_inquiry(), panjang) {
        Ok(bit) => match bit.get(..usb::PANJANG_INQUIRY).map(usb::urai_inquiry) {
            Some(Ok(i)) => Bacaan::Ada(i),
            Some(Err(g)) => Bacaan::Tiada(g.to_string()),
            None => Bacaan::Tiada("jawaban INQUIRY terlalu pendek".to_string()),
        },
        Err(sebab) => Bacaan::Tiada(sebab),
    }
}

/// Satu perintah ATA baca lewat metode jembatan yang dipilih.
fn kirim_ata_usb(
    h: Handle,
    metode: usb::Metode,
    taskfile: &ata::Taskfile,
) -> Result<[u8; PANJANG_SMART], String> {
    let cdb = usb::cdb_untuk(metode, taskfile);
    let panjang = u32::try_from(PANJANG_SMART).unwrap_or(0);
    kirim_scsi(h, &cdb, panjang)
}

/// Tiga bacaan ATA memakai satu metode lewat handle yang sudah dibuka.
///
/// Hanya task file baca (`ata::taskfile_identitas`, `taskfile_smart_data`,
/// `taskfile_smart_ambang`) yang dikirim.
fn baca_ata_usb(h: Handle, metode: usb::Metode) -> usb::HasilBaca {
    let identitas = match kirim_ata_usb(h, metode, &ata::taskfile_identitas()) {
        Ok(bit) => match ata::urai_identitas(&bit) {
            Ok(i) => Bacaan::Ada(i),
            Err(g) => Bacaan::Tiada(g.to_string()),
        },
        Err(sebab) => Bacaan::Tiada(sebab),
    };
    let kesehatan = match kirim_ata_usb(h, metode, &ata::taskfile_smart_data()) {
        Ok(bit) => match ata::urai_kesehatan(&bit) {
            Ok(k) => Bacaan::Ada(k),
            Err(g) => Bacaan::Tiada(g.to_string()),
        },
        Err(sebab) => Bacaan::Tiada(sebab),
    };
    let ambang = match kirim_ata_usb(h, metode, &ata::taskfile_smart_ambang()) {
        Ok(bit) => match ata::urai_ambang(&bit) {
            Ok(a) => Bacaan::Ada(a),
            Err(g) => Bacaan::Tiada(g.to_string()),
        },
        Err(sebab) => Bacaan::Tiada(sebab),
    };
    usb::HasilBaca {
        identitas,
        kesehatan,
        ambang,
    }
}

/// Semua `PhysicalDrive` berjenis bus USB di PC ini.
///
/// SAT dicoba lebih dulu untuk setiap perangkat; metode chip terdokumentasi
/// hanya dipakai bila SAT gagal dan VID:PID jembatan ada di tabel. Windows
/// belum membaca VID:PID jembatan (belum ada jalur SetupAPI di crate ini),
/// jadi di sini hanya SAT; jembatan tak dikenal tetap menjadi tidak tersedia
/// dengan alasan, bukan sehat.
pub fn semua_usb() -> Result<Vec<PengendaliUsb>, Galat> {
    let mut hasil = Vec::new();
    for nomor in 0..BATAS_DRIVE {
        let Some(h) = buka(nomor) else {
            continue;
        };
        let bus = jenis_bus(h);
        tutup(h);
        if bus != Some(BUS_USB) {
            continue;
        }
        let perangkat = format!("PhysicalDrive{nomor}");
        let h = match buka_smart(nomor) {
            Ok(h) => h,
            Err(sebab) => {
                hasil.push(PengendaliUsb {
                    perangkat,
                    inquiry: Bacaan::Tiada(sebab.clone()),
                    jembatan: Bacaan::Tiada(sebab.clone()),
                    metode: None,
                    identitas: Bacaan::Tiada(sebab.clone()),
                    kesehatan: Bacaan::Tiada(sebab.clone()),
                    ambang: Bacaan::Tiada(sebab),
                });
                continue;
            }
        };
        let inquiry = baca_inquiry(h);
        let jembatan = usb::teks_jembatan(None);
        let (metode, baca) = usb::baca_usb(None, |m| baca_ata_usb(h, m));
        tutup(h);
        hasil.push(PengendaliUsb {
            perangkat,
            inquiry,
            jembatan,
            metode,
            identitas: baca.identitas,
            kesehatan: baca.kesehatan,
            ambang: baca.ambang,
        });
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
    fn hak_tulis_hanya_pada_akses_smart() {
        // Bit hak tulis Windows (0x4000_0000) tidak boleh ada di nilai akses
        // NVMe; hanya handle SMART (IOCTL_ATA_PASS_THROUGH) yang memintanya.
        const BIT_TULIS: u32 = 0x4000_0000;
        assert_eq!(AKSES_TANPA_HAK & BIT_TULIS, 0);
        assert_eq!(AKSES_BACA & BIT_TULIS, 0);
        assert_eq!(AKSES_BACA, 0x8000_0000);
        assert_eq!(AKSES_SMART, 0xC000_0000);
        assert_eq!(AKSES_SMART & BIT_TULIS, BIT_TULIS);
    }

    #[test]
    fn ukuran_struktur_ata_sesuai_header() {
        // ATA_PASS_THROUGH_EX: 48 bita di x64, 40 bita di x86.
        let ukuran_kepala = if cfg!(target_pointer_width = "64") {
            48
        } else {
            40
        };
        assert_eq!(std::mem::size_of::<AtaLewat>(), ukuran_kepala);
        assert_eq!(std::mem::offset_of!(PaketAta, data), ukuran_kepala);
        assert_eq!(
            std::mem::size_of::<PaketAta>(),
            ukuran_kepala + PANJANG_SMART
        );
        assert_eq!(IOCTL_ATA_PASS_THROUGH, 0x0004_D02C);
        assert_eq!(BUS_ATA, 3);
        assert_eq!(BUS_SATA, 11);
    }

    #[test]
    fn paket_ata_membawa_task_file_baca_saja() {
        let p = paket_ata(&ata::taskfile_smart_data());
        assert_eq!(
            p.kepala.panjang,
            u16::try_from(std::mem::size_of::<AtaLewat>()).unwrap_or(0)
        );
        assert_eq!(p.kepala.bendera, BENDERA_DRDY | BENDERA_DATA_IN);
        // Bendera 0x0004 = DATA_OUT tidak boleh menyala.
        assert_eq!(p.kepala.bendera & 0x0004, 0);
        assert_eq!(p.kepala.panjang_data, 512);
        assert_eq!(p.kepala.batas_waktu, 10);
        assert_eq!(
            p.kepala.task_file_kini,
            [0xD0, 1, 0, 0x4F, 0xC2, 0xA0, 0xB0, 0]
        );
        // Offset data menunjuk buffer data di dalam paket yang sama.
        assert_eq!(p.kepala.offset_data, std::mem::offset_of!(PaketAta, data));

        let p = paket_ata(&ata::taskfile_identitas());
        assert_eq!(p.kepala.task_file_kini, [0, 1, 0, 0, 0, 0xA0, 0xEC, 0]);
        let p = paket_ata(&ata::taskfile_smart_ambang());
        assert_eq!(
            p.kepala.task_file_kini,
            [0xD1, 1, 0, 0x4F, 0xC2, 0xA0, 0xB0, 0]
        );
    }

    #[test]
    fn semua_ata_membawa_nilai_atau_alasan() {
        // PC uji hanya punya NVMe dan pembaca kartu USB, jadi daftar kosong
        // sah. Yang tidak sah adalah galat atau bacaan tanpa nilai/alasan.
        let daftar = semua_ata().unwrap_or_else(|e| panic!("tidak boleh galat: {e}"));
        for p in &daftar {
            assert!(!p.perangkat.is_empty());
            assert!(p.identitas.nilai().is_some() || p.identitas.alasan().is_some());
            assert!(p.kesehatan.nilai().is_some() || p.kesehatan.alasan().is_some());
            assert!(p.ambang.nilai().is_some() || p.ambang.alasan().is_some());
        }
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

    #[test]
    fn ukuran_dan_isi_paket_scsi_sesuai_header() {
        // SCSI_PASS_THROUGH: 56 bita di x64, 44 bita di x86.
        let ukuran_kepala = if cfg!(target_pointer_width = "64") {
            56
        } else {
            44
        };
        assert_eq!(std::mem::size_of::<ScsiLewat>(), ukuran_kepala);
        assert_eq!(std::mem::offset_of!(PaketScsi, data), ukuran_kepala);
        assert_eq!(
            std::mem::offset_of!(PaketScsi, sense),
            ukuran_kepala + PANJANG_SMART
        );
        assert_eq!(IOCTL_SCSI_PASS_THROUGH, 0x0004_D004);
        assert_eq!(BUS_USB, 7);

        let cdb = ata::cdb_sat16(&ata::taskfile_smart_data());
        let p = paket_scsi(&cdb, 512);
        assert_eq!(
            usize::from(p.kepala.panjang),
            std::mem::size_of::<ScsiLewat>()
        );
        assert_eq!(p.kepala.panjang_cdb, 16);
        assert_eq!(p.kepala.panjang_sense, 32);
        // Arah data hanya dari perangkat.
        assert_eq!(p.kepala.data_masuk, 1);
        assert_eq!(p.kepala.panjang_data, 512);
        assert_eq!(p.kepala.batas_waktu, 10);
        assert_eq!(p.kepala.offset_data, std::mem::offset_of!(PaketScsi, data));
        assert_eq!(
            p.kepala.offset_sense,
            std::mem::offset_of!(PaketScsi, sense)
        );
        assert_eq!(p.kepala.cdb, cdb);

        // INQUIRY meminta 36 bita; CDB tetap 16 bita.
        let p = paket_scsi(&usb::cdb_inquiry(), 36);
        assert_eq!(p.kepala.panjang_data, 36);
        assert_eq!(p.kepala.cdb.first().copied(), Some(0x12));
    }

    #[test]
    fn pesan_status_scsi_menyebut_sense_key_dan_asc() {
        let mut sense = [0u8; PANJANG_SENSE];
        sense[0] = 0x70;
        sense[2] = 0x05; // ILLEGAL REQUEST
        sense[12] = 0x20; // INVALID COMMAND OPERATION CODE
        sense[13] = 0x00;
        let pesan = pesan_status_scsi(0x02, &sense);
        assert!(pesan.contains("status 0x02"), "{pesan}");
        assert!(pesan.contains("sense key 0x05"), "{pesan}");
        assert!(pesan.contains("ASC 0x20"), "{pesan}");
        // Sense bukan format tetap: tetap ada pesan, tanpa panic.
        let pesan = pesan_status_scsi(0x02, &[0u8; PANJANG_SENSE]);
        assert!(pesan.contains("tidak berformat tetap"), "{pesan}");
    }

    #[test]
    fn semua_usb_membawa_nilai_atau_alasan_dan_tak_dikenal_tidak_sehat() {
        // PC uji punya pembaca kartu USB (BusType USB). Perangkat USB nyata
        // bisa juga tidak ada; keduanya sah. Yang tidak sah: galat, bacaan
        // tanpa nilai/alasan, atau jembatan tak dikenal yang disebut sehat.
        let daftar = semua_usb().unwrap_or_else(|e| panic!("tidak boleh galat: {e}"));
        for p in &daftar {
            assert!(!p.perangkat.is_empty());
            assert!(p.identitas.nilai().is_some() || p.identitas.alasan().is_some());
            assert!(p.kesehatan.nilai().is_some() || p.kesehatan.alasan().is_some());
            assert!(p.ambang.nilai().is_some() || p.ambang.alasan().is_some());
            assert!(
                p.inquiry.nilai().is_some() || p.inquiry.alasan().is_some(),
                "inquiry harus punya nilai atau alasan"
            );
            if p.jembatan.nilai().is_none() {
                assert!(
                    !p.sehat(),
                    "jembatan tak dikenal tidak boleh dilaporkan sehat"
                );
            }
        }
    }
}

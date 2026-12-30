# Fixture: satu PC Windows, 30 Desember 2026

Data mentah SMBIOS, EDID, dan SMART dari satu laptop (ThinkPad X1 Yoga 3rd,
Intel Core i7-8650U, SSD NVMe ADATA SX8200PNP) sesudah disamarkan.
Dipakai oleh uji parser di crate `cadiag-probe`, `ca-storage`, dan `cadiag-sensors`.

## Isi

| Berkas | Bita | Isi |
|---|---|---|
| `smbios.bin` | 3175 | `RawSMBIOSData` dari `GetSystemFirmwareTable('RSMB')`: 8 bita kepala, lalu 64 struktur SMBIOS (versi 3.0) termasuk tipe 0, 1, 2, 3, 4, 17, dan OEM Lenovo |
| `edid-00.bin` .. `edid-07.bin` | 128 tiap | Blok EDID dari registry `HKLM\SYSTEM\CurrentControlSet\Enum\DISPLAY\*\*\Device Parameters\EDID` (delapan entri registry, termasuk monitor yang pernah dipasang) |
| `nvme0-identify.bin` | 4096 | NVMe Identify Controller (`IOCTL_STORAGE_QUERY_PROPERTY`, `StorageAdapterProtocolSpecificProperty`) |
| `nvme0-health.bin` | 512 | NVMe SMART/Health Information log (LID `0x02`) |

SHA-256:

```text
bc6290041b31593f02c4523702540088034e62b1dd55cd8a9e13da444ea72d53  edid-00.bin
060c7b9c16f20b2e2fcc289ded0e2db93227c88239b0c9c2f0fe7929939a6af5  edid-01.bin
1a86362258a82e8e3b009ae07fd12a7fd9b154a15c1d459469c9d3afb260b34e  edid-02.bin
1a86362258a82e8e3b009ae07fd12a7fd9b154a15c1d459469c9d3afb260b34e  edid-03.bin
6e5d9984021b04ff58df0d913984d0de0332aabf2c8e7d30799783153bb1ca6c  edid-04.bin
c199ebe0de105dc2e448e0773604c56f3cdddd31ce49370b6a1cb15b4e877536  edid-05.bin
e07547960a90ca7fa3b59dab0432547446401f7fa4417271f5aac45bd94509f5  edid-06.bin
b01f481699890da7fa1c77cc162e9ae5810ac431231c46267a83f3243db810c5  edid-07.bin
a83c30b02b4353987d4541a92a57447e207cf53a9aa801159c3db4984db808c0  nvme0-health.bin
91e738b12f0e3cf53c507ba5f37616bc6c09b65744a52374164b4fa90ec173d5  nvme0-identify.bin
5d7613891230f8a79fbcc3dda48d056e375c848549998f808b7d24ee7244d619  smbios.bin
```

## Cara mengambil dan menyamarkan

```sh
# di folder kerja di luar repo (berisi pengenal asli, jangan di-commit)
cadiag-fixture capture /tmp/cadiag-mentah
cadiag-fixture scrub /tmp/cadiag-mentah fixtures/pc-2026-12-30
cadiag-fixture check fixtures/pc-2026-12-30
```

`capture` menyimpan `identifiers.txt` (serial, UUID, MAC, IP, nama PC) di folder
mentah, bukan di folder fixture. `scrub` menyamarkan lalu memeriksa ulang dan
gagal bila masih ada satu pun pengenal asli; tidak ada berkas yang ditulis bila
gagal.

## Aturan penyamaran

| Pengenal | Pengganti | Panjang | Tanda |
|---|---|---|---|
| Serial (SMBIOS tipe 1, 2, 3, 17, 11; EDID; NVMe; ATA) | teks alfanumerik besar | sama | berawalan `CADX` |
| UUID (SMBIOS tipe 1, 16 bita) | 16 bita acuan | sama | dua bita pertama `CA DA`, versi 4, varian RFC |
| Nomor seri EDID 32 bit | 32 bit acuan | sama | bita tertinggi `CA` |
| MAC | MAC lokal | sama | bita pertama `02` |
| IP | angka dengan jumlah digit sama per oktet | sama | - |
| Nama PC | huruf kecil dan angka | sama | berawalan `pc-` |

Pengganti ditentukan oleh nilai aslinya (FNV-1a), jadi nilai yang sama selalu
menjadi pengganti yang sama di semua berkas; hubungan antar medan tetap utuh.

- **SMBIOS**: tabel tidak punya checksum sendiri (checksum hanya di entry point
  yang tidak ikut tersimpan); karena semua string pengganti sama panjang, offset
  dan susunan struktur tidak bergeser. String umum seperti `Not Available`,
  `None`, `No Asset Information` tidak diubah.
- **EDID**: bita checksum dihitung ulang sehingga jumlah semua bita tetap
  modulo 256 = 0.
- **NVMe**: Identify Controller tidak punya checksum; hanya medan nomor seri
  (bita 4..24) yang diganti, model dan firmware tetap.

Yang **tidak** disamarkan karena bukan pengenal unik: nama pabrikan, nama model
(`LENOVO`, `20LES30000`, `ThinkPad X1 Yoga 3rd`, `ADATA SX8200PNP`), nama
tampilan monitor, kode produk, dan string OEM umum.

## Yang belum ada di fixture

- Data mentah SATA/ATA (`IDENTIFY DEVICE`, `SMART READ DATA`): PC ini hanya punya
  NVMe; membaca SMART SATA butuh hak administrator. Sejak CD-012 parser SATA
  diuji dengan fixture tiruan di `fixtures/ata-tiruan/` (disusun dari tata
  letak ATA8-ACS, bukan tangkapan perangkat).
- EDID di sini hanya blok dasar 128 bita; blok ekstensi (CEA-861) belum ada.
- Identify Namespace NVMe belum diambil; baru Identify Controller.

## Memeriksa ulang

```sh
cargo test -p cadiag-fixture        # termasuk tests/fixture_nyata.rs
cadiag-fixture check fixtures/pc-2026-12-30
```

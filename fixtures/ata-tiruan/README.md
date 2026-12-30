# Fixture tiruan SATA/ATA: HDD dan SSD

Fixture ini **tiruan**, bukan tangkapan perangkat nyata: laptop pengembang hanya
punya NVMe dan pembaca kartu USB, jadi tidak ada HDD/SSD SATA yang bisa dibaca.
Nilai disusun sendiri dari tata letak ATA8-ACS (`IDENTIFY DEVICE`, `SMART READ
DATA`, `SMART READ THRESHOLDS`) dan dari database atribut CADiag
(`crates/ca-storage/src/atribut.rs`). Tidak ada data dari `drivedb.h`
smartmontools (GPL) yang disalin.

Dipakai uji `crates/ca-storage/tests/ata.rs`. Berkas disusun ulang dengan:

```sh
node fixtures/ata-tiruan/buat.mjs
```

## Isi

| Berkas | Bita | Isi |
|---|---|---|
| `hdd-identify.bin` | 512 | IDENTIFY DEVICE HDD 3.5", 7200 rpm, 976 773 168 sektor 512 bita |
| `hdd-smart.bin` | 512 | SMART READ DATA HDD, 21 atribut |
| `hdd-ambang.bin` | 512 | SMART READ THRESHOLDS HDD, 21 ambang |
| `ssd-identify.bin` | 512 | IDENTIFY DEVICE SSD 2.5", media padat, 500 118 192 sektor 512 bita |
| `ssd-smart.bin` | 512 | SMART READ DATA SSD, 13 atribut termasuk 0xAB, 0xE9, 0xF1 tak dikenal |
| `ssd-ambang.bin` | 512 | SMART READ THRESHOLDS SSD, 13 ambang |

SHA-256:

```text
99a708c1cb655ed8d1196e47963ee70b4c4f6f39f29860c1c0c2f8e5020b7105  hdd-identify.bin
4b44dbd1a3152e5258129dfb216e9efc38329cbcc9787daf3a7cfe3222dedbbf  hdd-smart.bin
70f9e9bdd3c3f50876435bfb77fed1b0282304201d7b074feb4551ed0d0c6271  hdd-ambang.bin
dc06690e61e57547544d9a73a4a4d053172dae486f809fbc43f2b78930fdc885  ssd-identify.bin
e33c88e840d1256787b749be3d03a38efb280b3b8d0c344539db8cee295b84fd  ssd-smart.bin
034449ad2f849424fd0253653c809a5ac03111acc41ce7ee705541b66a70bb59  ssd-ambang.bin
```

## IDENTIFY DEVICE

Kata 16 bit little-endian; teks (kata 10..19 serial, 23..26 firmware, 27..46
model) disimpan berpasangan bita terbalik per kata, sesuai ATA.

| Medan | HDD | SSD |
|---|---|---|
| Serial (kata 10..19) | `CADXHDD00001` | `CADXSSD00001` |
| Firmware (kata 23..26) | `CAHD1.0` | `CASS1.0` |
| Model (kata 27..46) | `CA-UJI HDD 500GB` | `CA-UJI SSD 256GB` |
| Sektor LBA 28 (kata 60..61) | `0x0FFF`:`0xFFFF` (jenuh) | `0x0FFF`:`0xFFFF` (jenuh) |
| Sektor LBA 48 (kata 100..103) | 976 773 168 (`0x3A386030`) | 500 118 192 (`0x1DCF32B0`) |
| Kata 79 / 80 | `0x07F0` / `0x0000` | `0x07F0` / `0x0000` |
| Kata 82 / 83 / 85 / 86 / 87 | `0x4001` / `0x4400` / `0x4001` / `0x4400` / `0x4001` | sama |
| Kata 106 | `0x4000` (sektor logis 512 bita) | `0x6003` (sektor logis 512 bita) |
| Kata 168 (form factor) | `0x0002` (3.5") | `0x0003` (2.5") |
| Kata 217 (rotation rate) | `0x1C20` (7200 rpm) | `0x0001` (media padat) |
| Kata 222 (transport) | `0x1020` (serial, SATA 3.0) | `0x1020` |

Serial berawalan `CADX` mengikuti aturan penyamaran fixture CD-003.

## SMART READ DATA

Struktur 512 bita: revisi `0x0010` di bita 0..1, 30 slot atribut 12 bita mulai
bita 2 (ID, bendera 16 bit, nilai, terburuk, nilai mentah 48 bit, cadangan),
status koleksi offline di bita 362 (`0x00` HDD, `0x82` SSD), status self-test
bita 363 (`0x00`), kapabilitas offline bita 367 (`0x7B`), kapabilitas SMART
bita 368..369 (`0x0003`), log galat bita 370 (`0x01`), checksum di bita 511
(jumlah semua 512 bita modulo 256 = 0).

### HDD (21 atribut)

| ID | Bendera | Nilai | Terburuk | Mentah |
|---|---|---|---|---|
| 0x01 | 0x000F | 117 | 99 | 2587 |
| 0x03 | 0x0003 | 97 | 97 | 0 |
| 0x04 | 0x0032 | 99 | 99 | 2700 |
| 0x05 | 0x0033 | 100 | 100 | 0 |
| 0x07 | 0x000F | 72 | 60 | 4660 |
| 0x09 | 0x0032 | 88 | 88 | 12345 |
| 0x0A | 0x0013 | 100 | 100 | 0 |
| 0x0B | 0x0012 | 100 | 100 | 0 |
| 0x0C | 0x0032 | 99 | 99 | 42 |
| 0xB8 | 0x0032 | 100 | 100 | 0 |
| 0xBB | 0x0032 | 100 | 100 | 0 |
| 0xBC | 0x0032 | 100 | 100 | 0 |
| 0xBF | 0x0022 | 100 | 100 | 0 |
| 0xC0 | 0x0032 | 200 | 200 | 27 |
| 0xC1 | 0x0032 | 197 | 197 | 200 |
| 0xC2 | 0x0022 | 34 | 45 | 34 |
| 0xC4 | 0x0033 | 100 | 100 | 0 |
| 0xC5 | 0x0033 | 100 | 100 | 0 |
| 0xC6 | 0x0032 | 100 | 100 | 0 |
| 0xC7 | 0x003E | 200 | 200 | 0 |
| 0xF2 | 0x0000 | 100 | 100 | 1 250 999 896 491 (`0x0123456789AB`) |

0xF2 sengaja tidak ada di database atribut (khusus pabrikan) sehingga harus
tampil mentah.

### SSD (13 atribut)

| ID | Bendera | Nilai | Terburuk | Mentah |
|---|---|---|---|---|
| 0x05 | 0x0033 | 100 | 100 | 0 |
| 0x09 | 0x0032 | 100 | 100 | 1000 |
| 0x0C | 0x0032 | 99 | 99 | 12 |
| 0xAB | 0x0032 | 128 | 128 | 16 |
| 0xB8 | 0x0032 | 100 | 100 | 0 |
| 0xBB | 0x0032 | 100 | 100 | 0 |
| 0xBC | 0x0032 | 100 | 100 | 0 |
| 0xC2 | 0x0022 | 36 | 50 | 36 |
| 0xC5 | 0x0033 | 100 | 100 | 0 |
| 0xC6 | 0x0032 | 100 | 100 | 0 |
| 0xC7 | 0x003E | 100 | 100 | 0 |
| 0xE9 | 0x0013 | 100 | 100 | 100 |
| 0xF1 | 0x0032 | 100 | 100 | 305 419 896 (`0x12345678`) |

0xAB, 0xE9, dan 0xF1 sengaja tidak ada di database atribut.

## SMART READ THRESHOLDS

Revisi `0x0010`, 30 slot 12 bita mulai bita 2; ID di bita 0, ambang di bita 1;
checksum di bita 511. Semua ambang bernilai 0 kecuali:

| Berkas | ID | Ambang |
|---|---|---|
| `hdd-ambang.bin` | 0x01 | 6 |
| `hdd-ambang.bin` | 0x05 | 36 |
| `hdd-ambang.bin` | 0x07 | 30 |
| `hdd-ambang.bin` | 0x0A | 51 |
| `ssd-ambang.bin` | 0x05 | 10 |

Dengan nilai normalisasi di atas, tidak ada atribut yang melewati ambang
(`Ambang::gagal` kosong). Uji `ambang_mendeteksi_atribut_di_bawah_batas_dari_fixture_hdd`
menurunkan nilai 0x05 menjadi 20 untuk membuktikan deteksi.

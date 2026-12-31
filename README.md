# CADiag

Hardware diagnostics for Windows and Linux. In development.

## Panduan / Guides

Dokumen dua bahasa (Bahasa Indonesia + English):

- [`docs/PANDUAN-PENGGUNA.md`](docs/PANDUAN-PENGGUNA.md) — pasang aplikasi
  desktop, inspeksi terpandu, membaca hasil, tes layar/perangkat, CLI, laporan
  HTML/PDF, lisensi Free/Pro/Teknisi/Business, dan AI dengan kunci sendiri.
- [`docs/PANDUAN-TEKNISI.md`](docs/PANDUAN-TEKNISI.md) — pasang agen (MSI,
  skrip PowerShell, systemd), daftar ke server dengan token, perintah tertutup,
  inventaris/peringatan, lisensi USB/server, dan paket Linux dari CI.

## Workspace

| Bagian | Isi |
|---|---|
| `crates/cadiag-model` | Skema data, murni tanpa OS, jam, atau I/O |
| `crates/cadiag-rules` | Penilaian kesehatan dan perbandingan snapshot, murni |
| `crates/ca-storage` | SMART NVMe/SATA dan USB bridge, tanpa dependensi crate CADiag |
| `crates/cadiag-probe` | Trait `Probe`, backend Windows dan Linux |
| `crates/cadiag-sensors` | hwmon Linux, API Windows, PawnIO opsional |
| `crates/cadiag-tests` | Tes stres, RAM, kecepatan, audio |
| `crates/cadiag-proto` | Pesan agen dan server |
| `crates/cadiag-agent` | Service agen |
| `crates/cadiag-engine` | Perangkai probe, rules, dan tes |
| `crates/cadiag-cli` | Binary `cadiag` |
| `crates/cadiag-fixture` | Alat pengembang: ambil data mentah PC ini, samarkan jadi fixture |
| `fixtures/` | Fixture mentah yang sudah disamarkan |

## Model data

`crates/cadiag-model` memuat skema snapshot `cadiag.snapshot/1`: sampul snapshot
(`machine_id`, `taken_at`, `tool_version`, `elevated`) dan bagian `cpu`, `ram`,
`board`, `gpu`, `storage`, `battery`, `ports`, `sensors`, `software`, `os`, serta
`crash`. Setiap medan berupa nilai bermutu (`terukur`, `dilaporkan`, `perkiraan`)
dengan sumber, atau nilai tidak tersedia dengan alasan. Nilai kosong tanpa alasan
ditolak oleh tipe data dan oleh pembaca JSON. Berkas acuan ada di
`crates/cadiag-model/tests/fixtures/snapshot.json`; uji memastikan berkas itu sama
persis dengan hasil serialisasi.

## Protokol agen dan server

`crates/cadiag-proto` memuat pesan agen dan server menurut 03-Data-Protokol-Keamanan
bagian 3. Pesan adalah JSON terkompresi zlib di dalam bingkai 10 bita:

```text
0..4   "CDGP"
4      versi protokol (u8)
5      metode kompresi (1 = zlib)
6..10  panjang JSON setelah dekompresi (u32 big-endian)
10..   zlib(JSON)
```

- Versi protokol yang dilayani: versi saat ini (`VERSI_PROTOKOL = 1`) dan satu versi
  sebelumnya. Versi 0 tidak pernah diterbitkan sehingga ditolak sebagai versi lama;
  versi di atas versi saat ini ditolak sebagai versi baru. Versi di kepala bingkai
  wajib sama dengan `protocol` di JSON.
- Batas ukuran 5 MiB (`5 * 1024 * 1024` bita) berlaku untuk JSON setelah dekompresi
  dan untuk isi terkompresi. Panjang yang dinyatakan di kepala bingkai wajib sama
  dengan hasil dekompresi. Pembaca berhenti satu bita setelah panjang yang
  dinyatakan, sehingga bom kompresi ditolak tanpa menghabiskan memori. Hanya zlib
  (metode 1) yang diterima; bita sisa setelah aliran zlib ditolak.
- Amplop JSON hanya boleh memuat `protocol`, `id`, dan `message`. Pengurai JSON
  amplop ditulis sendiri di crate ini: ketat, tanpa komentar, tanpa koma di ujung,
  tanpa kunci ganda, tanpa nol di depan, berbatas kedalaman 64. Medan asing, tipe
  yang salah, angka pecahan untuk bilangan bulat, dan versi yang tidak cocok
  ditolak. Badan `snapshot` diserahkan ke skema `cadiag-model`.
- Tipe pesan tertutup: `enroll` (token, `machine_id`, `public_key`), `challenge`
  (`nonce`), `auth` (`agent_id`, `nonce`, `signature`), `snapshot` (`snapshot`),
  `command` (`command`), dan `ack` (`ref`, `status`). `Pesan::dari_bingkai_agen`
  menolak pesan yang bukan milik arah agen ke server, dan
  `Pesan::dari_bingkai_server` sebaliknya.
- Perintah server adalah daftar tertutup: `RescanAll`, `SmartRefresh`,
  `CpuTestShort` (60 detik), `RamTestQuick`, dan `SetInterval`. `SetInterval`
  wajib membawa `seconds` 30 sampai 3600. Tidak ada perintah yang membawa teks
  bebas, path berkas, atau URL; medan tambahan seperti `text`, `path`, atau `url`
  ditolak.
- Setiap penolakan berupa `Galat` beralasan dengan teks Indonesia (`pesan_id`) dan
  Inggris (`pesan_en`). Tidak ada `unwrap`, `expect`, indexing tanpa pemeriksaan,
  atau `unsafe`. Uji `fuzz` singkat memberi 4.000 masukan bita acak, 3.000 mutasi
  bingkai sah, dan 2.000 mutasi JSON tanpa panic.
- Token pendaftaran server (`TokenServer`) berbentuk
  `cad1.<sidik jari 64 hex>.<rahasia 16-128 hex>.<host:port>` sehingga agen bisa
  mencocokkan sidik jari TLS sebelum mengirim pesan. Bytes yang ditandatangani
  agen pada `auth` adalah `cadiag-auth-v1\0` + nonce 32 bita + sidik jari server
  32 bita + ID agen 16 bita (`pesan_autentikasi`).

### Crate agen (`cadiag-agent`)

`crates/cadiag-agent` berisi runtime agen: pasangan kunci Ed25519
(`IdentitasAgen`, kunci privat tidak pernah keluar), pin sidik jari sertifikat
TLS dengan verifier rustls sendiri (`pin_cocok`, `KlienAgen`), pendaftaran token
+ tantangan + sesi, permintaan tantangan baru setelah proses dimulai ulang
(`minta_tantangan`), antrean keluar 24 jam/50 MB dengan ID unik (`Antrean`),
jeda sambung membesar maksimal 5 menit (`JedaSambung`), penyaring perintah
tertutup (`perintah_dari_bingkai_server`) yang menolak perintah asing walau
datang dari server bersertifikat sah, dan penyimpanan konfigurasi/kunci/antrean
di folder data (`SimpananAgen`). Transport tahap ini adalah HTTPS
request/response berbingkai CDGP di atas TLS (semua sambungan dimulai agen,
tanpa port masuk); upgrade WebSocket (WSS) belum diuji.

Berkas agen di folder data (bawaan Windows `%ProgramData%\CADiag\agent`, Linux
`/var/lib/cadiag/agent`, dapat diubah lewat `--data-dir` atau `CADIAG_AGENT_DIR`):

| Berkas | Isi |
|---|---|
| `agent.json` | Alamat server, sidik jari, ID agen, ID mesin, interval (30-3600 detik, bawaan 300) |
| `agent.key` | Benih kunci privat Ed25519; mode 0600 di Unix, di Windows mengikuti ACL folder data |
| `agent-antrean.json` | Antrean pesan keluar 24 jam / 50 MB yang bertahan saat proses berhenti |

`cadiag agent enroll <token>` mendaftar dan menyimpan konfigurasi + kunci;
`cadiag agent status` melaporkan keadaan tersimpan (kode 10 jujur bila belum
terdaftar); `cadiag agent run` menjalankan mode konsol (meminta tantangan baru,
mengautentikasi, mengirim snapshot, memproses perintah tertutup, dan jeda
sambung acak saat server putus). `--once` menjalankan satu siklus untuk uji atau
otomasi. Perintah `RescanAll`/`SmartRefresh` memicu snapshot baru dan konfirmasi
`ok`; `SetInterval` memperbarui interval tersimpan; `CpuTestShort`/`RamTestQuick`
belum dijalankan agen konsol tahap ini sehingga dikonfirmasi `failed` secara
jujur. Sebelum dijalankan, perintah diterima lewat `proses_perintah` agen:
pemeriksaan batas keselamatan (`keamanan.rs`), pemberitahuan lokal dua bahasa di
konsol sebelum perintah berjalan (`pemberitahuan.rs`), dan catatan audit lokal
di memori (`audit.rs`); perintah yang ditolak batas keselamatan dikonfirmasi
`rejected`.

### Paket service agen (`crates/cadiag-agent/packaging/`)

Skrip pasang dan copot untuk pemilik; **tidak dipasang otomatis** oleh build,
uji, atau PC pengembang. Teks dua bahasa ada di berkas skrip dan README paket.

| Berkas | Isi |
|---|---|
| `packaging/windows/install-service.ps1` | Pasang service Windows `CADiagAgent` (`"<cadiag.exe>" agent run`), akun `NT AUTHORITY\LocalService`, folder data `%ProgramData%\CADiag\agent` hanya dapat diakses Administrators dan LocalService, restart-saat-gagal, senyap |
| `packaging/windows/uninstall-service.ps1` | Hentikan dan hapus service; data dipertahankan kecuali `-RemoveData` |
| `packaging/windows/cadiag-agent.wxs` | Definisi MSI senyap agen (WiX v3, `perMachine`, x64): `cadiag.exe` ke `%ProgramFiles%\CADiag\Agent`, service `CADiagAgent` (`Arguments="agent run"`, akun `LocalService`, otomatis, mulai saat pasang), folder data `%ProgramData%\CADiag\agent` dengan ACL Administrators + LocalService |
| `packaging/windows/build-msi.ps1` | Bangun `cadiag-agent-0.1.0-x64.msi` dengan `candle.exe`/`light.exe` (WiX v3.14) dari folder alat yang diberikan; tidak memasang atau mengunduh apa pun |
| `packaging/linux/cadiag-agent.service` | Unit systemd: `User=cadiag-agent`, `Group=cadiag-agent`, `ExecStart=/usr/bin/cadiag agent run`, `NoNewPrivileges=yes`, `CapabilityBoundingSet=` kosong, `ProtectSystem=strict`, `ProtectHome=yes`, `ReadWritePaths=/var/lib/cadiag/agent`, `PrivateTmp=yes`, `RestrictAddressFamilies=AF_INET AF_INET6 AF_UNIX`, `SystemCallFilter=@system-service`, `UMask=0077` |
| `packaging/linux/install-service.sh`, `uninstall-service.sh` | Buat pengguna sistem `cadiag-agent`, folder data `/var/lib/cadiag/agent` (0700, kunci/konfigurasi 0600), pasang unit, `systemctl enable --now`; copot dengan opsi `--purge` |
| `packaging/README.md` | Penjelasan pemasangan, akun, dan hak minimum |

Validasi statis ada di uji `crates/cadiag-agent/tests/kemasan_layanan.rs`; pada
bukti tugas, skrip PowerShell diurai dengan parser AST PowerShell dan skrip
Linux dengan `bash -n` tanpa memasang service di PC pengembang.
`crates/cadiag-agent` berisi runtime agen tingkat pustaka: pasangan kunci
Ed25519 (`IdentitasAgen`, kunci privat tidak pernah keluar), pin sidik jari
sertifikat TLS dengan verifier rustls sendiri (`pin_cocok`, `KlienAgen`),
pendaftaran token + tantangan + sesi, antrean keluar 24 jam/50 MB dengan ID
unik (`Antrean`), jeda sambung membesar maksimal 5 menit (`JedaSambung`), dan
penyaring perintah tertutup (`perintah_dari_bingkai_server`) yang menolak
perintah asing walau datang dari server bersertifikat sah. `proses_perintah`
menambahkan pemeriksaan batas keselamatan oleh agen sendiri (`keamanan.rs`:
suhu stres, durasi 60 detik tanpa sensor, baterai di bawah 30% tanpa charger,
RAM 70%/sisa 1 GiB, interval 30–3600 detik), pemberitahuan lokal dua bahasa
sebelum perintah dijalankan (`pemberitahuan.rs`), dan catatan audit agen
(`audit.rs`). Transport tahap ini adalah HTTPS request/response berbingkai CDGP
di atas TLS (semua sambungan dimulai agen, tanpa port masuk); upgrade WebSocket
(WSS) belum diuji. CLI `cadiag agent` belum disambungkan ke crate ini.

```rust
use cadiag_proto::{IdPesan, IsiPesan, Perintah, Pesan};

let pesan = Pesan::new(
    IdPesan::new("pesan-001")?,
    IsiPesan::Perintah(Perintah::SetInterval { detik: 60 }),
);
let bingkai = pesan.ke_bingkai()?;
let diterima = Pesan::dari_bingkai_server(&bingkai)?;
```

## Penilaian kesehatan

`crates/cadiag-rules` menilai snapshot dengan aturan tetap tahap 1
(02-Arsitektur bagian 6). Semua fungsi murni. Setiap temuan membawa ID aturan,
nilai sumber (nilai, mutu, sumber), dan saran dalam Bahasa Indonesia dan
Inggris.

| ID | Nilai | Terpicu bila |
|---|---|---|
| `BAT-WEAR-20` | B | keausan baterai ≥ 20% |
| `BAT-WEAR-40` | C | keausan baterai ≥ 40% |
| `NVME-CRIT-WARN` | D | NVMe `critical_warning` ≠ 0 |
| `NVME-USED-80` | B | NVMe `percentage_used` ≥ 80% |
| `NVME-USED-100` | C | NVMe `percentage_used` ≥ 100% |
| `SATA-REALLOC` | B | SATA `reallocated_sectors` > 0 |
| `SATA-PENDING` | D | SATA `pending_sectors` > 0 |
| `SATA-UNCORR` | D | SATA `uncorrectable_sectors` > 0 |
| `RAM-TEST-ERR` | D | uji RAM menemukan kesalahan |
| `THERM-THROTTLE` | B | throttling termal saat uji stres |

Ambang ini **usulan rancangan**, belum dikalibrasi dengan data lapangan. Nilai
akhir adalah temuan terberat (B < C < D). Bila tidak ada temuan dan ada data
utama (baterai atau penyimpanan) yang tidak bisa dinilai, nilainya `?`, bukan
`A`; temuan yang sudah ada tetap menang atas `?`. Hasil uji RAM dan uji stres
masuk lewat `HasilUji`; uji yang belum dijalankan dilewati dan tidak memaksa
`?`. Aturan disk mengikuti `bus`: NVMe dinilai dengan aturan NVMe, SATA dengan
aturan SATA, bus lain (termasuk `usb`) belum punya aturan sehingga menjadi `?`.

## Perbandingan snapshot (CD-032)

`cadiag_rules::bandingkan_snapshot(&sebelum, &sesudah)` membandingkan dua
snapshot tanpa OS, jam, atau I/O (02-Arsitektur bagian 2). Hasilnya
`Perbandingan` berisi daftar `Perubahan` (`bagian`, `jalur`, `jenis`,
`sebelum`, `sesudah`) dengan jenis `Komponen` atau `Keausan`; label keduanya
tersedia dalam Bahasa Indonesia dan Inggris.

- Sampul snapshot (`taken_at`, `tool_version`, `elevated`, `machine_id`) tidak
  dianggap perubahan.
- Nilai bergerak tidak dianggap perubahan (03-Data-Protokol-Keamanan bagian 2):
  seluruh bagian `sensors` (suhu, kipas, tegangan, throttling),
  `battery.power_rate_mw`, `storage.disks[*].temperature_c`,
  `storage.disks[*].power_on_hours`,
  `ports.network_adapters[*].link_speed_mbps`,
  `ports.usb_devices[*].speed_mbps`, dan `ports.pci_devices[*].link_speed`.
- Perubahan komponen misalnya `ram.total_bytes`,
  `ram.slots[1].size_bytes`, `storage.disks[0].model`, dan
  `storage.disks[0].firmware`.
- Perubahan keausan misalnya `battery.wear_percent`, `battery.cycles`, dan
  `storage.disks[0].percentage_used`.
- Bagian yang tidak tersedia pada salah satu snapshot dilewati; kolom yang
  tidak ada di satu sisi karena beda versi skema juga dilewati.

Fixture uji ada di `fixtures/riwayat/` (`sebelum.json`, `sesudah.json`,
`bergerak.json`). Uji `crates/cadiag-rules/tests/banding.rs` membuktikan
penggantian RAM dan disk terdeteksi tepat, sedangkan snapshot yang hanya
berubah nilai bergeraknya dianggap sama.

## Fixture dan penyamar data

`crates/cadiag-fixture` menangkap data mentah PC pengembang lalu menyamarkannya:

```sh
cargo run -p cadiag-fixture -- capture <folder-kerja>
cargo run -p cadiag-fixture -- scrub <folder-kerja> fixtures/pc-2026-12-30
cargo run -p cadiag-fixture -- check fixtures/pc-2026-12-30
```

Yang diambil: tabel SMBIOS mentah, blok EDID dari registry, NVMe Identify
Controller dan SMART/Health log. Serial, UUID, MAC, IP, dan nama PC diganti
dengan nilai sintetis yang sama panjang; checksum EDID dihitung ulang. `scrub`
gagal bila masih ada pengenal asli. Fixture tersedia di `fixtures/pc-2026-12-30/`.

## Sumber data tahap 2: CPU, RAM, board/BIOS, GPU/monitor, baterai/daya, port/perangkat, sensor, software, OS

`crates/cadiag-probe` membaca sembilan bagian dari data nyata:

| Bagian | Sumber | Mutu |
|---|---|---|
| `cpu` | CPUID daun 0, 1, 4, 7, 0xB, 0x16 (tanpa OS, tanpa hak khusus); soket dari SMBIOS tipe 4; jumlah thread logis dari `available_parallelism` | CPUID `dilaporkan`, cache `terukur`, thread logis `terukur` |
| `ram` | SMBIOS tipe 17 (slot, kapasitas, kecepatan, jenis, pembuat) dan tipe 16; cadangan total dari OS | `dilaporkan`; total dari OS `terukur`; **jumlah channel selalu `perkiraan`** |
| `board` | SMBIOS tipe 2 (board) dan tipe 0 (BIOS) | `dilaporkan` |
| `gpu` | Windows: DXGI `EnumAdapters1`/`GetDesc1` + registry kelas Display (`ProviderName`, `DriverVersion`); Linux: sysfs DRM `/sys/class/drm/card*`. Monitor: EDID dari registry `Enum\DISPLAY\*\*\Device Parameters` (enumerasi SetupAPI) atau `/sys/class/drm/*/edid` | `dilaporkan` |
| `battery` | Windows: `IOCTL_BATTERY_QUERY_TAG` / `_INFORMATION` / `_STATUS` pada perangkat kelas Battery (SetupAPI); Linux: `/sys/class/power_supply/*` bertipe `Battery` | `dilaporkan`; keausan `perkiraan` (turunan) |
| `ports` | Windows: `GetIfTable2` + registry kelas Net (`Speed & Duplex`), enumerasi SetupAPI (`PCI`, `USB`, kelas Bluetooth), `IOCTL_USB_GET_NODE_CONNECTION_INFORMATION_EX`, `DEVPKEY_PciDevice_CurrentLinkSpeed`/`MaxLinkSpeed`; Linux: `/sys/class/net`, `/sys/bus/usb/devices`, `/sys/bus/pci/devices`, `/sys/class/bluetooth` | `dilaporkan` |
| `sensors` | Linux: `/sys/class/hwmon/hwmon*` (`name`, `temp*_input`, `fan*_input`, `in*_input`, `*_label`) dan `/sys/devices/system/cpu/cpu*/thermal_throttle`. Windows tanpa driver: zona termal ACPI lewat performance counter PDH `\Thermal Zone Information(*)\High Precision Temperature`/`Temperature`, suhu GPU NVIDIA lewat NVML (`nvml.dll`); kipas, tegangan, dan GPU AMD/Intel `tidak tersedia` dengan alasan; PawnIO opsional (bila dipasang pengguna) untuk suhu paket CPU dan throttling lewat MSR | `dilaporkan` |
| `software` | Windows: registry `Uninstall` 64-bit, 32-bit (`WOW6432Node`), dan `HKCU`; driver dari registry `Control\Class`; update tertunda dari penanda restart Windows Update/CBS. Linux: `/var/lib/dpkg/status`, `rpmdb.sqlite` (RPM), `/proc/modules` | `dilaporkan` |
| `os` | Windows: registry `CurrentVersion` + `RtlGetVersion`; Linux: `/etc/os-release` + `/proc/sys/kernel/osrelease` | `dilaporkan` |

Nilai 0 pada `InstallDate` dan versi SMBIOS 0.0 tidak diubah menjadi tanggal
1970 atau nomor versi karangan: keduanya `tidak tersedia` dengan alasan.

- Parser SMBIOS dan pembaca CPUID ditulis sendiri di `smbios.rs` dan `cpuid.rs`
  (tanpa crate luar, tanpa `unsafe`). Data terpotong tidak membuat parser gagal
  total: struktur yang utuh dikembalikan, `terpotong` bernilai benar, dan
  `berakhir` bernilai salah bila penanda tipe 127 tidak ditemukan.
- Parser EDID ada di `edid.rs`: blok dasar 128 bita dan blok ekstensi (CEA-861
  dengan blok data dan DTD tambahan, Colorimetry Data Block, tag lain dihitung
  saja), checksum per blok, tanpa `unsafe`. Nomor seri EDID (32 bit dan string
  `0xFF`) sengaja tidak disimpan. Blok ekstensi yang rusak dilewati dengan
  catatan; blok dasar rusak menjadi galat, bukan panic. DTD tambahan CEA-861
  yang menempati bita 110-127 (tepat sampai ujung blok) ikut dibaca.
- Monitor: nama dari deskriptor `0xFC`, resolusi dari DTD pertama (blok dasar
  lalu blok ekstensi), diagonal dihitung dari ukuran tampak cm (bita 21-22),
  dan `gamut_claim` dari klaim Colorimetry CTA-861 atau koordinat kromatisitas
  primer yang dicocokkan ke gamut baku (sRGB, Adobe RGB, DCI-P3, BT.2020,
  toleransi 20/1024). Semuanya klaim pabrik, bukan hasil ukur.
- Sumber Windows: `GetSystemFirmwareTable('RSMB')` (SMBIOS),
  `GlobalMemoryStatusEx` (total RAM cadangan), `RtlGetVersion` dan registry
  (nomor versi dan tanggal pemasangan), `CreateDXGIFactory1` dari `dxgi.dll`
  (adaptor; hanya `unsafe` di pembungkus kecil `slot_vtable`), dan SetupAPI
  (`SetupDiGetClassDevsW`/`SetupDiEnumDeviceInfo`/`SetupDiGetDeviceInstanceIdW`)
  untuk monitor yang hadir. Adaptor berlabel `DXGI_ADAPTER_FLAG_SOFTWARE`
  (renderer perangkat lunak) tidak dilaporkan sebagai GPU. Sumber Linux: sysfs
  `/sys/firmware/dmi/tables/DMI`, `/proc/meminfo`, `/etc/os-release`,
  `/sys/class/drm`. Nama pemasaran adaptor tidak ada di sysfs DRM, jadi di
  Linux medan itu `tidak tersedia` dengan alasan.
- Jumlah channel diturunkan dari pola lokasi slot (`ChannelA-DIMM0` →
  kanal `A`). Bila polanya tidak dikenali, nilainya tidak tersedia dengan
  alasan; nilainya tidak pernah bermutu selain `perkiraan`.
- Baterai (Windows): `SetupDiGetClassDevsW` dengan `GUID_DEVCLASS_BATTERY`
  (`DIGCF_PRESENT | DIGCF_DEVICEINTERFACE`) mendaftar baterai yang hadir;
  `SetupDiEnumDeviceInterfaces` + `SetupDiGetDeviceInterfaceDetailW` memberi
  jalur perangkat yang dibuka dengan `GENERIC_READ` saja. Tag diambil lewat
  `IOCTL_BATTERY_QUERY_TAG`, lalu `IOCTL_BATTERY_QUERY_INFORMATION` untuk nama
  (`BatteryDeviceName`), kapasitas desain/penuh, dan siklus
  (`BATTERY_INFORMATION`), serta `IOCTL_BATTERY_QUERY_STATUS` untuk laju daya
  (`BATTERY_STATUS.Rate`). Tidak ada `IOCTL_BATTERY_SET_INFORMATION` dan tidak
  ada jalur tulis. Keausan `(1 - penuh / desain) x 100` bermutu `perkiraan`;
  nilainya boleh negatif bila kapasitas penuh melebihi desain. Siklus `0`
  dianggap tidak dilaporkan (`tidak tersedia`). Buffer status nol seluruhnya
  atau `BATTERY_UNKNOWN_RATE` menjadi laju `tidak tersedia` dengan alasan.
  `BATTERY_CAPACITY_RELATIVE` membuat kapasitas tidak disebut mWh; keausan
  tetap dihitung karena rasionya tanpa satuan.
- Baterai (Linux): `/sys/class/power_supply/*` yang `type`-nya `Battery`.
  Kapasitas dari `energy_full_design`/`energy_full` (µWh) atau
  `charge_full_design`/`charge_full` (µAh) x tegangan (µV); laju dari
  `power_now` atau `current_now` x `voltage_now`; siklus dari `cycle_count`
  dengan aturan nol yang sama. Folder tanpa entri baterai menjadi daftar kosong.
  Folder `power_supply` yang berkas `type`-nya tidak terbaca menjadi galat
  bagian dengan alasan, bukan diam-diam dianggap tidak ada baterai.
- Baterai tanpa perangkat (PC desktop): daftar kosong disusun menjadi bagian
  `battery` yang tetap berstatus terbaca, semua medan `tidak tersedia` dengan
  alasan `tidak ada baterai pada PC ini` — bukan bagian gagal. Bila ada lebih
  dari satu baterai, dilaporkan baterai dengan keausan tertinggi.
- Port dan perangkat (Windows): adaptor jaringan dari `GetIfTable2`
  (`MIB_IF_ROW2`) hanya untuk antarmuka fisik (bendera `HardwareInterface`,
  loopback dan terowongan dilewati). Kecepatan tautan saat ini dari
  `TransmitLinkSpeed`; bila tidak ada tautan aktif medan itu `tidak tersedia`
  dengan alasan. Kecepatan maksimum dari daftar kecepatan yang didukung driver
  (`Ndi\Params\*SpeedDuplex\Enum` di registry kelas Net, dicocokkan lewat
  `NetCfgInstanceId`); adaptor tanpa daftar itu (misalnya nirkabel) `tidak
  tersedia` dengan alasan. Nirkabel ditandai dari `IF_TYPE_IEEE80211`.
  Perangkat PCI dan USB dienumerasi lewat SetupAPI (`SetupDiGetClassDevsW`
  dengan enumerator `PCI`/`USB`); nama dari `SPDRP_FRIENDLYNAME`/`SPDRP_DEVICEDESC`,
  VID/PID dari ID instans. Kecepatan tautan PCIe dari
  `DEVPKEY_PciDevice_CurrentLinkSpeed` (+ `MaxLinkSpeed`), ditulis seperti
  `8 GT/s (maks 8 GT/s)`; perangkat tanpa properti itu `tidak tersedia` dengan
  alasan. Bluetooth dari kelas Bluetooth SetupAPI.
- Kecepatan USB: `IOCTL_USB_GET_NODE_CONNECTION_INFORMATION_EX` pada tiap hub
  (`GUID_DEVINTERFACE_USB_HUB`), dibaca saja dengan `GENERIC_READ`. Hub tanpa
  hak tulis tetap bisa dibaca; port dicocokkan lewat prefix hub + port dari ID
  instans atau induknya (`DEVPKEY_Device_Parent` + `Address`), cadangannya
  VID/PID descriptor. USB yang lambat (≤ 12 Mbps) hanya diberi **dugaan**
  (`ports::dugaan_usb_lambat`): kabel atau perangkat bisa menjadi sebab, jadi
  tidak dilaporkan sebagai kerusakan. Low speed 1,5 Mbps tidak muat di medan
  `speed_mbps` yang bilangan bulat, sehingga medan itu `tidak tersedia` dengan
  alasan yang menyebut 1,5 Mbps.
- Port dan perangkat (Linux): `/sys/class/net` (hanya antarmuka berfolder
  `device`), `/sys/bus/usb/devices` (folder ber-`idVendor`), `/sys/bus/pci/devices`,
  dan `/sys/class/bluetooth`. Kecepatan tautan jaringan dari `speed`; kecepatan
  maksimum dan nama perangkat PCI tidak ada di sysfs sehingga `tidak tersedia`
  dengan alasan.
- Software (Windows): daftar aplikasi dari registry `Uninstall` 64-bit
  (`SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall`), 32-bit
  (`SOFTWARE\WOW6432Node\...\Uninstall`), dan per pengguna
  (`HKCU\...\Uninstall`). Yang dibaca hanya `DisplayName`, `DisplayVersion`,
  `Publisher`, `SystemComponent`, `ReleaseType`, dan `ParentKeyName`. Entri
  tanpa nama, komponen sistem (`SystemComponent` = 1), update/hotfix, dan
  entri anak (`ParentKeyName`) disaring. `Win32_Product` tidak pernah dipakai
  karena dapat memicu perbaikan MSI, dan kunci produk tidak pernah dibaca.
  Driver dari registry `SYSTEM\CurrentControlSet\Control\Class`: tiap subkunci
  bernomor (`0000`, `0001`, …) yang punya `DriverDesc` menjadi satu entri
  (`DriverDesc`, `DriverVersion`, `ProviderName`). Update tertunda hanya
  penanda restart yang bisa dibaca luring: `WindowsUpdate\Auto Update\RebootRequired`
  dan `Component Based Servicing\RebootPending`; daftar kosong berarti tidak
  ada penanda, bukan gagal.
- Software (Linux): dpkg dari `/var/lib/dpkg/status` (hanya baris
  `Status: install ok installed`; `Maintainer` dipisah dari alamat surel);
  RPM dari `rpmdb.sqlite` (`/usr/lib/sysimage/rpm/` lalu `/var/lib/rpm/`)
  dengan pembaca SQLite dan kepala RPM sendiri di `rpmdb.rs` (tanpa
  dependensi, tanpa `unsafe`), nama paket, versi-rilis, dan vendor. Driver
  berupa modul kernel dari `/proc/modules` dengan versi dari
  `/sys/module/<nama>/version` bila ada. Linux tidak menyimpan daftar update
  tertunda yang bisa dibaca luring, jadi medan itu `tidak tersedia` dengan
  alasan.
- Sensor (Linux): hwmon dan `thermal_throttle` dibaca crate `cadiag-sensors`
  lewat `ProbeSensors`; rincian di bagian [Sensor platform](#sensor-platform-cadiag-sensors).
- Sensor (Windows tanpa driver): zona termal ACPI lewat performance counter
  PDH (berlabel ACPI, bukan suhu CPU) dan suhu GPU NVIDIA lewat NVML; PawnIO
  opsional (CD-017) untuk suhu paket CPU dan throttling lewat MSR bila
  pengguna memasangnya sendiri; kipas, tegangan, serta GPU AMD/Intel `tidak
  tersedia` dengan alasan beserta tautan situs resmi. Tidak ada driver yang
  dipasang dan tidak ada program luar yang dijalankan.
- Di Windows semua probe berjalan tanpa hak administrator. Di Linux probe RAM
  dan board butuh hak administrator karena berkas DMI di sysfs hanya bisa
  dibaca root.
- Slot memori yang dilaporkan hanya modul terpasang (Size ≠ 0).

## NVMe (ca-storage)

`crates/ca-storage` adalah crate bersama untuk CADiag dan CADisk: tidak
bergantung pada crate CADiag lain dan hanya memakai `std` (tanpa dependensi
pihak ketiga). Tahap 2 (CD-011) berisi pembacaan NVMe:

```rust
let daftar = ca_storage::semua_nvme()?;      // daftar kosong = PC tanpa NVMe
for p in &daftar {
    println!("{} {:?} {:?}", p.nomor, p.identitas, p.kesehatan);
}
```

- `nvme::urai_identitas` dan `nvme::urai_kesehatan` adalah pengurai murni:
  Identify Controller (4096 bita) dan SMART/Health Information log LID `0x02`
  (512 bita) menurut NVMe Base Specification 1.4. Panjang yang salah menjadi
  `Galat::Panjang`; isi rusak tidak pernah membuat panic.
- Nilai yang tidak dilaporkan pengendali menjadi `None`, bukan 0: suhu 0 K,
  sensor bernilai 0, serta `serial`/`model`/`firmware` yang kosong.
- 1 satuan Data Units Read/Written = 1000 × 512 bita (`bita_terbaca()`,
  `bita_tertulis()`); suhu kelvin menjadi Celsius lewat `suhu_c()`.
- Satu pengendali dibawa sebagai `PengendaliNvme { nomor, identitas, kesehatan }`;
  tiap bagian `Bacaan::Ada(nilai)` atau `Bacaan::Tiada(alasan)`, sehingga
  Identify yang gagal tidak menghapus SMART dan sebaliknya.
- **Windows**: `\\.\PhysicalDriveN` dibuka lewat `CreateFileW` tanpa hak
  (akses 0, cadangan `GENERIC_READ`), lalu `IOCTL_STORAGE_QUERY_PROPERTY` dengan
  `StorageAdapterProtocolSpecificProperty` + `STORAGE_PROTOCOL_SPECIFIC_DATA`
  (`ProtocolTypeNvme`, `NVMeDataTypeIdentify` CNS 1 dan `NVMeDataTypeLogPage`
  LID 2). Hanya `PhysicalDrive` ber-`BusType` NVMe (17) yang diambil.
- **Linux**: `File::open` (`O_RDONLY`) pada `/dev/nvmeN` lalu
  `ioctl(NVME_IOCTL_ADMIN_CMD)`; daftar `nvmeN` dari `/sys/class/nvme`.
- Tidak ada jalur tulis: `tests/tanpa_tulis.rs` memindai sumber crate untuk
  API dan modus buka tulis, memastikan `CreateFileW`/`File::open` dipakai
  tanpa bit tulis, dan memastikan `Cargo.toml` tidak bergantung pada crate
  CADiag.
- `cargo run -p ca-storage --example nvme` mencetak pembacaan PC ini apa adanya
  (alat bukti, bukan bagian produk). Nilai di PC uji (ADATA SX8200PNP) cocok
  dengan `Get-PhysicalDisk`: model, firmware `S0118C`, serial, jenis bus NVMe.

## SATA/ATA (`ca-storage`)

Tahap 2 (CD-012) menambah pembacaan SATA/ATA di crate yang sama:

```rust
let daftar = ca_storage::semua_ata()?;       // daftar kosong = PC tanpa ATA/SATA
for p in &daftar {
    println!("{} {:?} {:?} {:?}", p.perangkat, p.identitas, p.kesehatan, p.ambang);
}
```

- `ata::urai_identitas`, `ata::urai_kesehatan`, dan `ata::urai_ambang` adalah
  pengurai murni: IDENTIFY DEVICE, SMART READ DATA (`0xB0`/`0xD0`), dan SMART
  READ THRESHOLDS (`0xB0`/`0xD1`), masing-masing 512 bita menurut ATA8-ACS.
  Panjang yang salah menjadi `Galat::Panjang`; isi rusak tidak pernah membuat
  panic. Checksum halaman (bita 511) diperiksa dan dilaporkan lewat
  `checksum_sah`.
- `ata::taskfile_identitas`, `taskfile_smart_data`, dan `taskfile_smart_ambang`
  adalah satu-satunya bentuk perintah ATA yang bisa dibentuk crate ini: semuanya
  PIO data-in (IDENTIFY `0xEC`, SMART `0xB0` dengan fitur `0xD0`/`0xD1` dan LBA
  tengah `0x4F`/tinggi `0xC2`).
- `atribut::SEMUA` adalah database atribut SMART yang disusun sendiri dari
  konvensi nomor atribut ATA8-ACS (tidak disalin dari `drivedb.h` smartmontools
  yang GPL). Tiap entri punya `id`, `kode`, nama Inggris, dan nama Indonesia.
  Atribut khusus pabrikan (`0xE7`, `0xE9`, `0xF1`, `0xF2`) tidak dikarang
  namanya: `atribut::baris` menampilkannya **mentah** (ID heksadesimal, nilai,
  terburuk, ambang, nilai mentah 48 bit) sampai basis data pabrikan tersedia.
- Satu pengendali dibawa sebagai `PengendaliAta { perangkat, identitas,
  kesehatan, ambang }`; tiap bagian `Bacaan::Ada(nilai)` atau
  `Bacaan::Tiada(alasan)`. `Ambang::gagal` menerapkan aturan ATA: ambang `0x00`
  selalu lolos, `0xFE` tidak valid, `0xFF` selalu gagal, selain itu gagal bila
  nilai bukan nol dan `nilai <= ambang`.
- **Windows**: `\\.\PhysicalDriveN` dengan `BusType` ATA (3) atau SATA (11)
  dibaca lewat `IOCTL_ATA_PASS_THROUGH` (`ATA_PASS_THROUGH_EX` + 512 bita data,
  bendera `DRDY` dan `DATA_IN`). Karena CTL_CODE ioctl itu mensyaratkan hak baca
  dan hak tulis, handle SMART dibuka dengan `AKSES_SMART` (hanya di `buka_smart`);
  tidak ada bendera data-out, DMA, atau API tulis yang dipakai. Tanpa hak
  administrator, `CreateFileW` gagal dan pengendali tetap masuk daftar dengan
  alasan.
- **Linux**: daftar `/sys/block/sd*` yang `device/vendor`-nya `ATA` (libata),
  `File::open` (`O_RDONLY`), lalu `ioctl(SG_IO)` dengan CDB ATA PASS-THROUGH(16)
  (`0x85`, PROTOCOL 4 PIO data-in, `SG_DXFER_FROM_DEV`). Jembatan USB-SATA dan
  NVMe bukan bagian fungsi ini.
- **Fixture**: `fixtures/ata-tiruan/` berisi HDD dan SSD 512 bita x 6 berkas
  (IDENTIFY, SMART, ambang) yang disusun dari tata letak ATA8-ACS oleh
  `fixtures/ata-tiruan/buat.mjs`; bukan tangkapan perangkat karena PC uji hanya
  punya NVMe. SHA-256 dan rincian nilai ada di README foldernya.
- `tests/tanpa_tulis.rs` memindai seluruh sumber (termasuk `ata.rs` dan
  `atribut.rs`): tidak ada API/modus tulis, `AKSES_SMART` hanya dipakai
  `buka_smart`, satu-satunya IOCTL ATA adalah `IOCTL_ATA_PASS_THROUGH`, dan CDB
  Linux hanya arah dari perangkat.
- `cargo run -p ca-storage --example sata` mencetak pembacaan PC ini apa adanya.

## Jembatan USB (`ca-storage`)

Tahap 2 (CD-013) menambah pembacaan pengendali di balik jembatan USB (enclosure,
adapter, pembaca kartu):

```rust
let daftar = ca_storage::semua_usb()?;       // daftar kosong = tanpa perangkat USB
for p in &daftar {
    println!("{} {:?} {:?} sehat={}", p.perangkat, p.jembatan, p.metode, p.sehat());
}
```

- **SAT lebih dulu.** Setiap jembatan dibaca dengan ATA PASS-THROUGH(16)
  (`ata::cdb_sat16`, opcode SCSI `0x85`) lewat SCSI pass-through. Ini standar
  SAT (INCITS 431), bukan metode tebakan.
- **Metode chip yang terdokumentasi** hanya dipakai bila SAT gagal dan VID:PID
  jembatan ada di `usb::TABEL`. Tabel disusun sendiri dari dokumen umum;
  satu-satunya entri saat ini `0bc2:0503` (Seagate external berjembatan Cypress)
  dengan metode **Cypress ATACB** (`usb::cdb_cypress_atacb`, opcode `0x24`),
  sesuai datasheet Cypress 001-05809 Rev. *K Tabel 6.
- **Jembatan tak dikenal menghasilkan tidak tersedia.** Tanpa entri tabel hanya
  SAT yang dicoba; bila gagal, IDENTIFY, SMART, dan ambang semuanya
  `Bacaan::Tiada` dengan alasan. `PengendaliUsb::sehat()` hanya benar bila
  SMART benar-benar terbaca dan tidak ada atribut yang gagal menurut ambang,
  sehingga jembatan tak dikenal **tidak pernah** dilaporkan sehat.
- Satu pengendali dibawa sebagai `PengendaliUsb { perangkat, inquiry, jembatan,
  metode, identitas, kesehatan, ambang }`. `inquiry` adalah jawaban SCSI
  INQUIRY (vendor, produk, revisi) yang diurai `usb::urai_inquiry`.
- **Windows**: `PhysicalDriveN` ber-`BusType` USB (7) dibaca lewat
  `IOCTL_SCSI_PASS_THROUGH` (buffered, `SCSI_PASS_THROUGH` 56 bita x64 + 512
  bita data + 32 bita sense). CTL_CODE ioctl itu mensyaratkan hak baca dan hak
  tulis, jadi handle dibuka lewat `buka_smart` yang sama dengan SATA; CDB-nya
  hanya INQUIRY, ATA PASS-THROUGH(16), dan ATACB, semuanya data-in
  (`data_masuk` = 1). VID:PID jembatan belum dibaca di Windows (butuh jalur
  SetupAPI), jadi di Windows baru SAT yang dipakai.
- **Linux**: `/sys/block/sd*` yang berada di bus USB (ada `idVendor`/`idProduct`
  di pohon sysfs, atau jalur `usbN`/`N-M`); `SG_IO` dengan CDB yang sama;
  vendor/produk/revisi dari `device/vendor`, `device/model`, `device/rev`.
- `tests/tanpa_tulis.rs` (`jembatan_usb_hanya_baca`) menjaga: hanya
  `IOCTL_SCSI_PASS_THROUGH` (bukan `_DIRECT`), arah data hanya dari perangkat,
  modul `usb.rs` murni tanpa OS/unsafe, dan hanya tiga CDB baca yang bisa
  dibentuk.
- `cargo run -p ca-storage --example usb` mencetak pembacaan PC ini apa adanya.
  Di PC uji (tanpa hak administrator) pembaca kartu USB `PhysicalDrive1` muncul
  dengan semua bacaan tidak tersedia beralasan "perlu hak administrator" dan
  `sehat() = false`.

## Sensor platform (`cadiag-sensors`)

Tahap 2 (CD-015) menambah pembacaan sensor Linux di crate `cadiag-sensors`
(hwmon dan `thermal_throttle`); tahap 2 (CD-016) menambah sensor Windows tanpa
driver (zona termal ACPI lewat PDH dan suhu GPU NVIDIA lewat NVML);
tahap 2 (CD-017) menambah PawnIO **opsional** (deteksi, situs resmi, dan baca
MSR suhu paket CPU serta throttling bila pengguna memasangnya sendiri).
`cadiag-probe` membungkusnya sebagai `ProbeSensors` untuk bagian `sensors`.
Di platform lain `baca()` mengembalikan galat beralasan.

```rust
let sensors = cadiag_sensors::baca()?;   // Linux: /sys; Windows: ACPI (PDH) + NVML + PawnIO opsional
```

- **hwmon** (`/sys/class/hwmon/hwmon*`): `name`, `tempN_input` (miliderajat
  Celsius), `fanN_input` (RPM), `inN_input` (milivolt), masing-masing dengan
  `*_label` bila ada; tanpa label, nama medan dipakai apa adanya (`temp1`,
  `fan1`, `in1`). Nilai disimpan dalam °C (dua desimal), RPM, dan V (tiga
  desimal), bermutu `dilaporkan` dengan sumber `sysfs hwmon/<chip>/<berkas>`.
- **Nama chip umum** (`nama_chip`): `coretemp`, `k10temp`/`k8temp`, `zenpower`,
  `cpu_thermal`/`soc_thermal`, `acpitz` (diberi label bahwa ia **bukan
  pengganti suhu CPU**), `thinkpad`, `nct67xx`/`nct668x`, `it87xx`, `f718xx`,
  `amdgpu`/`radeon`, `nouveau`, `nvme`, `drivetemp`, `iwlwifi_1` (`k8temp`
  berlabel `k8temp`, tidak disamakan dengan `k10temp`). Label bacaan
  berbentuk `<chip>: <label sensor>`, misalnya
  `CPU Intel (coretemp): Package id 0`. Chip lain memakai nama yang dilaporkan
  kernel apa adanya (atau nama folder `hwmonN` bila berkas `name` tidak ada).
- **Nilai mustahil dibuang dengan alasan.** Suhu di luar −40..150 °C, kipas di
  luar 0..30000 RPM, dan tegangan ≤ 0 atau > 25 V menjadi `tidak tersedia`
  dengan alasan yang menyebut berkas, angka, dan rentangnya. Berkas yang kosong
  atau bukan angka juga menjadi alasan, bukan nol; bacaannya tetap tercatat
  supaya alasannya ikut terbaca.
- **Throttling** dari `cpu*/thermal_throttle/core_throttle_count` dan
  `package_throttle_count`: `true` bila salah satu penghitung lebih dari nol.
  Folder `thermal_throttle` yang tidak ada (kernel atau CPU tanpa pelaporan
  itu) menghasilkan `tidak tersedia` dengan alasan.
- `class/hwmon` yang tidak terbaca atau tanpa satu pun chip hwmon menjadi
  galat bagian; chip tanpa berkas sensor tertentu menghasilkan medan
  `tidak tersedia` beralasan, bukan galat.
- Uji (`crates/cadiag-sensors/tests/sysfs.rs`) memakai pohon sysfs tiruan dari
  beberapa chip (`coretemp`, `nct6775`, `acpitz`, `amdgpu`, `thinkpad`, chip
  tak dikenal) untuk label, satuan, batas rentang, nilai mustahil, berkas
  rusak, dan `thermal_throttle`.

### Sensor Windows tanpa driver (CD-016)

Tanpa driver, yang bisa dibaca hanya yang disediakan API resmi Windows:

- **Zona termal ACPI** lewat performance counter PDH (`pdh.dll`):
  `\Thermal Zone Information(*)\High Precision Temperature` (sepuluh Kelvin,
  dipilih bila ada) atau `\Thermal Zone Information(*)\Temperature` (Kelvin).
  Nilai diubah ke °C (dua desimal), bermutu `dilaporkan`. Label selalu
  berbentuk `Zona termal ACPI (<instans>; bukan pengganti suhu CPU)` — suhu
  ACPI sering bukan suhu CPU. Counter ini terbaca tanpa hak administrator.
- **Suhu GPU NVIDIA** lewat NVML resmi yang dimuat dinamis: `nvml.dll` dicari
  di System32 (driver DCH) lalu `%ProgramW6432%\NVIDIA Corporation\NVSMI`
  (driver standar). Fungsi yang dipanggil hanya `nvmlInit_v2`,
  `nvmlDeviceGetCount_v2`, `nvmlDeviceGetHandleByIndex_v2`,
  `nvmlDeviceGetTemperature` (`NVML_TEMPERATURE_GPU`), `nvmlDeviceGetName`,
  dan `nvmlShutdown`; label `GPU NVIDIA (NVML): <nama>`. Tanpa `nvml.dll`
  hasilnya `tidak tersedia` dengan alasan yang menyebut kedua lokasi itu.
  `nvml.dll` dimuat lewat jalur eksplisit (bukan nama telanjang) agar tidak
  mengikuti pencarian direktori aplikasi; bila nama GPU gagal dibaca, labelnya
  `GPU NVIDIA #<indeks> (nama tidak terbaca)`, bukan nama karangan.
- **GPU AMD (ADL) dan Intel (IGCL)** belum didukung; bacaannya tercatat
  `tidak tersedia` dengan alasan, bukan nol.
- **Kipas, tegangan, dan throttling** tidak punya API resmi Windows tanpa
  driver: ketiganya `tidak tersedia` dengan alasan yang menyebut PawnIO
  opsional dan tautan <https://pawnio.eu/>.
- **Nilai yang tidak berubah ditandai meragukan.** Dua sampel diambil
  berjarak `JEDA_SAMPEL_MS` (1000 ms); bacaan yang sama persis ditambah
  `; meragukan: nilai tidak berubah pada dua bacaan berjarak 1000 ms` pada
  label. Ini menandai suhu ACPI yang beku; nilai tetap dilaporkan apa adanya.
- Nilai di luar rentang wajar (−40..150 °C) menjadi `tidak tersedia` dengan
  alasan; kegagalan bagian hanya bila tidak satu pun suhu terbaca, dan
  alasannya menyebut sebab ACPI, NVML, dan PawnIO.
- Uji unit di `crates/cadiag-sensors/src/windows.rs` memakai sampel tiruan
  (label ACPI, penanda meragukan, nilai mustahil, semua medan kosong
  beralasan, galat gabungan); uji nyata di `tests/windows.rs` memeriksa mesin
  ini: tiap medan kosong membawa alasan, tiap nilai membawa mutu dan sumber,
  suhu ACPI berlabel ACPI. Semua panggilan hanya membaca; tidak ada driver,
  service, atau program luar.

Tidak ada dependensi Cargo baru: `cadiag-sensors` tetap hanya `cadiag-model`
(path). Modul resmi PawnIO `IntelMSR.bin` (0.2.12, LGPL-2.1-or-later) disimpan
apa adanya di `crates/cadiag-sensors/assets/pawnio/` bersama `COPYING` dan
`README.md`; `LICENSES-THIRD-PARTY.md` mencatatnya di bagian data pihak ketiga.

### PawnIO opsional (CD-017)

PawnIO (<https://pawnio.eu/>) adalah driver pihak ketiga yang **dipasang
pengguna sendiri**; CADiag tidak membundel driver, tidak memasangnya diam-diam,
dan tidak menulis apa pun lewat driver itu. Keputusan lisensi (driver
GPL-2.0-or-later dengan pengecualian device IO control, `PawnIOLib` dan modul
resmi LGPL-2.1-or-later) tercatat di bukti tugas CD-017 (`LISENSI-PAWNIO.md`).

- **Deteksi** (`cadiag_sensors::pawnio`): membaca `InstallLocation` dari
  `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\PawnIO`, lalu
  cadangan `%ProgramW6432%\PawnIO` dan `%ProgramFiles%\PawnIO`; terpasang bila
  `PawnIOLib.dll` ada. Tidak ada yang ditulis atau dipasang.
- **Situs resmi**: `cadiag_sensors::SITUS_PAWNIO` (`https://pawnio.eu/`) dan
  `cadiag_sensors::buka_situs_resmi()` untuk membuka situs itu di browser
  bawaan pengguna (untuk UI; dipanggil atas kehendak pengguna). Semua alasan
  tanpa PawnIO menyebut tautan ini.
- **Baca saja**: `PawnIOLib.dll` dimuat dinamis (`LoadLibraryW`), lalu modul
  resmi bertanda tangan `IntelMSR` versi 0.2.12 (LGPL-2.1-or-later, disimpan
  apa adanya di `crates/cadiag-sensors/assets/pawnio/`) dimuat lewat
  `pawnio_open`/`pawnio_load`. CADiag hanya memanggil `pawnio_execute`
  `ioctl_read_msr` untuk `IA32_TEMPERATURE_TARGET` (`0x1A2`) dan
  `IA32_PACKAGE_THERM_STATUS` (`0x1B1`); tidak pernah memanggil
  `ioctl_write_msr` dan menolak MSR di luar dua itu. Suhu paket = TjMax −
  digital readout; throttling = bit 0 (aktif) atau bit 1 (log) status termal.
  Label `CPU (PawnIO MSR): suhu paket`, sumber
  `PawnIO modul resmi IntelMSR: ioctl_read_msr(...)`, mutu `dilaporkan`.
- **Tanpa PawnIO** semua fungsi lain tetap berjalan: ACPI dan NVML seperti
  CD-016, ditambah satu bacaan `CPU (PawnIO MSR)` `tidak tersedia` dengan
  alasan dan tautan. Bila PawnIO terpasang tetapi modul ditolak atau CPU bukan
  Intel, alasannya disebut, bukan nilai nol.
- **Belum didukung**: kipas dan tegangan lewat PawnIO (butuh modul LpcIO/EC
  khusus chip), CPU AMD (modul AMDFamily/RyzenSMU belum dipakai), dan pembacaan
  lewat `PawnIOUtil.exe`. Semua itu `tidak tersedia` dengan alasan.
- **Belum diuji nyata**: PC pengembangan tidak memasang driver PawnIO (sesuai
  aturan), jadi jalur `pawnio_load`/`ioctl_read_msr` belum pernah berjalan di
  driver sungguhan; yang teruji adalah deteksi, alasan, penolakan MSR di luar
  daftar, tafsir nilai MSR dengan sampel tiruan, dan semua jalur tanpa PawnIO.
- Uji unit di `pawnio.rs` (tafsir suhu/throttling, TjMax mustahil, daftar MSR)
  dan `windows.rs` (alasan+tautan, PawnIO terpasang, PawnIO gagal, PawnIO satu-
  satunya sumber suhu).

## Stres CPU aman (`cadiag-tests`)

Tahap 3 (CD-019) menambah tes stres CPU di `crates/cadiag-tests` sesuai
batas keselamatan 02-Arsitektur bagian 5 (FR-13):

```rust
use cadiag_tests::{OpsiStres, Pembatalan, SumberSistem, jalankan_stres};

let batal = Pembatalan::baru();
let hasil = jalankan_stres(
    SumberSistem::baru(),
    OpsiStres::baru()
        .dengan_durasi(std::time::Duration::from_secs(60))
        .dengan_pembatalan(batal.clone()),
);
```

- **Batas keselamatan.** Tes berhenti pada `suhu_henti_c = min(95 °C, batas
  CPU − 5 °C)`; tanpa batas CPU yang terbaca, batasnya tetap 95 °C. Tanpa
  bacaan suhu sama sekali, durasi dipotong menjadi 60 detik
  (`BATAS_WAKTU_TANPA_SUHU`). Batas ini konstanta dan tidak bisa diubah lewat
  `OpsiStres`.
- **Sensor hilang.** Bila suhu pernah terbaca lalu sensor gagal/menghilang,
  tes berhenti segera dengan sebab `SensorSuhuHilang`; suhu yang tidak bisa
  dipantau tidak dibiarkan berjalan tanpa batas suhu.
- **Pembatalan.** `Pembatalan` adalah tanda batal berbagi yang selalu
  disertakan di `OpsiStres`; koordinator memeriksanya setiap maksimal 25 ms.
  Pembacaan sensor berjalan di thread sampler terpisah yang dilepas, sehingga
  pembatalan selesai di bawah 1 detik meskipun sensor lambat atau macet.
- **Pencatatan.** Setiap sampel menyimpan suhu, frekuensi, dan throttling
  sebagai `Value` (nilai dengan mutu/sumber, atau `tidak tersedia` dengan
  alasan). Hasil akhir membawa suhu tertinggi, frekuensi tertinggi dan
  rata-rata, serta throttling (benar bila ada sampel yang melaporkan benar).
- **Sumber sensor.** Trait `SumberStres` memisahkan sensor dari mesin stres.
  `SumberSistem` membaca suhu dan throttling dari `cadiag-sensors` (hanya
  bacaan berlabel `CPU ...`; suhu ACPI yang berlabel bukan pengganti suhu CPU
  tidak dipakai), frekuensi Windows lewat
  `CallNtPowerInformation(ProcessorInformation)` (baca saja, satu pembungkus
  `unsafe` dengan komentar SAFETY) atau Linux lewat baris `cpu MHz`
  `/proc/cpuinfo`. Batas TjMax belum diekspos `cadiag-sensors`, jadi
  `batas_cpu_c` `tidak tersedia` beralasan dan batas henti memakai 95 °C.
- **Tanpa tulis.** Beban CPU memakai aritmetika Rust yang aman; tidak ada
  penulisan MSR, register, disk, atau driver. Uji `tests/tanpa_tulis.rs`
  memindai sumber crate untuk API tulis dan memastikan `unsafe` hanya ada di
  pembungkus frekuensi Windows.
- **Uji sensor tiruan.** `tests/stres.rs` dan uji unit `src/sumber.rs` berjalan
  di Windows tanpa hardware khusus: henti pada 95 °C, henti 5 °C di bawah
  batas CPU, batas mana yang lebih rendah, batas waktu tanpa suhu, sensor
  hilang, pembatalan di bawah 1 detik (termasuk saat sensor lambat), serta
  pencatatan frekuensi/suhu/throttling dan alasan nilai yang tidak terbaca.

Tidak ada dependensi pihak ketiga baru: `cadiag-tests` hanya menambah
dependensi path `cadiag-model` dan `cadiag-sensors`.

## Uji RAM (`cadiag-tests`)

Tahap 3 (CD-020) menambah uji RAM kosong yang dapat dipakai aplikasi (FR-14)
di `crates/cadiag-tests`. Uji RAM hanya memakai `std` (tanpa dependensi
pihak ketiga).

```rust
let laporan = cadiag_tests::uji_ram(256 * 1024 * 1024)?; // batas tetap ditegakkan
println!("{} GB diuji, lulus={}", laporan.gb_diuji(), laporan.lulus());
```

- **Tiga pola** dijalankan berurutan pada satu penyangga `Vec<u8>` milik proses
  ini: **tetap** (`Pola::Tetap { bita }`, semua bita sama), **acak**
  (`Pola::Acak { benih }`, aliran SplitMix64 deterministik), dan **alamat**
  (`Pola::Alamat { benih }`, kata diturunkan dari alamat selnya). Pengisian dan
  pemeriksaan deterministik sehingga tidak perlu salinan pembanding; RAM yang
  dipakai tidak berlipat dua. Penyangga yang panjangnya bukan kelipatan 8
  ditangani sampai bita sisa.
- **Batas keselamatan** (02-Arsitektur bagian 5): `batas_uji_ram(tersedia)`
  menghitung `min(70% RAM kosong, RAM kosong - 1 GiB)`. Ukuran yang benar-benar
  diuji selalu `min(permintaan, batas)`. RAM kosong ≤ 1 GiB ditolak dengan
  alasan dua bahasa. Sisa 1 GiB dipilih (bukan 1 GB desimal) agar selalu
  memenuhi syarat minimal 1 GB.
- **Laporan GB**: `LaporanUjiRam` membawa `bytes_diuji`, `gb_diuji()` (1 GB =
  1.000.000.000 bita), `gib_diuji()` (1 GiB = 2^30 bita), hasil tiap pola, dan
  `teks_ringkas(Bahasa)` dalam Bahasa Indonesia dan Inggris.
- **Kesalahan buatan**: `periksa_pola` melaporkan jumlah ketidakcocokan beserta
  offset, nilai diharapkan, dan nilai terbaca (16 contoh pertama);
  `suntik_kesalahan_bita` membalik satu bit di penyangga milik pemanggil untuk
  membuktikan kesalahan terdeteksi pada offset yang tepat.
- **Tanpa hak khusus dan tanpa menyentuh proses lain**: RAM kosong dibaca lewat
  `GlobalMemoryStatusEx` (Windows, pembungkus `unsafe` kecil dengan komentar
  `SAFETY`) atau `/proc/meminfo` (Linux). Alokasi memakai `Vec::try_reserve_exact`
  agar kegagalan menjadi galat beralasan, bukan abort. Tidak ada API memori
  proses lain (`tests/tanpa_tulis.rs` memindai sumber untuk itu).
- **Alat bukti**: `cargo run -p cadiag-tests --example ram -- 256` menjalankan
  uji nyata 256 MB (dibatasi batas aman), mencetak GB yang diuji, lalu
  membuktikan kesalahan buatan terdeteksi. Uji `tests/ram.rs` menjalankan uji
  nyata kecil dan memeriksa batas serta deteksi kesalahan.

## Uji kewajaran kecepatan (`cadiag-tests`)

Tahap 3 (CD-022) menambah uji kewajaran kecepatan FR-15 di
`crates/cadiag-tests` untuk CPU, RAM, dan berkas sementara milik sendiri.
Uji ini **bukan benchmark**: tidak ada skor atau peringkat (K12); setiap nilai
dibandingkan dengan rentang wajar yang sumbernya ikut ditampilkan. Modul ini
hanya memakai `std` (tanpa dependensi pihak ketiga).

```rust
use cadiag_tests::{OpsiKecepatan, jalankan_uji_kecepatan};

let laporan = jalankan_uji_kecepatan(
    OpsiKecepatan::baru().dengan_persetujuan_berkas_sementara(),
);
println!("{}", laporan.teks_ringkas(cadiag_tests::Bahasa::Indonesia));
```

- **CPU**: aritmetika satu utas yang aman (tanpa MSR/register) selama 250 ms;
  nilai dilaporkan dalam juta operasi/detik dengan rentang wajar 1–100000.
- **RAM**: pita baca-tulis pada penyangga `Vec<u64>` milik proses ini (bawaan
  8 MiB, maksimum 64 MiB) selama 250 ms; nilai dalam GB/detik dengan rentang
  wajar 0,1–1000.
- **Berkas sementara**: hanya dibuat bila pemanggil memberi persetujuan
  (`dengan_persetujuan_berkas_sementara`); tanpa itu bagian disk
  `tidak tersedia` beralasan dan tidak ada berkas dibuat. Berkas dibuat di
  folder temp OS (atau folder yang diberikan pemanggil/uji) dengan nama
  `cadiag-speed-<pid>-<n>.tmp` dan mode `create_new`, ditulis lalu dibaca
  berurutan (bawaan 4 MiB, maksimum 64 MiB; rentang wajar 0,1–100000 MB/detik).
- **Selalu terhapus**: `PenjagaBerkas` menghapus berkas lewat `Drop` pada
  jalur berhasil, galat, maupun pembatalan. `Pembatalan` diperiksa di setiap
  potongan 64 KiB sehingga pembatalan menghentikan pekerjaan dan penjaga
  tetap menghapus berkas. Status berkas dilaporkan (`tidak dibuat`, `dihapus`,
  atau `GAGAL dihapus`). Uji unit memicu pembatalan deterministik di tengah
  penulisan dan pembacaan lalu memastikan folder sementara kosong; uji
  integrasi memastikan hal yang sama lewat API publik.
- **Rentang dan sumber**: rentang bawaan adalah usulan rancangan CADiag yang
  lebar ("kewajaran kasar"), belum dikalibrasi data lapangan, dan sumbernya
  selalu ikut ditampilkan di teks Indonesia dan Inggris. Nilai di luar rentang
  hanya ditandai di bawah/atas rentang wajar, bukan dinilai.
- **Tanpa tulis di luar uji**: `src/kecepatan/berkas.rs` satu-satunya modul
  sumber yang boleh menyentuh berkas tulis; `tests/tanpa_tulis.rs` memindai
  seluruh sumber secara rekursif untuk memastikan hanya berkas sementara di
  folder temp yang ditulis, tanpa `remove_dir_all` di kode produksi, tanpa
  `unsafe`, dan tanpa API tulis sistem/register.
- **Uji otomatis cepat**: uji memakai durasi 5 ms dan berkas 128 KiB sehingga
  selesai jauh di bawah 1 detik di Windows tanpa hardware khusus. Alat bukti
  manual: `cargo run -p cadiag-tests --example kecepatan -- --izinkan-berkas-sementara`.

## Engine dan probe

`crates/cadiag-probe` menetapkan trait `Probe` (satu probe mengisi satu bagian
snapshot) dan menjalankannya serentak:

- Setiap probe berjalan di thread sendiri dengan batas waktu 5 detik per bagian
  (`BATAS_BAKU`).
- Probe yang macet, panic, mengembalikan galat, atau mengembalikan data untuk
  bagian lain menjadi bagian `unavailable` dengan alasan; probe lain tidak
  terganggu.
- Probe yang `butuh_admin()` tidak dijalankan sama sekali bila proses tanpa hak
  administrator; alasannya menyebut hak administrator.
- `adalah_admin()` mendeteksi hak administrator: Windows lewat token proses
  (`TokenElevation`), Linux lewat effective UID 0 di `/proc/self/status`. Gagal
  membaca keadaan proses dianggap bukan administrator.

`crates/cadiag-engine` merangkai probe, aturan, dan fitur tambahan:

```rust
let hasil = Engine::baru()
    .dengan_probe(probe_baterai)
    .dengan_fitur(fitur_tambahan)
    .jalankan(&sampul)?;
```

Engine mengisi `Snapshot` dari hasil probe, menilai kesehatan dengan
`cadiag-rules`, lalu memanggil setiap `FiturTambahan` yang terdaftar setelah
snapshot dan penilaian siap. Titik sambung fitur tambahan itu trait umum;
implementasinya didaftarkan dari crate lain. Kegagalan fitur dicatat di
`hasil.fitur` tanpa menggagalkan snapshot. ID mesin dan waktu snapshot
diberikan pemanggil lewat `Sampul`.

## CLI

`crates/cadiag-cli` menghasilkan binary `cadiag` dengan 25 perintah
02-Arsitektur bagian 7 (`summary`, `cpu`, `ram`, `gpu`, `storage`, `battery`,
`ports`, `sensors`, `software`, `test cpu|ram|audio|speed`, `inspect`, `report`,
`history`, `crash`, `verify-hw`, `ai`, `license`, `agent enroll|status|run`,
`tui`, `doctor`). Yang berjalan sejak CD-007: `doctor`, `cpu`, `ram`, dan
`summary` (CPU, RAM, board/BIOS, OS). Sejak CD-008 ditambah `gpu` (adaptor
grafis dan monitor) dan `summary` ikut memuat bagian `gpu`. Sejak CD-009
ditambah `battery` (baterai dan daya). Sejak CD-010 ditambah `ports` (jaringan,
USB, PCI, Bluetooth). Sejak CD-014 ditambah `software` (aplikasi, driver,
update tertunda). Sejak CD-015 ditambah `sensors` (sensor Linux hwmon dan
`thermal_throttle`). Sejak CD-016 `sensors` di Windows membaca zona termal
ACPI lewat PDH dan suhu GPU NVIDIA lewat NVML; kipas, tegangan, throttling,
dan GPU AMD/Intel `tidak tersedia` dengan alasan. Sejak CD-023 `storage`
membaca disk lewat `ca-storage` (probe `ProbeStorage` terdaftar di
`probe_tahap2()`), `test cpu`, `test audio`, `inspect`, dan `license` berjalan.
Sejak CD-024 `tui` berjalan dengan CATUI yang dikunci ke satu commit
(`rev 7baac8da9e05dce9b05c5b322ee33a37437aeaf2` di Cargo.toml dan Cargo.lock).
Perintah paket Pro (`report`, `history`, `crash`, `verify-hw`, `ai`, `test
ram`, `test speed`) tetap keluar 4.

```sh
cargo run -p cadiag-cli -- doctor
cargo run -p cadiag-cli -- cpu --json
cargo run -p cadiag-cli -- gpu --lang id
cargo run -p cadiag-cli -- storage --lang id
cargo run -p cadiag-cli -- battery --json
cargo run -p cadiag-cli -- ports --lang id
cargo run -p cadiag-cli -- software --lang id
cargo run -p cadiag-cli -- sensors --lang id
cargo run -p cadiag-cli -- --lang en summary
cargo run -p cadiag-cli -- test cpu --seconds 5
cargo run -p cadiag-cli -- test audio            # hanya rencana, tanpa suara
cargo run -p cadiag-cli -- test audio --play --mode left
cargo run -p cadiag-cli -- inspect --json
cargo run -p cadiag-cli -- license
cargo run -p cadiag-cli -- agent status --data-dir <folder-uji>
cargo run -p cadiag-cli -- agent run --once --data-dir <folder-uji>
cargo run -p cadiag-cli -- tui                   # layar penuh (butuh terminal)
cargo run -p cadiag-cli -- tui --json --width 80 --height 24
```

- **`doctor`** menjalankan probe yang terpasang lalu melaporkan tiap bagian
  snapshot: terbaca, atau tidak tersedia beserta alasannya. Bagian yang belum
  punya pembaca dilaporkan "belum ada pembaca untuk bagian ini". Tanpa `--json`
  keluarannya tabel; dengan `--json` skemanya `cadiag.doctor/1` (`sections`
  berisi `name`, `status`, `reason`; `summary` berisi `readable`,
  `unavailable`).
- **`cpu`**, **`ram`**, **`gpu`**, **`storage`**, **`battery`**, **`ports`**,
  **`sensors`**, **`software`** keluar sebagai satu bagian: `cadiag.section/1`
  dengan `section`, `status` (`ok`/`unavailable`), lalu `data` atau `reason`.
  Bentuk `data` sama dengan isi bagian snapshot. `storage` memakai `ProbeStorage`
  yang memanggil `ca-storage` (NVMe, SATA, jembatan USB) hanya-baca; disk yang
  tidak bisa dibaca tetap muncul dengan nilai `tidak tersedia` dan alasannya.
- **`summary`** mengeluarkan lima bagian (`cpu`, `ram`, `board`, `gpu`, `os`)
  dalam `cadiag.summary/1`; tiap bagian berbentuk `{status, data|reason}`.
- **`test cpu`** menjalankan stres aman 1-60 detik (`--seconds`, bawaan 60)
  memakai `cadiag_tests::jalankan_stres` dengan `SumberSistem`: berhenti pada
  95 °C atau 5 °C di bawah batas CPU, tanpa membaca suhu paling lama 60 detik.
  Enter di terminal atau Ctrl+C membatalkan. JSON: `cadiag.test.cpu/1`.
- **`test audio`** tidak membunyikan suara tanpa `--play`; tanpa itu ia hanya
  melaporkan rencana dan ketersediaan perangkat (JSON: `cadiag.test.audio/1`).
  Dengan `--play`, mesin audio CD-021 berjalan dengan hitung mundur 3 detik dan
  volume awal 30%; `--mode left|right|both|sweep|mic`, `--frequency-hz`,
  `--duration-ms` mengatur tes; Enter atau Ctrl+C membatalkan.
- **`inspect`** menjalankan seluruh probe lewat `cadiag-engine`, menilai
  kesehatan dengan `cadiag-rules`, dan merangkum nilai, status 11 bagian,
  temuan, serta data kosong. JSON: `cadiag.inspect/1` memuat `snapshot` nyata
  dan `assessment`.
- **`license`** melaporkan keadaan sebenarnya untuk build CORE ini: paket Free
  dan belum ada lisensi Pro (build terbuka tidak memuat pemeriksaan lisensi
  Pro). Ia keluar 0 sebagai perintah informasi; perintah Pro tetap keluar 4.
  JSON: `cadiag.license/1`.
- **`tui`** membuka TUI CATUI (FR-52) dengan empat layar: ringkasan, sensor,
  disk, dan temuan (04-Keputusan B3). Isinya snapshot dan penilaian yang sama
  dengan `inspect`; nilai yang tidak terbaca ditulis "tidak tersedia" beserta
  alasannya. Tombol `1`–`4`, Tab/Shift+Tab mengganti layar, `↑/↓`/`j`/`k`/PgUp/
  PgDn menggulir, `q`/Esc/Ctrl+C keluar. Terminal dipulihkan lewat Drop guard
  dan panic hook `catui::terminal::TerminalSession`. Tanpa `--json` di luar
  terminal, perintah berhenti dengan kode 10 dan pesan jujur agar otomasi tidak
  menggantung. Dengan `--json` keempat layar dirender offscreen ke buffer
  80×24/120×40 (`--width`, `--height`) tanpa TTY dan keluar sebagai
  `cadiag.tui/1` (`screens.ringkasan|sensor|disk|temuan` berupa daftar baris).
- **`agent enroll <token>`** mendaftar dengan token sekali pakai, mencocokkan
  sidik jari TLS server, membuat kunci Ed25519, menandatangani tantangan, lalu
  menyimpan `agent.json` dan `agent.key` (0600 di Unix) di folder data
  (`--data-dir`/`CADIAG_AGENT_DIR`, bawaan folder data sistem). JSON:
  `cadiag.agent.enroll/1`.
- **`agent status`** melaporkan konfigurasi tersimpan (`cadiag.agent.status/1`);
  kode 10 dengan galat `belum_terdaftar` bila belum terdaftar.
- **`agent run`** menjalankan mode konsol: meminta tantangan baru, autentikasi,
  mengirim snapshot dengan antrean persisten 24 jam/50 MB, memproses perintah
  tertutup (`RescanAll`/`SmartRefresh` kirim snapshot baru + `ok`,
  `SetInterval` simpan interval + `ok`, `CpuTestShort`/`RamTestQuick`
  dikonfirmasi `failed` karena belum dijalankan agen konsol tahap ini), dan
  jeda sambung acak maksimal 5 menit saat server putus. `--once` satu siklus
  lalu keluar (JSON `cadiag.agent.run/1`); saat server tak terjangkau, snapshot
  disimpan di antrean dan perintah keluar 10 dengan alasan jujur. Kode 10
  `belum_terdaftar` bila folder data belum berisi konfigurasi.
- Pada keluaran manusia, setiap nilai ditulis bersama mutunya (`terukur`,
  `dilaporkan`, `perkiraan`) dan nilai yang tidak tersedia disertai alasannya.
- **`--json`** berlaku untuk semua perintah dan boleh diletakkan sebelum atau
  sesudah perintah. Galat dalam mode ini tetap satu dokumen JSON
  (`cadiag.cli.error/1`) di stdout dengan `ok: false`, `command`, `exit_code`,
  `error.code`, dan `error.message`.
- **`--lang id|en`** memilih bahasa keluaran; tanpa bendera, urutannya
  `CADIAG_LANG`, `LANG`, `LC_ALL`, lalu Inggris. Kunci JSON tidak berubah
  bahasa; hanya `reason`, `message`, dan keluaran manusia.
- **Kode keluar** (02-Arsitektur bagian 7): 0 sehat, 1 ada peringatan, 2 ada
  masalah, 3 butuh hak lebih, 4 butuh lisensi, 10 kesalahan program.
  `cadiag doctor` keluar 0, atau 3 bila ada bagian yang tidak terbaca karena
  butuh hak administrator (`kode_dari_gagal`). Perintah data `cpu`, `ram`,
  `gpu`, `battery`, `ports`, `sensors`, `software`, dan `summary` keluar 0 bila
  semua bagiannya terbaca, 3 bila ada bagian yang butuh hak administrator, dan
  1 bila ada bagian lain yang tidak tersedia. Perintah
  paket Pro (`report`, `history`, `crash`, `verify-hw`, `ai`, `test ram`,
  `test speed`) keluar 4 selama belum ada lisensi aktif. `test cpu` keluar 1
  bila berhenti karena suhu/sensor hilang atau mencatat throttling, selain itu
  0. `test audio` keluar 1 bila perangkat tidak tersedia, 0 bila selesai atau
  dibatalkan. `inspect` mengikuti nilai kesehatan aturan (`A`→0, `B`/`?`→1,
  `C`/`D`→2, kegagalan hak→3). `tui` mengikuti aturan yang sama; `tui` tanpa
  `--json` di luar terminal keluar 10. `agent` keluar 10 dengan alasan jujur
  bila belum terdaftar, gagal mendaftar, atau (pada `run --once`) server tidak
  terjangkau; `agent run` tanpa `--once` berjalan terus sampai dihentikan.
  `?` (data utama kurang) dipetakan ke 1, bukan 0.

## Mesin audio (cadiag-tests)

`crates/cadiag-tests/src/audio` berisi mesin audio FR-11: nada kanal kiri,
kanan, kedua kanal, sapuan nada, dan level mikrofon.

- `sinyal` murni tanpa perangkat keras: `GeneratorNada` (sinus per kanal) dan
  `GeneratorSapuan` (sapuan linear berdurasi tetap), plus `ukur_rms`,
  `ukur_puncak`, `ukur_frekuensi` (persilangan nol berinterpolasi), dan
  `hitung_level_mikrofon`/`AkumulatorLevel` (RMS, puncak, dBFS).
- Batas keselamatan 02-Arsitektur bagian 5 ada di `penjaga::PenjagaAudio`:
  volume awal 30% dan hitung mundur 3000 ms sebelum suara boleh dimulai.
  `jalankan_uji` memakai penjaga itu dan melaporkan teks dua bahasa.
- `perangkat` adalah integrasi `cpal` yang tipis: memilih konfigurasi dua
  kanal, mengisi callback keluaran langsung dari generator, dan mengukur
  mikrofon sebagai akumulasi RMS/puncak. Tidak ada buffer rekaman dan tidak
  ada penulisan disk; suara hanya diproses di memori.
- `jalankan_uji_dengan_batal` menerima tanda batal tambahan; CLI memakainya
  agar tombol Enter atau Ctrl+C menghentikan hitung mundur atau pemutaran
  tanpa menunggu durasi habis. `jalankan_uji` tetap tanpa pembatalan untuk
  pemanggil lama.
- Uji `crates/cadiag-tests/tests/audio.rs` berjalan tanpa perangkat audio dan
  membuktikan isolasi kanal, frekuensi nada, arah sapuan, batas 30%/3 detik,
  serta level mikrofon. Uji `ketersediaan_perangkat_tidak_panic` hanya
  melaporkan apakah sistem punya perangkat keluaran/masukan.

## Pemeriksaan

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
node scripts/cek-lisensi.mjs
node --test scripts/cek-lisensi.test.mjs
node scripts/cek-bahasa.mjs
node scripts/cek-aksesibilitas.mjs
node --test scripts/cek-bahasa.test.mjs scripts/cek-aksesibilitas.test.mjs
```

- `scripts/cek-bahasa.mjs` memeriksa kamus `packages/ui/src/lib/i18n.ts` dan
  semua komponen/TS UI: setiap kunci punya teks `id` dan `en`, teks `en` tidak
  sekadar salinan `id`, setiap kunci yang dipakai ada di kamus, dan tidak ada
  teks UI keras atau `locale === 'id' ? ... : ...` di komponen (FR-53, B6,
  AGENTS 18).
- `scripts/cek-aksesibilitas.mjs` memeriksa komponen `packages/ui/src` dan
  `apps/desktop/src`: label tombol/kontrol formulir, `aria-label`/`role`,
  fokus dan urutan tab, gaya `:focus-visible`, `{@html}` dilarang, warna
  status yang selalu disertai teks, serta menghitung rasio kontras nyata token
  tema terang dan gelap (WCAG AA 4.5:1 teks normal, 3:1 teks besar) dari
  `apps/desktop/src/app.css` (FR-53, B7).

Lint `unwrap_used`, `expect_used`, dan `indexing_slicing` ditolak lewat
`[workspace.lints.clippy]`. CI menjalankan pemeriksaan yang sama di Windows dan
Linux pada setiap push ke `main`.

## Paket Linux (CD-052)

Workflow `.github/workflows/paket-linux.yml` (push ke `main` atau `workflow_dispatch`)
membangun paket Linux di runner `ubuntu-22.04` dan memeriksa isinya:

| Paket | Isi | Dibuat oleh |
|---|---|---|
| `cadiag_<versi>-1_amd64.deb` | CLI dan agen `/usr/bin/cadiag`, unit systemd `/usr/lib/systemd/system/cadiag-agent.service` (salinan di `/usr/share/cadiag/packaging/` agar `install-service.sh` jalan mandiri), skrip CD-039, README paket, lisensi | `cargo-deb` (`[package.metadata.deb]` di `crates/cadiag-cli/Cargo.toml`) |
| `cadiag-<versi>-1.x86_64.rpm` | Isi sama dengan DEB, lisensi di `/usr/share/licenses/cadiag/LICENSE` | `cargo-generate-rpm` (`[package.metadata.generate-rpm]`) |
| `cadiag-desktop_<versi>_amd64.deb`, `cadiag-desktop-<versi>-1.x86_64.rpm` | Aplikasi desktop Tauri `/usr/bin/cadiag-desktop`, berkas `.desktop`, ikon | `tauri build --bundles deb,rpm` dengan `apps/desktop/src-tauri/tauri.linux.conf.json` |
| `cadiag-<versi>-linux-x86_64.tar.gz` | `cadiag`, `packaging/linux/cadiag-agent.service`, `install-service.sh`, `uninstall-service.sh`, `packaging/README.md`, `LICENSE` | `scripts/buat-tar-linux.sh` |

- **Pustaka dinamis.** Audio (`cpal`) dan desktop memakai pustaka sistem, tidak
  dikemas ulang: DEB CLI bergantung `libc6`, `libgcc-s1`, `libasound2 |
  libasound2t64`; RPM CLI bergantung `alsa-lib` (plus soname otomatis); DEB
  desktop `libwebkit2gtk-4.1-0`, `libgtk-3-0`, `librsvg2-2`, `libasound2`; RPM
  desktop `webkit2gtk4.1`, `gtk3`, `librsvg2`, `alsa-lib`.
- **Service tidak dipasang otomatis.** Paket hanya menaruh unit dan skrip;
  pemilik menjalankan `sudo /usr/share/cadiag/packaging/install-service.sh`
  (atau dari folder `packaging/linux` di tar.gz).
- **Pemeriksaan.** `scripts/cek-paket-linux.sh dist-paket` menjalankan
  `dpkg-deb -c/-f`, `rpm -qlp/-qp --requires/-qip`, `tar -tzf`, memeriksa
  isi/dependensi wajib, lalu menulis `isi-*.txt`, `kontrol-*.txt`,
  `requires-*.txt`, `info-*.txt`, `SHA256SUMS`, dan `UKURAN.txt`.
- **Tanda tangan.** Paket belum ditandatangani (tanpa kunci rilis).
- **Alat CI.** `cargo-deb` 3.8.0 dan `cargo-generate-rpm` 0.21.1 dipasang hanya
  di runner CI, bukan alat global PC pengembang. Audio memakai `libasound2-dev`
  saat build; Tauri memakai `libwebkit2gtk-4.1-dev` dan kawan-kawan.
- **Belum diuji di PC pengembang (Windows).** Paket dibuat CI Linux; isi dan
  pemasangan nyata diuji di CI dan gerbang pemilik (Fedora/Ubuntu).

## Paket UI dan kerangka desktop (CD-025)

Tahap 3 menambah `packages/ui` dan `apps/desktop` (FR-50, 02-Arsitektur bagian 2):

| Bagian | Isi |
|---|---|
| `packages/ui` | Paket `@cadiag/ui`: komponen Svelte 5 di atas CAUI (`DiagnosticDashboard`, `DeviceTests`, `HealthCard`, `SectionPanel`, `ValueView`, `TitleBar`), logika tes perangkat, penyusun tampilan snapshot, dan teks dua bahasa |
| `packages/ui/src/lib/bindings` | Ikatan tipe TypeScript hasil turunan model Rust (`cadiag-model.ts`, `cadiag-rules.ts`) |
| `crates/cadiag-bindings` | Alat pengembang: tulis/periksa ikatan tipe (`cargo run -p cadiag-bindings -- packages/ui/src/lib/bindings`) |
| `apps/desktop` | Aplikasi SvelteKit statis (`@cadiag/desktop`) + kerangka Tauri v2 di `apps/desktop/src-tauri` |

- `@cecepazhar/caui` dikunci tepat `1.0.0` dan diambil dari npm. Patch kecil
  (`patches/@cecepazhar__caui@1.0.0.patch`) membuang ekspor templat yang memakai
  alias `$lib` SvelteKit dan memperbaiki impor `toast.svelte.js`/`LanguageSwitcher`
  pada paket rilis 1.0.0.
- Kerangka Tauri hanya memasang izin jendela yang dipakai bilah judul frameless:
  `allow-start-dragging`, `allow-minimize`, `allow-toggle-maximize`,
  `allow-close`, `allow-is-maximized`. Tidak ada plugin Tauri. Perintah
  `snapshot` menjalankan `cadiag-engine` dengan `probe_tahap2()` dan
  `cadiag-rules`, lalu mengembalikan snapshot nyata + penilaian; perintah tes
  layar ditambahkan di CD-027, perintah audio di CD-028, dan perintah sensor
  langsung di CD-026 (lihat bagian berikut).
- `apps/desktop/src-tauri` adalah ruang kerja Cargo sendiri (bukan anggota ruang
  kerja akar) agar dependensi GUI tidak memengaruhi penerbitan crate. Perintah
  pemeriksaannya memakai `--manifest-path apps/desktop/src-tauri/Cargo.toml`.
- Ikatan tipe dibuat dengan `ts-rs` 12.0.1: `cadiag-model` dan `cadiag-rules`
  punya fitur opsional `ts` (compile-time, tanpa I/O). `cargo run -p cadiag-bindings`
  menulis berkas TypeScript; `--check` gagal bila isinya berbeda dari model.
- UI dua bahasa (Indonesia mengikuti bahasa OS, cadangan Inggris) dan tema CAUI
  terang/gelap. Nilai yang tidak tersedia selalu tampil "tidak tersedia" beserta
  alasannya; tidak ada data tiruan di layar.

```sh
# UI
pnpm install
pnpm --filter @cadiag/ui run check && pnpm --filter @cadiag/ui run test
pnpm --filter @cadiag/desktop run check && pnpm --filter @cadiag/desktop run test
pnpm --filter @cadiag/desktop run build

# Ikatan tipe
cargo run -p cadiag-bindings -- --check packages/ui/src/lib/bindings

# Kerangka Tauri (butuh frontend sudah dibangun ke apps/desktop/build)
cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml
cargo build --release --manifest-path apps/desktop/src-tauri/Cargo.toml
```

## Paket Windows (CD-051)

FR-55: tiga paket Windows, semuanya **belum bertanda tangan** (tanpa sertifikat
penandatanganan kode; Windows SmartScreen dapat menampilkan peringatan). Tidak
ada driver atau WinRing0 di dalam paket mana pun, dan build tidak memasang
service di PC pembangun.

| Paket | Isi | Perintah bangun |
|---|---|---|
| NSIS desktop | `CADiag_0.1.0_x64-setup.exe` dari `apps/desktop` (Tauri v2 bundler, `nsis`; mode `currentUser`, pemilih bahasa Inggris/Indonesia) | `pnpm install && pnpm --filter @cadiag/desktop run tauri build --bundles nsis` |
| MSI agen senyap | `cadiag-agent-0.1.0-x64.msi` dari `crates/cadiag-agent/packaging/windows/cadiag-agent.wxs`: `cadiag.exe` + service `CADiagAgent` (`agent run`, `LocalService`) + folder data dengan ACL | `.\build-msi.ps1 -BinaryPath <cadiag.exe> -WixToolsDir <WiX v3 bin>` |
| Zip CLI | `cadiag-0.1.0-windows-x64.zip`: `cadiag.exe` (CLI + agen konsol), skrip pasang/copot service Windows, `LICENSE`, `BACA-SAYA.txt` dua bahasa | `cargo build --release -p cadiag-cli --bin cadiag`, lalu arsipkan |

- Biner rilis: `CARGO_TARGET_DIR` diarahkan ke folder target bersama; bundler
  Tauri memakai NSIS dan WiX yang diunduh ke cache pengguna
  (`%LOCALAPPDATA%\tauri`), bukan dipasang ke sistem.
- Teks installer: NSIS memakai bahasa Indonesia bawaan NSIS; pesan khusus
  Tauri yang belum diterjemahkan tetap jatuh ke bahasa Inggris.
- NSIS memakai mode unduh WebView2 bawaan Tauri: bila WebView2 belum ada di
  PC target, installer memerlukannya dari jaringan; Windows 11 sudah
  menyertakannya.
- MSI: `msiexec /i cadiag-agent-0.1.0-x64.msi /qn` (pemilik, elevated);
  berbeda dari `install-service.ps1`, MSI tidak memasang aksi pemulihan
  `sc.exe failure` dan tidak menghapus data saat dicopot.
- Pemasangan dan pengujian nyata di PC target adalah langkah pemilik.

## Tes layar penuh (CD-027)

FR-10: warna solid, gradasi, kebocoran cahaya, dan gerak di monitor pilihan.

| Bagian | Isi |
|---|---|
| `packages/ui/src/lib/screen-test.ts` | Logika murni: urutan 16 pola (8 solid, 4 gradasi, 3 kebocoran, 1 gerak), konversi `#RRGGBB` ke RGB, gradasi linear 0–255, penggabungan monitor OS + EDID, tombol pintas, posisi blok gerak |
| `packages/ui/src/lib/ScreenTest.svelte` | Layar siap dengan peringatan fotosensitif + kotak konfirmasi, pemilih monitor, pola layar penuh tanpa transformasi/zoom CSS |
| `apps/desktop/src/routes/tes-layar` | Rute `/tes-layar`; tombol "Tes layar" di dasbor |
| `apps/desktop/src-tauri/src/layar.rs` | Perintah `screen_monitors`, `screen_fullscreen`, `screen_windowed`, `screen_status`; layar penuh native di monitor pilihan, indeks di luar daftar ditolak |
| `apps/desktop/scripts/verifikasi-tes-layar.mjs` | Verifikasi otomatis Windows: menjalankan exe, mengendalikan WebView2 lewat CDP, membandingkan piksel tangkapan layar tiap pola, menguji Esc dan dua monitor, tangkapan layar OS opsional |

- Jendela dibuat di `setup` (`create: false` di `tauri.conf.json`) dengan argumen
  WebView2 `--force-color-profile=srgb` agar pola tes tidak dikonversi profil ICC
  monitor (tanpa itu, monitor sekunder mengubah `#FF0000` menjadi `rgb(214,21,0)`).
- Esc selalu keluar dari tes layar dan mengembalikan jendela ke mode biasa; panah
  kiri/kanan mengganti pola. Tidak ada CSS `transform` atau `zoom`; pola
  memenuhi ukuran fisik layar penuh 1:1.
- Nama monitor EDID hanya ditampilkan bila resolusi OS unik dan tepat satu EDID
  cocok; selain itu label memakai nomor monitor agar tidak menebak identitas.
- Fitur Cargo `cdp-test` di kerangka Tauri (hanya untuk verifikasi; tidak ikut
  build rilis biasa) meneruskan `CADIAG_CDP_PORT` ke WebView2 agar skrip CDP bisa
  terpasang. Build rilis normal memakai `--features custom-protocol` saja.
- Tidak ada dependensi npm atau Cargo baru untuk CD-027.

```sh
# Verifikasi nyata (butuh build release dengan fitur cdp-test)
cargo build --release --features custom-protocol,cdp-test \
  --manifest-path apps/desktop/src-tauri/Cargo.toml
node apps/desktop/scripts/verifikasi-tes-layar.mjs \
  --exe target/release/cadiag-desktop.exe --out <folder-tangkapan> [--os-capture]
```

## Tes perangkat desktop (CD-028)

Tahap 3 menambah tes audio, keyboard, touchpad, dan kamera (FR-11, FR-12) di
aplikasi desktop. Semua hasil tes dan penilaian pengguna hanya ada di memori;
tidak ada suara, gambar, atau ketikan yang ditulis ke disk atau dikirim.

| Bagian | Isi |
|---|---|
| `packages/ui/src/lib/device-tests.ts` | Logika murni tanpa DOM: alur izin (`belum_dijelaskan` → `dijelaskan` → `diminta` → `diberi`/`ditolak`/`tidak_tersedia`), klasifikasi galat kamera/audio, model keyboard, touchpad, umpan balik pengguna, tipe adaptor audio |
| `packages/ui/src/lib/DeviceTests.svelte` | Bingkai tab tes perangkat yang merangkai keempat panel |
| `packages/ui/src/lib/AudioTestPanel.svelte` | Panel tes audio + izin; tombol kiri/kanan (440 Hz), sapuan (200→2000 Hz), mikrofon (3 detik), hitung mundur, hasil, penilaian ya/tidak |
| `packages/ui/src/lib/KeyboardTest.svelte` | Tes keyboard: menampilkan tombol ditekan, menyorot tombol di papan ketik layar, menghitung tombol teruji |
| `packages/ui/src/lib/TouchpadTest.svelte` | Tes touchpad: gerak, klik kiri/kanan, gulir, multi-sentuh/cubit, dengan status bertext |
| `packages/ui/src/lib/CameraTest.svelte` | Pratinjau kamera di memori lewat `getUserMedia`; berhenti saat pengguna berhenti/keluar; penilaian gambar ya/tidak |
| `apps/desktop/src-tauri/src/audio.rs` | Perintah `audio_ketersediaan` dan `audio_jalankan` yang memanggil mesin `cadiag-tests`; durasi 1–10 detik; hasil membawa pesan dua bahasa |
| `apps/desktop/src-tauri/src/lib.rs` | Kebijakan izin webview tertutup `on_permission_request`: hanya `Camera` yang `Allow`, semua izin lain `Deny` |
| `apps/desktop/src-tauri/tauri.conf.json` | CSP menambah `media-src 'self' blob: mediastream:` untuk elemen `<video>` pratinjau |
| `apps/desktop/src/routes/+page.svelte` | Tab ringkasan/tes perangkat dan adaptor audio |

- **Izin dijelaskan lebih dulu.** Panel audio dan kamera menampilkan penjelasan
  (apa yang diminta, diproses di memori, tidak direkam/diunggah, pengaturan
  privasi OS tetap berlaku) sebelum tombol persetujuan. `mintaDenganAlur`
  menolak memanggil aksi perangkat selama keadaan masih `belum_dijelaskan`.
  Penolakan izin (`NotAllowedError`), perangkat hilang (`NotFoundError`), atau
  perangkat terpakai (`NotReadableError`) menjadi keadaan jujur dengan teks dua
  bahasa dan tombol coba ulang.
- **Audio memakai mesin CD-021.** Perintah tetap memakai hitung mundur 3 detik
  dan volume awal 30% yang ditegakkan `jalankan_uji`; frontend tidak bisa
  menaikkan volume atau melewati hitung mundur. Hasil nada/sapuan/mikrofon
  dikembalikan sebagai nilai nyata (bingkai, RMS, puncak, dBFS) atau alasan
  dua bahasa bila perangkat tidak tersedia.
- **Kamera di memori.** Pratinjau memakai `navigator.mediaDevices.getUserMedia`
  ke elemen `<video>` melalui `srcObject`; tidak ada `<canvas>`, `toDataURL`,
  `MediaRecorder`, atau penyimpanan. WebView2 di Windows menolak kamera secara
  bawaan tanpa handler izin; handler menutup itu dengan hanya mengizinkan
  `Camera` untuk halaman aplikasi, sementara izin OS Windows tetap menjadi
  gerbang sebenarnya. Bila webview atau OS menolak, UI menampilkan "Izin
  ditolak" dan alur coba ulang.
- **Keyboard dan touchpad** memakai event DOM standar. Papan ketik layar
  menyorot `KeyboardEvent.code` yang dikenal (Esc, F1–F12, angka, huruf,
  modifier, panah); kode lain dicatat di daftar "Tombol lain". Touchpad
  melacak pointermove, tombol 0/2, wheel, pointer kedua, dan `ctrl+wheel`
  (cubit pada precision touchpad Windows); bukan sentuhan presisi tidak dapat
  dibedakan dari mouse, jadi status ditulis apa adanya.
- **Penilaian manual** (ya/tidak) disimpan di state komponen saja dan hilang
  saat aplikasi ditutup. Uji statis memastikan berkas tes perangkat bebas API
  penyimpanan/jaringan; uji Rust `tests/tanpa_simpan.rs` memastikan `audio.rs`
  bebas API berkas/disk dan `unsafe`.
- **Verifikasi baru**: `packages/ui/tests/device-tests.test.mjs` (alur izin
  lulus/ditolak, klasifikasi galat, keyboard, touchpad, umpan balik, privasi),
  uji unit `audio.rs` + `lib.rs` (pemetaan permintaan/hasil, kebijakan izin
  webview), dan `apps/desktop/src-tauri/tests/tanpa_simpan.rs`.

```sh
pnpm --filter @cadiag/ui run check && pnpm --filter @cadiag/ui run test
pnpm --filter @cadiag/desktop run check && pnpm --filter @cadiag/desktop run test
pnpm --filter @cadiag/desktop run build
cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml
```

Tidak ada dependensi npm/crate pihak ketiga baru: desktop menambah dependensi
path `cadiag-tests` (mesin audio sudah memakai `cpal` yang tercatat).

## Inspeksi terpandu (CD-029)

FR-17: alur inspeksi berurutan cepat (target di bawah 5 menit) di rute desktop
`/inspeksi`. Setiap langkah boleh dilewati dengan alasan dan inspeksi bisa
dilanjutkan setelah aplikasi ditutup lalu dibuka lagi.

| Bagian | Isi |
|---|---|
| `packages/ui/src/lib/inspection.ts` | Logika murni: urutan 7 langkah (`ringkasan`, `layar`, `audio`, `keyboard`, `touchpad`, `kamera`, `stres`), transisi status, alasan lewati, serialisasi simpanan, ringkasan akhir, klasifikasi hasil stres |
| `packages/ui/src/lib/GuidedInspection.svelte` | Komponen Svelte 5 + CAUI: satu langkah aktif, daftar langkah dengan status bertext, tombol Lewati + pilihan alasan, langkah otomatis mulai sendiri, ringkasan akhir lulus/gagal/dilewati |
| `apps/desktop/src/routes/inspeksi/+page.svelte` | Rute `/inspeksi`; menyimpan keadaan ke `localStorage` (`cadiag-inspeksi-v1`) hanya status/alasan/ringkasan penilaian |
| `apps/desktop/src-tauri/src/stres.rs` | Perintah `stres_cpu` (stres CPU 10 detik memakai mesin CD-019 `SumberSistem`, batas aman 95 °C/5 °C di bawah batas CPU tetap) dan `stres_batal` (menghentikan tes yang sedang berjalan lewat tanda batal `Pembatalan`) |
| `apps/desktop/src/routes/+page.svelte` | Tombol navigasi "Inspeksi terpandu" di dasbor |

- **Langkah.** `ringkasan` (otomatis: snapshot + penilaian), `layar` (tautan ke
  `/tes-layar` dengan penilaian pengguna), `audio`, `keyboard`, `touchpad`,
  `kamera` (komponen tes perangkat yang sudah ada + penilaian pengguna), dan
  `stres` (otomatis: beban CPU 10 detik). Data uji tetap nyata dari perangkat;
  tidak ada hasil karangan.
- **Lewati.** Setiap langkah punya tombol Lewati dengan alasan baku
  (`dilewati oleh pengguna`, `perangkat tidak ada`, `perangkat tidak didukung`,
  `tidak sempat dalam alur cepat`). Alasan selalu disimpan dan tampil di
  ringkasan akhir bersama status `dilewati`.
- **Bersambung.** Keadaan (versi, indeks langkah, status tiap langkah, alasan
  lewati, ringkasan penilaian A–D/?) disimpan sebagai JSON di `localStorage`;
  dibaca ulang dengan validasi ketat dan kembali ke langkah terakhir. Simpanan
  rusak/versi asing diabaikan dan inspeksi mulai dari awal. Tidak ada identitas
  mesin, suara, gambar, atau ketikan yang disimpan.
- **Penilaian jujur.** Ringkasan akhir menghitung lulus/gagal/dilewati/belum per
  langkah. Putusan `lulus` (sehat) hanya bila SEMUA langkah lulus; langkah yang
  dilewati membuat putusan `tidak lengkap` dan secara eksplisit ditulis
  "dilewati tidak dihitung sehat". Langkah gagal membuat putusan `gagal`.
- **Stres singkat.** `stres_cpu` memakai `cadiag_tests::jalankan_stres` durasi
  tetap 10 detik (tidak bisa diubah frontend) dan mengembalikan sebab berhenti,
  suhu/frekuensi/throttling sebagai nilai model atau alasan. Selama tes
  berjalan, tombol "Batalkan tes stres" (`stres_batal`) selalu ada di UI dan
  menghentikan tes lewat `Pembatalan` (berhenti di bawah 1 detik); hanya satu
  tes boleh berjalan sekaligus. Klasifikasi: lulus bila `waktu_habis` tanpa
  throttling; gagal bila throttling, batas suhu, sensor suhu hilang, atau
  dibatalkan.
- **Verifikasi.** `packages/ui/tests/inspection.test.mjs` (urutan, lewati
  beralasan, lulus/gagal, bersambung, simpanan rusak, klasifikasi stres, uji
  statis komponen), `apps/desktop/tests/desktop.test.mjs`, uji Rust `stres.rs`
  dan `tests/tanpa_simpan.rs`. Tidak ada dependensi npm/crate baru.

```sh
pnpm --filter @cadiag/ui run check && pnpm --filter @cadiag/ui run test
pnpm --filter @cadiag/desktop run check && pnpm --filter @cadiag/desktop run test
cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml
```

## Layar informasi desktop (CD-026)

Tahap 3 melengkapi layar informasi FR-01 sampai FR-09 dan FR-16 di aplikasi
desktop. Semua nilai berasal dari snapshot nyata Rust; tidak ada data tiruan.

| Bagian | Isi |
|---|---|
| `packages/ui/src/lib/SummaryCard.svelte` | Ringkasan sistem (FR-01): CPU, RAM, board, BIOS, GPU, disk, jaringan, OS; tiap nilai membawa sumber, mutu, dan alasan bila kosong |
| `packages/ui/src/lib/LiveSensors.svelte` | Panel sensor langsung: membaca perintah `sensor_langsung`, menyegarkan otomatis tiap 5 detik, tombol baca sekarang/jeda, menampilkan waktu baca, sumber, mutu, dan alasan sensor yang tidak tersedia |
| `packages/ui/src/lib/DiagnosticDashboard.svelte` | Menyusun ringkasan, penilaian + temuan, sensor langsung, metadata snapshot, dan seluruh bagian (cpu, ram, board, gpu, storage, battery, ports, sensors, software, os, crash) |
| `packages/ui/src/lib/snapshot-view.ts` | `describeSummary` dan `describeSensorSection` murni; nilai/section kosong selalu membawa alasan, bagian tanpa probe menjadi "belum ada pembaca" |
| `packages/ui/src/lib/types.ts`, `index.ts` | Tipe `HasilSensorLangsung`, `SensorAdapter`, ekspor komponen baru |
| `apps/desktop/src-tauri/src/lib.rs` | Perintah Tauri `sensor_langsung` (async, `spawn_blocking`) yang memanggil `cadiag_sensors::baca()` hanya-baca; jawaban `{ taken_at, sensors }` atau alasan tidak tersedia |
| `apps/desktop/src/lib/desktop.ts`, `src/routes/+page.svelte` | `fetchLiveSensors` memanggil `sensor_langsung`; adaptor sensor diteruskan ke dasbor |
| `packages/ui/tests/ui.test.mjs`, `apps/desktop/tests/desktop.test.mjs` | Uji ringkasan (sumber/mutu/alasan), sensor langsung, bagian tanpa pembaca, pendaftaran perintah Rust, dan tidak ada data tiruan |

- **Sumber, mutu, alasan.** Setiap baris nilai memakai `ValueView`: nilai
  terbaca menampilkan lencana mutu (`terukur`, `dilaporkan`, `perkiraan`) dan
  teks sumber; nilai kosong menampilkan "tidak tersedia" beserta alasannya.
  Bagian yang belum punya probe (misalnya `crash` dan `storage` pada rantai
  probe tahap 2 saat ini) menampilkan "belum ada pembaca" dengan alasannya,
  bukan nol atau daftar kosong palsu.
- **Sensor langsung hanya-baca.** `sensor_langsung` memakai crate
  `cadiag-sensors` yang sama dengan probe snapshot; tanpa driver bawaan,
  PawnIO tetap opsional. Tidak ada jalur tulis. Sensor yang tidak tersedia
  (kipas, tegangan, throttling di Windows tanpa PawnIO) membawa alasan dan
  tautan resmi PawnIO.
- **Temuan penilaian.** Kartu `HealthCard` menampilkan nilai A–D/?,
  versi aturan, tiap temuan dengan nilai sumber (mutu, sumber, jalur), saran, dan
  kekosongan data yang belum bisa dinilai.
- **Dua bahasa dan tema.** Seluruh label/tombol dua bahasa (ID/EN); teks
  alasan/sumber dari model Rust tetap teks bebas dari probe (keputusan CD-002)
  dan akan diterjemahkan di lapisan tampil pada tugas terjemahan berikutnya.
  Tema CAUI gelap/terang berganti lewat tombol tema.
- **Tidak ada dependensi baru.** `cadiag-sensors` adalah dependensi path yang
  sudah masuk `Cargo.lock` kerangka desktop lewat `cadiag-probe`; `@cecepazhar/caui`
  tetap `1.0.0`.
- **Verifikasi.** `pnpm --filter @cadiag/ui run check` dan `test` (26 lulus),
  `pnpm --filter @cadiag/desktop run check` dan `test` (7 lulus), build
  frontend, serta `cargo test` kerangka desktop (23 unit + 2 integrasi lulus).
  Tangkapan layar gelap/terang dengan data PC nyata disimpan di PRO
  `evidence/CD-026/` (pengenal unik disamarkan).

```sh
pnpm --filter @cadiag/ui run check && pnpm --filter @cadiag/ui run test
pnpm --filter @cadiag/desktop run check && pnpm --filter @cadiag/desktop run test
pnpm --filter @cadiag/desktop run build
cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml
```

## Lisensi

MIT, lihat `LICENSE`. Dependensi pihak ketiga dicatat di
`LICENSES-THIRD-PARTY.md` dan diperiksa otomatis. Dependensi npm langsung dicatat
di bagian npm pada berkas yang sama. Mesin audio memakai `cpal` 0.17.3
(Apache-2.0); daftar lengkap dependensi transitifnya ada di tabel.

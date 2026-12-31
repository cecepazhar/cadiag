# Panduan Teknisi CADiag / CADiag Technician Guide

Versi alat: 0.1.0 · Diperiksa: 2026-12-31

Panduan ini untuk teknisi yang memasang `cadiag` di PC pelanggan, mendaftarkan
agen ke server, memakai perintah tertutup, dan memasang paket Linux. Setiap
perintah diperiksa terhadap `cadiag --help`, `cadiag agent --help`,
`cadiag agent <sub> --help`, dan berkas paket di repo ini. Hal yang belum ada
atau belum diuji disebut terbuka.

---

## Bahasa Indonesia

### 1. Isi paket yang tersedia

| Paket | Berkas | Isi |
|---|---|---|
| NSIS desktop | `CADiag_0.1.0_x64-setup.exe` | Aplikasi desktop (lihat `docs/PANDUAN-PENGGUNA.md`) |
| MSI agen senyap | `cadiag-agent-0.1.0-x64.msi` | `cadiag.exe` di `%ProgramFiles%\CADiag\Agent`, service `CADiagAgent` (`"<cadiag.exe>" agent run`, akun `LocalService`, mulai otomatis), folder data `%ProgramData%\CADiag\agent` dengan ACL Administrators + LocalService |
| Zip CLI + agen konsol | `cadiag-0.1.0-windows-x64.zip` | `cadiag.exe`, `packaging/windows/install-service.ps1`, `uninstall-service.ps1`, `LICENSE`, `BACA-SAYA.txt` |

Ketiganya **belum ditandatangani** (SmartScreen dapat memperingatkan), tidak
berisi driver atau WinRing0, dan tidak memasang apa pun saat build. Pemasangan
nyata di PC target serta jalan service belum diuji (langkah pemilik U10).

### 2. Memasang agen di Windows

#### Cara A — MSI senyap (disarankan untuk banyak PC)

Jalankan dari prompt Administrator:

```powershell
msiexec /i cadiag-agent-0.1.0-x64.msi /qn
msiexec /i cadiag-agent-0.1.0-x64.msi /l*v install.log /qn   # dengan log
sc query CADiagAgent
```

- MSI bersifat `perMachine` (x64), memasang `cadiag.exe` ke
  `%ProgramFiles%\CADiag\Agent`, mendaftarkan service `CADiagAgent` dengan
  argumen `agent run`, akun `NT AUTHORITY\LocalService`, mulai otomatis, dan
  membuat `%ProgramData%\CADiag\agent` hanya untuk Administrators (penuh) dan
  LocalService (ubah).
- Service mencoba mulai saat pemasangan. Bila agen belum terdaftar, proses
  `agent run` berhenti dengan kode 10 (`belum_terdaftar`). Lakukan pendaftaran
  (bagian 4) lalu jalankan `Start-Service -Name CADiagAgent`.
- MSI **tidak** memasang aksi pemulihan `sc.exe failure` dan **tidak**
  menghapus data saat dicopot:
  `msiexec /x cadiag-agent-0.1.0-x64.msi /qn`
- Untuk aksi pemulihan saat gagal (5 s / 30 s / 60 s) dan opsi hapus data,
  pakai skrip Cara B.

#### Cara B — skrip service PowerShell

Dari PowerShell yang ditinggikan (Administrator):

```powershell
.\install-service.ps1 -BinaryPath .\cadiag.exe
# opsi: -DataDir <folder>   -NoStart
.\uninstall-service.ps1              # data agen dipertahankan
.\uninstall-service.ps1 -RemoveData  # data agen dihapus
```

- Service: `CADiagAgent`, perintah `"<cadiag.exe>" agent run`, akun
  `NT AUTHORITY\LocalService`, mulai otomatis, restart saat gagal
  5 s / 30 s / 60 s.
- Data: `%ProgramData%\CADiag\agent` (ACL Administrators penuh, LocalService
  ubah; pengguna lain tidak dapat membaca). Berkas konfigurasi dan kunci
  mewarisi ACL folder ini.

### 3. Memasang agen di Linux

Paket CLI/agen hasil CI menaruh biner di `/usr/bin/cadiag` dan unit systemd di
`/usr/lib/systemd/system/cadiag-agent.service` (salinan unit + skrip di
`/usr/share/cadiag/packaging/`). **Paket tidak mengaktifkan atau menjalankan
service otomatis.** Setelah paket terpasang (atau dari arsip tar.gz), jalankan
sebagai root:

```sh
sudo /usr/share/cadiag/packaging/install-service.sh
# atau dari tar.gz: sudo ./packaging/linux/install-service.sh --binary ./cadiag
# opsi: --no-start
sudo ./uninstall-service.sh          # data dan pengguna dipertahankan
sudo ./uninstall-service.sh --purge  # data dan pengguna dihapus
```

- Unit: `cadiag-agent.service`, pengguna/grup sistem `cadiag-agent` dibuat oleh
  skrip, data `/var/lib/cadiag/agent` (0700 milik `cadiag-agent`; kunci dan
  konfigurasi 0600 dengan `UMask=0077`).
- Pengerasan unit: `NoNewPrivileges=yes`, `CapabilityBoundingSet=` kosong,
  `ProtectSystem=strict`, `ProtectHome=yes`, `ReadWritePaths=/var/lib/cadiag/agent`,
  `PrivateTmp=yes`, `PrivateDevices=no` (agar pembacaan disk tetap mungkin),
  `RestrictAddressFamilies=AF_INET AF_INET6 AF_UNIX`,
  `SystemCallFilter=@system-service`.
- Pengguna layanan tidak memakai root. Verifikasi unit dengan
  `systemd-analyze verify` di mesin target belum dijalankan pada PC
  pengembangan.

### 4. Mendaftarkan agen ke server (token sekali pakai)

1. Minta admin server membuat token pendaftaran di dashboard (Pengaturan →
   **Token pendaftaran**) atau lewat `POST /api/enroll-tokens`. Token
   berbentuk `cad1.<sidik jari 64 hex>.<rahasia>.<host:port>`, berlaku 24 jam,
   jumlah pakai bawaan 1 (maksimum 100), dan memuat alamat serta sidik jari TLS
   server. Token mentah hanya ditampilkan sekali.
2. Jalankan pendaftaran dengan folder data yang sama dengan layanan:

```powershell
# Windows, PowerShell Administrator (data bawaan %ProgramData%\CADiag\agent)
& "$env:ProgramFiles\CADiag\Agent\cadiag.exe" agent enroll "<token>"
# atau dengan folder eksplisit:
cadiag.exe agent enroll "<token>" --data-dir "$env:ProgramData\CADiag\agent"
```

```sh
# Linux, sebagai pengguna layanan atau sebelum install-service.sh
sudo -u cadiag-agent /usr/bin/cadiag agent enroll "<token>"
```

3. Periksa keadaan tersimpan:

```sh
cadiag agent status
cadiag agent status --data-dir <folder>
```

   `agent status` melaporkan konfigurasi tersimpan dan keluar **10** dengan
   pesan `belum_terdaftar` bila folder data belum berisi konfigurasi.

4. Jalankan layanan. Untuk uji/otomasi satu siklus tersedia
   `cadiag agent run --once`; mode konsol biasa `cadiag agent run` berjalan
   terus sampai dihentikan.

Data agen (folder bawaan Windows `%ProgramData%\CADiag\agent`, Linux
`/var/lib/cadiag/agent`; ubah lewat `--data-dir` atau `CADIAG_AGENT_DIR`):

| Berkas | Isi |
|---|---|
| `agent.json` | Alamat server, sidik jari TLS, ID agen, ID mesin, interval (30–3600 detik, bawaan 300) |
| `agent.key` | Benih kunci privat Ed25519; mode 0600 di Unix, di Windows mengikuti ACL folder data |
| `agent-antrean.json` | Antrean pesan keluar 24 jam / 50 MB yang bertahan saat proses berhenti |

### 5. Cara agen tersambung dan aman

- Semua sambungan dimulai agen (keluar) ke server; **agen tidak membuka port
  masuk**.
- Agen mencocokkan sidik jari sertifikat TLS server dengan sidik jari di token
  sebelum mengirim data. Sertifikat palsu ditolak walaupun token benar.
- Setelah token, agen membuat pasangan kunci Ed25519 (kunci privat tidak
  pernah keluar dari PC) dan menandatangani tantangan server. Server menyimpan
  kunci publik pada baris agen.
- Saat server tidak terjangkau, pesan ditahan di antrean paling lama 24 jam
  atau 50 MB (yang tertua dibuang bila ukuran penuh), dikirim ulang dengan ID
  unik, dan jeda sambung acak membesar maksimal 5 menit.
- Transport tahap ini adalah HTTPS request/response berbingkai protokol CDGP di
  atas TLS 1.2/1.3 dengan pin sidik jari; upgrade WebSocket (WSS) penuh belum
  diimplementasikan (dicatat belum diuji).
- Pesan berbingkai dibatasi 5 MiB dan hanya menerima tipe tertutup; server
  menolak pesan ganda (409).

### 6. Perintah tertutup (hanya lima, tanpa teks/path/URL bebas)

Admin mengirim perintah dari detail PC di dashboard atau
`POST /api/machines/{id}/commands` (admin + CSRF). Agen hanya menerima daftar
tertutup berikut; perintah lain atau medan asing (`text`, `path`, `url`, `args`,
`seconds` pada perintah yang tidak menerimanya) ditolak sebelum aksi apa pun.

| Perintah | Parameter | Perilaku agen konsol saat ini |
|---|---|---|
| `RescanAll` | — | Memicu snapshot baru, mengirimnya, konfirmasi `ok` |
| `SmartRefresh` | — | Memicu snapshot baru, mengirimnya, konfirmasi `ok` |
| `SetInterval` | `seconds` 30–3600 | Menyimpan interval baru, konfirmasi `ok` |
| `CpuTestShort` | — (tetap 60 detik) | Dikonfirmasi `failed` — belum dijalankan agen konsol tahap ini |
| `RamTestQuick` | — | Dikonfirmasi `failed` — belum dijalankan agen konsol tahap ini |

Sebelum perintah dijalankan, agen memeriksa batas keselamatan sendiri
(02-Arsitektur bagian 5):

- stres CPU ditolak bila suhu sudah di batas henti, bila baterai <30% tanpa
  pengisi daya, atau bila durasi stres >60 detik tanpa sensor suhu;
- uji RAM ditolak bila RAM kosong ≤1 GiB;
- interval di luar 30–3600 detik ditolak.

Catatan jujur tahap ini: agen konsol belum membaca baterai/pengisi daya,
sehingga aturan baterai belum ditegakkan di agen; RAM yang tidak terbaca
diperlakukan 0 bita sehingga `RamTestQuick` ditolak (fail closed). Perintah
yang lolos menampilkan pemberitahuan lokal dua bahasa di **stderr** sebelum
jalan (toast OS belum ada), mencatat audit lokal di **memori** (belum ke
disk), dan menolak dengan konfirmasi `rejected` bila batas keselamatan gagal
(`failed` untuk penolakan lain). Eksekusi nyata stres/RAM dari perintah server
belum disambungkan (FR-37).

### 7. Inventaris, perubahan, dan peringatan di server

- Setiap snapshot yang diterima dibandingkan dengan snapshot terakhir mesin
  yang sama. Nilai yang selalu bergerak (sensor, suhu disk, jam menyala,
  kecepatan tautan sesaat, laju daya baterai) tidak dianggap perubahan; bagian
  yang gagal terbaca (`unavailable`) dilewati sehingga gangguan baca sementara
  tidak menjadi perubahan atau pencabutan palsu.
- Perubahan nyata disimpan di tabel `changes` dan tampil di detail PC
  dashboard (`GET /api/machines/{id}/changes`, maksimum 500 terbaru).
- Peringatan bawaan B10 dihitung server (bukan agen): ruang bebas Disk C/D
  ≤10%, suhu maksimum ≥85 °C selama 5 menit berturut-turut, PC hilang 24 jam,
  dan perubahan hardware. **Angka ambang adalah usulan rancangan** dan dapat
  diubah admin di `alert_rules`. Pengiriman lewat dashboard, SMTP, dan webhook
  HTTPS diatur admin (lihat panduan admin).

### 8. Lisensi Teknisi (flashdisk USB) dan Business (server)

- **Teknisi** terikat ke satu flashdisk USB berdasarkan serial + VID + PID.
  Serial kosong, spasi, atau serial umum (misalnya `00000000`, `none`,
  `generic`, atau serial yang seluruh karakternya sama) ditolak dengan pesan
  jelas. Selama flashdisk terpasang, fitur Pro tersedia di PC mana pun; bila
  flashdisk dicabut, fitur berhenti setelah pekerjaan yang sedang berjalan
  disimpan. Data pengguna tidak dihapus. Serial USB dapat ditiru; ini risiko
  kecil yang diterima.
- **Business** terikat ke satu server dengan batas 10, 50, atau 200 PC sesuai
  SKU (`CADIAG-BIZ10`, `CADIAG-BIZ50`, `CADIAG-BIZ200`). Lisensi server
  dipasang admin lewat berkas lisensi dan variabel `CADIAG_LICENSE_FILE`.
  Setelah masa token 14 hari lewat atau lisensi dicabut, semua data tetap
  terbaca tetapi hanya 3 PC paling awal yang boleh memperbarui snapshot.
- **Status di build ini:** pemeriksaan lisensi flashdisk dan server tersedia
  di pustaka lisensi (diuji dengan kunci dan identitas sintetis); pembacaan
  flashdisk fisik dari desktop/CLI dan aktivasi online ke GCC belum
  disambungkan, dan belum diuji dengan flashdisk fisik nyata atau kunci
  produksi (gerbang U8/U9). Detail operasional lisensi server ada di panduan
  admin.

### 9. Paket Linux dari CI

Workflow CI `.github/workflows/paket-linux.yml` membangun paket di runner
`ubuntu-22.04` (x86_64/amd64), **belum pernah dijalankan** dan belum ada
berkas paket nyata di PC pengembangan:

| Berkas | Isi |
|---|---|
| `cadiag_0.1.0-1_amd64.deb` | `/usr/bin/cadiag`, unit systemd, salinan unit + `install-service.sh`/`uninstall-service.sh` di `/usr/share/cadiag/packaging/`, README paket, lisensi; dependensi `libc6, libgcc-s1, libasound2 | libasound2t64` |
| `cadiag-0.1.0-1.x86_64.rpm` | Isi sama dengan DEB, lisensi di `/usr/share/licenses/cadiag/LICENSE`; `Requires: alsa-lib` + soname otomatis |
| `cadiag-desktop_0.1.0_amd64.deb` | Aplikasi desktop `/usr/bin/cadiag-desktop`, berkas `.desktop`, ikon; `libwebkit2gtk-4.1-0, libgtk-3-0, librsvg2-2, libasound2` |
| `cadiag-desktop-0.1.0-1.x86_64.rpm` | Sama (Tauri); `webkit2gtk4.1, gtk3, librsvg2, alsa-lib` |
| `cadiag-0.1.0-linux-x86_64.tar.gz` | Folder `cadiag-0.1.0-linux-x86_64/`: `cadiag`, `LICENSE`, `packaging/README.md`, `packaging/linux/cadiag-agent.service`, `install-service.sh`, `uninstall-service.sh` |

Pemasangan standar distro (belum dijalankan pada paket nyata):

```sh
sudo apt install ./cadiag_0.1.0-1_amd64.deb
sudo dnf install ./cadiag-0.1.0-1.x86_64.rpm
```

- Paket tidak membuat pengguna, tidak mengaktifkan, dan tidak menjalankan
  service. Setelah pemasangan, jalankan
  `sudo /usr/share/cadiag/packaging/install-service.sh`.
- Paket belum ditandatangani dan tidak diunggah ke rilis; workflow hanya
  mengunggah artefak `paket-linux`. Pemeriksaan isi/checksum/ukuran berjalan di
  CI lewat `scripts/cek-paket-linux.sh`.
- Pemasangan nyata (`dpkg -i`/`rpm -ivh`), uji service systemd, dan aplikasi
  desktop Linux tetap langkah pemilik di Ubuntu/Fedora (gerbang U6/U10).

### 10. Pemeriksaan cepat dan pemecahan masalah

| Gejala | Periksa |
|---|---|
| `agent status` keluar 10 `belum_terdaftar` | Belum ada `agent.json` di folder data; jalankan `agent enroll` dengan `--data-dir` yang sama dengan service |
| Service berhenti segera setelah MSI dipasang | Agen belum terdaftar; daftar dulu, lalu `Start-Service -Name CADiagAgent` |
| Server tidak terjangkau | Agen menyimpan pesan di `agent-antrean.json` (24 jam/50 MB) dan mencoba lagi dengan jeda acak maksimal 5 menit; periksa `cadiag agent run --once` untuk keluaran alasan |
| Token ditolak | Token sekali pakai (bawaan 1), berlaku 24 jam, atau sudah dicabut admin; buat token baru |
| Sensor/disk tidak tersedia | Jalankan `cadiag doctor --lang id` atau `cadiag sensors`; alasan dan tautan resmi PawnIO tampil bila relevan |
| Data tidak muncul di dashboard | Pastikan mesin terdaftar (token) dan snapshot terkirim; periksa detail PC dan audit admin |

Kode keluar `cadiag`: 0 sehat, 1 peringatan, 2 masalah, 3 butuh hak lebih,
4 butuh lisensi, 10 kesalahan program.

---

## English

### 1. Available packages

| Package | File | Contents |
|---|---|---|
| NSIS desktop | `CADiag_0.1.0_x64-setup.exe` | Desktop application (see `docs/PANDUAN-PENGGUNA.md`) |
| Silent agent MSI | `cadiag-agent-0.1.0-x64.msi` | `cadiag.exe` in `%ProgramFiles%\CADiag\Agent`, service `CADiagAgent` (`"<cadiag.exe>" agent run`, `LocalService` account, automatic start), data folder `%ProgramData%\CADiag\agent` with Administrators + LocalService ACL |
| CLI + console agent zip | `cadiag-0.1.0-windows-x64.zip` | `cadiag.exe`, `packaging/windows/install-service.ps1`, `uninstall-service.ps1`, `LICENSE`, `BACA-SAYA.txt` |

All three are **unsigned** (SmartScreen may warn), contain no driver or
WinRing0, and install nothing during the build. Real installation on a target
PC and actually running the service have not been tested (owner step U10).

### 2. Installing the agent on Windows

#### Option A — silent MSI (recommended for many PCs)

Run from an elevated prompt:

```powershell
msiexec /i cadiag-agent-0.1.0-x64.msi /qn
msiexec /i cadiag-agent-0.1.0-x64.msi /l*v install.log /qn   # with log
sc query CADiagAgent
```

- The MSI is `perMachine` x64, installs `cadiag.exe` to
  `%ProgramFiles%\CADiag\Agent`, registers service `CADiagAgent` with argument
  `agent run`, account `NT AUTHORITY\LocalService`, automatic start, and
  creates `%ProgramData%\CADiag\agent` for Administrators (full) and
  LocalService (modify) only.
- The service tries to start during installation. If the agent is not enrolled
  yet, `agent run` exits with code 10 (`belum_terdaftar`). Enrol first (section
  4), then run `Start-Service -Name CADiagAgent`.
- The MSI does **not** install `sc.exe failure` recovery actions and does
  **not** remove data on uninstall:
  `msiexec /x cadiag-agent-0.1.0-x64.msi /qn`
- For failure recovery (5 s / 30 s / 60 s) and data removal options, use the
  script in Option B.

#### Option B — PowerShell service script

From an elevated PowerShell:

```powershell
.\install-service.ps1 -BinaryPath .\cadiag.exe
# options: -DataDir <folder>   -NoStart
.\uninstall-service.ps1              # keeps agent data
.\uninstall-service.ps1 -RemoveData  # removes agent data
```

- Service: `CADiagAgent`, command `"<cadiag.exe>" agent run`, account
  `NT AUTHORITY\LocalService`, automatic start, restart on failure
  5 s / 30 s / 60 s.
- Data: `%ProgramData%\CADiag\agent` (Administrators full, LocalService
  modify; no other users). Config and key files inherit this folder ACL.

### 3. Installing the agent on Linux

The CI CLI/agent packages place the binary at `/usr/bin/cadiag` and the
systemd unit at `/usr/lib/systemd/system/cadiag-agent.service` (unit copy and
scripts also in `/usr/share/cadiag/packaging/`). **Packages do not enable or
start the service.** After installing the package (or from the tar.gz
archive), run as root:

```sh
sudo /usr/share/cadiag/packaging/install-service.sh
# or from tar.gz: sudo ./packaging/linux/install-service.sh --binary ./cadiag
# option: --no-start
sudo ./uninstall-service.sh          # keeps data and user
sudo ./uninstall-service.sh --purge  # removes data and user
```

- Unit: `cadiag-agent.service`; system user/group `cadiag-agent` is created by
  the script; data `/var/lib/cadiag/agent` (0700 owned by `cadiag-agent`; key
  and config 0600 via `UMask=0077`).
- Unit hardening: `NoNewPrivileges=yes`, empty `CapabilityBoundingSet`,
  `ProtectSystem=strict`, `ProtectHome=yes`, `ReadWritePaths=/var/lib/cadiag/agent`,
  `PrivateTmp=yes`, `PrivateDevices=no` (so disk probing stays possible),
  `RestrictAddressFamilies=AF_INET AF_INET6 AF_UNIX`,
  `SystemCallFilter=@system-service`.
- The service user is not root. Running `systemd-analyze verify` on the target
  machine has not been done on the development PC.

### 4. Enrolling the agent with the server (one-time token)

1. Ask the server admin to create an enrolment token in the dashboard
   (Settings → **Enrolment tokens**) or via `POST /api/enroll-tokens`. The
   token has the form `cad1.<64-hex fingerprint>.<secret>.<host:port>`, is
   valid for 24 hours, defaults to 1 use (maximum 100), and carries the
   server address and TLS fingerprint. The raw token is shown only once.
2. Enrol using the same data folder as the service:

```powershell
# Windows, elevated PowerShell (default data folder %ProgramData%\CADiag\agent)
& "$env:ProgramFiles\CADiag\Agent\cadiag.exe" agent enroll "<token>"
# or with an explicit data folder:
cadiag.exe agent enroll "<token>" --data-dir "$env:ProgramData\CADiag\agent"
```

```sh
# Linux, as the service user or before install-service.sh
sudo -u cadiag-agent /usr/bin/cadiag agent enroll "<token>"
```

3. Check the stored state:

```sh
cadiag agent status
cadiag agent status --data-dir <folder>
```

   `agent status` reports the stored configuration and exits **10** with
   `belum_terdaftar` when the data folder has no configuration yet.

4. Start the service. For tests/automation one cycle is available via
   `cadiag agent run --once`; plain console mode `cadiag agent run` keeps
   running until stopped.

Agent data (default folders Windows `%ProgramData%\CADiag\agent`, Linux
`/var/lib/cadiag/agent`; override with `--data-dir` or `CADIAG_AGENT_DIR`):

| File | Contents |
|---|---|
| `agent.json` | Server address, TLS fingerprint, agent ID, machine ID, interval (30–3600 seconds, default 300) |
| `agent.key` | Ed25519 private key seed; mode 0600 on Unix, follows data folder ACL on Windows |
| `agent-antrean.json` | Persistent 24-hour / 50 MB outgoing message queue |

### 5. How the agent connects securely

- All connections are initiated outbound by the agent; **the agent opens no
  inbound ports**.
- The agent matches the server TLS certificate fingerprint against the token
  fingerprint before sending data. A fake certificate is rejected even with a
  valid token.
- After the token, the agent creates an Ed25519 key pair (the private key never
  leaves the PC) and signs a server challenge. The server stores the public
  key on the agent row.
- When the server is unreachable, messages are held in the queue for up to 24
  hours or 50 MB (oldest evicted when full), resent with unique IDs, and the
  random reconnect backoff grows to at most 5 minutes.
- The current transport is HTTPS request/response with CDGP frames over TLS
  1.2/1.3 with fingerprint pinning; a full WebSocket (WSS) upgrade is not
  implemented yet (recorded as untested).
- Frames are limited to 5 MiB and only closed message types are accepted; the
  server rejects duplicate messages (409).

### 6. Closed commands (only five, no free-form text/path/URL)

The admin sends commands from the PC detail page in the dashboard or via
`POST /api/machines/{id}/commands` (admin + CSRF). The agent accepts only the
closed list below; other commands or extra fields (`text`, `path`, `url`,
`args`, `seconds` on commands that do not take it) are rejected before any
action.

| Command | Parameter | Current console agent behaviour |
|---|---|---|
| `RescanAll` | — | Triggers a new snapshot, sends it, acknowledges `ok` |
| `SmartRefresh` | — | Triggers a new snapshot, sends it, acknowledges `ok` |
| `SetInterval` | `seconds` 30–3600 | Stores the new interval, acknowledges `ok` |
| `CpuTestShort` | — (fixed 60 seconds) | Acknowledged `failed` — not executed by this console agent stage |
| `RamTestQuick` | — | Acknowledged `failed` — not executed by this console agent stage |

Before running a command the agent enforces its own safety limits
(Architecture section 5):

- CPU stress is refused when the temperature is already at the stop limit,
  when the battery is <30% without a charger, or when stress duration >60
  seconds with no temperature sensor;
- RAM test is refused when free RAM is ≤1 GiB;
- intervals outside 30–3600 seconds are refused.

Honest notes for this stage: the console agent does not read battery/charger
yet, so the battery rule is not enforced in the agent; unreadable RAM is
treated as 0 bytes so `RamTestQuick` is refused (fail closed). Accepted
commands print a bilingual local notification to **stderr** before running (no
OS toast yet), record a local audit entry **in memory** (not on disk), and are
acknowledged `rejected` when a safety limit fails (`failed` for other
refusals). Real stress/RAM execution from server commands is not wired yet
(FR-37).

### 7. Inventory, changes, and alerts on the server

- Every received snapshot is compared with the previous snapshot of the same
  machine. Always-moving values (sensors, disk temperature, power-on hours,
  instantaneous link speeds, battery power rate) are not changes; sections
  that failed to read (`unavailable`) are skipped so temporary read failures do
  not create false changes or removals.
- Real changes are stored in the `changes` table and shown on the dashboard PC
  detail page (`GET /api/machines/{id}/changes`, latest 500).
- Default B10 alerts are computed by the server (not the agent): Disk C/D free
  space ≤10%, maximum temperature ≥85 °C for 5 consecutive minutes, PC missing
  for 24 hours, and hardware changes. **These thresholds are design proposals**
  and can be changed by the admin in `alert_rules`. Delivery via dashboard,
  SMTP, and HTTPS webhook is configured by the admin (see the admin guide).

### 8. Technician (USB flashdisk) and Business (server) licences

- **Technician** is bound to one USB flashdisk by serial + VID + PID. Blank,
  whitespace, or common serials (for example `00000000`, `none`, `generic`, or
  all-identical characters) are rejected with a clear message. While the
  flashdisk is plugged in, Pro features are available on any PC; when it is
  removed, features stop after in-progress work is saved. User data is not
  deleted. USB serials can be cloned; this is an accepted small risk.
- **Business** is bound to one server with a 10, 50, or 200 PC limit according
  to the SKU (`CADIAG-BIZ10`, `CADIAG-BIZ50`, `CADIAG-BIZ200`). The admin
  installs the server licence file via the `CADIAG_LICENSE_FILE` variable.
  After the 14-day token expires or the licence is revoked, all data remains
  readable but only the 3 earliest PCs may update snapshots.
- **Status in this build:** flashdisk and server licence checks exist in the
  licence library (tested with synthetic keys and identities); physical
  flashdisk reading from the desktop/CLI and online GCC activation are not
  wired yet, and have not been tested with a real flashdisk or production key
  (gates U8/U9). Server licence operations are detailed in the admin guide.

### 9. Linux packages from CI

The CI workflow `.github/workflows/paket-linux.yml` builds packages on the
`ubuntu-22.04` runner (x86_64/amd64); it has **never run yet** and no real
package files exist on the development PC:

| File | Contents |
|---|---|
| `cadiag_0.1.0-1_amd64.deb` | `/usr/bin/cadiag`, systemd unit, unit copy + `install-service.sh`/`uninstall-service.sh` in `/usr/share/cadiag/packaging/`, package README, licence; depends `libc6, libgcc-s1, libasound2 | libasound2t64` |
| `cadiag-0.1.0-1.x86_64.rpm` | Same contents as DEB, licence in `/usr/share/licenses/cadiag/LICENSE`; `Requires: alsa-lib` + automatic sonames |
| `cadiag-desktop_0.1.0_amd64.deb` | Desktop app `/usr/bin/cadiag-desktop`, `.desktop` file, icons; `libwebkit2gtk-4.1-0, libgtk-3-0, librsvg2-2, libasound2` |
| `cadiag-desktop-0.1.0-1.x86_64.rpm` | Same (Tauri); `webkit2gtk4.1, gtk3, librsvg2, alsa-lib` |
| `cadiag-0.1.0-linux-x86_64.tar.gz` | Folder `cadiag-0.1.0-linux-x86_64/`: `cadiag`, `LICENSE`, `packaging/README.md`, `packaging/linux/cadiag-agent.service`, `install-service.sh`, `uninstall-service.sh` |

Standard distro installation (not yet run on real packages):

```sh
sudo apt install ./cadiag_0.1.0-1_amd64.deb
sudo dnf install ./cadiag-0.1.0-1.x86_64.rpm
```

- Packages create no user and do not enable or start the service. After
  installation run `sudo /usr/share/cadiag/packaging/install-service.sh`.
- Packages are unsigned and not uploaded to a release; the workflow only
  uploads the `paket-linux` artifact. Content/checksum/size checks run in CI via
  `scripts/cek-paket-linux.sh`.
- Real installation (`dpkg -i`/`rpm -ivh`), systemd service tests, and the Linux
  desktop app remain owner steps on Ubuntu/Fedora (gates U6/U10).

### 10. Quick checks and troubleshooting

| Symptom | Check |
|---|---|
| `agent status` exits 10 `belum_terdaftar` | No `agent.json` in the data folder; run `agent enroll` with the same `--data-dir` as the service |
| Service stops right after MSI install | Agent not enrolled yet; enrol first, then `Start-Service -Name CADiagAgent` |
| Server unreachable | Agent queues messages in `agent-antrean.json` (24 h/50 MB) and retries with random backoff up to 5 minutes; run `cadiag agent run --once` to see the reason |
| Token rejected | Token is single-use (default 1), valid 24 hours, or revoked by the admin; create a new token |
| Sensor/disk unavailable | Run `cadiag doctor --lang en` or `cadiag sensors`; the reason and official PawnIO link are shown where relevant |
| Data not showing in the dashboard | Ensure the machine is enrolled (token) and snapshots are sent; check the PC detail page and admin audit |

`cadiag` exit codes: 0 healthy, 1 warning, 2 problem, 3 needs more privilege,
4 licence required, 10 program error.

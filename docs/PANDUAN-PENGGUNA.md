# Panduan Pengguna CADiag / CADiag User Guide

Versi alat: 0.1.0 · Diperiksa: 2026-12-31

Dokumen ini ditulis untuk aplikasi desktop dan CLI CADiag terbuka (MIT) pada
versi 0.1.0. Setiap perintah dan jalur di bawah diperiksa terhadap biner nyata
`cadiag --help`, `cadiag <perintah> --help`, dan berkas aplikasi di repo ini.
Bila suatu fitur belum tersambung atau belum diuji, dokumen ini menyebutkannya
secara terbuka.

---

## Bahasa Indonesia

### 1. Pasang aplikasi desktop (Windows)

1. Jalankan `CADiag_0.1.0_x64-setup.exe` (paket NSIS, identitas aplikasi
   `com.fathforce.cadiag`, versi 0.1.0).
2. Pilih bahasa installer (English atau Indonesian). Sebagian pesan bawaan
   bundler Tauri masih berbahasa Inggris karena belum diterjemahkan.
3. Pemasangan berjalan dalam mode **currentUser** (untuk pengguna yang masuk,
   tanpa memasang untuk semua pengguna).
4. Paket **belum ditandatangani** (tanpa sertifikat penandatanganan kode), jadi
   Windows SmartScreen dapat menampilkan peringatan. Ini keadaan yang diketahui
   dan dicatat; belum ada tanda tangan rilis.
5. Bila WebView2 belum ada di PC, installer mengunduhnya dari jaringan
   (Windows 11 sudah menyertakannya).
6. Paket tidak berisi driver, tidak memasang WinRing0, dan tidak memasang
   layanan apa pun. Sensor Windows lanjutan (suhu paket CPU, throttling) hanya
   tersedia bila Anda memasang PawnIO sendiri secara opsional dari situs
   resminya; CADiag tidak membundel atau memasangnya.

> Pemasangan nyata di PC pengguna dan peringatan SmartScreen adalah langkah
> pemilik yang belum dijalankan pada PC pengembangan (lihat `docs/` bukti di
> repo rilis).

### 2. Layar utama dan membaca hasil

Setelah aplikasi terbuka, bilah judul menyediakan tombol tema (gelap/terang)
dan pilihan bahasa **ID / EN**. Navigasi utama berisi:

| Tombol | Isi |
|---|---|
| **Ringkasan** / *Overview* | Ringkasan sistem (CPU, RAM, papan/BIOS, GPU, disk, jaringan, OS), penilaian kesehatan A–D/? beserta temuan, panel sensor langsung yang diperbarui tiap 5 detik, dan rincian semua bagian snapshot |
| **Tes perangkat** / *Device tests* | Tes audio, keyboard, touchpad, dan kamera |
| **Inspeksi terpandu** / *Guided inspection* | Alur pemeriksaan berurutan cepat (rute `/inspeksi`) |

Cara membaca nilai:

- Setiap nilai membawa mutu **terukur** (*measured*), **dilaporkan**
  (*reported*), atau **perkiraan** (*estimated*) dan teks sumbernya.
- Nilai yang tidak terbaca ditulis **"tidak tersedia"** beserta alasannya,
  bukan 0 atau "sehat". Contoh: kipas dan tegangan di Windows tanpa PawnIO
  menyebut alasannya dan tautan situs resmi PawnIO.
- Penilaian kesehatan memakai nilai **A** (tidak ada temuan), **B** (perlu
  diperhatikan), **C** (perlu diperbaiki), **D** (risiko kehilangan data atau
  kerusakan), dan **?** (data utama kurang). Ambang aturan masih usulan
  rancangan dan belum dikalibrasi dengan data lapangan.

### 3. Inspeksi terpandu (7 langkah, target di bawah 5 menit)

Buka **Inspeksi terpandu**. Langkah berjalan berurutan:

1. **Ringkasan sistem & penilaian** — otomatis mengambil snapshot dan penilaian.
2. **Tes layar** — membuka rute `/tes-layar`; setelah selesai kembali ke alur.
3. **Tes audio** — tes kiri/kanan, sapuan, atau mikrofon dengan penilaian Anda.
4. **Tes keyboard** — tekan tombol; tombol yang dikenali disorot.
5. **Tes touchpad** — gerak, klik kiri/kanan, gulir, multi-sentuh/cubit.
6. **Tes kamera** — pratinjau di memori dengan izin yang dijelaskan lebih dulu.
7. **Stres CPU singkat** — otomatis 10 detik dengan batas aman suhu.

Ketentuan yang perlu diketahui:

- Setiap langkah dapat dilewati dengan salah satu alasan baku: *dilewati oleh
  pengguna*, *perangkat tidak ada*, *perangkat tidak didukung*, atau *tidak
  sempat dalam alur cepat*. Alasan selalu tampil di ringkasan akhir.
- Langkah manual mencatat penilaian Anda lewat tombol **Tandai lulus** /
  **Tandai gagal**; CADiag tidak mengarang hasil yang tidak bisa diukurnya
  (misalnya apakah suara terdengar dari speaker).
- Putusan **lulus/sehat** hanya bila semua langkah lulus. Bila ada langkah
  dilewati, putusannya **tidak lengkap** dan ditulis "dilewati tidak dihitung
  sehat". Bila ada yang gagal, putusannya **gagal**.
- Selama tes stres berjalan selalu ada tombol **Batalkan tes stres**; batas
  keselamatan mesin (berhenti pada 95 °C atau 5 °C di bawah batas CPU) tetap
  berlaku dan tidak bisa diubah dari layar.
- Inspeksi dapat dilanjutkan setelah aplikasi ditutup lalu dibuka lagi. Keadaan
  disimpan di `localStorage` peramban aplikasi dengan kunci `cadiag-inspeksi-v1`
  dan hanya berisi versi, indeks langkah, status, alasan lewati, dan ringkasan
  penilaian — tanpa identitas mesin, suara, gambar, atau ketikan.

### 4. Tes perangkat

- **Audio**: izin/penjelasan ditampilkan lebih dulu. Tersedia nada kiri/kanan
  440 Hz, sapuan 200→2000 Hz, dan mikrofon 3 detik. Suara selalu dimulai
  dengan hitung mundur 3 detik dan volume awal 30%; durasi perintah desktop
  dibatasi 1–10 detik. Suara hanya diproses di memori, tidak direkam ke disk.
- **Keyboard**: menampilkan tombol yang ditekan dan menyorot tombol yang
  dikenali (Esc, F1–F12, angka, huruf, modifier, panah); kode lain masuk daftar
  "Tombol lain".
- **Touchpad**: melacak gerak, klik kiri/kanan, gulir, pointer kedua, dan
  `ctrl+wheel` (cubit pada precision touchpad Windows). Perangkat non-presisi
  tidak dapat dibedakan dari mouse; status ditulis apa adanya.
- **Kamera**: meminta izin setelah menjelaskan tujuannya, menampilkan pratinjau
  di memori, berhenti saat Anda menghentikan atau keluar. Tidak ada perekaman
  atau unggahan; izin OS Windows tetap menjadi gerbang sebenarnya.

### 5. Tes layar penuh

Rute `/tes-layar` menampilkan peringatan fotosensitif dan kotak konfirmasi
lebih dulu, lalu 16 pola: 8 warna solid, 4 gradasi, 3 kebocoran cahaya, dan
1 pola gerak. Pilih monitor bila lebih dari satu. Tombol **Esc** selalu keluar
dari tes layar dan mengembalikan jendela ke mode biasa; panah kiri/kanan
mengganti pola. Pola digambar 1:1 tanpa zoom/transformasi. Defek fisik panel
(dead pixel, backlight bleed, ghosting) tetap penilaian mata Anda.

### 6. Pemakaian CLI

Binary `cadiag` menyediakan perintah berikut (semuanya menerima `--json` dan
`--lang id|en`):

```sh
cadiag summary                 # ringkasan CPU, RAM, board, GPU, OS
cadiag cpu                     # topologi, cache, fitur, frekuensi
cadiag ram                     # slot, kapasitas, kecepatan, perkiraan channel
cadiag gpu                     # GPU, monitor, EDID
cadiag storage                 # disk dan SMART (hanya baca)
cadiag battery                 # baterai dan daya
cadiag ports                   # port, perangkat, jaringan
cadiag sensors                 # suhu, kipas, tegangan
cadiag software                # aplikasi, driver, update tertunda
cadiag inspect                 # snapshot lengkap + penilaian kesehatan
cadiag test cpu --seconds 5    # stres CPU aman 1–60 detik; Enter/Ctrl+C batal
cadiag test audio              # hanya rencana + ketersediaan (tanpa suara)
cadiag test audio --play --mode left
cadiag license                 # status lisensi
cadiag tui                     # TUI CATUI layar penuh (butuh terminal)
cadiag tui --json --width 80 --height 24   # render offscreen
cadiag doctor                  # bagian mana yang terbaca / tidak tersedia
```

Kode keluar: **0** sehat, **1** ada peringatan (termasuk nilai `?`), **2** ada
masalah, **3** butuh hak lebih (misalnya DMI Linux tanpa root), **4** butuh
lisensi, **10** kesalahan program (termasuk argumen salah dan agen belum
terdaftar). Perintah paket Pro (`report`, `history`, `crash`, `verify-hw`,
`ai`, `test ram`, `test speed`) keluar **4** pada build terbuka ini karena tidak
memuat pemeriksaan lisensi Pro.

Tanpa hak administrator, CADiag tetap berjalan; bagian yang terkunci memberi
alasan (misalnya tabel DMI Linux hanya bisa dibaca root).

### 7. Laporan HTML / PDF (paket Pro)

Laporan inspeksi A4 adalah fitur paket **Pro** sesuai PRD:

- Laporan berupa satu berkas HTML mandiri ber-CSS tertanam, tanpa skrip dan
  tanpa aset eksternal; semua teks dinamis di-escape.
- Isinya: kop teks `CADiag` + nama toko/layanan dan teknisi opsional; ringkasan
  penilaian A–D/?; identitas unit dengan ID mesin tersamar; hasil tes (baterai,
  SMART per disk, uji RAM/stres bila ada); temuan beserta nilai sumber dan
  saran dua bahasa; daftar data yang tidak dinilai; catatan teknisi bebas.
  Serial, MAC, IP, dan nama PC tidak dicetak. Belum ada gambar logo resmi,
  sehingga kop memakai judul teks.
- PDF dibuat dengan mencetak HTML dari peramban (tidak ada mesin PDF sendiri),
  misalnya:
  `msedge --headless=new --no-pdf-header-footer --print-to-pdf=laporan.pdf laporan.html`
- **Status di build terbuka ini:** perintah `cadiag report` keluar 4 dan
  aplikasi desktop belum menampilkan tombol laporan; pembuat laporan Pro dan
  alat contohnya ada di paket berlisensi, tetapi penyambungan ke tombol
  desktop/CLI belum dikerjakan. Dokumentasi paket Pro memuat cara memakainya.

### 8. Lisensi: Free, Pro, Teknisi, Business, dan AI dengan kunci sendiri

| Paket | Harga lifetime | Terikat ke | Isi utama |
|---|---|---|---|
| Free | $0 | — | Semua informasi hardware, sensor, baterai, SMART ringkas, tes layar dan audio dasar, stres CPU 60 detik, ekspor JSON, server untuk 3 PC |
| Pro | $9.9 | 1 PC | Free + laporan HTML A4, stres sampai 30 menit, SMART lengkap, uji RAM panjang, riwayat lokal, analisa crash, cek kejanggalan, AI dengan kunci sendiri |
| Teknisi | $24.9 | 1 flashdisk | Semua Pro, di PC mana pun tempat flashdisk terpasang |
| Business 10 / 50 / 200 | $49 / $149 / $299 | 1 server | Server dan dashboard sampai 10/50/200 PC, peringatan, laporan armada, ekspor; PC server mendapat fitur Pro |

- Token lisensi GCC berlaku 14 hari secara baku lalu perlu disegarkan; setelah
  lewat, paket turun ke Free dan data tidak dikunci. Server Business perlu
  internet ke GCC sedikitnya sekali per 14 hari; PC klien tidak perlu.
- Flashdisk Teknisi tanpa serial atau dengan serial umum ditolak. Fitur
  Teknisi berhenti bila flashdisk dicabut, setelah pekerjaan yang sedang
  berjalan disimpan.
- **Status di build terbuka ini:** `cadiag license` melaporkan paket Free
  secara jujur dan keluar 0; perintah Pro keluar 4. Aktivasi/pembacaan lisensi
  dari desktop dan CLI belum tersambung pada build ini (belum diuji dengan
  kunci GCC nyata; lihat gerbang U8/U9).
- **AI dengan kunci sendiri (BYOK)**: penyedia yang direncanakan Anthropic,
  OpenAI, Gemini, dan alamat kompatibel OpenAI termasuk Ollama. Kunci API
  disimpan di keyring OS, bukan di berkas konfigurasi; pengguna melihat isi
  kiriman yang sudah disamarkan (serial, MAC, IP, nama PC dibuang) sebelum
  pengiriman pertama; nama model diisi pengguna atau diambil dari penyedia;
  AI tidak pernah menentukan nilai kesehatan. **Status:** modul AI Pro sudah ada
  sebagai pustaka, tetapi panel/layar AI belum tersambung ke desktop dan
  perintah `cadiag ai` keluar 4; panggilan ke penyedia nyata belum diuji.

### 9. Privasi

CADiag mengumpulkan hardware, sensor, software terpasang, versi OS, dan nama
PC (pada agen armada). CADiag tidak mengumpulkan isi/nama berkas, riwayat
peramban, ketikan, tangkapan layar, product key, sandi, atau nama pengguna.
Suara mikrofon dan gambar kamera hanya diproses di memori. Tidak ada telemetri
ke Fathforce; sambungan internet hanya untuk lisensi, AI yang Anda atur, dan
email/webhook yang diatur admin server.

### 10. Batasan yang diketahui

- Paket Windows belum ditandatangani; pemasangan, jalan aplikasi, dan
  SmartScreen belum diuji di PC bersih.
- Nilai `reason`/`source` dari probe masih berbahasa Indonesia walau bahasa
  antarmuka dipilih Inggris (label dan tombol UI sudah dua bahasa).
- Sensor Windows tanpa PawnIO terbatas: suhu ACPI berlabel "bukan pengganti
  suhu CPU", suhu GPU NVIDIA lewat NVML; kipas, tegangan, throttling, dan GPU
  AMD/Intel "tidak tersedia" dengan alasan.
- Laporan HTML/PDF, riwayat, analisa crash, cek kejanggalan, AI, dan uji
  RAM/kecepatan belum tersambung ke desktop/CLI; perintah CLI-nya keluar 4.
- Linux dan macOS: desktop hanya dibangun/diuji di Windows; paket Linux dibuat
  CI dan pemasangannya belum dijalankan.

---

## English

### 1. Install the desktop application (Windows)

1. Run `CADiag_0.1.0_x64-setup.exe` (NSIS package, application identifier
   `com.fathforce.cadiag`, version 0.1.0).
2. Choose the installer language (English or Indonesian). Some built-in Tauri
   bundler messages are still English because they have not been translated.
3. Installation runs in **currentUser** mode (for the signed-in user, not for
   all users).
4. The package is **not code-signed**, so Windows SmartScreen may show a
   warning. This is known and recorded; there is no release signature yet.
5. If WebView2 is missing on the PC, the installer downloads it from the
   network (Windows 11 ships it).
6. The package contains no driver, installs no WinRing0, and installs no
   service. Advanced Windows sensors (CPU package temperature, throttling) are
   available only if you optionally install PawnIO yourself from its official
   site; CADiag does not bundle or install it.

> Real installation on a target PC and the SmartScreen warning are owner steps
> that have not been run on the development PC (see the evidence in the
> release repository).

### 2. Main screen and reading results

The title bar offers a theme toggle (dark/light) and the **ID / EN** language
switch. The main navigation contains:

| Button | Content |
|---|---|
| **Overview** | System summary (CPU, RAM, board/BIOS, GPU, disk, network, OS), A–D/? health rating with findings, live sensor panel refreshed every 5 seconds, and details of every snapshot section |
| **Device tests** | Audio, keyboard, touchpad, and camera tests |
| **Guided inspection** | Fast ordered inspection flow (route `/inspeksi`) |

How to read values:

- Every value carries a quality: **measured** (`terukur`), **reported**
  (`dilaporkan`), or **estimated** (`perkiraan`), plus its source text.
- An unreadable value is shown as **"not available"** (`tidak tersedia`) with a
  reason, never as 0 or "healthy". On Windows without PawnIO, fan and voltage
  entries state the reason and the official PawnIO link.
- The health rating uses **A** (no findings), **B** (worth attention),
  **C** (needs repair), **D** (risk of data loss or damage), and **?** (main
  data missing). Rule thresholds are still design proposals and have not been
  calibrated against field data.

### 3. Guided inspection (7 steps, target under 5 minutes)

Open **Guided inspection**. Steps run in order:

1. **System summary & assessment** — automatically takes a snapshot and rating.
2. **Screen test** — opens `/tes-layar`; returns to the flow when finished.
3. **Audio test** — left/right tone, sweep, or microphone, with your verdict.
4. **Keyboard test** — press keys; recognised keys are highlighted.
5. **Touchpad test** — move, left/right click, scroll, multi-touch/pinch.
6. **Camera test** — in-memory preview after permission is explained.
7. **Short CPU stress** — automatic 10 seconds with the safe temperature stop.

Rules to know:

- Every step can be skipped with one of four standard reasons: *skipped by the
  user*, *device not present*, *device not supported*, or *no time in the
  quick flow*. The reason always appears in the final summary.
- Manual steps record your verdict through **Mark passed** / **Mark failed**;
  CADiag never invents results it cannot measure (for example whether sound is
  audible from the speakers).
- The verdict is **passed/healthy** only if every step passed. If any step was
  skipped the verdict is **incomplete** and explicitly says "skipped steps are
  not counted as healthy". Any failed step makes the verdict **failed**.
- While the stress test runs, a **Cancel stress test** button is always shown;
  the engine safety limits (stop at 95 °C or 5 °C below the CPU limit) still
  apply and cannot be changed from the screen.
- Inspection resumes after the application is closed and reopened. State is
  kept in the application webview `localStorage` under `cadiag-inspeksi-v1`
  and holds only version, step index, statuses, skip reasons, and rating
  summary — no machine identity, audio, pictures, or keystrokes.

### 4. Device tests

- **Audio**: permission/explanation is shown first. Left/right 440 Hz tone, a
  200→2000 Hz sweep, and a 3-second microphone test are available. Sound always
  starts with a 3-second countdown at 30% initial volume; the desktop command
  duration is limited to 1–10 seconds. Audio is processed in memory only and
  is never written to disk.
- **Keyboard**: shows pressed keys and highlights recognised keys (Esc,
  F1–F12, digits, letters, modifiers, arrows); other codes go to "Other keys".
- **Touchpad**: tracks movement, left/right click, wheel, second pointer, and
  `ctrl+wheel` (pinch on a Windows precision touchpad). Non-precision devices
  cannot be distinguished from a mouse; the status says so honestly.
- **Camera**: asks for permission after explaining the purpose, shows an
  in-memory preview, and stops when you stop or leave. Nothing is recorded or
  uploaded; the Windows OS privacy setting remains the real gate.

### 5. Full screen test

Route `/tes-layar` first shows a photosensitivity warning and a confirmation
box, then 16 patterns: 8 solid colours, 4 gradients, 3 light-leak tests, and
1 motion pattern. Pick a monitor when more than one exists. **Esc** always
exits the screen test and restores the window; left/right arrows change the
pattern. Patterns are drawn 1:1 without zoom/transform. Physical panel defects
(dead pixels, backlight bleed, ghosting) remain your own visual judgement.

### 6. CLI usage

The `cadiag` binary provides these commands (all accept `--json` and
`--lang id|en`):

```sh
cadiag summary                 # CPU, RAM, board, GPU, OS summary
cadiag cpu                     # topology, cache, features, frequency
cadiag ram                     # slots, capacity, speed, channel estimate
cadiag gpu                     # GPU, monitors, EDID
cadiag storage                 # disks and SMART (read-only)
cadiag battery                 # battery and power
cadiag ports                   # ports, devices, network
cadiag sensors                 # temperature, fan, voltage
cadiag software                # applications, drivers, pending updates
cadiag inspect                 # full snapshot + health assessment
cadiag test cpu --seconds 5    # safe CPU stress 1–60 s; Enter/Ctrl+C cancels
cadiag test audio              # plan + availability only (no sound)
cadiag test audio --play --mode left
cadiag license                 # licence status
cadiag tui                     # full-screen CATUI TUI (needs a terminal)
cadiag tui --json --width 80 --height 24   # offscreen render
cadiag doctor                  # which sections are readable / unavailable
```

Exit codes: **0** healthy, **1** warning (including rating `?`), **2** problem,
**3** needs more privilege (for example Linux DMI without root), **4** licence
required, **10** program error (including bad arguments and agent not
enrolled). Pro-tier commands (`report`, `history`, `crash`, `verify-hw`, `ai`,
`test ram`, `test speed`) exit **4** in this open build because it contains no
Pro licence check.

Without administrator rights CADiag still runs; locked sections give a reason
(for example Linux DMI tables are root-only).

### 7. HTML / PDF report (Pro tier)

The A4 inspection report is a **Pro** feature according to the PRD:

- The report is a single self-contained HTML file with inline CSS, no scripts,
  and no external assets; all dynamic text is escaped.
- Contents: text header `CADiag` plus optional shop/service and technician
  names; A–D/? rating summary; unit identity with a masked machine ID; test
  results (battery, SMART per disk, RAM/stress tests when present); findings
  with source values and bilingual advice; list of unassessed data; free-form
  technician notes. Serial numbers, MACs, IPs, and the PC name are not printed.
  There is no official logo image yet, so the header uses text.
- PDF is produced by printing the HTML from a browser (there is no built-in
  PDF engine), for example:
  `msedge --headless=new --no-pdf-header-footer --print-to-pdf=laporan.pdf laporan.html`
- **Status in this open build:** `cadiag report` exits 4 and the desktop app
  has no report button yet; the Pro report generator and its example tool live
  in the licensed package, but they are not wired to the desktop window/CLI
  yet. The Pro package documentation explains how to use it.

### 8. Licences: Free, Pro, Technician, Business, and bring-your-own-key AI

| Tier | Lifetime price | Bound to | Main contents |
|---|---|---|---|
| Free | $0 | — | All hardware information, sensors, battery, summary SMART, basic screen and audio tests, 60-second CPU stress, JSON export, server for 3 PCs |
| Pro | $9.9 | 1 PC | Free + A4 HTML report, stress up to 30 minutes, full SMART, long RAM test, local history, crash analysis, anomaly check, AI with your own key |
| Technician | $24.9 | 1 USB flashdisk | All Pro features, on any PC where the flashdisk is plugged in |
| Business 10 / 50 / 200 | $49 / $149 / $299 | 1 server | Server and dashboard for up to 10/50/200 PCs, alerts, fleet reports, exports; the server PC gets Pro features |

- GCC licence tokens are valid for 14 days by default and then need a refresh;
  after expiry the tier drops to Free and data is not locked. A Business server
  needs internet access to GCC at least once every 14 days; client PCs do not.
- A Technician flashdisk without a serial or with a common serial is rejected.
  Technician features stop when the flashdisk is removed, after in-progress
  work is saved.
- **Status in this open build:** `cadiag license` truthfully reports the Free
  tier and exits 0; Pro commands exit 4. Licence activation/reading from the
  desktop and CLI is not wired in this build yet (not tested with a real GCC
  key; see owner gates U8/U9).
- **Bring-your-own-key AI (BYOK)**: planned providers are Anthropic, OpenAI,
  Gemini, and OpenAI-compatible endpoints including Ollama. The API key is
  stored in the OS keyring, not in a config file; the user sees the sanitised
  payload (serial, MAC, IP, PC name removed) before the first send; the model
  name is entered by the user or fetched from the provider; AI never decides
  the health rating. **Status:** the Pro AI module exists as a library, but the
  AI panel/screen is not wired to the desktop and `cadiag ai` exits 4; calls to
  real providers have not been tested.

### 9. Privacy

CADiag collects hardware, sensors, installed software, OS version, and the PC
name (for the fleet agent). CADiag does not collect file contents or names,
browser history, keystrokes, screenshots, product keys, passwords, or user
names. Microphone audio and camera images are processed in memory only. There
is no telemetry to Fathforce; internet connections are only for licences, AI
that you configure, and email/webhooks configured by the server admin.

### 10. Known limitations

- Windows packages are unsigned; installation, app launch, and SmartScreen have
  not been tested on a clean PC.
- Probe `reason`/`source` strings remain Indonesian even when the UI language
  is English (UI labels and buttons are bilingual).
- Windows sensors without PawnIO are limited: ACPI temperatures are labelled
  "not a CPU temperature substitute", NVIDIA GPU temperature comes via NVML;
  fans, voltages, throttling, and AMD/Intel GPUs are "not available" with a
  reason.
- HTML/PDF report, history, crash analysis, anomaly checks, AI, and RAM/speed
  tests are not wired to the desktop/CLI yet; their CLI commands exit 4.
- Linux and macOS: the desktop was built/tested on Windows only; Linux packages
  are produced by CI and their installation has not been run yet.

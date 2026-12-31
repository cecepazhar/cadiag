# Lisensi Pihak Ketiga

Daftar dependensi pihak ketiga ruang kerja `cadiag`. Setiap dependensi yang
masuk lewat `Cargo.toml` wajib punya satu baris di tabel ini dengan nama,
versi, dan lisensi yang sama dengan metadata Cargo. Kode dan data GPL tidak
boleh dipakai.

Diperiksa otomatis oleh `node scripts/cek-lisensi.mjs` (lihat
`.github/workflows/ci.yml`).

### Data pihak ketiga (bukan dependensi Cargo)

Modul resmi PawnIO berlisensi LGPL-2.1-or-later (kode dan data LGPL, bukan
GPL); ia hanya data yang dimuat ke driver PawnIO milik pengguna secara
opsional, tidak ditautkan ke CADiag, dan disimpan apa adanya beserta teks
lisensinya.

| Nama | Versi | Lisensi | Dipakai oleh |
|---|---|---|---|
| PawnIO.Modules IntelMSR | 0.2.12 | LGPL-2.1-or-later | cadiag-sensors (modul opsional, tidak ditautkan; `crates/cadiag-sensors/assets/pawnio/`) |

### Dependensi Cargo

| Nama | Versi | Lisensi | Dipakai oleh |
|---|---|---|---|
| anstyle | 1.0.15 | MIT OR Apache-2.0 | clap_builder |
| clap | 4.6.10 | MIT OR Apache-2.0 | cadiag-cli |
| clap_builder | 4.6.10 | MIT OR Apache-2.0 | clap |
| clap_lex | 1.1.2 | MIT OR Apache-2.0 | clap_builder |
| itoa | 1.0.19 | MIT OR Apache-2.0 | serde_json (dev, cadiag-model) |
| memchr | 2.8.4 | Unlicense OR MIT | serde_json (dev, cadiag-model) |
| proc-macro2 | 1.0.113 | MIT OR Apache-2.0 | serde_derive |
| quote | 1.0.47 | MIT OR Apache-2.0 | serde_derive |
| serde | 1.0.230 | MIT OR Apache-2.0 | cadiag-model, cadiag-rules, cadiag-cli |
| serde_core | 1.0.230 | MIT OR Apache-2.0 | serde, serde_json |
| serde_derive | 1.0.230 | MIT OR Apache-2.0 | serde (fitur derive) |
| serde_json | 1.0.157 | MIT OR Apache-2.0 | cadiag-cli; uji cadiag-model, cadiag-rules (dev) |
| strsim | 0.11.1 | MIT | clap (suggestions) |
| syn | 3.0.12 | MIT OR Apache-2.0 | serde_derive |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | proc-macro2 |
| zmij | 1.0.23 | MIT | serde_json |

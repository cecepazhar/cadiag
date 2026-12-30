# CADiag

Hardware diagnostics for Windows and Linux. In development.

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

## Pemeriksaan

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
node scripts/cek-lisensi.mjs
node --test scripts/cek-lisensi.test.mjs
```

Lint `unwrap_used`, `expect_used`, dan `indexing_slicing` ditolak lewat
`[workspace.lints.clippy]`. CI menjalankan pemeriksaan yang sama di Windows dan
Linux pada setiap push ke `main`.

## Lisensi

MIT, lihat `LICENSE`. Dependensi pihak ketiga dicatat di
`LICENSES-THIRD-PARTY.md` dan diperiksa otomatis.

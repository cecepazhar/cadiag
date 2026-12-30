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

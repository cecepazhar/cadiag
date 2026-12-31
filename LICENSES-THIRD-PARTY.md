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
| adler2 | 2.0.1 | 0BSD OR MIT OR Apache-2.0 | miniz_oxide (lewat flate2) |
| allocator-api2 | 0.2.22 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| alsa-sys | 0.4.0 | MIT | alsa |
| alsa | 0.11.0 | Apache-2.0/MIT | cpal |
| anstyle | 1.0.15 | MIT OR Apache-2.0 | clap_builder |
| autocfg | 1.5.2 | Apache-2.0 OR MIT | cadiag |
| base64ct | 1.8.3 | Apache-2.0 OR MIT | cadiag (tidak langsung) |
| bitflags | 2.13.4 | MIT OR Apache-2.0 | cadiag |
| block-buffer | 0.10.4 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| block2 | 0.6.2 | MIT | objc2-core-foundation, objc2-foundation |
| bumpalo | 3.20.4 | MIT OR Apache-2.0 | wasm-bindgen-macro-support |
| bytes | 1.12.2 | MIT | cadiag |
| cassowary | 0.3.0 | MIT / Apache-2.0 | cadiag (tidak langsung) |
| castaway | 0.2.4 | MIT | cadiag (tidak langsung) |
| catui | 0.1.0 | MIT OR Apache-2.0 | cadiag-cli |
| cc | 1.16.0 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| cesu8 | 1.1.0 | Apache-2.0/MIT | jni |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 | crc32fast (lewat flate2) |
| clap_builder | 4.6.10 | MIT OR Apache-2.0 | clap |
| clap_lex | 1.1.2 | MIT OR Apache-2.0 | clap_builder |
| clap | 4.6.10 | MIT OR Apache-2.0 | cadiag-cli |
| combine | 4.6.10 | MIT | jni |
| compact_str | 0.8.2 | MIT | cadiag (tidak langsung) |
| const-oid | 0.9.6 | Apache-2.0 OR MIT | cadiag (tidak langsung) |
| coreaudio-rs | 0.14.2 | MIT/Apache-2.0 | cpal |
| cpal | 0.17.3 | Apache-2.0 | cadiag-tests |
| cpufeatures | 0.2.17 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| crc32fast | 1.5.6 | MIT OR Apache-2.0 | flate2 |
| crossterm_winapi | 0.9.1 | MIT | cadiag (tidak langsung) |
| crossterm | 0.28.1 | MIT | cadiag (tidak langsung) |
| crypto-common | 0.1.7 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| curve25519-dalek-derive | 0.1.1 | MIT/Apache-2.0 | cadiag (tidak langsung) |
| curve25519-dalek | 4.1.4 | BSD-3-Clause | cadiag (tidak langsung) |
| darling_core | 0.24.1 | MIT | cadiag (tidak langsung) |
| darling_macro | 0.24.1 | MIT | cadiag (tidak langsung) |
| darling | 0.24.1 | MIT | cadiag (tidak langsung) |
| dasp_sample | 0.11.0 | MIT OR Apache-2.0 | cpal |
| der | 0.7.10 | Apache-2.0 OR MIT | cadiag (tidak langsung) |
| digest | 0.10.7 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| dispatch2 | 0.3.1 | Zlib OR Apache-2.0 OR MIT | objc2-core-audio, objc2-core-foundation |
| ed25519-dalek | 2.2.0 | BSD-3-Clause | cadiag (tidak langsung) |
| ed25519 | 2.2.3 | Apache-2.0 OR MIT | cadiag (tidak langsung) |
| either | 1.19.0 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| equivalent | 1.0.3 | Apache-2.0 OR MIT | cadiag |
| errno | 0.3.15 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| fiat-crypto | 0.2.9 | MIT OR Apache-2.0 OR BSD-1-Clause | cadiag (tidak langsung) |
| find-msvc-tools | 0.1.18 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| flate2 | 1.1.11 | MIT OR Apache-2.0 | cadiag-proto |
| foldhash | 0.1.5 | Zlib | cadiag (tidak langsung) |
| futures-core | 0.3.34 | MIT OR Apache-2.0 | cadiag |
| futures-task | 0.3.34 | MIT OR Apache-2.0 | cadiag |
| futures-util | 0.3.34 | MIT OR Apache-2.0 | cadiag |
| generic-array | 0.14.7 | MIT | cadiag (tidak langsung) |
| getrandom | 0.2.17 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| hashbrown | 0.15.5 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| hashbrown | 0.17.2 | MIT OR Apache-2.0 | cadiag |
| heck | 0.5.0 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| ident_case | 1.0.1 | MIT/Apache-2.0 | cadiag (tidak langsung) |
| indexmap | 2.15.0 | Apache-2.0 OR MIT | cadiag |
| indoc | 2.0.9 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| instability | 0.3.14 | MIT | cadiag (tidak langsung) |
| itertools | 0.13.0 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| itoa | 1.0.19 | MIT OR Apache-2.0 | serde_json (cadiag-proto, cadiag-cli; dev cadiag-model) |
| jni-sys-macros | 0.4.1 | MIT OR Apache-2.0 | jni-sys |
| jni-sys | 0.3.1 | MIT OR Apache-2.0 | jni, ndk, ndk-sys |
| jni-sys | 0.4.1 | MIT OR Apache-2.0 | jni-sys |
| jni | 0.21.1 | MIT/Apache-2.0 | cpal |
| js-sys | 0.3.109 | MIT OR Apache-2.0 | cpal, wasm-bindgen-futures, web-sys |
| libc | 0.2.192 | MIT OR Apache-2.0 | cadiag |
| linux-raw-sys | 0.4.15 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | cadiag (tidak langsung) |
| lock_api | 0.4.14 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| log | 0.4.35 | MIT OR Apache-2.0 | cadiag |
| lru | 0.12.5 | MIT | cadiag (tidak langsung) |
| mach2 | 0.5.0 | BSD-2-Clause OR MIT OR Apache-2.0 | cpal |
| memchr | 2.8.4 | Unlicense OR MIT | serde_json (cadiag-proto, cadiag-cli; dev cadiag-model) |
| miniz_oxide | 0.9.1 | MIT OR Zlib OR Apache-2.0 | flate2 |
| mio | 1.2.6 | MIT | cadiag (tidak langsung) |
| ndk-context | 0.1.1 | MIT OR Apache-2.0 | cpal |
| ndk-sys | 0.6.0+11769913 | MIT OR Apache-2.0 | ndk |
| ndk | 0.9.0 | MIT OR Apache-2.0 | cpal |
| num_enum_derive | 0.7.7 | BSD-3-Clause OR MIT OR Apache-2.0 | num_enum |
| num_enum | 0.7.7 | BSD-3-Clause OR MIT OR Apache-2.0 | ndk |
| num-derive | 0.4.2 | MIT OR Apache-2.0 | cpal |
| num-traits | 0.2.19 | MIT OR Apache-2.0 | cpal |
| objc2-audio-toolbox | 0.3.2 | Zlib OR Apache-2.0 OR MIT | coreaudio-rs, cpal |
| objc2-avf-audio | 0.3.2 | Zlib OR Apache-2.0 OR MIT | cpal |
| objc2-core-audio-types | 0.3.2 | Zlib OR Apache-2.0 OR MIT | coreaudio-rs, cpal, objc2-audio-toolbox, objc2-core-audio |
| objc2-core-audio | 0.3.2 | Zlib OR Apache-2.0 OR MIT | coreaudio-rs, cpal, objc2-audio-toolbox |
| objc2-core-foundation | 0.3.2 | Zlib OR Apache-2.0 OR MIT | coreaudio-rs, cpal, objc2-audio-toolbox, objc2-core-audio, objc2-foundation |
| objc2-encode | 4.1.0 | MIT | objc2 |
| objc2-foundation | 0.3.2 | MIT | cpal, objc2-audio-toolbox, objc2-avf-audio, objc2-core-audio |
| objc2 | 0.6.5 | MIT | block2, cpal, dispatch2, objc2-audio-toolbox, objc2-avf-audio, objc2-core-audio, objc2-core-audio-types, objc2-core-foundation, objc2-foundation |
| once_cell | 1.21.4 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| parking_lot_core | 0.9.12 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| parking_lot | 0.12.5 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| paste | 1.0.15 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| pin-project-lite | 0.2.19 | Apache-2.0 OR MIT | cadiag |
| pkcs8 | 0.10.2 | Apache-2.0 OR MIT | cadiag (tidak langsung) |
| pkg-config | 0.3.34 | MIT OR Apache-2.0 | cadiag |
| proc-macro-crate | 3.5.0 | MIT OR Apache-2.0 | cadiag |
| proc-macro2 | 1.0.113 | MIT OR Apache-2.0 | serde_derive |
| quote | 1.0.47 | MIT OR Apache-2.0 | serde_derive |
| rand_core | 0.6.4 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| ratatui | 0.29.0 | MIT | cadiag (tidak langsung) |
| redox_syscall | 0.5.18 | MIT | cadiag (tidak langsung) |
| ring | 0.17.14 | Apache-2.0 AND ISC | cadiag (tidak langsung) |
| rustc_version | 0.4.1 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| rustix | 0.38.44 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | cadiag (tidak langsung) |
| rustls-pki-types | 1.16.0 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| rustls-webpki | 0.103.17 | ISC | cadiag (tidak langsung) |
| rustls | 0.23.49 | Apache-2.0 OR ISC OR MIT | cadiag (tidak langsung) |
| rustversion | 1.0.23 | MIT OR Apache-2.0 | num_enum, wasm-bindgen |
| ryu | 1.0.23 | Apache-2.0 OR BSL-1.0 | cadiag (tidak langsung) |
| same-file | 1.0.6 | Unlicense/MIT | cadiag |
| scopeguard | 1.2.0 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| semver | 1.0.28 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| serde_core | 1.0.230 | MIT OR Apache-2.0 | serde, serde_json |
| serde_derive | 1.0.230 | MIT OR Apache-2.0 | serde (fitur derive) |
| serde_json | 1.0.157 | MIT OR Apache-2.0 | cadiag-proto, cadiag-cli, cadiag-rules; uji cadiag-model |
| serde | 1.0.230 | MIT OR Apache-2.0 | cadiag-model, cadiag-rules, cadiag-cli |
| sha2 | 0.10.9 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| shlex | 2.0.1 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| signal-hook-mio | 0.2.5 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| signal-hook-registry | 1.4.9 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| signal-hook | 0.3.18 | Apache-2.0/MIT | cadiag (tidak langsung) |
| signature | 2.2.0 | Apache-2.0 OR MIT | cadiag (tidak langsung) |
| simd-adler32 | 0.3.10 | MIT | miniz_oxide (lewat flate2) |
| slab | 0.4.12 | MIT | cadiag |
| smallvec | 1.16.7 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| spki | 0.7.3 | Apache-2.0 OR MIT | cadiag (tidak langsung) |
| static_assertions | 1.1.0 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| strsim | 0.11.1 | MIT | clap (suggestions) |
| strum_macros | 0.26.4 | MIT | cadiag (tidak langsung) |
| strum | 0.26.3 | MIT | cadiag (tidak langsung) |
| subtle | 2.6.1 | BSD-3-Clause | cadiag (tidak langsung) |
| syn | 2.0.119 | MIT OR Apache-2.0 | ts-rs-macros |
| syn | 3.0.12 | MIT OR Apache-2.0 | serde_derive |
| termcolor | 1.4.1 | Unlicense OR MIT | ts-rs-macros |
| thiserror-impl | 1.0.69 | MIT OR Apache-2.0 | thiserror |
| thiserror-impl | 2.0.27 | MIT OR Apache-2.0 | ts-rs / thiserror |
| thiserror | 1.0.69 | MIT OR Apache-2.0 | jni, ndk |
| thiserror | 2.0.27 | MIT OR Apache-2.0 | ts-rs |
| tokio | 1.55.1 | MIT | cadiag |
| toml_datetime | 1.1.3+spec-1.1.0 | MIT OR Apache-2.0 | cadiag |
| toml_edit | 0.25.22+spec-1.1.0 | MIT OR Apache-2.0 | cadiag |
| toml_parser | 1.1.7+spec-1.1.0 | MIT OR Apache-2.0 | cadiag |
| ts-rs-macros | 12.0.1 | MIT | ts-rs |
| ts-rs | 12.0.1 | MIT | cadiag-model (fitur ts), cadiag-rules (fitur ts), cadiag-bindings |
| typenum | 1.20.1 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | proc-macro2 |
| unicode-segmentation | 1.14.0 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| unicode-truncate | 1.1.0 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| unicode-width | 0.1.14 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| unicode-width | 0.2.0 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| untrusted | 0.9.0 | ISC | cadiag (tidak langsung) |
| version_check | 0.9.5 | MIT/Apache-2.0 | cadiag (tidak langsung) |
| walkdir | 2.5.1 | Unlicense/MIT | cadiag |
| wasi | 0.11.1+wasi-snapshot-preview1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | cadiag (tidak langsung) |
| wasm-bindgen-futures | 0.4.82 | MIT OR Apache-2.0 | cpal |
| wasm-bindgen-macro-support | 0.2.132 | MIT OR Apache-2.0 | wasm-bindgen-macro |
| wasm-bindgen-macro | 0.2.132 | MIT OR Apache-2.0 | wasm-bindgen |
| wasm-bindgen-shared | 0.2.132 | MIT OR Apache-2.0 | wasm-bindgen, wasm-bindgen-macro-support |
| wasm-bindgen | 0.2.132 | MIT OR Apache-2.0 | cpal, js-sys, wasm-bindgen-futures, web-sys |
| web-sys | 0.3.109 | MIT OR Apache-2.0 | cpal |
| winapi-i686-pc-windows-gnu | 0.4.0 | MIT/Apache-2.0 | cadiag (tidak langsung) |
| winapi-util | 0.1.11 | Unlicense OR MIT | termcolor (Windows) |
| winapi-x86_64-pc-windows-gnu | 0.4.0 | MIT/Apache-2.0 | cadiag (tidak langsung) |
| winapi | 0.3.9 | MIT/Apache-2.0 | cadiag (tidak langsung) |
| windows_aarch64_gnullvm | 0.42.2 | MIT OR Apache-2.0 | windows-targets |
| windows_aarch64_gnullvm | 0.52.6 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| windows_aarch64_msvc | 0.42.2 | MIT OR Apache-2.0 | windows-targets |
| windows_aarch64_msvc | 0.52.6 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| windows_i686_gnu | 0.42.2 | MIT OR Apache-2.0 | windows-targets |
| windows_i686_gnu | 0.52.6 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| windows_i686_gnullvm | 0.52.6 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| windows_i686_msvc | 0.42.2 | MIT OR Apache-2.0 | windows-targets |
| windows_i686_msvc | 0.52.6 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| windows_x86_64_gnu | 0.42.2 | MIT OR Apache-2.0 | windows-targets |
| windows_x86_64_gnu | 0.52.6 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| windows_x86_64_gnullvm | 0.42.2 | MIT OR Apache-2.0 | windows-targets |
| windows_x86_64_gnullvm | 0.52.6 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| windows_x86_64_msvc | 0.42.2 | MIT OR Apache-2.0 | windows-targets |
| windows_x86_64_msvc | 0.52.6 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| windows-collections | 0.3.2 | MIT OR Apache-2.0 | cadiag |
| windows-core | 0.62.2 | MIT OR Apache-2.0 | cadiag |
| windows-future | 0.3.2 | MIT OR Apache-2.0 | cadiag |
| windows-implement | 0.60.2 | MIT OR Apache-2.0 | cadiag |
| windows-interface | 0.59.3 | MIT OR Apache-2.0 | cadiag |
| windows-link | 0.2.1 | MIT OR Apache-2.0 | windows-sys |
| windows-numerics | 0.3.1 | MIT OR Apache-2.0 | cadiag |
| windows-result | 0.4.1 | MIT OR Apache-2.0 | cadiag |
| windows-strings | 0.5.1 | MIT OR Apache-2.0 | cadiag |
| windows-sys | 0.45.0 | MIT OR Apache-2.0 | jni |
| windows-sys | 0.52.0 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| windows-sys | 0.59.0 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| windows-sys | 0.61.2 | MIT OR Apache-2.0 | winapi-util (Windows) |
| windows-targets | 0.42.2 | MIT OR Apache-2.0 | windows-sys |
| windows-targets | 0.52.6 | MIT OR Apache-2.0 | cadiag (tidak langsung) |
| windows-threading | 0.2.1 | MIT OR Apache-2.0 | cadiag |
| windows | 0.62.2 | MIT OR Apache-2.0 | cadiag |
| winnow | 1.0.5 | MIT | cadiag |
| zeroize | 1.9.2 | Apache-2.0 OR MIT | cadiag (tidak langsung) |
| zmij | 1.0.23 | MIT | serde_json |

### Dependensi Cargo tambahan (CD-024 TUI, CD-038 agen)

Dependensi ruang kerja Cargo akar (selain tabel utama di atas) yang masuk lewat
`catui`/`ratatui`/`crossterm` (CD-024) dan ed25519/rustls/sha2 agen (CD-038).

| Nama | Versi | Lisensi | Dipakai oleh |
|---|---|---|---|
| allocator-api2 | 0.2.22 | MIT OR Apache-2.0 | bumpalo, hashbrown |
| cassowary | 0.3.0 | MIT / Apache-2.0 | ratatui |
| castaway | 0.2.4 | MIT | compact_str |
| catui | 0.1.0 | MIT OR Apache-2.0 | cadiag-cli (git, commit 7baac8d) |
| compact_str | 0.8.2 | MIT | ratatui |
| crossterm_winapi | 0.9.1 | MIT | crossterm |
| crossterm | 0.28.1 | MIT | catui, ratatui |
| either | 1.19.0 | MIT OR Apache-2.0 | itertools |
| errno | 0.3.15 | MIT OR Apache-2.0 | rustix, signal-hook-registry |
| foldhash | 0.1.5 | Zlib | hashbrown, serde_json |
| hashbrown | 0.15.5 | MIT OR Apache-2.0 | foldhash, indexmap, lru |
| indoc | 2.0.9 | MIT OR Apache-2.0 | instability, ratatui, serde_json |
| instability | 0.3.14 | MIT | ratatui |
| itertools | 0.13.0 | MIT OR Apache-2.0 | indexmap, ratatui, unicode-truncate |
| linux-raw-sys | 0.4.15 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | rustix |
| lru | 0.12.5 | MIT | ratatui |
| paste | 1.0.15 | MIT OR Apache-2.0 | castaway, itertools, ratatui |
| ratatui | 0.29.0 | MIT | catui |
| redox_syscall | 0.5.18 | MIT | parking_lot_core |
| rustix | 0.38.44 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | crossterm |
| ryu | 1.0.23 | Apache-2.0 OR BSL-1.0 | compact_str, zmij |
| signal-hook-mio | 0.2.5 | MIT OR Apache-2.0 | crossterm |
| signal-hook-registry | 1.4.9 | MIT OR Apache-2.0 | signal-hook, tokio |
| signal-hook | 0.3.18 | Apache-2.0/MIT | crossterm, signal-hook-mio, signal-hook-registry |
| static_assertions | 1.1.0 | MIT OR Apache-2.0 | clap_builder, compact_str, dispatch2 |
| strum_macros | 0.26.4 | MIT | strum |
| strum | 0.26.3 | MIT | ratatui, strum_macros |
| unicode-truncate | 1.1.0 | MIT OR Apache-2.0 | ratatui |
| unicode-width | 0.1.14 | MIT OR Apache-2.0 | catui, clap_builder, ratatui |
| unicode-width | 0.2.0 | MIT OR Apache-2.0 | catui, clap_builder, ratatui |
| wasi | 0.11.1+wasi-snapshot-preview1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | mio |
| winapi-i686-pc-windows-gnu | 0.4.0 | MIT/Apache-2.0 | winapi |
| winapi-x86_64-pc-windows-gnu | 0.4.0 | MIT/Apache-2.0 | winapi |
| winapi | 0.3.9 | MIT/Apache-2.0 | crossterm, crossterm_winapi |
| windows_aarch64_gnullvm | 0.52.6 | MIT OR Apache-2.0 | windows-targets |
| windows_aarch64_msvc | 0.52.6 | MIT OR Apache-2.0 | windows-targets |
| windows_i686_gnu | 0.52.6 | MIT OR Apache-2.0 | windows-targets |
| windows_i686_gnullvm | 0.52.6 | MIT OR Apache-2.0 | windows-targets |
| windows_i686_msvc | 0.52.6 | MIT OR Apache-2.0 | windows-targets |
| windows_x86_64_gnu | 0.52.6 | MIT OR Apache-2.0 | windows-targets |
| windows_x86_64_gnullvm | 0.52.6 | MIT OR Apache-2.0 | windows-targets |
| windows_x86_64_msvc | 0.52.6 | MIT OR Apache-2.0 | windows-targets |
| windows-sys | 0.59.0 | MIT OR Apache-2.0 | errno, jni, mio |
| windows-targets | 0.52.6 | MIT OR Apache-2.0 | windows-sys |
| base64ct | 1.8.3 | Apache-2.0 OR MIT | cadiag-agent/cadiag-proto (CD-038) |
| block-buffer | 0.10.4 | MIT OR Apache-2.0 | cadiag-agent/cadiag-proto (CD-038) |
| const-oid | 0.9.6 | Apache-2.0 OR MIT | cadiag-agent/cadiag-proto (CD-038) |
| cpufeatures | 0.2.17 | MIT OR Apache-2.0 | cadiag-agent/cadiag-proto (CD-038) |
| crypto-common | 0.1.7 | MIT OR Apache-2.0 | cadiag-agent/cadiag-proto (CD-038) |
| curve25519-dalek | 4.1.4 | BSD-3-Clause | cadiag-agent/cadiag-proto (CD-038) |
| curve25519-dalek-derive | 0.1.1 | MIT/Apache-2.0 | cadiag-agent/cadiag-proto (CD-038) |
| der | 0.7.10 | Apache-2.0 OR MIT | cadiag-agent/cadiag-proto (CD-038) |
| digest | 0.10.7 | MIT OR Apache-2.0 | cadiag-agent/cadiag-proto (CD-038) |
| ed25519 | 2.2.3 | Apache-2.0 OR MIT | cadiag-agent/cadiag-proto (CD-038) |
| ed25519-dalek | 2.2.0 | BSD-3-Clause | cadiag-agent/cadiag-proto (CD-038) |
| fiat-crypto | 0.2.9 | MIT OR Apache-2.0 OR BSD-1-Clause | cadiag-agent/cadiag-proto (CD-038) |
| generic-array | 0.14.7 | MIT | cadiag-agent/cadiag-proto (CD-038) |
| getrandom | 0.2.17 | MIT OR Apache-2.0 | cadiag-agent/cadiag-proto (CD-038) |
| pkcs8 | 0.10.2 | Apache-2.0 OR MIT | cadiag-agent/cadiag-proto (CD-038) |
| rand_core | 0.6.4 | MIT OR Apache-2.0 | cadiag-agent/cadiag-proto (CD-038) |
| ring | 0.17.14 | Apache-2.0 AND ISC | cadiag-agent/cadiag-proto (CD-038) |
| rustls | 0.23.49 | Apache-2.0 OR ISC OR MIT | cadiag-agent/cadiag-proto (CD-038) |
| rustls-pki-types | 1.16.0 | MIT OR Apache-2.0 | cadiag-agent/cadiag-proto (CD-038) |
| rustls-webpki | 0.103.17 | ISC | cadiag-agent/cadiag-proto (CD-038) |
| sha2 | 0.10.9 | MIT OR Apache-2.0 | cadiag-agent/cadiag-proto (CD-038) |
| signature | 2.2.0 | Apache-2.0 OR MIT | cadiag-agent/cadiag-proto (CD-038) |
| spki | 0.7.3 | Apache-2.0 OR MIT | cadiag-agent/cadiag-proto (CD-038) |
| subtle | 2.6.1 | BSD-3-Clause | cadiag-agent/cadiag-proto (CD-038) |
| untrusted | 0.9.0 | ISC | cadiag-agent/cadiag-proto (CD-038) |
| wasi | 0.11.1+wasi-snapshot-preview1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | cadiag-agent/cadiag-proto (CD-038) |
| windows-sys | 0.52.0 | MIT OR Apache-2.0 | cadiag-agent/cadiag-proto (CD-038) |
| windows-targets | 0.52.6 | MIT OR Apache-2.0 | cadiag-agent/cadiag-proto (CD-038) |
| windows_aarch64_gnullvm | 0.52.6 | MIT OR Apache-2.0 | cadiag-agent/cadiag-proto (CD-038) |
| windows_aarch64_msvc | 0.52.6 | MIT OR Apache-2.0 | cadiag-agent/cadiag-proto (CD-038) |
| windows_i686_gnu | 0.52.6 | MIT OR Apache-2.0 | cadiag-agent/cadiag-proto (CD-038) |
| windows_i686_gnullvm | 0.52.6 | MIT OR Apache-2.0 | cadiag-agent/cadiag-proto (CD-038) |
| windows_i686_msvc | 0.52.6 | MIT OR Apache-2.0 | cadiag-agent/cadiag-proto (CD-038) |
| windows_x86_64_gnu | 0.52.6 | MIT OR Apache-2.0 | cadiag-agent/cadiag-proto (CD-038) |
| windows_x86_64_gnullvm | 0.52.6 | MIT OR Apache-2.0 | cadiag-agent/cadiag-proto (CD-038) |
| windows_x86_64_msvc | 0.52.6 | MIT OR Apache-2.0 | cadiag-agent/cadiag-proto (CD-038) |
| zeroize | 1.9.2 | Apache-2.0 OR MIT | cadiag-agent/cadiag-proto (CD-038) |

### Dependensi Cargo kerangka desktop (`apps/desktop/src-tauri`)

Kerangka Tauri v2 (`cadiag-desktop`) punya ruang kerja Cargo sendiri sehingga daftar ini
mencakup dependensi untuk target Windows dan Linux (B4) yang benar-benar ikut terbangun.
Dependensi khusus target lain (macOS/iOS, WASM, Redox, UEFI) dicatat di tabel terpisah
di bagian bawah. Semua lisensi lolos aturan
pemeriksa (tanpa keluarga GPL/SSPL/BUSL/CPAL/Commons-Clause).

| Nama | Versi | Lisensi | Dipakai oleh |
|---|---|---|---|
| adler2 | 2.0.1 | 0BSD OR MIT OR Apache-2.0 | kerangka desktop Tauri |
| adler32furious | 0.1.2 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| aho-corasick | 1.1.5 | Unlicense OR MIT | kerangka desktop Tauri |
| alloc-no-stdlib | 3.0.0 | BSD-3-Clause | kerangka desktop Tauri |
| alloc-stdlib | 0.3.0 | BSD-3-Clause | kerangka desktop Tauri |
| anyhow | 1.0.105 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| async-channel | 2.5.0 | Apache-2.0 OR MIT | kerangka desktop Tauri |
| atk | 0.19.0 | MIT | kerangka desktop Tauri |
| atk-sys | 0.19.0 | MIT | kerangka desktop Tauri |
| autocfg | 1.5.2 | Apache-2.0 OR MIT | kerangka desktop Tauri |
| base64 | 0.23.1 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| bit-set | 0.11.1 | Apache-2.0 OR MIT | kerangka desktop Tauri |
| bit-vec | 0.10.2 | Apache-2.0 OR MIT | kerangka desktop Tauri |
| bitflags | 2.13.4 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| block-buffer | 0.12.3 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| brotli | 9.1.6 | BSD-3-Clause AND MIT | kerangka desktop Tauri |
| brotli-decompressor | 6.4.2 | BSD-3-Clause/MIT | kerangka desktop Tauri |
| byteorder | 1.5.1 | Unlicense OR MIT | kerangka desktop Tauri |
| bytes | 1.12.2 | MIT | kerangka desktop Tauri |
| cairo-rs | 0.22.11 | MIT | kerangka desktop Tauri |
| cairo-sys-rs | 0.22.9 | MIT | kerangka desktop Tauri |
| camino | 1.2.6 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| cargo_metadata | 0.23.1 | MIT | kerangka desktop Tauri |
| cargo_toml | 1.0.1 | Apache-2.0 OR MIT | kerangka desktop Tauri |
| cargo-platform | 0.3.5 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| cc | 1.16.0 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| cfb | 0.14.0 | MIT | kerangka desktop Tauri |
| cfg-expr | 0.20.11 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| concurrent-queue | 2.5.0 | Apache-2.0 OR MIT | kerangka desktop Tauri |
| const-oid | 0.10.3 | Apache-2.0 OR MIT | kerangka desktop Tauri |
| cookie | 0.18.4 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| cpufeatures | 0.3.2 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| crc32fast | 1.5.6 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| crossbeam-channel | 0.5.17 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| crossbeam-utils | 0.8.23 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| crypto-common | 0.2.2 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| cssparser | 0.38.0 | MPL-2.0 | kerangka desktop Tauri |
| cssparser-macros | 0.7.1 | MPL-2.0 | kerangka desktop Tauri |
| ctor | 1.0.15 | Apache-2.0 OR MIT | kerangka desktop Tauri |
| darling | 0.24.1 | MIT | kerangka desktop Tauri |
| darling_core | 0.24.1 | MIT | kerangka desktop Tauri |
| darling_macro | 0.24.1 | MIT | kerangka desktop Tauri |
| dbus | 0.9.12 | Apache-2.0/MIT | kerangka desktop Tauri |
| deranged | 0.5.9 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| derive_more | 2.1.1 | MIT | kerangka desktop Tauri |
| derive_more-impl | 2.1.1 | MIT | kerangka desktop Tauri |
| digest | 0.11.3 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| dirs | 7.0.0 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| dirs-sys | 0.5.0 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| displaydoc | 0.2.7 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| dlopen2 | 0.8.2 | MIT | kerangka desktop Tauri |
| dlopen2_derive | 0.4.3 | MIT | kerangka desktop Tauri |
| dom_query | 0.30.1 | MIT | kerangka desktop Tauri |
| dpi | 0.1.2 | Apache-2.0 AND MIT | kerangka desktop Tauri |
| dtoa | 1.0.11 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| dtoa-short | 0.3.5 | MPL-2.0 | kerangka desktop Tauri |
| dunce | 1.0.5 | CC0-1.0 OR MIT-0 OR Apache-2.0 | kerangka desktop Tauri |
| dyn-clone | 1.0.20 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| embed-resource | 3.0.12 | MIT | kerangka desktop Tauri |
| equivalent | 1.0.3 | Apache-2.0 OR MIT | kerangka desktop Tauri |
| erased-serde | 0.4.12 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| event-listener | 5.4.2 | Apache-2.0 OR MIT | kerangka desktop Tauri |
| event-listener-strategy | 0.5.4 | Apache-2.0 OR MIT | kerangka desktop Tauri |
| fastrand | 2.5.0 | Apache-2.0 OR MIT | kerangka desktop Tauri |
| fdeflate | 0.3.7 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| field-offset | 0.3.8 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| find-msvc-tools | 0.1.18 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| flate2 | 1.2.0 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| fnv | 1.0.7 | Apache-2.0 / MIT | kerangka desktop Tauri |
| foldhash | 0.2.0 | Zlib | kerangka desktop Tauri |
| form_urlencoded | 1.2.3 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| futures-channel | 0.3.34 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| futures-core | 0.3.34 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| futures-executor | 0.3.34 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| futures-io | 0.3.34 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| futures-macro | 0.3.34 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| futures-sink | 0.3.34 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| futures-task | 0.3.34 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| futures-util | 0.3.34 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| gdk | 0.19.0 | MIT | kerangka desktop Tauri |
| gdk-pixbuf | 0.22.11 | MIT | kerangka desktop Tauri |
| gdk-pixbuf-sys | 0.22.9 | MIT | kerangka desktop Tauri |
| gdk-sys | 0.19.0 | MIT | kerangka desktop Tauri |
| gdkwayland-sys | 0.19.0 | MIT | kerangka desktop Tauri |
| gdkx11 | 0.19.0 | MIT | kerangka desktop Tauri |
| gdkx11-sys | 0.19.0 | MIT | kerangka desktop Tauri |
| getrandom | 0.3.4 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| getrandom | 0.4.4 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| gio | 0.22.11 | MIT | kerangka desktop Tauri |
| gio-sys | 0.22.11 | MIT | kerangka desktop Tauri |
| glib | 0.22.11 | MIT | kerangka desktop Tauri |
| glib-macros | 0.22.11 | MIT | kerangka desktop Tauri |
| glib-sys | 0.22.11 | MIT | kerangka desktop Tauri |
| glob | 0.3.4 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| gobject-sys | 0.22.9 | MIT | kerangka desktop Tauri |
| gtk | 0.19.0 | MIT | kerangka desktop Tauri |
| gtk-sys | 0.19.0 | MIT | kerangka desktop Tauri |
| gtk3-macros | 0.19.0 | MIT | kerangka desktop Tauri |
| hashbrown | 0.17.2 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| heck | 0.5.0 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| html5ever | 0.40.1 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| http | 1.6.0 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| hybrid-array | 0.4.16 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| ico | 0.6.0 | MIT | kerangka desktop Tauri |
| icu_collections | 2.4.0 | Unicode-3.0 | kerangka desktop Tauri |
| icu_locale_core | 2.4.0 | Unicode-3.0 | kerangka desktop Tauri |
| icu_normalizer | 2.4.0 | Unicode-3.0 | kerangka desktop Tauri |
| icu_normalizer_data | 2.4.0 | Unicode-3.0 | kerangka desktop Tauri |
| icu_properties | 2.4.0 | Unicode-3.0 | kerangka desktop Tauri |
| icu_properties_data | 2.4.0 | Unicode-3.0 | kerangka desktop Tauri |
| icu_provider | 2.4.0 | Unicode-3.0 | kerangka desktop Tauri |
| ident_case | 1.0.1 | MIT/Apache-2.0 | kerangka desktop Tauri |
| idna | 1.1.0 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| idna_adapter | 1.2.2 | Apache-2.0 OR MIT | kerangka desktop Tauri |
| indexmap | 2.15.0 | Apache-2.0 OR MIT | kerangka desktop Tauri |
| infer | 0.22.0 | MIT | kerangka desktop Tauri |
| javascriptcore-rs | 2.1.0 | MIT | kerangka desktop Tauri |
| javascriptcore-rs-sys | 2.1.0 | MIT | kerangka desktop Tauri |
| json-patch | 5.0.0 | MIT/Apache-2.0 | kerangka desktop Tauri |
| jsonptr | 0.8.2 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| keyboard-types | 0.8.3 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| libappindicator | 0.10.0 | Apache-2.0 OR MIT | kerangka desktop Tauri |
| libappindicator-sys | 0.10.0 | Apache-2.0 OR MIT | kerangka desktop Tauri |
| libc | 0.2.192 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| libdbus-sys | 0.2.7 | Apache-2.0/MIT | kerangka desktop Tauri |
| libloading | 0.9.1 | ISC | kerangka desktop Tauri |
| litemap | 0.8.3 | Unicode-3.0 | kerangka desktop Tauri |
| lock_api | 0.4.14 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| log | 0.4.35 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| markup5ever | 0.40.0 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| memoffset | 0.9.1 | MIT | kerangka desktop Tauri |
| mime | 0.3.18 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| miniz_oxide | 0.8.9 | MIT OR Zlib OR Apache-2.0 | kerangka desktop Tauri |
| miniz_oxide | 0.9.1 | MIT OR Zlib OR Apache-2.0 | kerangka desktop Tauri |
| mio | 1.2.6 | MIT | kerangka desktop Tauri |
| muda | 0.22.3 | Apache-2.0 OR MIT | kerangka desktop Tauri |
| new_debug_unreachable | 1.0.6 | MIT | kerangka desktop Tauri |
| num-conv | 0.2.2 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| once_cell | 1.21.4 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| option-ext | 0.2.0 | MPL-2.0 | kerangka desktop Tauri |
| pango | 0.22.9 | MIT | kerangka desktop Tauri |
| pango-sys | 0.22.11 | MIT | kerangka desktop Tauri |
| parking | 2.2.1 | Apache-2.0 OR MIT | kerangka desktop Tauri |
| parking_lot | 0.12.5 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| parking_lot_core | 0.9.12 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| percent-encoding | 2.3.2 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| phf | 0.14.0 | MIT | kerangka desktop Tauri |
| phf_codegen | 0.14.0 | MIT | kerangka desktop Tauri |
| phf_generator | 0.14.0 | MIT | kerangka desktop Tauri |
| phf_macros | 0.14.0 | MIT | kerangka desktop Tauri |
| phf_shared | 0.14.0 | MIT | kerangka desktop Tauri |
| pin-project-lite | 0.2.19 | Apache-2.0 OR MIT | kerangka desktop Tauri |
| pkg-config | 0.3.34 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| plist | 1.11.1 | MIT | kerangka desktop Tauri |
| png | 0.18.1 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| potential_utf | 0.1.6 | Unicode-3.0 | kerangka desktop Tauri |
| powerfmt | 0.2.1 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| precomputed-hash | 0.1.1 | MIT | kerangka desktop Tauri |
| proc-macro-crate | 3.5.0 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| quick-xml | 0.43.0 | MIT | kerangka desktop Tauri |
| raw-window-handle | 0.6.2 | MIT OR Apache-2.0 OR Zlib | kerangka desktop Tauri |
| regex | 1.13.2 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| regex-automata | 0.4.19 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| regex-syntax | 0.8.12 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| rustc_version | 0.4.1 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| rustc-hash | 2.1.5 | Apache-2.0 OR MIT | kerangka desktop Tauri |
| same-file | 1.0.6 | Unlicense/MIT | kerangka desktop Tauri |
| schemars | 0.8.22 | MIT | kerangka desktop Tauri |
| schemars_derive | 0.8.22 | MIT | kerangka desktop Tauri |
| scopeguard | 1.2.0 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| selectors | 0.41.0 | MPL-2.0 | kerangka desktop Tauri |
| semver | 1.0.28 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| serde_derive_internals | 0.29.1 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| serde_json | 1.0.158 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| serde_repr | 0.1.21 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| serde_spanned | 1.1.3 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| serde_with | 3.25.0 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| serde_with_macros | 3.25.0 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| serde-untagged | 0.1.9 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| serialize-to-javascript | 0.1.2 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| serialize-to-javascript-impl | 0.1.2 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| servo_arc | 0.5.0 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| sha2 | 0.11.3 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| shlex | 2.0.1 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| simd-adler32 | 0.3.10 | MIT | kerangka desktop Tauri |
| siphasher | 1.0.6 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| sirocco | 0.4.3 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| slab | 0.4.12 | MIT | kerangka desktop Tauri |
| smallvec | 1.16.7 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| socket2 | 0.6.7 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| soup3 | 0.9.0 | MIT | kerangka desktop Tauri |
| soup3-sys | 0.9.0 | MIT | kerangka desktop Tauri |
| stable_deref_trait | 1.2.1 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| static_vcruntime | 3.0.0 | MIT OR Apache-2.0 OR Zlib | kerangka desktop Tauri |
| string_cache | 0.11.0 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| string_cache_codegen | 0.11.2 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| syn | 2.0.119 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| syn | 3.0.14 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| synstructure | 0.14.0 | MIT | kerangka desktop Tauri |
| system-deps | 7.0.8 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| system-deps | 9.0.1 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| tao | 0.38.1 | Apache-2.0 | kerangka desktop Tauri |
| target-lexicon | 0.13.5 | Apache-2.0 WITH LLVM-exception | kerangka desktop Tauri |
| tauri | 2.13.1 | Apache-2.0 OR MIT | kerangka desktop Tauri |
| tauri-build | 2.8.1 | Apache-2.0 OR MIT | kerangka desktop Tauri |
| tauri-codegen | 2.8.1 | Apache-2.0 OR MIT | kerangka desktop Tauri |
| tauri-macros | 2.8.1 | Apache-2.0 OR MIT | kerangka desktop Tauri |
| tauri-runtime | 2.13.1 | Apache-2.0 OR MIT | kerangka desktop Tauri |
| tauri-runtime-wry | 2.14.0 | Apache-2.0 OR MIT | kerangka desktop Tauri |
| tauri-utils | 2.11.1 | Apache-2.0 OR MIT | kerangka desktop Tauri |
| tauri-winres | 0.3.7 | MIT | kerangka desktop Tauri |
| tendril | 0.5.1 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| thiserror | 2.0.28 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| thiserror-impl | 2.0.28 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| time | 0.3.55 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| time-core | 0.1.9 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| time-macros | 0.2.32 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| tinystr | 0.8.5 | Unicode-3.0 | kerangka desktop Tauri |
| tokio | 1.55.1 | MIT | kerangka desktop Tauri |
| toml | 1.2.3+spec-1.1.0 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| toml_datetime | 1.1.3+spec-1.1.0 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| toml_edit | 0.25.22+spec-1.1.0 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| toml_parser | 1.1.7+spec-1.1.0 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| toml_writer | 1.2.0+spec-1.1.0 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| tray-icon | 0.27.0 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| typeid | 1.0.3 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| typenum | 1.20.1 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| unicode-segmentation | 1.14.0 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| url | 2.5.9 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| urlpattern | 0.6.0 | MIT | kerangka desktop Tauri |
| utf_types | 1.0.0 | Apache-2.0 OR MIT | kerangka desktop Tauri |
| utf8_iter | 1.1.0 | Apache-2.0 OR MIT | kerangka desktop Tauri |
| uuid | 1.30.1 | Apache-2.0 OR MIT | kerangka desktop Tauri |
| version_check | 0.9.5 | MIT/Apache-2.0 | kerangka desktop Tauri |
| version-compare | 0.2.2 | MIT | kerangka desktop Tauri |
| vswhom | 0.1.0 | MIT | kerangka desktop Tauri |
| vswhom-sys | 0.1.3 | MIT | kerangka desktop Tauri |
| walkdir | 2.5.1 | Unlicense/MIT | kerangka desktop Tauri |
| web_atoms | 0.3.0 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| web-time | 1.1.0 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| webkit2gtk | 3.1.0 | MIT | kerangka desktop Tauri |
| webkit2gtk-sys | 3.1.0 | MIT | kerangka desktop Tauri |
| webview2-com | 0.39.1 | MIT | kerangka desktop Tauri |
| webview2-com-macros | 0.8.1 | MIT | kerangka desktop Tauri |
| webview2-com-sys | 0.39.1 | MIT | kerangka desktop Tauri |
| winapi-util | 0.1.11 | Unlicense OR MIT | kerangka desktop Tauri |
| window-vibrancy | 0.8.1 | Apache-2.0 OR MIT | kerangka desktop Tauri |
| windows | 0.62.2 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| windows-collections | 0.3.2 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| windows-core | 0.62.2 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| windows-future | 0.3.2 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| windows-implement | 0.60.2 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| windows-interface | 0.59.3 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| windows-link | 0.101.0 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| windows-link | 0.2.1 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| windows-numerics | 0.3.1 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| windows-result | 0.4.1 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| windows-strings | 0.5.1 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| windows-sys | 0.101.0 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| windows-sys | 0.61.2 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| windows-threading | 0.2.1 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| windows-version | 0.1.7 | MIT OR Apache-2.0 | kerangka desktop Tauri |
| winnow | 1.0.5 | MIT | kerangka desktop Tauri |
| winreg | 0.56.0 | MIT | kerangka desktop Tauri |
| writeable | 0.6.4 | Unicode-3.0 | kerangka desktop Tauri |
| wry | 0.58.3 | Apache-2.0 OR MIT | kerangka desktop Tauri |
| x11 | 2.21.0 | MIT | kerangka desktop Tauri |
| x11-dl | 2.21.0 | MIT | kerangka desktop Tauri |
| yoke | 0.8.4 | Unicode-3.0 | kerangka desktop Tauri |
| yoke-derive | 0.8.4 | Unicode-3.0 | kerangka desktop Tauri |
| zerofrom | 0.1.8 | Unicode-3.0 | kerangka desktop Tauri |
| zerofrom-derive | 0.1.8 | Unicode-3.0 | kerangka desktop Tauri |
| zerotrie | 0.2.5 | Unicode-3.0 | kerangka desktop Tauri |
| zerovec | 0.11.9 | Unicode-3.0 | kerangka desktop Tauri |
| zerovec-derive | 0.11.7 | Unicode-3.0 | kerangka desktop Tauri |
| zlib-rs | 0.6.10 | Zlib | kerangka desktop Tauri |

### Paket kerangka desktop yang tidak terbangun di Windows/Linux (CD-055)

Paket berikut ada di `apps/desktop/src-tauri/Cargo.lock` dan `cargo metadata`, tetapi
**tidak ikut terbangun** pada dua target yang didukung (B4): `cargo tree --target
x86_64-pc-windows-msvc` dan `cargo tree --target x86_64-unknown-linux-gnu` tidak
memuatnya. Semuanya hanya untuk target lain (macOS/iOS, WASM, Redox) atau fitur yang
tidak dipakai; lisensinya permisif dan dicatat di sini agar setiap paket di lock punya
baris. `r-efi` (target UEFI saja) dicatat terpisah di bawah karena metadata-nya memuat
opsi LGPL yang tidak dipilih.

| Nama | Versi | Lisensi | Dipakai oleh |
|---|---|---|---|
| atomic-waker | 1.1.2 | Apache-2.0 OR MIT | target lain / tidak terbangun di Windows-Linux (CD-055) |
| base64 | 0.21.7 | MIT OR Apache-2.0 | target lain / tidak terbangun di Windows-Linux (CD-055) |
| embed_plist | 1.2.2 | MIT OR Apache-2.0 | target lain / tidak terbangun di Windows-Linux (CD-055) |
| http-body | 1.1.0 | MIT | target lain / tidak terbangun di Windows-Linux (CD-055) |
| http-body-util | 0.1.5 | MIT | target lain / tidak terbangun di Windows-Linux (CD-055) |
| httparse | 1.10.1 | MIT OR Apache-2.0 | target lain / tidak terbangun di Windows-Linux (CD-055) |
| hyper | 1.13.1 | MIT | target lain / tidak terbangun di Windows-Linux (CD-055) |
| hyper-util | 0.1.23 | MIT | target lain / tidak terbangun di Windows-Linux (CD-055) |
| ipnet | 2.12.3 | MIT OR Apache-2.0 | target lain / tidak terbangun di Windows-Linux (CD-055) |
| libredox | 0.1.25 | MIT | target lain / tidak terbangun di Windows-Linux (CD-055) |
| link-section | 0.19.5 | Apache-2.0 OR MIT | target lain / tidak terbangun di Windows-Linux (CD-055) |
| objc2-app-kit | 0.3.2 | Zlib OR Apache-2.0 OR MIT | target lain / tidak terbangun di Windows-Linux (CD-055) |
| objc2-cloud-kit | 0.3.2 | Zlib OR Apache-2.0 OR MIT | target lain / tidak terbangun di Windows-Linux (CD-055) |
| objc2-core-data | 0.3.2 | Zlib OR Apache-2.0 OR MIT | target lain / tidak terbangun di Windows-Linux (CD-055) |
| objc2-core-graphics | 0.3.2 | Zlib OR Apache-2.0 OR MIT | target lain / tidak terbangun di Windows-Linux (CD-055) |
| objc2-core-image | 0.3.2 | Zlib OR Apache-2.0 OR MIT | target lain / tidak terbangun di Windows-Linux (CD-055) |
| objc2-core-location | 0.3.2 | Zlib OR Apache-2.0 OR MIT | target lain / tidak terbangun di Windows-Linux (CD-055) |
| objc2-core-text | 0.3.2 | Zlib OR Apache-2.0 OR MIT | target lain / tidak terbangun di Windows-Linux (CD-055) |
| objc2-core-video | 0.3.2 | Zlib OR Apache-2.0 OR MIT | target lain / tidak terbangun di Windows-Linux (CD-055) |
| objc2-exception-helper | 0.1.1 | Zlib OR Apache-2.0 OR MIT | target lain / tidak terbangun di Windows-Linux (CD-055) |
| objc2-io-surface | 0.3.2 | Zlib OR Apache-2.0 OR MIT | target lain / tidak terbangun di Windows-Linux (CD-055) |
| objc2-quartz-core | 0.3.2 | Zlib OR Apache-2.0 OR MIT | target lain / tidak terbangun di Windows-Linux (CD-055) |
| objc2-ui-kit | 0.3.2 | Zlib OR Apache-2.0 OR MIT | target lain / tidak terbangun di Windows-Linux (CD-055) |
| objc2-user-notifications | 0.3.2 | Zlib OR Apache-2.0 OR MIT | target lain / tidak terbangun di Windows-Linux (CD-055) |
| objc2-web-kit | 0.3.2 | Zlib OR Apache-2.0 OR MIT | target lain / tidak terbangun di Windows-Linux (CD-055) |
| redox_users | 0.5.3 | MIT | target lain / tidak terbangun di Windows-Linux (CD-055) |
| reqwest | 0.13.6 | MIT OR Apache-2.0 | target lain / tidak terbangun di Windows-Linux (CD-055) |
| swift-rs | 1.0.9 | MIT OR Apache-2.0 | target lain / tidak terbangun di Windows-Linux (CD-055) |
| sync_wrapper | 1.0.3 | Apache-2.0 | target lain / tidak terbangun di Windows-Linux (CD-055) |
| tao-macros | 0.1.4 | MIT OR Apache-2.0 | target lain / tidak terbangun di Windows-Linux (CD-055) |
| tokio-util | 0.7.20 | MIT | target lain / tidak terbangun di Windows-Linux (CD-055) |
| tower | 0.5.3 | MIT | target lain / tidak terbangun di Windows-Linux (CD-055) |
| tower-http | 0.7.1 | MIT | target lain / tidak terbangun di Windows-Linux (CD-055) |
| tower-layer | 0.3.3 | MIT | target lain / tidak terbangun di Windows-Linux (CD-055) |
| tower-service | 0.3.3 | MIT | target lain / tidak terbangun di Windows-Linux (CD-055) |
| tracing | 0.1.45 | MIT | target lain / tidak terbangun di Windows-Linux (CD-055) |
| tracing-core | 0.1.37 | MIT | target lain / tidak terbangun di Windows-Linux (CD-055) |
| try-lock | 0.2.5 | MIT | target lain / tidak terbangun di Windows-Linux (CD-055) |
| want | 0.3.2 | MIT | target lain / tidak terbangun di Windows-Linux (CD-055) |
| wasip2 | 1.0.4+wasi-0.2.12 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | target lain / tidak terbangun di Windows-Linux (CD-055) |
| wasm-streams | 0.5.0 | MIT OR Apache-2.0 | target lain / tidak terbangun di Windows-Linux (CD-055) |
| wit-bindgen | 0.57.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | target lain / tidak terbangun di Windows-Linux (CD-055) |

- `r-efi` 5.3.0 dan 7.2.0: metadata menulis `MIT OR Apache-2.0 OR LGPL-2.1-or-later`;
  lisensi yang dipilih adalah `MIT OR Apache-2.0` (opsi LGPL tidak dipakai). Crate ini
  hanya untuk target UEFI, tidak terbangun di Windows/Linux, dan tidak diberi baris tabel
  agar pemeriksa lisensi (yang menolak token GPL apa pun) tetap konsisten.

### Dependensi npm (langsung)

Versi @cecepazhar/caui dikunci tepat (`1.0.0`) tanpa ^ atau ~. Tanda tangan isi pohon
pnpm ada di `pnpm-lock.yaml`. Patch CAUI ada di `patches/` (alasan lengkap dicatat di catatan keputusan pengembangan, di luar repo ini).

| Nama | Versi | Lisensi | Dipakai oleh |
|---|---|---|---|
| @cecepazhar/caui | 1.0.0 | MIT | packages/ui, apps/desktop |
| @sveltejs/adapter-static | 3.0.11 | MIT | apps/desktop (dev) |
| @sveltejs/kit | 2.70.4 | MIT | apps/desktop (dev) |
| @sveltejs/package | 2.5.8 | MIT | packages/ui (dev) |
| @sveltejs/vite-plugin-svelte | 7.4.0 | MIT | packages/ui, apps/desktop (dev) |
| @tailwindcss/vite | 4.3.5 | MIT | apps/desktop (dev) |
| @tauri-apps/api | 2.13.0 | Apache-2.0 OR MIT | apps/desktop |
| @tauri-apps/cli | 2.13.1 | Apache-2.0 OR MIT | apps/desktop (dev) |
| svelte | 5.64.0 | MIT | packages/ui, apps/desktop |
| svelte-check | 4.8.2 | MIT | packages/ui, apps/desktop (dev) |
| tailwindcss | 4.3.5 | MIT | apps/desktop (dev) |
| typescript | 6.0.3 | Apache-2.0 | packages/ui, apps/desktop (dev) |
| vite | 8.4.6 | MIT | packages/ui, apps/desktop (dev) |

### Alat paket (bukan dependensi; tidak ditanam atau ikut didistribusikan)

| Nama | Versi | Lisensi | Dipakai oleh |
|---|---|---|---|
| NSIS (Nullsoft Scriptable Install System) | 3.13 | zlib/libpng | Bundler Tauri v2 membuat `CADiag_0.1.0_x64-setup.exe`; Tauri mengunduhnya ke cache pengguna (`%LOCALAPPDATA%\tauri`), tidak dipasang ke sistem dan tidak ada berkasnya di repo |
| WiX Toolset | 3.14 | MS-RL | `crates/cadiag-agent/packaging/windows/build-msi.ps1` (candle/light, WixUtilExtension) membuat MSI agen; diambil dari folder alat yang diberikan pemanggil (di PC pembangun: cache pengguna), tidak dipasang ke sistem |




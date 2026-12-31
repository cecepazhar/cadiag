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

Semua dependensi di bawah ini berlisensi permisif dan tidak ada yang GPL. `cpal` 0.17.3 menarik dependensi khusus target (Windows, Linux ALSA, macOS/iOS, Android, dan WebAssembly) yang semuanya ikut tercatat di `Cargo.lock` dan tabel ini.

| alsa | 0.11.0 | Apache-2.0/MIT | cpal |
| alsa-sys | 0.4.0 | MIT | alsa |
| anstyle | 1.0.15 | MIT OR Apache-2.0 | clap_builder |
| autocfg | 1.5.2 | Apache-2.0 OR MIT | num-traits |
| bitflags | 2.13.4 | MIT OR Apache-2.0 | alsa, coreaudio-rs, dispatch2, ndk, objc2-audio-toolbox, objc2-core-audio-types, objc2-core-foundation, objc2-foundation |
| block2 | 0.6.2 | MIT | objc2-core-foundation, objc2-foundation |
| bumpalo | 3.20.4 | MIT OR Apache-2.0 | wasm-bindgen-macro-support |
| bytes | 1.12.2 | MIT | combine |
| cesu8 | 1.1.0 | Apache-2.0/MIT | jni |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 | alsa, jni, js-sys, wasm-bindgen |
| clap | 4.6.10 | MIT OR Apache-2.0 | cadiag-cli |
| clap_builder | 4.6.10 | MIT OR Apache-2.0 | clap |
| clap_lex | 1.1.2 | MIT OR Apache-2.0 | clap_builder |
| combine | 4.6.10 | MIT | jni |
| coreaudio-rs | 0.14.2 | MIT/Apache-2.0 | cpal |
| cpal | 0.17.3 | Apache-2.0 | cadiag-tests |
| dasp_sample | 0.11.0 | MIT OR Apache-2.0 | cpal |
| dispatch2 | 0.3.1 | Zlib OR Apache-2.0 OR MIT | objc2-core-audio, objc2-core-foundation |
| equivalent | 1.0.3 | Apache-2.0 OR MIT | indexmap |
| futures-core | 0.3.34 | MIT OR Apache-2.0 | futures-util |
| futures-task | 0.3.34 | MIT OR Apache-2.0 | futures-util |
| futures-util | 0.3.34 | MIT OR Apache-2.0 | js-sys |
| hashbrown | 0.17.2 | MIT OR Apache-2.0 | indexmap |
| indexmap | 2.15.0 | Apache-2.0 OR MIT | toml_edit |
| itoa | 1.0.19 | MIT OR Apache-2.0 | serde_json (dev, cadiag-model) |
| jni | 0.21.1 | MIT/Apache-2.0 | cpal |
| jni-sys | 0.3.1 | MIT OR Apache-2.0 | jni, ndk, ndk-sys |
| jni-sys | 0.4.1 | MIT OR Apache-2.0 | jni-sys |
| jni-sys-macros | 0.4.1 | MIT OR Apache-2.0 | jni-sys |
| js-sys | 0.3.108 | MIT OR Apache-2.0 | cpal, wasm-bindgen-futures, web-sys |
| libc | 0.2.192 | MIT OR Apache-2.0 | alsa, alsa-sys, coreaudio-rs, cpal, mach2, objc2-audio-toolbox, objc2-core-foundation, objc2-foundation |
| log | 0.4.35 | MIT OR Apache-2.0 | jni, ndk |
| mach2 | 0.5.0 | BSD-2-Clause OR MIT OR Apache-2.0 | cpal |
| memchr | 2.8.4 | Unlicense OR MIT | serde_json (dev, cadiag-model) |
| ndk | 0.9.0 | MIT OR Apache-2.0 | cpal |
| ndk-context | 0.1.1 | MIT OR Apache-2.0 | cpal |
| ndk-sys | 0.6.0+11769913 | MIT OR Apache-2.0 | ndk |
| num-derive | 0.4.2 | MIT OR Apache-2.0 | cpal |
| num-traits | 0.2.19 | MIT OR Apache-2.0 | cpal |
| num_enum | 0.7.7 | BSD-3-Clause OR MIT OR Apache-2.0 | ndk |
| num_enum_derive | 0.7.7 | BSD-3-Clause OR MIT OR Apache-2.0 | num_enum |
| objc2 | 0.6.5 | MIT | block2, cpal, dispatch2, objc2-audio-toolbox, objc2-avf-audio, objc2-core-audio, objc2-core-audio-types, objc2-core-foundation, objc2-foundation |
| objc2-audio-toolbox | 0.3.2 | Zlib OR Apache-2.0 OR MIT | coreaudio-rs, cpal |
| objc2-avf-audio | 0.3.2 | Zlib OR Apache-2.0 OR MIT | cpal |
| objc2-core-audio | 0.3.2 | Zlib OR Apache-2.0 OR MIT | coreaudio-rs, cpal, objc2-audio-toolbox |
| objc2-core-audio-types | 0.3.2 | Zlib OR Apache-2.0 OR MIT | coreaudio-rs, cpal, objc2-audio-toolbox, objc2-core-audio |
| objc2-core-foundation | 0.3.2 | Zlib OR Apache-2.0 OR MIT | coreaudio-rs, cpal, objc2-audio-toolbox, objc2-core-audio, objc2-foundation |
| objc2-encode | 4.1.0 | MIT | objc2 |
| objc2-foundation | 0.3.2 | MIT | cpal, objc2-audio-toolbox, objc2-avf-audio, objc2-core-audio |
| pin-project-lite | 0.2.19 | Apache-2.0 OR MIT | futures-util, tokio |
| pkg-config | 0.3.34 | MIT OR Apache-2.0 | alsa-sys |
| proc-macro-crate | 3.5.0 | MIT OR Apache-2.0 | num_enum_derive |
| proc-macro2 | 1.0.113 | MIT OR Apache-2.0 | serde_derive |
| quote | 1.0.47 | MIT OR Apache-2.0 | serde_derive |
| rustversion | 1.0.23 | MIT OR Apache-2.0 | num_enum, wasm-bindgen |
| same-file | 1.0.6 | Unlicense/MIT | walkdir |
| serde | 1.0.230 | MIT OR Apache-2.0 | cadiag-model, cadiag-rules, cadiag-cli |
| serde_core | 1.0.230 | MIT OR Apache-2.0 | serde, serde_json |
| serde_derive | 1.0.230 | MIT OR Apache-2.0 | serde (fitur derive) |
| serde_json | 1.0.157 | MIT OR Apache-2.0 | cadiag-cli; uji cadiag-model, cadiag-rules (dev) |
| slab | 0.4.12 | MIT | futures-util |
| strsim | 0.11.1 | MIT | clap (suggestions) |
| syn | 2.0.119 | MIT OR Apache-2.0 | jni-sys-macros, num-derive, thiserror-impl, windows-implement, windows-interface |
| syn | 3.0.12 | MIT OR Apache-2.0 | serde_derive |
| thiserror | 1.0.69 | MIT OR Apache-2.0 | jni, ndk |
| thiserror-impl | 1.0.69 | MIT OR Apache-2.0 | thiserror |
| tokio | 1.55.1 | MIT | js-sys |
| toml_datetime | 1.1.3+spec-1.1.0 | MIT OR Apache-2.0 | toml_edit |
| toml_edit | 0.25.22+spec-1.1.0 | MIT OR Apache-2.0 | proc-macro-crate |
| toml_parser | 1.1.7+spec-1.1.0 | MIT OR Apache-2.0 | toml_edit |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | proc-macro2 |
| walkdir | 2.5.1 | Unlicense/MIT | jni |
| wasm-bindgen | 0.2.131 | MIT OR Apache-2.0 | cpal, js-sys, wasm-bindgen-futures, web-sys |
| wasm-bindgen-futures | 0.4.81 | MIT OR Apache-2.0 | cpal |
| wasm-bindgen-macro | 0.2.131 | MIT OR Apache-2.0 | wasm-bindgen |
| wasm-bindgen-macro-support | 0.2.131 | MIT OR Apache-2.0 | wasm-bindgen-macro |
| wasm-bindgen-shared | 0.2.131 | MIT OR Apache-2.0 | wasm-bindgen, wasm-bindgen-macro-support |
| web-sys | 0.3.108 | MIT OR Apache-2.0 | cpal |
| winapi-util | 0.1.11 | Unlicense OR MIT | same-file, walkdir |
| windows | 0.62.2 | MIT OR Apache-2.0 | cpal |
| windows-collections | 0.3.2 | MIT OR Apache-2.0 | windows |
| windows-core | 0.62.2 | MIT OR Apache-2.0 | windows, windows-collections, windows-future, windows-numerics |
| windows-future | 0.3.2 | MIT OR Apache-2.0 | windows |
| windows-implement | 0.60.2 | MIT OR Apache-2.0 | windows-core |
| windows-interface | 0.59.3 | MIT OR Apache-2.0 | windows-core |
| windows-link | 0.2.1 | MIT OR Apache-2.0 | windows-core, windows-future, windows-numerics, windows-result, windows-strings, windows-sys, windows-threading |
| windows-numerics | 0.3.1 | MIT OR Apache-2.0 | windows |
| windows-result | 0.4.1 | MIT OR Apache-2.0 | windows-core |
| windows-strings | 0.5.1 | MIT OR Apache-2.0 | windows-core |
| windows-sys | 0.45.0 | MIT OR Apache-2.0 | jni |
| windows-sys | 0.61.2 | MIT OR Apache-2.0 | winapi-util |
| windows-targets | 0.42.2 | MIT OR Apache-2.0 | windows-sys |
| windows-threading | 0.2.1 | MIT OR Apache-2.0 | windows-future |
| windows_aarch64_gnullvm | 0.42.2 | MIT OR Apache-2.0 | windows-targets |
| windows_aarch64_msvc | 0.42.2 | MIT OR Apache-2.0 | windows-targets |
| windows_i686_gnu | 0.42.2 | MIT OR Apache-2.0 | windows-targets |
| windows_i686_msvc | 0.42.2 | MIT OR Apache-2.0 | windows-targets |
| windows_x86_64_gnu | 0.42.2 | MIT OR Apache-2.0 | windows-targets |
| windows_x86_64_gnullvm | 0.42.2 | MIT OR Apache-2.0 | windows-targets |
| windows_x86_64_msvc | 0.42.2 | MIT OR Apache-2.0 | windows-targets |
| winnow | 1.0.5 | MIT | toml_edit, toml_parser |
| zmij | 1.0.23 | MIT | serde_json |

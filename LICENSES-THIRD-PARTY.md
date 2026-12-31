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
| alsa-sys | 0.4.0 | MIT | alsa |
| alsa | 0.11.0 | Apache-2.0/MIT | cpal |
| anstyle | 1.0.15 | MIT OR Apache-2.0 | clap_builder |
| autocfg | 1.5.2 | Apache-2.0 OR MIT | cadiag |
| bitflags | 2.13.4 | MIT OR Apache-2.0 | cadiag |
| block2 | 0.6.2 | MIT | objc2-core-foundation, objc2-foundation |
| bumpalo | 3.20.4 | MIT OR Apache-2.0 | wasm-bindgen-macro-support |
| bytes | 1.12.2 | MIT | cadiag |
| cesu8 | 1.1.0 | Apache-2.0/MIT | jni |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 | crc32fast (lewat flate2) |
| clap_builder | 4.6.10 | MIT OR Apache-2.0 | clap |
| clap_lex | 1.1.2 | MIT OR Apache-2.0 | clap_builder |
| clap | 4.6.10 | MIT OR Apache-2.0 | cadiag-cli |
| combine | 4.6.10 | MIT | jni |
| coreaudio-rs | 0.14.2 | MIT/Apache-2.0 | cpal |
| cpal | 0.17.3 | Apache-2.0 | cadiag-tests |
| crc32fast | 1.5.6 | MIT OR Apache-2.0 | flate2 |
| dasp_sample | 0.11.0 | MIT OR Apache-2.0 | cpal |
| dispatch2 | 0.3.1 | Zlib OR Apache-2.0 OR MIT | objc2-core-audio, objc2-core-foundation |
| equivalent | 1.0.3 | Apache-2.0 OR MIT | cadiag |
| flate2 | 1.1.11 | MIT OR Apache-2.0 | cadiag-proto |
| futures-core | 0.3.34 | MIT OR Apache-2.0 | cadiag |
| futures-task | 0.3.34 | MIT OR Apache-2.0 | cadiag |
| futures-util | 0.3.34 | MIT OR Apache-2.0 | cadiag |
| hashbrown | 0.17.2 | MIT OR Apache-2.0 | cadiag |
| indexmap | 2.15.0 | Apache-2.0 OR MIT | cadiag |
| itoa | 1.0.19 | MIT OR Apache-2.0 | serde_json (cadiag-proto, cadiag-cli; dev cadiag-model) |
| jni-sys-macros | 0.4.1 | MIT OR Apache-2.0 | jni-sys |
| jni-sys | 0.3.1 | MIT OR Apache-2.0 | jni, ndk, ndk-sys |
| jni-sys | 0.4.1 | MIT OR Apache-2.0 | jni-sys |
| jni | 0.21.1 | MIT/Apache-2.0 | cpal |
| js-sys | 0.3.109 | MIT OR Apache-2.0 | cpal, wasm-bindgen-futures, web-sys |
| libc | 0.2.192 | MIT OR Apache-2.0 | cadiag |
| log | 0.4.35 | MIT OR Apache-2.0 | cadiag |
| mach2 | 0.5.0 | BSD-2-Clause OR MIT OR Apache-2.0 | cpal |
| memchr | 2.8.4 | Unlicense OR MIT | serde_json (cadiag-proto, cadiag-cli; dev cadiag-model) |
| miniz_oxide | 0.9.1 | MIT OR Zlib OR Apache-2.0 | flate2 |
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
| pin-project-lite | 0.2.19 | Apache-2.0 OR MIT | cadiag |
| pkg-config | 0.3.34 | MIT OR Apache-2.0 | cadiag |
| proc-macro-crate | 3.5.0 | MIT OR Apache-2.0 | cadiag |
| proc-macro2 | 1.0.113 | MIT OR Apache-2.0 | serde_derive |
| quote | 1.0.47 | MIT OR Apache-2.0 | serde_derive |
| rustversion | 1.0.23 | MIT OR Apache-2.0 | num_enum, wasm-bindgen |
| same-file | 1.0.6 | Unlicense/MIT | cadiag |
| serde_core | 1.0.230 | MIT OR Apache-2.0 | serde, serde_json |
| serde_derive | 1.0.230 | MIT OR Apache-2.0 | serde (fitur derive) |
| serde_json | 1.0.157 | MIT OR Apache-2.0 | cadiag-proto, cadiag-cli; uji cadiag-model, cadiag-rules (dev) |
| serde | 1.0.230 | MIT OR Apache-2.0 | cadiag-model, cadiag-rules, cadiag-cli |
| simd-adler32 | 0.3.10 | MIT | miniz_oxide (lewat flate2) |
| slab | 0.4.12 | MIT | cadiag |
| strsim | 0.11.1 | MIT | clap (suggestions) |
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
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | proc-macro2 |
| walkdir | 2.5.1 | Unlicense/MIT | cadiag |
| wasm-bindgen-futures | 0.4.82 | MIT OR Apache-2.0 | cpal |
| wasm-bindgen-macro-support | 0.2.132 | MIT OR Apache-2.0 | wasm-bindgen-macro |
| wasm-bindgen-macro | 0.2.132 | MIT OR Apache-2.0 | wasm-bindgen |
| wasm-bindgen-shared | 0.2.132 | MIT OR Apache-2.0 | wasm-bindgen, wasm-bindgen-macro-support |
| wasm-bindgen | 0.2.132 | MIT OR Apache-2.0 | cpal, js-sys, wasm-bindgen-futures, web-sys |
| web-sys | 0.3.109 | MIT OR Apache-2.0 | cpal |
| winapi-util | 0.1.11 | Unlicense OR MIT | termcolor (Windows) |
| windows_aarch64_gnullvm | 0.42.2 | MIT OR Apache-2.0 | windows-targets |
| windows_aarch64_msvc | 0.42.2 | MIT OR Apache-2.0 | windows-targets |
| windows_i686_gnu | 0.42.2 | MIT OR Apache-2.0 | windows-targets |
| windows_i686_msvc | 0.42.2 | MIT OR Apache-2.0 | windows-targets |
| windows_x86_64_gnu | 0.42.2 | MIT OR Apache-2.0 | windows-targets |
| windows_x86_64_gnullvm | 0.42.2 | MIT OR Apache-2.0 | windows-targets |
| windows_x86_64_msvc | 0.42.2 | MIT OR Apache-2.0 | windows-targets |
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
| windows-sys | 0.61.2 | MIT OR Apache-2.0 | winapi-util (Windows) |
| windows-targets | 0.42.2 | MIT OR Apache-2.0 | windows-sys |
| windows-threading | 0.2.1 | MIT OR Apache-2.0 | cadiag |
| windows | 0.62.2 | MIT OR Apache-2.0 | cadiag |
| winnow | 1.0.5 | MIT | cadiag |
| zmij | 1.0.23 | MIT | serde_json |
|---|---|---|---|

### Dependensi Cargo kerangka desktop (`apps/desktop/src-tauri`)

Kerangka Tauri v2 (`cadiag-desktop`) punya ruang kerja Cargo sendiri sehingga daftar ini
mencakup dependensi untuk target Windows dan Linux (B4) yang benar-benar ikut terbangun.
Dependensi khusus target lain (mis. UEFI) tidak termasuk. Semua lisensi lolos aturan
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



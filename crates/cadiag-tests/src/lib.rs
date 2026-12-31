//! Tes stres, RAM, kecepatan, dan audio.
//!
//! Tahap 3 (CD-021) berisi mesin audio FR-11: kanal kiri, kanan, sapuan nada,
//! dan level mikrofon. Generator sinyal murni dapat diuji tanpa perangkat
//! keras; integrasi `cpal` ada di [`audio::perangkat`] dan tidak pernah
//! menyimpan suara ke disk.

#![forbid(unsafe_code)]

pub mod audio;

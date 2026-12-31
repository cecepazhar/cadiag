//! Ikatan tipe TypeScript untuk tipe yang serialisasinya ditulis sendiri.
//!
//! `Value<T>` dan `Section<T>` punya bentuk JSON khusus (lihat `value.rs` dan
//! `snapshot.rs`), sehingga deklarasi TypeScript-nya juga ditulis sendiri agar
//! persis sama dengan JSON. Modul ini hanya aktif dengan fitur `ts`, dipakai
//! alat `cadiag-bindings` untuk membuat berkas TypeScript.

use std::path::PathBuf;

use ts_rs::{Config, Dummy, TS, TypeVisitor};

use crate::{Quality, Reason, Section, Source, Value};

/// Berkas tujuan seluruh tipe model.
const BERKAS: &str = "cadiag-model.ts";

impl<T: TS + 'static> TS for Value<T> {
    type WithoutGenerics = Value<Dummy>;
    type OptionInnerType = Self;

    fn name(cfg: &Config) -> String {
        format!("Value<{}>", T::name(cfg))
    }

    fn inline(cfg: &Config) -> String {
        format!(
            "{{ value: {}; quality: Quality; source: Source }} | {{ value: null; reason: Reason }}",
            T::inline(cfg)
        )
    }

    fn decl(_cfg: &Config) -> String {
        "type Value<T> = { value: T; quality: Quality; source: Source } | { value: null; reason: Reason };".to_string()
    }

    fn decl_concrete(cfg: &Config) -> String {
        format!("type Value = {};", <Self as TS>::inline(cfg))
    }

    fn output_path() -> Option<PathBuf> {
        Some(PathBuf::from(BERKAS))
    }

    fn visit_dependencies(v: &mut impl TypeVisitor)
    where
        Self: 'static,
    {
        v.visit::<T>();
        <T as TS>::visit_generics(v);
        <T as TS>::visit_dependencies(v);
        v.visit::<Quality>();
        <Quality as TS>::visit_dependencies(v);
        v.visit::<Source>();
        <Source as TS>::visit_dependencies(v);
        v.visit::<Reason>();
        <Reason as TS>::visit_dependencies(v);
    }

    fn visit_generics(v: &mut impl TypeVisitor)
    where
        Self: 'static,
    {
        v.visit::<T>();
        <T as TS>::visit_generics(v);
    }
}

impl<T: TS + 'static> TS for Section<T> {
    type WithoutGenerics = Section<Dummy>;
    type OptionInnerType = Self;

    fn name(cfg: &Config) -> String {
        format!("Section<{}>", T::name(cfg))
    }

    fn inline(cfg: &Config) -> String {
        format!(
            "{{ status: \"ok\"; data: {} }} | {{ status: \"unavailable\"; reason: Reason }}",
            T::inline(cfg)
        )
    }

    fn decl(_cfg: &Config) -> String {
        "type Section<T> = { status: \"ok\"; data: T } | { status: \"unavailable\"; reason: Reason };".to_string()
    }

    fn decl_concrete(cfg: &Config) -> String {
        format!("type Section = {};", <Self as TS>::inline(cfg))
    }

    fn output_path() -> Option<PathBuf> {
        Some(PathBuf::from(BERKAS))
    }

    fn visit_dependencies(v: &mut impl TypeVisitor)
    where
        Self: 'static,
    {
        v.visit::<T>();
        <T as TS>::visit_generics(v);
        <T as TS>::visit_dependencies(v);
        v.visit::<Reason>();
        <Reason as TS>::visit_dependencies(v);
    }

    fn visit_generics(v: &mut impl TypeVisitor)
    where
        Self: 'static,
    {
        v.visit::<T>();
        <T as TS>::visit_generics(v);
    }
}

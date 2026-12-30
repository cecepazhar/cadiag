//! Pemilihan bahasa keluaran CLI.
//!
//! Urutan pilihan (04-Keputusan bagian 2 B6): `--lang`, lalu `CADIAG_LANG`,
//! lalu `LANG` dan `LC_ALL`, lalu Inggris sebagai cadangan. Deteksi bahasa
//! sistem operasi secara langsung belum ada (CD-050).

use cadiag_rules::Bahasa;

/// Bahasa dari kode `id` atau `en`; tidak peka huruf besar.
pub fn dari_kode(teks: &str) -> Option<Bahasa> {
    match teks.trim().to_ascii_lowercase().as_str() {
        "id" => Some(Bahasa::Indonesia),
        "en" => Some(Bahasa::Inggris),
        _ => None,
    }
}

/// Bahasa dari argumen `--lang` sebelum clap mengurai argumen.
///
/// Mengenali `--lang en` dan `--lang=en`. Nilai yang tidak dikenal
/// menghasilkan `None`; clap kemudian memberi galat argumen.
pub fn dari_args<I: IntoIterator<Item = String>>(args: I) -> Option<Bahasa> {
    let mut sisa = args.into_iter();
    while let Some(argumen) = sisa.next() {
        if argumen == "--lang" {
            return sisa.next().and_then(|nilai| dari_kode(&nilai));
        }
        if let Some(nilai) = argumen.strip_prefix("--lang=") {
            return dari_kode(nilai);
        }
    }
    None
}

/// Bahasa baku dari lingkungan proses.
pub fn baku() -> Bahasa {
    baku_dengan(|nama| std::env::var(nama).ok())
}

/// Bahasa baku dengan pembaca variabel lingkungan yang bisa diganti saat uji.
///
/// `LANG=id_ID.UTF-8` dibaca sebagai Indonesia; nilai yang tidak dikenal
/// dilewati. Tanpa satu pun yang cocok, bahasa Inggris.
pub fn baku_dengan<F: Fn(&str) -> Option<String>>(baca: F) -> Bahasa {
    for nama in ["CADIAG_LANG", "LANG", "LC_ALL"] {
        let Some(nilai) = baca(nama) else { continue };
        if let Some(bahasa) = dari_kode(&nilai) {
            return bahasa;
        }
        let awalan = nilai.split(['_', '-', '.', '@']).next().unwrap_or_default();
        if let Some(bahasa) = dari_kode(awalan) {
            return bahasa;
        }
    }
    Bahasa::Inggris
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn argumen(daftar: &[&str]) -> Vec<String> {
        daftar.iter().map(|s| (*s).to_string()).collect()
    }

    fn env(pasangan: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let peta: HashMap<String, String> = pasangan
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect();
        move |nama: &str| peta.get(nama).cloned()
    }

    #[test]
    fn kode_bahasa_id_dan_en() {
        assert_eq!(dari_kode("id"), Some(Bahasa::Indonesia));
        assert_eq!(dari_kode("en"), Some(Bahasa::Inggris));
        assert_eq!(dari_kode("ID"), Some(Bahasa::Indonesia));
        assert_eq!(dari_kode(" en "), Some(Bahasa::Inggris));
        assert_eq!(dari_kode("fr"), None);
        assert_eq!(dari_kode(""), None);
    }

    #[test]
    fn argumen_lang_dua_bentuk() {
        assert_eq!(
            dari_args(argumen(&["--lang", "id"])),
            Some(Bahasa::Indonesia)
        );
        assert_eq!(dari_args(argumen(&["--lang=en"])), Some(Bahasa::Inggris));
        assert_eq!(
            dari_args(argumen(&["doctor", "--json", "--lang", "en"])),
            Some(Bahasa::Inggris)
        );
        assert_eq!(dari_args(argumen(&["doctor"])), None);
        assert_eq!(dari_args(argumen(&["--lang"])), None);
        assert_eq!(dari_args(argumen(&["--lang", "fr"])), None);
    }

    #[test]
    fn lingkungan_cadiag_lang_menang_atas_lang() {
        let baca = env(&[("CADIAG_LANG", "id"), ("LANG", "en_US.UTF-8")]);
        assert_eq!(baku_dengan(baca), Bahasa::Indonesia);
    }

    #[test]
    fn lingkungan_lang_bentuk_lokal_dengan_awalan() {
        assert_eq!(
            baku_dengan(env(&[("LANG", "id_ID.UTF-8")])),
            Bahasa::Indonesia
        );
        assert_eq!(baku_dengan(env(&[("LC_ALL", "id-ID")])), Bahasa::Indonesia);
        assert_eq!(
            baku_dengan(env(&[("LANG", "en_US.UTF-8")])),
            Bahasa::Inggris
        );
        assert_eq!(
            baku_dengan(env(&[("LANG", "de_DE.UTF-8")])),
            Bahasa::Inggris
        );
        assert_eq!(baku_dengan(env(&[])), Bahasa::Inggris);
    }

    #[test]
    fn nilai_lingkungan_asing_dilewati() {
        let baca = env(&[("CADIAG_LANG", "xx"), ("LANG", "id_ID.UTF-8")]);
        assert_eq!(baku_dengan(baca), Bahasa::Indonesia);
    }
}

//! Teks dua bahasa (Indonesia dan Inggris) untuk mesin audio.

/// Bahasa teks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Bahasa {
    /// Bahasa Indonesia.
    Indonesia,
    /// English.
    Inggris,
}

impl Bahasa {
    /// Kode bahasa: `id` atau `en`.
    pub fn kode(self) -> &'static str {
        match self {
            Bahasa::Indonesia => "id",
            Bahasa::Inggris => "en",
        }
    }
}

/// Teks yang tersedia dalam Bahasa Indonesia dan Inggris.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Teks {
    /// Teks Bahasa Indonesia.
    pub id: &'static str,
    /// Teks English.
    pub en: &'static str,
}

impl Teks {
    /// Membentuk teks dua bahasa.
    pub const fn new(id: &'static str, en: &'static str) -> Self {
        Teks { id, en }
    }

    /// Teks dalam bahasa yang dipilih.
    pub fn pilih(self, bahasa: Bahasa) -> &'static str {
        match bahasa {
            Bahasa::Indonesia => self.id,
            Bahasa::Inggris => self.en,
        }
    }
}

/// Hitung mundur 3 detik sebelum suara dimulai.
pub const HITUNG_MUNDUR_3: Teks = Teks::new(
    "Hitung mundur 3 detik sebelum suara dimulai",
    "3-second countdown before sound starts",
);
/// Hitung mundur 2 detik.
pub const HITUNG_MUNDUR_2: Teks = Teks::new(
    "Hitung mundur 2 detik sebelum suara dimulai",
    "2-second countdown before sound starts",
);
/// Hitung mundur 1 detik.
pub const HITUNG_MUNDUR_1: Teks = Teks::new(
    "Hitung mundur 1 detik sebelum suara dimulai",
    "1-second countdown before sound starts",
);
/// Hitung mundur umum.
pub const HITUNG_MUNDUR: Teks = Teks::new(
    "Hitung mundur sebelum tes audio dimulai",
    "Countdown before the audio test starts",
);
/// Memutar nada di kanal kiri.
pub const MULAI_KIRI: Teks = Teks::new(
    "Memutar nada di kanal kiri",
    "Playing tone on the left channel",
);
/// Memutar nada di kanal kanan.
pub const MULAI_KANAN: Teks = Teks::new(
    "Memutar nada di kanal kanan",
    "Playing tone on the right channel",
);
/// Memutar nada di kedua kanal.
pub const MULAI_KEDUANYA: Teks = Teks::new(
    "Memutar nada di kedua kanal",
    "Playing tone on both channels",
);
/// Memutar sapuan nada.
pub const SAPUAN: Teks = Teks::new("Memutar sapuan nada", "Playing tone sweep");
/// Mengukur level mikrofon.
pub const MIKROFON: Teks = Teks::new("Mengukur level mikrofon", "Measuring microphone level");
/// Tes audio selesai.
pub const SELESAI: Teks = Teks::new("Tes audio selesai", "Audio test complete");
/// Tes audio dibatalkan.
pub const DIBATALKAN: Teks = Teks::new("Tes audio dibatalkan", "Audio test cancelled");
/// Perangkat audio tidak tersedia.
pub const TANPA_PERANGKAT: Teks = Teks::new(
    "Perangkat audio tidak tersedia",
    "Audio device is not available",
);
/// Mikrofon tidak tersedia.
pub const MIKROFON_TANPA_PERANGKAT: Teks =
    Teks::new("Mikrofon tidak tersedia", "Microphone is not available");
/// Perangkat audio tidak mendukung dua kanal.
pub const KANAL_TIDAK_DIDUKUNG: Teks = Teks::new(
    "Perangkat audio tidak mendukung dua kanal",
    "Audio device does not support two channels",
);
/// Format sampel perangkat audio tidak didukung.
pub const FORMAT_TIDAK_DIDUKUNG: Teks = Teks::new(
    "Format sampel perangkat audio tidak didukung",
    "Audio device sample format is not supported",
);
/// Gagal membuka atau memulai aliran audio.
pub const GAGAL_STREAM: Teks = Teks::new(
    "Gagal membuka aliran audio",
    "Failed to open the audio stream",
);
/// Frekuensi nada tidak valid.
pub const FREKUENSI_TIDAK_VALID: Teks = Teks::new(
    "Frekuensi harus di atas 0 dan di bawah setengah laju sampel",
    "Frequency must be above 0 and below half the sample rate",
);
/// Sapuan nada tidak valid.
pub const SAPUAN_TIDAK_VALID: Teks = Teks::new(
    "Frekuensi awal dan akhir sapuan harus di atas 0 dan di bawah setengah laju sampel",
    "Sweep start and end frequencies must be above 0 and below half the sample rate",
);
/// Durasi tes tidak valid.
pub const DURASI_TIDAK_VALID: Teks = Teks::new(
    "Durasi harus lebih dari 0 milidetik",
    "Duration must be greater than 0 milliseconds",
);
/// Amplitudo tidak valid.
pub const AMPLITUDO_TIDAK_VALID: Teks = Teks::new(
    "Amplitudo harus di antara 0 dan 1",
    "Amplitude must be between 0 and 1",
);
/// Laju sampel tidak valid.
pub const LAJU_SAMPEL_TIDAK_VALID: Teks = Teks::new(
    "Laju sampel harus lebih dari 0",
    "Sample rate must be greater than 0",
);
/// Persentase volume tidak valid.
pub const VOLUME_TIDAK_VALID: Teks = Teks::new(
    "Volume harus di antara 0 dan 100 persen",
    "Volume must be between 0 and 100 percent",
);
/// Tidak ada sampel untuk diukur.
pub const DATA_KOSONG: Teks = Teks::new("Tidak ada sampel untuk diukur", "No samples to measure");
/// Sampel berisi nilai tidak hingga.
pub const SAMPEL_TIDAK_VALID: Teks = Teks::new(
    "Sampel berisi nilai tidak hingga",
    "Samples contain non-finite values",
);
/// Sinyal hening sehingga dBFS tidak terdefinisi.
pub const SINYAL_HENING: Teks = Teks::new(
    "Sinyal hening sehingga level dBFS tidak terdefinisi",
    "Silent signal, so the dBFS level is undefined",
);

/// Teks hitung mundur untuk sisa detik 3, 2, atau 1.
pub fn teks_hitung_mundur(detik: u8) -> Teks {
    match detik {
        3 => HITUNG_MUNDUR_3,
        2 => HITUNG_MUNDUR_2,
        1 => HITUNG_MUNDUR_1,
        _ => HITUNG_MUNDUR,
    }
}

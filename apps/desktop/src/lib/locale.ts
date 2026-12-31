import { detectLocale, type Locale } from '@cadiag/ui';

const KEY = 'cadiag-locale';

/** Bahasa awal: pilihan tersimpan, lalu bahasa OS, cadangan Inggris (B6). */
export function initialLocale(): Locale {
  try {
    const stored = localStorage.getItem(KEY);
    if (stored === 'id' || stored === 'en') {
      return stored;
    }
  } catch {
    // localStorage tidak tersedia: pakai bahasa OS.
  }
  const language = typeof navigator !== 'undefined' ? navigator.language : undefined;
  return detectLocale(language);
}

export function rememberLocale(locale: Locale): void {
  try {
    localStorage.setItem(KEY, locale);
  } catch {
    // abaikan: pilihan tetap berlaku untuk sesi ini.
  }
  document.documentElement.lang = locale;
}

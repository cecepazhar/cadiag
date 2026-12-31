export type ThemeMode = 'light' | 'dark';

const KEY = 'theme';

/** Tema CAUI saat ini dari kelas `dark` pada elemen html. */
export function currentTheme(): ThemeMode {
  if (typeof document === 'undefined') {
    return 'dark';
  }
  return document.documentElement.classList.contains('dark') ? 'dark' : 'light';
}

export function applyTheme(theme: ThemeMode): void {
  document.documentElement.classList.toggle('dark', theme === 'dark');
  try {
    localStorage.setItem(KEY, theme);
  } catch {
    // abaikan: tema tetap berlaku untuk sesi ini.
  }
}

export function nextTheme(theme: ThemeMode): ThemeMode {
  return theme === 'dark' ? 'light' : 'dark';
}

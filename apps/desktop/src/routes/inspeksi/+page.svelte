<script lang="ts">
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { Button } from '@cecepazhar/caui';
  import { GuidedInspection, TitleBar, t, type AdaptorAudio, type Locale } from '@cadiag/ui';
  import {
    audioJalankan,
    audioKetersediaan,
    closeWindow,
    fetchSnapshot,
    isTauri,
    minimizeWindow,
    stresBatal,
    stresCpu,
    toggleMaximizeWindow,
  } from '$lib/desktop';
  import { initialLocale, rememberLocale } from '$lib/locale';
  import { applyTheme, currentTheme, nextTheme, type ThemeMode } from '$lib/theme';

  // Hanya status langkah, alasan lewati, dan ringkasan penilaian yang disimpan;
  // tidak ada identitas mesin, suara, gambar, atau ketikan.
  const STORAGE_KEY = 'cadiag-inspeksi-v1';

  let locale = $state<Locale>('en');
  let theme = $state<ThemeMode>('dark');
  const desktop = isTauri();

  const audioAdaptor: AdaptorAudio = {
    ketersediaan: audioKetersediaan,
    jalankan: audioJalankan,
  };

  function muatKeadaan(): string | null {
    try {
      return localStorage.getItem(STORAGE_KEY);
    } catch {
      return null;
    }
  }

  function simpanKeadaan(json: string): void {
    try {
      localStorage.setItem(STORAGE_KEY, json);
    } catch {
      // Penyimpanan tidak tersedia: inspeksi tetap berjalan untuk sesi ini.
    }
  }

  function hapusKeadaan(): void {
    try {
      localStorage.removeItem(STORAGE_KEY);
    } catch {
      // abaikan
    }
  }

  function changeLocale(code: string): void {
    const next: Locale = code === 'id' ? 'id' : 'en';
    locale = next;
    rememberLocale(next);
  }

  function toggleTheme(): void {
    theme = nextTheme(theme);
    applyTheme(theme);
  }

  async function guard(action: () => Promise<void>): Promise<void> {
    try {
      await action();
    } catch {
      // Di luar Tauri (pratinjau browser) tombol jendela tidak berefek.
    }
  }

  onMount(() => {
    locale = initialLocale();
    rememberLocale(locale);
    theme = currentTheme();
  });
</script>

<div class="flex h-screen min-h-0 flex-col bg-[var(--ca-canvas)] text-[var(--ca-text-primary)]">
  <TitleBar
    {locale}
    onminimize={() => void guard(minimizeWindow)}
    onmaximize={() => void guard(toggleMaximizeWindow)}
    onclose={() => void guard(closeWindow)}
  >
    <Button variant="ghost" size="sm" onclick={toggleTheme}>
      {theme === 'dark' ? t(locale, 'themeLight') : t(locale, 'themeDark')}
    </Button>
    <div class="flex items-center gap-1" role="group" aria-label={t(locale, 'language')}>
      <span data-testid="locale-id" class="inline-flex">
        <Button variant={locale === 'id' ? 'primary' : 'ghost'} size="sm" onclick={() => changeLocale('id')}>
          ID
        </Button>
      </span>
      <span data-testid="locale-en" class="inline-flex">
        <Button variant={locale === 'en' ? 'primary' : 'ghost'} size="sm" onclick={() => changeLocale('en')}>
          EN
        </Button>
      </span>
    </div>
  </TitleBar>

  <main class="min-h-0 flex-1 overflow-hidden">
    <GuidedInspection
      {locale}
      audio={audioAdaptor}
      loadSnapshot={desktop ? fetchSnapshot : undefined}
      runStress={desktop ? stresCpu : undefined}
      runCancel={desktop ? stresBatal : undefined}
      loadState={muatKeadaan}
      saveState={simpanKeadaan}
      clearState={hapusKeadaan}
      onOpenScreenTest={() => void goto('/tes-layar')}
    />
  </main>
</div>

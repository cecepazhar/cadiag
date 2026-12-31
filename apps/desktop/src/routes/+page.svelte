<script lang="ts">
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { Button } from '@cecepazhar/caui';
  import { DiagnosticDashboard, TitleBar, t, type DiagnosticResult, type Locale } from '@cadiag/ui';
  import { closeWindow, fetchSnapshot, isTauri, minimizeWindow, toggleMaximizeWindow } from '$lib/desktop';
  import { initialLocale, rememberLocale } from '$lib/locale';
  import { applyTheme, currentTheme, nextTheme, type ThemeMode } from '$lib/theme';

  let locale = $state<Locale>('en');
  let theme = $state<ThemeMode>('dark');
  let result = $state<DiagnosticResult | null>(null);
  let loading = $state(true);
  let failure = $state<{ key: 'notDesktop' | 'loadError'; detail: string } | null>(null);

  const errorText = $derived(
    failure ? `${t(locale, failure.key)}${failure.detail ? `: ${failure.detail}` : ''}` : null,
  );

  async function load(): Promise<void> {
    loading = true;
    failure = null;
    if (!isTauri()) {
      result = null;
      failure = { key: 'notDesktop', detail: '' };
      loading = false;
      return;
    }
    try {
      result = await fetchSnapshot();
    } catch (e) {
      result = null;
      failure = { key: 'loadError', detail: e instanceof Error ? e.message : String(e) };
    } finally {
      loading = false;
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
    void load();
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
      <Button variant={locale === 'id' ? 'primary' : 'ghost'} size="sm" onclick={() => changeLocale('id')}>
        ID
      </Button>
      <Button variant={locale === 'en' ? 'primary' : 'ghost'} size="sm" onclick={() => changeLocale('en')}>
        EN
      </Button>
    </div>
  </TitleBar>

  <main class="min-h-0 flex-1">
    <DiagnosticDashboard
      {result}
      {locale}
      {loading}
      error={errorText}
      onRefresh={() => void load()}
      onScreenTest={() => void goto('/tes-layar')}
    />
  </main>
</div>

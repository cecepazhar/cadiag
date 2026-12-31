<script lang="ts">
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { Button } from '@cecepazhar/caui';
  import {
    ScreenTest,
    TitleBar,
    t,
    type DiagnosticResult,
    type EdidMonitor,
    type LayarMonitor,
    type Locale,
  } from '@cadiag/ui';
  import {
    closeWindow,
    enterScreenTest,
    fetchMonitors,
    fetchSnapshot,
    isTauri,
    leaveScreenTest,
    minimizeWindow,
    toggleMaximizeWindow,
  } from '$lib/desktop';
  import { initialLocale, rememberLocale } from '$lib/locale';
  import { applyTheme, currentTheme, nextTheme, type ThemeMode } from '$lib/theme';

  let locale = $state<Locale>('en');
  let theme = $state<ThemeMode>('dark');
  let monitors = $state<LayarMonitor[]>([]);
  let edidMonitors = $state<EdidMonitor[]>([]);
  let loading = $state(true);
  let notDesktop = $state(false);
  let failure = $state<string | null>(null);

  const errorText = $derived(
    failure ? `${t(locale, 'screenPrepareError')}${failure ? `: ${failure}` : ''}` : null,
  );

  /** Nama dan resolusi monitor EDID dari snapshot; bagian kosong diabaikan. */
  function edidDari(result: DiagnosticResult): EdidMonitor[] {
    const gpu = result.snapshot.sections.gpu;
    if (!gpu || gpu.status !== 'ok') {
      return [];
    }
    const raw = gpu.data.monitors;
    if (!raw || raw.value === null) {
      return [];
    }
    return raw.value.map((m) => ({
      name: m.name && m.name.value !== null ? String(m.name.value) : null,
      width: m.resolution_x && m.resolution_x.value !== null ? Number(m.resolution_x.value) : null,
      height: m.resolution_y && m.resolution_y.value !== null ? Number(m.resolution_y.value) : null,
    }));
  }

  async function load(): Promise<void> {
    loading = true;
    failure = null;
    if (!isTauri()) {
      notDesktop = true;
      loading = false;
      return;
    }
    try {
      const [osMonitors, snapshot] = await Promise.all([
        fetchMonitors(),
        fetchSnapshot().catch(() => null),
      ]);
      monitors = osMonitors;
      edidMonitors = snapshot ? edidDari(snapshot) : [];
    } catch (e) {
      failure = e instanceof Error ? e.message : String(e);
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
    {#if loading}
      <div class="flex h-full items-center justify-center p-6 text-xs text-[var(--ca-text-secondary)]">
        {t(locale, 'screenPreparing')}
      </div>
    {:else if notDesktop}
      <div class="mx-auto flex h-full max-w-xl flex-col items-center justify-center gap-4 p-6">
        <p class="text-sm text-[var(--ca-text-primary)]">{t(locale, 'screenNotDesktop')}</p>
        <Button variant="secondary" size="sm" onclick={() => void goto('/')}>
          {t(locale, 'screenDoneBack')}
        </Button>
      </div>
    {:else if errorText}
      <div class="mx-auto flex h-full max-w-xl flex-col items-center justify-center gap-4 p-6">
        <p class="text-sm text-[var(--ca-text-primary)]" role="alert" data-testid="layar-galat">{errorText}</p>
        <Button variant="secondary" size="sm" onclick={() => void load()}>
          {t(locale, 'retry')}
        </Button>
      </div>
    {:else}
      <ScreenTest
        {locale}
        {monitors}
        {edidMonitors}
        onRequestFullscreen={enterScreenTest}
        onRestoreWindow={leaveScreenTest}
        onExit={() => void goto('/')}
      />
    {/if}
  </main>
</div>

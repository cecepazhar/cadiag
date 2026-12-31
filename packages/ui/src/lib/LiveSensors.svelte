<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { Badge, Button, Card } from '@cecepazhar/caui';
  import ValueView from './ValueView.svelte';
  import { t, type Locale } from './i18n.js';
  import {
    SENSOR_LANGSUNG_INTERVAL_MS,
    describeSensorSection,
    type SectionView,
  } from './snapshot-view.js';
  import type { HasilSensorLangsung } from './types.js';

  let {
    locale,
    read,
    intervalMs = SENSOR_LANGSUNG_INTERVAL_MS,
  }: {
    locale: Locale;
    read: (() => Promise<HasilSensorLangsung>) | null;
    intervalMs?: number;
  } = $props();

  let hasil = $state<HasilSensorLangsung | null>(null);
  let failure = $state<string | null>(null);
  let loading = $state(false);
  let running = $state(true);
  let timer: ReturnType<typeof setTimeout> | null = null;
  let aktif = false;

  const view: SectionView | null = $derived(
    hasil ? describeSensorSection(locale, hasil.sensors) : null,
  );
  const errorReason: string = $derived(
    read === null ? t(locale, 'liveSensorsDesktopOnly') : (failure ?? ''),
  );

  function clearTimer(): void {
    if (timer !== null) {
      clearTimeout(timer);
      timer = null;
    }
  }

  async function baca(): Promise<void> {
    if (loading) {
      return;
    }
    if (read === null) {
      hasil = null;
      failure = null;
      loading = false;
      return;
    }
    loading = true;
    try {
      hasil = await read();
      failure = null;
    } catch (e) {
      failure = e instanceof Error ? e.message : String(e);
    } finally {
      loading = false;
    }
  }

  function jadwalkan(): void {
    clearTimer();
    if (!aktif || !running) {
      return;
    }
    timer = setTimeout(() => {
      void (async () => {
        if (!aktif) {
          return;
        }
        await baca();
        if (aktif && running) {
          jadwalkan();
        }
      })();
    }, intervalMs);
  }

  function toggleRunning(): void {
    running = !running;
    if (running) {
      void baca().then(() => {
        jadwalkan();
      });
    } else {
      clearTimer();
    }
  }

  function refresh(): void {
    void baca().then(() => {
      if (running) {
        jadwalkan();
      }
    });
  }

  onMount(() => {
    aktif = true;
    void baca().then(() => {
      jadwalkan();
    });
  });

  onDestroy(() => {
    aktif = false;
    clearTimer();
  });
</script>

<div data-testid="live-sensors">
  <Card class="border border-[var(--ca-border)] bg-[var(--ca-surface)]">
    <div class="flex flex-wrap items-start justify-between gap-2 border-b border-[var(--ca-border)] pb-2">
      <div class="min-w-0">
        <h2 class="text-xs font-semibold uppercase tracking-wider text-[var(--ca-text-muted)]">
          {t(locale, 'liveSensorsTitle')}
        </h2>
        <p class="mt-1 text-[11px] text-[var(--ca-text-muted)]">
          {t(locale, 'liveSensorsNote')}
          {t(locale, 'liveSensorsAuto')} ({Math.round(intervalMs / 1000)} s).
        </p>
      </div>
      <div class="flex items-center gap-2">
        <span class="inline-flex" data-testid="live-sensors-refresh">
          <Button variant="secondary" size="sm" disabled={loading} onclick={refresh}>
            {loading ? t(locale, 'liveSensorsReading') : t(locale, 'liveSensorsRefresh')}
          </Button>
        </span>
        <span class="inline-flex" data-testid="live-sensors-toggle">
          <Button variant="ghost" size="sm" onclick={toggleRunning}>
            {running ? t(locale, 'liveSensorsPause') : t(locale, 'liveSensorsResume')}
          </Button>
        </span>
      </div>
    </div>

    {#if read === null || failure !== null}
      <p class="mt-3 text-sm text-[var(--ca-text-secondary)]" data-testid="live-sensors-error">
        <Badge variant="warning" size="xs">{t(locale, 'unavailable')}</Badge>
        <span class="ml-2">{t(locale, 'liveSensorsError')} — {errorReason}</span>
      </p>
    {:else if view === null}
      <p class="mt-3 text-sm text-[var(--ca-text-secondary)]">
        {loading ? t(locale, 'liveSensorsReading') : t(locale, 'liveSensorsReading')}
      </p>
    {:else if view.status !== 'ok'}
      <p class="mt-3 text-sm text-[var(--ca-text-secondary)]" data-testid="live-sensors-reason">
        <span class="font-medium text-[var(--ca-text-primary)]">{t(locale, 'unavailable')}</span>
        — {view.reason}
      </p>
    {:else}
      {#if hasil}
        <p class="mt-2 text-[11px] text-[var(--ca-text-muted)]">
          {t(locale, 'liveSensorsUpdated')}:
          <span class="font-mono" data-testid="live-sensors-time">{hasil.taken_at}</span>
        </p>
      {/if}
      {#if view.fields.length > 0}
        <div class="mt-1">
          {#each view.fields as field (field.label)}
            <ValueView label={field.label} value={field.value} {locale} />
          {/each}
        </div>
      {/if}
      {#each view.groups as group, index (index)}
        <div class="mt-3 rounded-md border border-[var(--ca-border)] bg-[var(--ca-surface-base)] px-3 py-1">
          <h4 class="py-1.5 text-xs font-semibold uppercase tracking-wide text-[var(--ca-text-secondary)]">
            {group.title}
          </h4>
          {#each group.fields as field (field.label)}
            <ValueView label={field.label} value={field.value} {locale} />
          {/each}
        </div>
      {/each}
    {/if}
  </Card>
</div>

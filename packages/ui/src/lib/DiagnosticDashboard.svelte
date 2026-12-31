<script lang="ts">
  import { Button, Card } from '@cecepazhar/caui';
  import HealthCard from './HealthCard.svelte';
  import LiveSensors from './LiveSensors.svelte';
  import SectionPanel from './SectionPanel.svelte';
  import SummaryCard from './SummaryCard.svelte';
  import { t, type Locale } from './i18n.js';
  import { describeHealth, describeSnapshot, describeSummary } from './snapshot-view.js';
  import type { DiagnosticResult, SensorAdapter } from './types.js';

  let {
    result,
    locale,
    loading = false,
    error = null,
    sensorAdapter = null,
    onRefresh,
    onScreenTest,
  }: {
    result: DiagnosticResult | null;
    locale: Locale;
    loading?: boolean;
    error?: string | null;
    sensorAdapter?: SensorAdapter | null;
    onRefresh?: () => void;
    onScreenTest?: () => void;
  } = $props();

  const health = $derived(result ? describeHealth(locale, result.penilaian) : null);
  const summary = $derived(result ? describeSummary(locale, result.snapshot) : null);
  const sections = $derived(result ? describeSnapshot(locale, result.snapshot) : []);
</script>

<div class="flex h-full min-h-0 flex-col">
  <div class="flex flex-wrap items-center justify-between gap-3 border-b border-[var(--ca-border)] bg-[var(--ca-surface)] px-4 py-3">
    <div class="min-w-0">
      <h1 class="text-base font-semibold text-[var(--ca-text-primary)]">{t(locale, 'appTitle')}</h1>
      <p class="text-xs text-[var(--ca-text-secondary)]">
        {loading ? t(locale, 'scanning') : t(locale, 'subtitle')}
      </p>
    </div>
    <div class="flex items-center gap-2">
      {#if onScreenTest}
        <span class="inline-flex" data-testid="screen-test-open">
          <Button variant="secondary" size="sm" onclick={onScreenTest}>{t(locale, 'screenTestOpen')}</Button>
        </span>
      {/if}
      {#if onRefresh}
        <Button variant="secondary" size="sm" disabled={loading} onclick={onRefresh}>
          {loading ? t(locale, 'scanning') : t(locale, 'refresh')}
        </Button>
      {/if}
    </div>
  </div>

  <div class="min-h-0 flex-1 overflow-y-auto p-4">
    {#if error}
      <div class="rounded-lg border border-[var(--ca-danger)]/50 bg-[var(--ca-danger)]/10 p-4 text-sm text-[var(--ca-text-primary)]">
        <p class="font-semibold">{t(locale, 'loadError')}</p>
        <p class="mt-1 break-words text-[var(--ca-text-secondary)]">{error}</p>
        {#if onRefresh}
          <div class="mt-3">
            <Button variant="primary" size="sm" onclick={onRefresh}>{t(locale, 'retry')}</Button>
          </div>
        {/if}
      </div>
    {/if}

    {#if result && health}
      <div class="grid grid-cols-1 gap-4 xl:grid-cols-[minmax(0,1fr)_minmax(0,1fr)]">
        {#if summary}
          <SummaryCard summary={summary} {locale} />
        {/if}
        <HealthCard {health} {locale} />
      </div>

      <div class="mt-4 grid grid-cols-1 gap-4 xl:grid-cols-[minmax(0,1fr)_minmax(0,1fr)]">
        <LiveSensors {locale} read={sensorAdapter ? sensorAdapter.baca : null} />

        <Card class="border border-[var(--ca-border)] bg-[var(--ca-surface)]">
          <h2 class="text-xs font-semibold uppercase tracking-wider text-[var(--ca-text-muted)]">
            {t(locale, 'snapshotMeta')}
          </h2>
          <dl class="mt-2 grid grid-cols-1 gap-y-1 text-xs sm:grid-cols-[auto_minmax(0,1fr)] sm:gap-x-3">
            <dt class="text-[var(--ca-text-secondary)]">{t(locale, 'takenAt')}</dt>
            <dd class="break-all font-mono text-[var(--ca-text-primary)]">{result.snapshot.taken_at}</dd>
            <dt class="text-[var(--ca-text-secondary)]">{t(locale, 'toolVersion')}</dt>
            <dd class="font-mono text-[var(--ca-text-primary)]">{result.snapshot.tool_version}</dd>
            <dt class="text-[var(--ca-text-secondary)]">{t(locale, 'machineId')}</dt>
            <dd class="break-all font-mono text-[var(--ca-text-primary)]">{result.snapshot.machine_id}</dd>
            <dt class="text-[var(--ca-text-secondary)]">{t(locale, 'snapshotStatus')}</dt>
            <dd class="text-[var(--ca-text-primary)]">
              {result.snapshot.elevated ? t(locale, 'elevatedYes') : t(locale, 'elevatedNo')}
            </dd>
          </dl>
        </Card>
      </div>

      <h2 class="mt-5 mb-2 text-xs font-semibold uppercase tracking-wider text-[var(--ca-text-muted)]">
        {t(locale, 'sectionsTitle')}
      </h2>
      <div class="grid grid-cols-1 gap-4 2xl:grid-cols-2">
        {#each sections as section (section.key)}
          <SectionPanel view={section} {locale} />
        {/each}
      </div>
    {/if}
  </div>
</div>

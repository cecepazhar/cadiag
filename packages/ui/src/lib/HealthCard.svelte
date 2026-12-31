<script lang="ts">
  import { Badge, Card } from '@cecepazhar/caui';
  import { t, type Locale } from './i18n.js';
  import type { HealthView } from './snapshot-view.js';

  let { health, locale }: { health: HealthView; locale: Locale } = $props();

  const gradeVariant = $derived(
    health.grade === 'A'
      ? 'success'
      : health.grade === 'B'
        ? 'warning'
        : health.grade === 'C' || health.grade === 'D'
          ? 'danger'
          : 'neutral',
  );
</script>

<Card class="border border-[var(--ca-border)] bg-[var(--ca-surface)]">
  <div class="flex flex-wrap items-start justify-between gap-3">
    <div class="min-w-0">
      <h2 class="text-xs font-semibold uppercase tracking-wider text-[var(--ca-text-muted)]">
        {t(locale, 'healthTitle')}
      </h2>
      <p class="mt-1 text-sm text-[var(--ca-text-primary)]">{t(locale, health.gradeText)}</p>
      <p class="mt-1 text-[11px] text-[var(--ca-text-muted)]">
        {t(locale, 'ruleVersion')}: {health.ruleVersion}
      </p>
    </div>
    <span
      class="flex h-14 w-14 shrink-0 items-center justify-center rounded-xl border border-[var(--ca-border)] bg-[var(--ca-surface-base)] text-2xl font-bold text-[var(--ca-text-primary)]"
      data-testid="health-grade"
    >
      {health.grade}
    </span>
  </div>

  <div class="mt-4">
    <h3 class="text-xs font-semibold uppercase tracking-wider text-[var(--ca-text-muted)]">
      {t(locale, 'findings')} ({health.findings.length})
    </h3>
    {#if health.findings.length === 0}
      <p class="mt-1 text-sm text-[var(--ca-text-secondary)]">{t(locale, 'noFindings')}</p>
    {:else}
      <ul class="mt-2 space-y-2">
        {#each health.findings as finding (finding.rule + (finding.subject ?? ''))}
          <li class="rounded-md border border-[var(--ca-border)] bg-[var(--ca-surface-base)] p-3">
            <div class="flex flex-wrap items-center gap-2">
              <Badge variant={finding.grade === 'D' || finding.grade === 'C' ? 'danger' : 'warning'} size="xs">
                {finding.grade}
              </Badge>
              <span class="font-mono text-[10px] text-[var(--ca-text-muted)]">{finding.rule}</span>
              <span class="text-sm font-medium text-[var(--ca-text-primary)]">{finding.title}</span>
            </div>
            {#if finding.subject}
              <p class="mt-1 text-xs text-[var(--ca-text-secondary)]">{finding.subject}</p>
            {/if}
            <p class="mt-1 text-xs text-[var(--ca-text-secondary)]">
              {t(locale, 'sourceValue')}: {finding.sourceValue} ({finding.quality}; {finding.source}) —
              <span class="font-mono">{finding.path}</span>
            </p>
            <p class="mt-1 text-xs text-[var(--ca-text-secondary)]">
              <span class="font-medium text-[var(--ca-text-primary)]">{t(locale, 'advice')}:</span>
              {finding.advice}
            </p>
          </li>
        {/each}
      </ul>
    {/if}
  </div>

  {#if health.gaps.length > 0}
    <div class="mt-4">
      <h3 class="text-xs font-semibold uppercase tracking-wider text-[var(--ca-text-muted)]">
        {t(locale, 'gaps')} ({health.gaps.length})
      </h3>
      <ul class="mt-1 space-y-1">
        {#each health.gaps as gap (gap.path)}
          <li class="text-xs text-[var(--ca-text-secondary)]">
            <span class="font-mono">{gap.path}</span> — {gap.reason}
          </li>
        {/each}
      </ul>
    </div>
  {/if}
</Card>

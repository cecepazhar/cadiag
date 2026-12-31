<script lang="ts">
  import { Card } from '@cecepazhar/caui';
  import ValueView from './ValueView.svelte';
  import { t, type Locale } from './i18n.js';
  import type { SummaryView } from './snapshot-view.js';

  let { summary, locale }: { summary: SummaryView; locale: Locale } = $props();
</script>

<div data-testid="summary-card">
  <Card class="border border-[var(--ca-border)] bg-[var(--ca-surface)]">
    <div class="flex flex-wrap items-center justify-between gap-2 border-b border-[var(--ca-border)] pb-2">
      <h2 class="text-xs font-semibold uppercase tracking-wider text-[var(--ca-text-muted)]">
        {t(locale, 'summaryTitle')}
      </h2>
      <span class="text-[11px] text-[var(--ca-text-muted)]">{t(locale, 'summaryNote')}</span>
    </div>
    <div class="mt-2">
      {#each summary.fields as field (field.label)}
        <ValueView label={field.label} value={field.value} {locale} />
      {/each}
    </div>
  </Card>
</div>

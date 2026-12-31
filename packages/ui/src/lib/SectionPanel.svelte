<script lang="ts">
  import { Card } from '@cecepazhar/caui';
  import ValueView from './ValueView.svelte';
  import { t, type Locale } from './i18n.js';
  import type { SectionView } from './snapshot-view.js';

  let { view, locale }: { view: SectionView; locale: Locale } = $props();

  const statusLabel = $derived(
    view.status === 'ok'
      ? t(locale, 'statusOk')
      : view.status === 'unavailable'
        ? t(locale, 'statusUnavailable')
        : t(locale, 'statusMissing'),
  );
</script>

<Card class="border border-[var(--ca-border)] bg-[var(--ca-surface)]">
  <div class="flex flex-wrap items-center justify-between gap-2 border-b border-[var(--ca-border)] pb-2">
    <h3 class="text-sm font-semibold tracking-wide text-[var(--ca-text-primary)]">{view.title}</h3>
    <span class="text-xs text-[var(--ca-text-secondary)]">
      {statusLabel}
    </span>
  </div>

  {#if view.status !== 'ok'}
    <p class="mt-3 text-sm text-[var(--ca-text-secondary)]">
      <span class="font-medium text-[var(--ca-text-primary)]">{t(locale, 'unavailable')}</span>
      — {view.reason}
    </p>
  {:else}
    {#if view.fields.length > 0}
      <div class="mt-2">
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

<script lang="ts">
  import { Badge } from '@cecepazhar/caui';
  import { qualityLabel, type DisplayValue } from './format.js';
  import { t, type Locale } from './i18n.js';

  let {
    label,
    value,
    locale,
  }: { label: string; value: DisplayValue; locale: Locale } = $props();

  const variant = $derived(
    value.kind !== 'present'
      ? 'warning'
      : value.quality === 'terukur'
        ? 'success'
        : value.quality === 'perkiraan'
          ? 'warning'
          : 'neutral',
  );
</script>

<div class="grid grid-cols-1 gap-1 border-b border-[var(--ca-border)]/60 py-1.5 last:border-b-0 sm:grid-cols-[minmax(9rem,0.55fr)_minmax(0,1fr)] sm:gap-3">
  <span class="text-xs text-[var(--ca-text-secondary)]">{label}</span>
  {#if value.kind === 'present'}
    <div class="flex flex-wrap items-baseline gap-x-2 gap-y-1 text-sm">
      <span class="break-words font-medium text-[var(--ca-text-primary)]">{value.text}</span>
      <Badge variant={variant} size="xs">{qualityLabel(value.quality, locale)}</Badge>
      <span class="font-mono text-[10px] text-[var(--ca-text-muted)]">{value.source}</span>
    </div>
  {:else}
    <div class="flex flex-wrap items-baseline gap-x-2 gap-y-1 text-sm">
      <Badge variant="warning" size="xs">{t(locale, 'unavailable')}</Badge>
      <span class="break-words text-[var(--ca-text-secondary)]">{value.reason}</span>
    </div>
  {/if}
</div>

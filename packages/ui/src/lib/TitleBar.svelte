<script lang="ts">
  import type { Snippet } from 'svelte';
  import { t, type Locale } from './i18n.js';

  let {
    title,
    locale,
    children,
    onminimize,
    onmaximize,
    onclose,
  }: {
    title?: string;
    locale: Locale;
    children?: Snippet;
    onminimize?: () => void;
    onmaximize?: () => void;
    onclose?: () => void;
  } = $props();

  const heading = $derived(title ?? t(locale, 'appTitle'));
</script>

<header
  data-tauri-drag-region
  class="flex h-10 shrink-0 select-none items-center justify-between border-b border-[var(--ca-border)] bg-[var(--ca-surface-base)] px-3"
>
  <div class="flex min-w-0 items-center gap-2" data-tauri-drag-region>
    <span class="h-2.5 w-2.5 shrink-0 rounded-full bg-[var(--ca-brand)]" aria-hidden="true"></span>
    <span class="truncate text-xs font-semibold tracking-wide text-[var(--ca-text-primary)]">{heading}</span>
  </div>

  <div class="flex items-center gap-2">
    {#if children}
      {@render children()}
    {/if}
    <div class="ml-1 flex items-center gap-1 border-l border-[var(--ca-border)] pl-2">
      {#if onminimize}
        <button
          type="button"
          class="no-drag flex h-7 w-7 items-center justify-center rounded-md border border-transparent text-[var(--ca-text-secondary)] transition-colors hover:border-[var(--ca-border)] hover:bg-[var(--ca-surface-subtle)] hover:text-[var(--ca-text-primary)]"
          title={t(locale, 'minimize')}
          aria-label={t(locale, 'minimize')}
          onclick={onminimize}
        >
          <svg viewBox="0 0 24 24" class="h-3.5 w-3.5" fill="none" stroke="currentColor" stroke-width="2">
            <path stroke-linecap="round" d="M5 12h14" />
          </svg>
        </button>
      {/if}
      {#if onmaximize}
        <button
          type="button"
          class="no-drag flex h-7 w-7 items-center justify-center rounded-md border border-transparent text-[var(--ca-text-secondary)] transition-colors hover:border-[var(--ca-border)] hover:bg-[var(--ca-surface-subtle)] hover:text-[var(--ca-text-primary)]"
          title={t(locale, 'maximize')}
          aria-label={t(locale, 'maximize')}
          onclick={onmaximize}
        >
          <svg viewBox="0 0 24 24" class="h-3.5 w-3.5" fill="none" stroke="currentColor" stroke-width="1.8">
            <rect x="5" y="5" width="14" height="14" rx="2" />
          </svg>
        </button>
      {/if}
      {#if onclose}
        <button
          type="button"
          class="no-drag flex h-7 w-7 items-center justify-center rounded-md border border-transparent text-[var(--ca-text-secondary)] transition-colors hover:border-[var(--ca-danger)]/40 hover:bg-[var(--ca-danger)]/15 hover:text-[var(--ca-danger)]"
          title={t(locale, 'close')}
          aria-label={t(locale, 'close')}
          onclick={onclose}
        >
          <svg viewBox="0 0 24 24" class="h-3.5 w-3.5" fill="none" stroke="currentColor" stroke-width="2">
            <path stroke-linecap="round" d="M6 6l12 12M18 6L6 18" />
          </svg>
        </button>
      {/if}
    </div>
  </div>
</header>

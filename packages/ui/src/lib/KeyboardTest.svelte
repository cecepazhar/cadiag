<script lang="ts">
  import { Button, Card } from '@cecepazhar/caui';
  import {
    TOMBOL_KEYBOARD,
    lepasSemuaKeyboard,
    lepasTombolKeyboard,
    persenKeyboardTeruji,
    statusKeyboardAwal,
    tekanTombolKeyboard,
    totalTombolKeyboard,
    type StatusKeyboard,
  } from './device-tests.js';
  import { t, type Locale } from './i18n.js';

  let { locale }: { locale: Locale } = $props();

  let aktif = $state(false);
  let status = $state<StatusKeyboard>(statusKeyboardAwal());

  const barisKeyboard = Array.from({ length: 6 }, (_, baris) =>
    TOMBOL_KEYBOARD.filter((tombol) => tombol.baris === baris),
  );
  const total = totalTombolKeyboard();
  const persen = $derived(persenKeyboardTeruji(status));
  const labelDitekan = $derived(
    status.ditekan
      .map((id) => TOMBOL_KEYBOARD.find((tombol) => tombol.id === id)?.label ?? id)
      .join(', '),
  );

  function ketikaTekan(event: KeyboardEvent): void {
    if (!aktif) {
      return;
    }
    event.preventDefault();
    if (event.repeat) {
      return;
    }
    status = tekanTombolKeyboard(status, event.code, event.key);
  }

  function ketikaLepas(event: KeyboardEvent): void {
    if (!aktif) {
      return;
    }
    event.preventDefault();
    status = lepasTombolKeyboard(status, event.code);
  }

  function ketikaKabur(): void {
    if (aktif) {
      status = lepasSemuaKeyboard(status);
    }
  }

  function mulai(): void {
    aktif = true;
  }

  function hentikan(): void {
    aktif = false;
    status = lepasSemuaKeyboard(status);
  }

  function aturUlang(): void {
    aktif = false;
    status = statusKeyboardAwal();
  }
</script>

<svelte:window onkeydown={ketikaTekan} onkeyup={ketikaLepas} onblur={ketikaKabur} />

<Card class="border border-[var(--ca-border)] bg-[var(--ca-surface)]">
  <div class="flex flex-wrap items-center justify-between gap-2 border-b border-[var(--ca-border)] pb-2">
    <h3 class="text-sm font-semibold text-[var(--ca-text-primary)]">{t(locale, 'keyboardTitle')}</h3>
    <span class="text-xs text-[var(--ca-text-secondary)]">
      {aktif ? t(locale, 'keyboardWaiting') : t(locale, 'keyboardInactive')}
    </span>
  </div>

  <p class="mt-2 text-xs text-[var(--ca-text-secondary)]">{t(locale, 'keyboardNote')}</p>

  <div class="mt-3 flex flex-wrap gap-2">
    {#if aktif}
      <Button variant="secondary" size="sm" onclick={hentikan}>{t(locale, 'keyboardStop')}</Button>
    {:else}
      <Button variant="primary" size="sm" onclick={mulai}>{t(locale, 'keyboardStart')}</Button>
    {/if}
    <Button variant="ghost" size="sm" onclick={aturUlang}>{t(locale, 'keyboardReset')}</Button>
  </div>

  <dl class="mt-3 grid grid-cols-[auto_minmax(0,1fr)] gap-x-3 gap-y-1 text-xs">
    <dt class="text-[var(--ca-text-secondary)]">{t(locale, 'keyboardLastKey')}</dt>
    <dd class="text-[var(--ca-text-primary)]">
      {status.terakhir ?? t(locale, 'keyboardNone')}
      {#if status.terakhirKode}
        <span class="ml-1 font-mono text-[10px] text-[var(--ca-text-muted)]">({status.terakhirKode})</span>
      {/if}
    </dd>
    <dt class="text-[var(--ca-text-secondary)]">{t(locale, 'keyboardPressed')}</dt>
    <dd class="text-[var(--ca-text-primary)]">{labelDitekan || t(locale, 'keyboardNone')}</dd>
    <dt class="text-[var(--ca-text-secondary)]">{t(locale, 'keyboardTested')}</dt>
    <dd class="text-[var(--ca-text-primary)]">
      {status.teruji.length} / {total} ({persen}%)
    </dd>
  </dl>

  {#if status.lain.length > 0}
    <p class="mt-2 text-xs text-[var(--ca-text-secondary)]">
      {t(locale, 'keyboardOther')}:
      <span class="font-mono text-[var(--ca-text-primary)]">{status.lain.join(', ')}</span>
    </p>
  {/if}

  <div class="mt-3 space-y-1 overflow-x-auto" aria-hidden="true">
    {#each barisKeyboard as baris, indeks (indeks)}
      <div class="flex min-w-[520px] gap-1">
        {#each baris as tombol (tombol.id)}
          <div
            class="flex h-8 min-w-0 items-center justify-center rounded border px-1 text-[10px] font-medium {status.ditekan.includes(
              tombol.id,
            )
              ? 'border-[var(--ca-brand)] bg-[var(--ca-brand)]/25 text-[var(--ca-text-primary)]'
              : status.teruji.includes(tombol.id)
                ? 'border-[var(--ca-border-hover)] bg-[var(--ca-surface-subtle)] text-[var(--ca-text-primary)]'
                : 'border-[var(--ca-border)] bg-[var(--ca-surface-base)] text-[var(--ca-text-secondary)]'}"
            style={`flex-grow: ${tombol.lebar}; flex-basis: 0;`}
            data-key={tombol.id}
          >
            <span class="truncate">{tombol.label}</span>
          </div>
        {/each}
      </div>
    {/each}
  </div>
</Card>

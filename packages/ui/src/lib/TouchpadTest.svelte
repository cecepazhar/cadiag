<script lang="ts">
  import { Button, Card } from '@cecepazhar/caui';
  import {
    catatTouchpad,
    ringkasanTouchpad,
    statusTouchpadAwal,
    type StatusTouchpad,
  } from './device-tests.js';
  import { t, type Locale } from './i18n.js';

  let { locale }: { locale: Locale } = $props();

  let status = $state<StatusTouchpad>(statusTouchpadAwal());
  const pointerAktif = new Set<number>();
  let posisiTerakhir: { x: number; y: number } | null = null;

  const ringkasan = $derived(ringkasanTouchpad(status));
  const butir = $derived([
    { kunci: 'touchpadMove' as const, aktif: ringkasan.gerak, jumlah: status.gerak },
    { kunci: 'touchpadLeft' as const, aktif: ringkasan.klikKiri, jumlah: status.klikKiri },
    { kunci: 'touchpadRight' as const, aktif: ringkasan.klikKanan, jumlah: status.klikKanan },
    {
      kunci: 'touchpadScroll' as const,
      aktif: ringkasan.gulir,
      jumlah: status.gulirAtas + status.gulirBawah,
    },
    {
      kunci: 'touchpadMulti' as const,
      aktif: ringkasan.multiSentuh,
      jumlah: status.multiSentuh + status.cubit,
    },
  ]);

  function catat(aksi: Parameters<typeof catatTouchpad>[1], jumlah = 1): void {
    status = catatTouchpad(status, aksi, jumlah);
  }

  function pointerTurun(event: PointerEvent): void {
    const sebelum = pointerAktif.size;
    pointerAktif.add(event.pointerId);
    if (sebelum >= 1) {
      catat('multi_sentuh');
    } else if (event.button === 0) {
      catat('klik_kiri');
    } else if (event.button === 2) {
      catat('klik_kanan');
    }
    posisiTerakhir = { x: event.clientX, y: event.clientY };
  }

  function pointerGerak(event: PointerEvent): void {
    if (posisiTerakhir !== null) {
      const dx = event.clientX - posisiTerakhir.x;
      const dy = event.clientY - posisiTerakhir.y;
      const jarak = Math.hypot(dx, dy);
      if (jarak > 0) {
        catat('gerak', jarak);
      }
    }
    posisiTerakhir = { x: event.clientX, y: event.clientY };
  }

  function pointerNaik(event: PointerEvent): void {
    pointerAktif.delete(event.pointerId);
  }

  function pointerKeluar(): void {
    posisiTerakhir = null;
  }

  function roda(event: WheelEvent): void {
    event.preventDefault();
    if (event.deltaY < 0 || (event.deltaY === 0 && event.deltaX < 0)) {
      catat('gulir_atas');
    } else if (event.deltaY > 0 || (event.deltaY === 0 && event.deltaX > 0)) {
      catat('gulir_bawah');
    }
    if (event.ctrlKey) {
      catat('cubit');
    }
  }

  function aturUlang(): void {
    status = statusTouchpadAwal();
    pointerAktif.clear();
    posisiTerakhir = null;
  }
</script>

<Card class="border border-[var(--ca-border)] bg-[var(--ca-surface)]">
  <div class="flex flex-wrap items-center justify-between gap-2 border-b border-[var(--ca-border)] pb-2">
    <h3 class="text-sm font-semibold text-[var(--ca-text-primary)]">{t(locale, 'touchpadTitle')}</h3>
    <Button variant="ghost" size="sm" onclick={aturUlang}>{t(locale, 'touchpadReset')}</Button>
  </div>

  <p class="mt-2 text-xs text-[var(--ca-text-secondary)]">{t(locale, 'touchpadNote')}</p>

  <!-- Pad sentuh adalah area interaktif (role application) yang harus dapat
       difokus dari papan ketik; Svelte menganggap div noninteraktif sehingga
       peringatan tabindex diabaikan di sini. Pemeriksa a11y repo tetap
       mewajibkan role dan tabindex untuk elemen ber-handler. -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <div
    role="application"
    tabindex="0"
    aria-label={t(locale, 'touchpadPad')}
    class="mt-3 flex h-36 cursor-crosshair touch-none select-none items-center justify-center rounded-md border border-dashed border-[var(--ca-border-hover)] bg-[var(--ca-surface-base)] p-3 text-center text-xs text-[var(--ca-text-secondary)]"
    onpointerdown={pointerTurun}
    onpointermove={pointerGerak}
    onpointerup={pointerNaik}
    onpointercancel={pointerNaik}
    onpointerleave={pointerKeluar}
    onwheel={roda}
    oncontextmenu={(event) => event.preventDefault()}
  >
    {t(locale, 'touchpadHint')}
  </div>

  <ul class="mt-3 space-y-1 text-xs">
    {#each butir as item (item.kunci)}
      <li class="flex flex-wrap items-center justify-between gap-2 rounded-md border border-[var(--ca-border)] bg-[var(--ca-surface-base)] px-2 py-1">
        <span class="text-[var(--ca-text-primary)]">{t(locale, item.kunci)}</span>
        <span class="flex items-center gap-2">
          <span class="text-[var(--ca-text-secondary)]">
            {t(locale, 'touchpadCount')}: {item.jumlah}
          </span>
          <span
            class={item.aktif
              ? 'font-medium text-[var(--ca-success)]'
              : 'text-[var(--ca-text-secondary)]'}
          >
            {item.aktif ? t(locale, 'touchpadDetected') : t(locale, 'touchpadNotDetected')}
          </span>
        </span>
      </li>
    {/each}
  </ul>
</Card>

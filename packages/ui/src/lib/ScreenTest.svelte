<script lang="ts">
  import { onMount } from 'svelte';
  import { Button, Card } from '@cecepazhar/caui';
  import { pickText, t, type Locale } from './i18n.js';
  import {
    GERAK_PERIODE_MS,
    JEDA_PETUNJUK_MS,
    URUTAN_POLA,
    WARNA_HITAM,
    WARNA_PUTIH,
    aksiTombol,
    cssGradasi,
    gabungMonitor,
    indeksBerikut,
    indeksSebelum,
    polaPada,
    posisiBlokGerak,
    type EdidMonitor,
    type LayarMonitor,
    type PilihanMonitor,
    type StatusTes,
  } from './screen-test.js';

  let {
    locale,
    monitors,
    edidMonitors,
    onRequestFullscreen,
    onRestoreWindow,
    onExit,
  }: {
    locale: Locale;
    monitors: LayarMonitor[];
    edidMonitors: EdidMonitor[];
    onRequestFullscreen: (index: number) => Promise<void>;
    onRestoreWindow: () => Promise<void>;
    onExit: () => void;
  } = $props();

  let status = $state<StatusTes>('siap');
  let setuju = $state(false);
  let dipilih = $state<number | null>(null);
  let indeks = $state(0);
  let sibuk = $state(false);
  let galat = $state<string | null>(null);
  let hintTampil = $state(false);
  let kanvas = $state<HTMLCanvasElement | null>(null);

  let hintTimer: ReturnType<typeof setTimeout> | null = null;
  let keluarMulai = false;

  const pilihan = $derived(gabungMonitor(monitors, edidMonitors));
  const terpilih = $derived<PilihanMonitor | null>(
    pilihan.find((m) => m.index === dipilih) ??
      pilihan.find((m) => m.primary) ??
      pilihan[0] ??
      null,
  );
  const polaAktif = $derived(status === 'pola' ? polaPada(URUTAN_POLA, indeks) : null);

  function labelMonitor(m: PilihanMonitor): string {
    const nama = m.edidName ?? `${t(locale, 'screenMonitorSection')} #${m.index + 1} (${t(locale, 'screenMonitorEdidNone')})`;
    const utama = m.primary ? ` · ${t(locale, 'screenMonitorPrimary')}` : '';
    return `${nama} — ${m.width}×${m.height}${utama}`;
  }

  function bersihkanHint(): void {
    if (hintTimer) {
      clearTimeout(hintTimer);
      hintTimer = null;
    }
  }

  function mulaiHint(): void {
    bersihkanHint();
    hintTampil = true;
    hintTimer = setTimeout(() => {
      hintTampil = false;
      hintTimer = null;
    }, JEDA_PETUNJUK_MS);
  }

  async function pulihkanJendela(): Promise<void> {
    try {
      await onRestoreWindow();
    } catch {
      // Jendela tetap bisa ditutup walau pemulihan gagal; status layar penuh
      // dilaporkan oleh perintah `screen_status` saat diuji.
    }
  }

  async function mulai(): Promise<void> {
    if (!setuju || sibuk || !terpilih) {
      return;
    }
    sibuk = true;
    galat = null;
    try {
      await onRequestFullscreen(terpilih.index);
      indeks = 0;
      status = 'pola';
      mulaiHint();
    } catch (e) {
      status = 'siap';
      galat = `${t(locale, 'screenFullscreenError')}: ${e instanceof Error ? e.message : String(e)}`;
    } finally {
      sibuk = false;
    }
  }

  function lanjut(): void {
    if (status !== 'pola') {
      return;
    }
    const next = indeksBerikut(indeks, URUTAN_POLA.length);
    if (next < 0) {
      void selesai();
      return;
    }
    indeks = next;
    mulaiHint();
  }

  function mundur(): void {
    if (status !== 'pola') {
      return;
    }
    indeks = indeksSebelum(indeks, URUTAN_POLA.length);
    mulaiHint();
  }

  async function selesai(): Promise<void> {
    bersihkanHint();
    hintTampil = false;
    status = 'selesai';
    await pulihkanJendela();
  }

  async function keluar(): Promise<void> {
    if (keluarMulai) {
      return;
    }
    keluarMulai = true;
    bersihkanHint();
    hintTampil = false;
    await pulihkanJendela();
    onExit();
  }

  function pilihMonitor(e: Event): void {
    const el = e.currentTarget;
    if (!(el instanceof HTMLSelectElement)) {
      return;
    }
    const n = Number(el.value);
    if (Number.isInteger(n)) {
      dipilih = n;
    }
  }

  $effect(() => {
    const aktif = status === 'pola' && polaAktif?.jenis === 'gerak';
    if (!aktif) {
      return;
    }
    const c = kanvas;
    if (!c) {
      return;
    }
    const ctx = c.getContext('2d');
    if (!ctx) {
      return;
    }
    ctx.imageSmoothingEnabled = false;

    const sesuaikan = (): void => {
      const dpr = window.devicePixelRatio || 1;
      const rect = c.getBoundingClientRect();
      const lebar = Math.max(1, Math.round(rect.width * dpr));
      const tinggi = Math.max(1, Math.round(rect.height * dpr));
      if (c.width !== lebar) {
        c.width = lebar;
      }
      if (c.height !== tinggi) {
        c.height = tinggi;
      }
    };
    sesuaikan();
    window.addEventListener('resize', sesuaikan);

    let raf = 0;
    const mulaiWaktu = performance.now();
    const gambar = (now: number): void => {
      const w = c.width;
      const h = c.height;
      ctx.fillStyle = WARNA_HITAM;
      ctx.fillRect(0, 0, w, h);
      const blok = posisiBlokGerak((now - mulaiWaktu) % GERAK_PERIODE_MS, w, h);
      ctx.fillStyle = WARNA_PUTIH;
      ctx.fillRect(blok.x, blok.y, blok.ukuran, blok.ukuran);
      raf = requestAnimationFrame(gambar);
    };
    raf = requestAnimationFrame(gambar);

    return () => {
      cancelAnimationFrame(raf);
      window.removeEventListener('resize', sesuaikan);
    };
  });

  onMount(() => {
    const onKey = (e: KeyboardEvent): void => {
      const aksi = aksiTombol(e.key, status);
      if (aksi === 'keluar') {
        e.preventDefault();
        e.stopPropagation();
        void keluar();
      } else if (aksi === 'berikutnya') {
        e.preventDefault();
        lanjut();
      } else if (aksi === 'sebelumnya') {
        e.preventDefault();
        mundur();
      }
    };
    const onPointer = (e: PointerEvent): void => {
      if (status === 'pola' && e.button === 0) {
        lanjut();
      }
    };
    window.addEventListener('keydown', onKey, true);
    window.addEventListener('pointerdown', onPointer, true);
    return () => {
      window.removeEventListener('keydown', onKey, true);
      window.removeEventListener('pointerdown', onPointer, true);
      bersihkanHint();
    };
  });
</script>

{#if status === 'pola' && polaAktif}
  <div
    class="fixed inset-0 z-[100] cursor-none select-none overflow-hidden"
    data-testid="pola"
    data-pola={polaAktif.id}
    data-jenis={polaAktif.jenis}
  >
    {#if polaAktif.jenis === 'solid' || polaAktif.jenis === 'kebocoran'}
      <div
        class="absolute inset-0"
        data-testid="pola-warna"
        style:background-color={polaAktif.hex}
      ></div>
    {:else if polaAktif.jenis === 'gradasi'}
      <div
        class="absolute inset-0"
        data-testid="pola-warna"
        style:background-image={cssGradasi(polaAktif.kanal)}
      ></div>
    {:else}
      <canvas bind:this={kanvas} class="block h-full w-full" data-testid="pola-kanvas"></canvas>
    {/if}

    {#if hintTampil}
      <div class="pointer-events-none absolute inset-x-0 bottom-6 flex justify-center">
        <div
          class="rounded-full bg-black/70 px-4 py-1.5 text-xs font-medium text-white shadow"
          data-testid="pola-petunjuk"
        >
          {pickText(locale, polaAktif.nama)} · {indeks + 1}/{URUTAN_POLA.length} · {t(
            locale,
            'screenPatternHint',
          )}
        </div>
      </div>
    {/if}
  </div>
{/if}

{#if status === 'siap'}
  <div class="mx-auto flex h-full w-full max-w-3xl flex-col gap-4 overflow-y-auto p-5" data-testid="layar-siap">
    <div>
      <h1 class="text-base font-semibold text-[var(--ca-text-primary)]">{t(locale, 'screenTestTitle')}</h1>
      <p class="mt-1 text-xs text-[var(--ca-text-secondary)]">{t(locale, 'screenTestIntro')}</p>
    </div>

    <div data-testid="peringatan-fotosensitif">
      <Card class="border border-[var(--ca-warning)]/50 bg-[var(--ca-warning)]/10">
        <h2 class="text-sm font-semibold text-[var(--ca-text-primary)]">{t(locale, 'screenPhotoWarningTitle')}</h2>
        <p class="mt-1 text-xs leading-relaxed text-[var(--ca-text-primary)]">
          {t(locale, 'screenPhotoWarningBody')}
        </p>
        <label class="mt-3 flex cursor-pointer items-start gap-2 text-xs text-[var(--ca-text-primary)]">
          <input
            type="checkbox"
            class="mt-0.5 h-4 w-4 shrink-0"
            bind:checked={setuju}
            data-testid="konfirmasi-fotosensitif"
          />
          <span>{t(locale, 'screenPhotoConfirm')}</span>
        </label>
      </Card>
    </div>

    <Card class="border border-[var(--ca-border)] bg-[var(--ca-surface)]">
      <h2 class="text-xs font-semibold uppercase tracking-wider text-[var(--ca-text-muted)]">
        {t(locale, 'screenMonitorSection')}
      </h2>
      {#if pilihan.length === 0}
        <p class="mt-2 text-xs text-[var(--ca-text-secondary)]" data-testid="monitor-tidak-ada">
          {t(locale, 'screenMonitorNone')}
        </p>
      {:else}
        <p class="mt-2 text-xs text-[var(--ca-text-secondary)]">
          {pilihan.length > 1 ? t(locale, 'screenMonitorMany') : t(locale, 'screenMonitorOne')}
        </p>
        {#if pilihan.length > 1}
          <label class="mt-3 block text-xs font-medium text-[var(--ca-text-primary)]" for="monitor-pilihan">
            {t(locale, 'screenMonitorSelectLabel')}
          </label>
          <select
            id="monitor-pilihan"
            class="mt-1 w-full rounded-md border border-[var(--ca-border)] bg-[var(--ca-surface-elevated)] px-2 py-1.5 text-xs text-[var(--ca-text-primary)]"
            value={terpilih ? terpilih.index : ''}
            onchange={pilihMonitor}
            data-testid="pilih-monitor"
          >
            {#each pilihan as m (m.index)}
              <option value={m.index}>{labelMonitor(m)}</option>
            {/each}
          </select>
        {:else if terpilih}
          <p class="mt-2 text-xs text-[var(--ca-text-primary)]" data-testid="monitor-tunggal">
            {labelMonitor(terpilih)}
          </p>
        {/if}
        <p class="mt-2 text-[11px] text-[var(--ca-text-muted)]">{t(locale, 'screenMonitorSource')}</p>
      {/if}
    </Card>

    <div class="grid gap-1 text-xs text-[var(--ca-text-secondary)]">
      <p>{t(locale, 'screenNoScaling')}</p>
      <p>{t(locale, 'screenEscAlways')}</p>
    </div>

    {#if galat}
      <div
        class="rounded-lg border border-[var(--ca-danger)]/50 bg-[var(--ca-danger)]/10 p-3 text-xs text-[var(--ca-text-primary)]"
        role="alert"
        data-testid="galat-layar"
      >
        {galat}
      </div>
    {/if}

    <div class="flex flex-wrap items-center gap-2">
      <span class="inline-flex" data-testid="mulai-tes">
        <Button
          variant="primary"
          size="sm"
          disabled={!setuju || sibuk || !terpilih}
          onclick={() => void mulai()}
        >
          {t(locale, 'screenStart')}
        </Button>
      </span>
      <span class="inline-flex" data-testid="keluar-siap">
        <Button variant="secondary" size="sm" onclick={() => void keluar()}>
          {t(locale, 'screenExit')}
        </Button>
      </span>
    </div>
  </div>
{/if}

{#if status === 'selesai'}
  <div class="mx-auto flex h-full w-full max-w-2xl flex-col justify-center gap-4 p-5" data-testid="layar-selesai">
    <h1 class="text-base font-semibold text-[var(--ca-text-primary)]">{t(locale, 'screenDoneTitle')}</h1>
    <p class="text-xs leading-relaxed text-[var(--ca-text-secondary)]">{t(locale, 'screenDoneBody')}</p>
    <p class="text-xs text-[var(--ca-text-secondary)]">{t(locale, 'screenEscAlways')}</p>
    <div class="flex flex-wrap items-center gap-2">
      <span class="inline-flex" data-testid="ulangi-tes">
        <Button variant="primary" size="sm" disabled={!setuju || sibuk || !terpilih} onclick={() => void mulai()}>
          {t(locale, 'screenDoneAgain')}
        </Button>
      </span>
      <span class="inline-flex" data-testid="kembali-tes">
        <Button variant="secondary" size="sm" onclick={() => void keluar()}>
          {t(locale, 'screenDoneBack')}
        </Button>
      </span>
    </div>
  </div>
{/if}

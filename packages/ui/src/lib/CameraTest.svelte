<script lang="ts">
  import { onDestroy } from 'svelte';
  import { Button, Card } from '@cecepazhar/caui';
  import {
    izinAwal,
    izinHasil,
    izinJelaskan,
    izinMinta,
    izinUlangi,
    kunciKeadaanIzin,
    kunciPesanGalat,
    mintaDenganAlur,
    nilaiUmpanBalik,
    teksGalat,
    umpanBalikAwal,
    type AlurIzin,
    type KodeGalatPerangkat,
    type PetaUmpanBalik,
  } from './device-tests.js';
  import { t, type Locale } from './i18n.js';

  let { locale }: { locale: Locale } = $props();

  let izin = $state<AlurIzin>(izinAwal('kamera'));
  let berjalan = $state(false);
  let aktif = $state(false);
  let dihentikan = $state(false);
  let galat = $state<{ kode: KodeGalatPerangkat; detail: string | null } | null>(null);
  let umpan = $state<PetaUmpanBalik>(umpanBalikAwal());
  let videoEl = $state<HTMLVideoElement | null>(null);
  let streamAktif: MediaStream | null = null;

  const keadaanTeks = $derived(t(locale, kunciKeadaanIzin(izin.keadaan)));
  const galatTeks = $derived(galat ? t(locale, kunciPesanGalat(galat.kode)) : null);
  const nilaiKamera = $derived(umpan.kamera);

  function adaApiKamera(): boolean {
    return (
      typeof navigator !== 'undefined' &&
      typeof navigator.mediaDevices === 'object' &&
      navigator.mediaDevices !== null &&
      typeof navigator.mediaDevices.getUserMedia === 'function'
    );
  }

  function hentikanTrack(): void {
    if (streamAktif !== null) {
      for (const track of streamAktif.getTracks()) {
        track.stop();
      }
      streamAktif = null;
    }
    if (videoEl !== null) {
      videoEl.srcObject = null;
    }
  }

  async function pasangStream(media: MediaStream): Promise<void> {
    hentikanTrack();
    streamAktif = media;
    if (videoEl !== null) {
      videoEl.srcObject = media;
      try {
        await videoEl.play();
      } catch {
        // Pratinjau tetap tampil; browser akan memutar ulang setelah metadata siap.
      }
    }
    aktif = true;
    dihentikan = false;
  }

  async function minta(): Promise<void> {
    berjalan = true;
    if (!adaApiKamera()) {
      izin = izinHasil(izinMinta(izin), 'tidak_tersedia');
      berjalan = false;
      galat = { kode: 'tidak_didukung', detail: null };
      return;
    }
    const r = await mintaDenganAlur(izin, () =>
      navigator.mediaDevices.getUserMedia({ video: true, audio: false }),
    );
    berjalan = false;
    izin = r.alur;
    if (r.galat) {
      hentikanTrack();
      aktif = false;
      galat = { kode: r.galat.kode, detail: teksGalat(r.galat.error, locale) };
      return;
    }
    if (r.hasil) {
      galat = null;
      await pasangStream(r.hasil);
    }
  }

  async function setuju(): Promise<void> {
    izin = izinJelaskan(izin);
    await minta();
  }

  async function cobaUlang(): Promise<void> {
    izin = izinUlangi(izin);
    galat = null;
    await minta();
  }

  function hentikan(): void {
    hentikanTrack();
    aktif = false;
    dihentikan = true;
    if (izin.keadaan === 'diberi') {
      izin = izinUlangi(izin);
    }
  }

  function nilaiKameraSebagai(pilihan: 'ya' | 'tidak'): void {
    umpan = nilaiUmpanBalik(umpan, 'kamera', pilihan);
  }

  onDestroy(() => {
    hentikanTrack();
  });
</script>

<Card class="border border-[var(--ca-border)] bg-[var(--ca-surface)]">
  <div class="flex flex-wrap items-center justify-between gap-2 border-b border-[var(--ca-border)] pb-2">
    <h3 class="text-sm font-semibold text-[var(--ca-text-primary)]">{t(locale, 'cameraTitle')}</h3>
    <span class="text-xs text-[var(--ca-text-secondary)]">{keadaanTeks}</span>
  </div>

  <div class="mt-3 rounded-md border border-[var(--ca-border)] bg-[var(--ca-surface-base)] p-3">
    <h4 class="text-xs font-semibold uppercase tracking-wide text-[var(--ca-text-muted)]">
      {t(locale, 'permissionTitleCamera')}
    </h4>
    <p class="mt-1 text-xs text-[var(--ca-text-secondary)]">{t(locale, 'permissionExplainCamera')}</p>

    {#if izin.keadaan === 'belum_dijelaskan'}
      <div class="mt-3">
        <Button variant="primary" size="sm" onclick={() => void setuju()}>
          {t(locale, 'permissionAgreeCamera')}
        </Button>
      </div>
    {:else if berjalan || izin.keadaan === 'diminta'}
      <p class="mt-2 text-xs text-[var(--ca-text-primary)]">{t(locale, 'permissionRequesting')}</p>
    {:else if izin.keadaan === 'ditolak' || izin.keadaan === 'tidak_tersedia'}
      <div class="mt-2 space-y-1">
        {#if galatTeks}
          <p class="text-xs font-medium text-[var(--ca-danger)]">{galatTeks}</p>
        {/if}
        {#if galat?.detail}
          <p class="text-xs break-words text-[var(--ca-text-secondary)]">{galat.detail}</p>
        {/if}
        {#if izin.keadaan === 'ditolak'}
          <p class="text-xs text-[var(--ca-text-secondary)]">{t(locale, 'permissionDeniedHelp')}</p>
        {/if}
        <div class="pt-1">
          <Button variant="secondary" size="sm" onclick={() => void cobaUlang()}>
            {t(locale, 'permissionRetry')}
          </Button>
        </div>
      </div>
    {/if}
  </div>

  <video
    bind:this={videoEl}
    class="mt-3 h-56 w-full rounded-md bg-black object-contain {aktif ? '' : 'hidden'}"
    muted
    autoplay
    playsinline
    aria-label={t(locale, 'cameraPreviewAlt')}
  ></video>

  {#if izin.keadaan === 'dijelaskan' || (izin.keadaan === 'diberi' && !aktif)}
    <div class="mt-3 flex flex-wrap items-center gap-2">
      <Button variant="primary" size="sm" onclick={() => void minta()}>
        {t(locale, 'cameraStart')}
      </Button>
      {#if dihentikan}
        <span class="text-xs text-[var(--ca-text-secondary)]">{t(locale, 'cameraStopped')}</span>
      {:else if !aktif}
        <span class="text-xs text-[var(--ca-text-secondary)]">{t(locale, 'cameraNoPreview')}</span>
      {/if}
    </div>
  {/if}

  {#if aktif}
    <div class="mt-3 flex flex-wrap items-center justify-between gap-2">
      <span class="text-xs font-medium text-[var(--ca-text-primary)]">{t(locale, 'cameraActive')}</span>
      <Button variant="secondary" size="sm" onclick={hentikan}>{t(locale, 'cameraStop')}</Button>
    </div>
  {/if}

  {#if aktif || nilaiKamera !== 'belum'}
    <div class="mt-3 rounded-md border border-[var(--ca-border)] bg-[var(--ca-surface-base)] p-3 text-xs">
      <p class="font-medium text-[var(--ca-text-primary)]">{t(locale, 'feedbackCamera')}</p>
      <div class="mt-2 flex flex-wrap items-center gap-2">
        <Button
          variant={nilaiKamera === 'ya' ? 'primary' : 'secondary'}
          size="sm"
          onclick={() => nilaiKameraSebagai('ya')}
        >
          {t(locale, 'ratingYes')}
        </Button>
        <Button
          variant={nilaiKamera === 'tidak' ? 'primary' : 'secondary'}
          size="sm"
          onclick={() => nilaiKameraSebagai('tidak')}
        >
          {t(locale, 'ratingNo')}
        </Button>
        <span class="text-[var(--ca-text-secondary)]">
          {t(locale, 'ratingChosen')}:
          {nilaiKamera === 'ya'
            ? t(locale, 'ratingYes')
            : nilaiKamera === 'tidak'
              ? t(locale, 'ratingNo')
              : t(locale, 'ratingNotYet')}
        </span>
      </div>
      <p class="mt-1 text-[11px] text-[var(--ca-text-muted)]">{t(locale, 'feedbackNote')}</p>
    </div>
  {/if}
</Card>

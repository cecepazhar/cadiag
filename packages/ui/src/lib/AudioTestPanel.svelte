<script lang="ts">
  import { onDestroy } from 'svelte';
  import { Button, Card } from '@cecepazhar/caui';
  import {
    izinAwal,
    izinJelaskan,
    izinHasil,
    izinMinta,
    izinUlangi,
    kunciKanalAudio,
    kunciKeadaanIzin,
    kunciPesanGalat,
    kunciPromptUmpanBalik,
    mintaDenganAlur,
    nilaiUmpanBalik,
    pilihTeksDua,
    teksGalat,
    umpanBalikAwal,
    type AdaptorAudio,
    type AlurIzin,
    type HasilAudioJs,
    type IdUji,
    type KetersediaanAudio,
    type KodeGalatPerangkat,
    type PenilaianPengguna,
    type PetaUmpanBalik,
    type PermintaanAudio,
  } from './device-tests.js';
  import { formatNumber } from './format.js';
  import { t, type Locale } from './i18n.js';

  let { locale, adaptor }: { locale: Locale; adaptor?: AdaptorAudio } = $props();

  let izin = $state<AlurIzin>(izinAwal('audio'));
  let ketersediaan = $state<KetersediaanAudio | null>(null);
  let memeriksa = $state(false);
  let berjalan = $state<IdUji | null>(null);
  let hitung = $state(0);
  let hasil = $state<HasilAudioJs | null>(null);
  let hasilUntuk = $state<IdUji | null>(null);
  let galat = $state<{ kode: KodeGalatPerangkat; detail: string | null } | null>(null);
  let umpan = $state<PetaUmpanBalik>(umpanBalikAwal());
  let timer: ReturnType<typeof setInterval> | null = null;

  const keadaanTeks = $derived(t(locale, kunciKeadaanIzin(izin.keadaan)));
  const galatTeks = $derived(galat ? t(locale, kunciPesanGalat(galat.kode)) : null);
  const bisaNada = $derived(
    izin.keadaan === 'diberi' &&
      adaptor !== undefined &&
      berjalan === null &&
      (ketersediaan?.keluaran ?? true),
  );
  const bisaMik = $derived(
    izin.keadaan === 'diberi' &&
      adaptor !== undefined &&
      berjalan === null &&
      (ketersediaan?.masukan ?? true),
  );
  const hasilTersedia = $derived(hasil !== null && hasil.jenis !== 'tidak_tersedia');
  const umpanAktif = $derived(hasilUntuk !== null ? umpan[hasilUntuk] : 'belum');

  function hentikanHitung(): void {
    if (timer !== null) {
      clearInterval(timer);
      timer = null;
    }
  }

  function mulaiHitung(): void {
    hentikanHitung();
    hitung = 3;
    timer = setInterval(() => {
      hitung = Math.max(0, hitung - 1);
      if (hitung === 0) {
        hentikanHitung();
      }
    }, 1000);
  }

  async function setuju(): Promise<void> {
    izin = izinJelaskan(izin);
    await siapkan();
  }

  async function siapkan(): Promise<void> {
    if (adaptor === undefined) {
      izin = izinHasil(izinMinta(izin), 'tidak_tersedia');
      return;
    }
    memeriksa = true;
    const r = await mintaDenganAlur(izin, () => adaptor.ketersediaan());
    memeriksa = false;
    izin = r.alur;
    if (r.galat) {
      ketersediaan = null;
      galat = { kode: r.galat.kode, detail: teksGalat(r.galat.error, locale) };
      return;
    }
    if (r.hasil) {
      ketersediaan = r.hasil;
      galat = null;
    }
  }

  async function cobaUlang(): Promise<void> {
    izin = izinUlangi(izin);
    galat = null;
    await siapkan();
  }

  function permintaanUntuk(id: IdUji): PermintaanAudio | null {
    switch (id) {
      case 'audioKiri':
        return { jenis: 'kanal', kanal: 'kiri', frekuensi_hz: 440, durasi_ms: 1200 };
      case 'audioKanan':
        return { jenis: 'kanal', kanal: 'kanan', frekuensi_hz: 440, durasi_ms: 1200 };
      case 'audioSapuan':
        return { jenis: 'sapuan', awal_hz: 200, akhir_hz: 2000, durasi_ms: 1500 };
      case 'audioMikrofon':
        return { jenis: 'mikrofon', durasi_ms: 3000 };
      case 'kamera':
        return null;
    }
  }

  async function jalankan(id: IdUji): Promise<void> {
    if (adaptor === undefined || berjalan !== null) {
      return;
    }
    const permintaan = permintaanUntuk(id);
    if (permintaan === null) {
      return;
    }
    berjalan = id;
    galat = null;
    hasil = null;
    hasilUntuk = null;
    mulaiHitung();
    const r = await mintaDenganAlur(izin, () => adaptor.jalankan(permintaan));
    hentikanHitung();
    berjalan = null;
    izin = r.alur;
    if (r.galat) {
      galat = { kode: r.galat.kode, detail: teksGalat(r.galat.error, locale) };
      return;
    }
    if (r.hasil) {
      hasil = r.hasil;
      hasilUntuk = id;
    }
  }

  function nilai(id: IdUji, pilihan: PenilaianPengguna): void {
    umpan = nilaiUmpanBalik(umpan, id, pilihan);
  }

  function teksDbfs(nilaiDbfs: number | null): string {
    return nilaiDbfs === null
      ? t(locale, 'audioSilentDbfs')
      : `${formatNumber(nilaiDbfs, locale, 1)} dBFS`;
  }

  onDestroy(() => {
    hentikanHitung();
  });
</script>

<Card class="border border-[var(--ca-border)] bg-[var(--ca-surface)]">
  <div class="flex flex-wrap items-center justify-between gap-2 border-b border-[var(--ca-border)] pb-2">
    <h3 class="text-sm font-semibold text-[var(--ca-text-primary)]">{t(locale, 'audioSectionTitle')}</h3>
    <span class="text-xs text-[var(--ca-text-secondary)]">{keadaanTeks}</span>
  </div>

  <p class="mt-2 text-xs text-[var(--ca-text-secondary)]">{t(locale, 'audioSectionNote')}</p>

  <div class="mt-3 rounded-md border border-[var(--ca-border)] bg-[var(--ca-surface-base)] p-3">
    <h4 class="text-xs font-semibold uppercase tracking-wide text-[var(--ca-text-muted)]">
      {t(locale, 'permissionTitleAudio')}
    </h4>
    <p class="mt-1 text-xs text-[var(--ca-text-secondary)]">{t(locale, 'permissionExplainAudio')}</p>

    {#if izin.keadaan === 'belum_dijelaskan'}
      <div class="mt-3">
        <Button variant="primary" size="sm" onclick={() => void setuju()}>
          {t(locale, 'permissionAgreeAudio')}
        </Button>
      </div>
    {:else if !adaptor}
      <p class="mt-2 text-xs text-[var(--ca-text-primary)]">{t(locale, 'audioNotInDesktop')}</p>
    {:else if memeriksa || izin.keadaan === 'diminta'}
      <p class="mt-2 text-xs text-[var(--ca-text-primary)]">{t(locale, 'audioChecking')}</p>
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

  {#if adaptor && (izin.keadaan === 'diberi' || izin.keadaan === 'diminta') && ketersediaan}
    <div class="mt-3 grid grid-cols-2 gap-2 text-xs">
      <div class="rounded-md border border-[var(--ca-border)] bg-[var(--ca-surface-base)] p-2">
        <span class="text-[var(--ca-text-secondary)]">{t(locale, 'audioOutput')}:</span>
        <span class="ml-1 font-medium text-[var(--ca-text-primary)]">
          {ketersediaan.keluaran ? t(locale, 'audioAvailableWord') : t(locale, 'unavailable')}
        </span>
      </div>
      <div class="rounded-md border border-[var(--ca-border)] bg-[var(--ca-surface-base)] p-2">
        <span class="text-[var(--ca-text-secondary)]">{t(locale, 'audioInput')}:</span>
        <span class="ml-1 font-medium text-[var(--ca-text-primary)]">
          {ketersediaan.masukan ? t(locale, 'audioAvailableWord') : t(locale, 'unavailable')}
        </span>
      </div>
    </div>
  {/if}

  {#if izin.keadaan === 'diberi' && adaptor}
    <div class="mt-3 flex flex-wrap gap-2">
      <Button variant="secondary" size="sm" disabled={!bisaNada} onclick={() => void jalankan('audioKiri')}>
        {t(locale, 'audioTestLeft')}
      </Button>
      <Button variant="secondary" size="sm" disabled={!bisaNada} onclick={() => void jalankan('audioKanan')}>
        {t(locale, 'audioTestRight')}
      </Button>
      <Button variant="secondary" size="sm" disabled={!bisaNada} onclick={() => void jalankan('audioSapuan')}>
        {t(locale, 'audioTestSweep')}
      </Button>
      <Button variant="secondary" size="sm" disabled={!bisaMik} onclick={() => void jalankan('audioMikrofon')}>
        {t(locale, 'audioTestMic')}
      </Button>
    </div>
  {/if}

  {#if berjalan !== null}
    <div class="mt-3 rounded-md border border-[var(--ca-border)] bg-[var(--ca-surface-base)] p-3 text-xs">
      {#if hitung > 0}
        <p class="font-medium text-[var(--ca-text-primary)]">
          {hitung} — {t(locale, 'audioCountdown')}
        </p>
      {:else}
        <p class="font-medium text-[var(--ca-text-primary)]">{t(locale, 'audioRunning')}</p>
      {/if}
      {#if berjalan === 'audioMikrofon'}
        <p class="mt-1 text-[var(--ca-text-secondary)]">{t(locale, 'audioMicHint')}</p>
      {/if}
    </div>
  {/if}

  {#if galatTeks && (izin.keadaan === 'diberi' || izin.keadaan === 'diminta')}
    <div class="mt-3 text-xs">
      <p class="font-medium text-[var(--ca-danger)]">{galatTeks}</p>
      {#if galat?.detail}
        <p class="break-words text-[var(--ca-text-secondary)]">{galat.detail}</p>
      {/if}
    </div>
  {/if}

  {#if hasil}
    <div class="mt-3 rounded-md border border-[var(--ca-border)] bg-[var(--ca-surface-base)] p-3 text-xs">
      {#if hasil.jenis === 'tidak_tersedia'}
        <p class="font-medium text-[var(--ca-text-primary)]">
          {t(locale, 'audioResultUnavailable')}: {pilihTeksDua(hasil.alasan, locale)}
        </p>
      {:else if hasil.jenis === 'selesai_nada'}
        <dl class="grid grid-cols-[auto_minmax(0,1fr)] gap-x-3 gap-y-1">
          <dt class="text-[var(--ca-text-secondary)]">{t(locale, 'audioResultFreq')}</dt>
          <dd class="text-[var(--ca-text-primary)]">
            {t(locale, kunciKanalAudio(hasil.kanal))} — {formatNumber(hasil.frekuensi_hz, locale)} Hz
          </dd>
          <dt class="text-[var(--ca-text-secondary)]">{t(locale, 'audioResultVolume')}</dt>
          <dd class="text-[var(--ca-text-primary)]">{hasil.volume_persen}%</dd>
          <dt class="text-[var(--ca-text-secondary)]">{t(locale, 'audioResultFrames')}</dt>
          <dd class="text-[var(--ca-text-primary)]">{formatNumber(hasil.bingkai, locale)}</dd>
        </dl>
      {:else if hasil.jenis === 'selesai_sapuan'}
        <dl class="grid grid-cols-[auto_minmax(0,1fr)] gap-x-3 gap-y-1">
          <dt class="text-[var(--ca-text-secondary)]">{t(locale, 'audioResultFreq')}</dt>
          <dd class="text-[var(--ca-text-primary)]">
            {formatNumber(hasil.awal_hz, locale)}–{formatNumber(hasil.akhir_hz, locale)} Hz
          </dd>
          <dt class="text-[var(--ca-text-secondary)]">{t(locale, 'audioResultVolume')}</dt>
          <dd class="text-[var(--ca-text-primary)]">{hasil.volume_persen}%</dd>
          <dt class="text-[var(--ca-text-secondary)]">{t(locale, 'audioResultFrames')}</dt>
          <dd class="text-[var(--ca-text-primary)]">{formatNumber(hasil.bingkai, locale)}</dd>
        </dl>
      {:else}
        <dl class="grid grid-cols-[auto_minmax(0,1fr)] gap-x-3 gap-y-1">
          <dt class="text-[var(--ca-text-secondary)]">{t(locale, 'audioResultRms')}</dt>
          <dd class="text-[var(--ca-text-primary)]">{hasil.rms.toFixed(4)}</dd>
          <dt class="text-[var(--ca-text-secondary)]">{t(locale, 'audioResultPeak')}</dt>
          <dd class="text-[var(--ca-text-primary)]">{hasil.puncak.toFixed(4)}</dd>
          <dt class="text-[var(--ca-text-secondary)]">{t(locale, 'audioResultRmsDbfs')}</dt>
          <dd class="text-[var(--ca-text-primary)]">{teksDbfs(hasil.rms_dbfs)}</dd>
          <dt class="text-[var(--ca-text-secondary)]">{t(locale, 'audioResultPeakDbfs')}</dt>
          <dd class="text-[var(--ca-text-primary)]">{teksDbfs(hasil.puncak_dbfs)}</dd>
        </dl>
      {/if}

      {#if hasilTersedia && hasilUntuk}
        <div class="mt-3 border-t border-[var(--ca-border)] pt-2">
          <p class="font-medium text-[var(--ca-text-primary)]">
            {t(locale, kunciPromptUmpanBalik(hasilUntuk))}
          </p>
          <div class="mt-2 flex flex-wrap items-center gap-2">
            <Button
              variant={umpanAktif === 'ya' ? 'primary' : 'secondary'}
              size="sm"
              onclick={() => {
                if (hasilUntuk) {
                  nilai(hasilUntuk, 'ya');
                }
              }}
            >
              {t(locale, 'ratingYes')}
            </Button>
            <Button
              variant={umpanAktif === 'tidak' ? 'primary' : 'secondary'}
              size="sm"
              onclick={() => {
                if (hasilUntuk) {
                  nilai(hasilUntuk, 'tidak');
                }
              }}
            >
              {t(locale, 'ratingNo')}
            </Button>
            <span class="text-[var(--ca-text-secondary)]">
              {t(locale, 'ratingChosen')}:
              {umpanAktif === 'ya'
                ? t(locale, 'ratingYes')
                : umpanAktif === 'tidak'
                  ? t(locale, 'ratingNo')
                  : t(locale, 'ratingNotYet')}
            </span>
          </div>
          <p class="mt-1 text-[11px] text-[var(--ca-text-muted)]">{t(locale, 'feedbackNote')}</p>
        </div>
      {/if}
    </div>
  {/if}
</Card>

<script lang="ts">
  import { Button, Card } from '@cecepazhar/caui';
  import AudioTestPanel from './AudioTestPanel.svelte';
  import CameraTest from './CameraTest.svelte';
  import KeyboardTest from './KeyboardTest.svelte';
  import TouchpadTest from './TouchpadTest.svelte';
  import { t, type Locale } from './i18n.js';
  import type { AdaptorAudio } from './device-tests.js';
  import type { DiagnosticResult } from './types.js';
  import {
    DAFTAR_ALASAN_LEWATI,
    DAFTAR_LANGKAH,
    KUNCI_ALASAN_LEWATI,
    KUNCI_KODE_CATATAN,
    KUNCI_STATUS,
    bacaKeadaan,
    buatKeadaanAwal,
    catatGagal,
    catatLulus,
    klasifikasiStres,
    langkahAktif,
    lewatiLangkah,
    majukan,
    mulaiLangkah,
    mundurkan,
    pindahKe,
    pulihkanKeadaan,
    ringkasInspeksi,
    serialisasiKeadaan,
    simpanRingkasan,
    type AlasanLewati,
    type HasilStresJs,
    type IdLangkah,
    type KeadaanInspeksi,
    type NilaiStres,
  } from './inspection.js';

  let {
    locale,
    audio = null,
    loadSnapshot,
    runStress,
    runCancel,
    loadState,
    saveState,
    clearState,
    onOpenScreenTest,
  }: {
    locale: Locale;
    audio?: AdaptorAudio | null;
    loadSnapshot?: () => Promise<DiagnosticResult>;
    runStress?: () => Promise<HasilStresJs>;
    runCancel?: () => Promise<unknown>;
    loadState?: () => string | null;
    saveState?: (json: string) => void;
    clearState?: () => void;
    onOpenScreenTest?: () => void;
  } = $props();

  function keadaanAwal(): KeadaanInspeksi {
    const teks = loadState ? loadState() : null;
    const tersimpan = bacaKeadaan(teks);
    return tersimpan ? pulihkanKeadaan(tersimpan) : buatKeadaanAwal();
  }

  let keadaan = $state<KeadaanInspeksi>(keadaanAwal());
  let hasilSnapshot = $state<DiagnosticResult | null>(null);
  let galatSnapshot = $state<string | null>(null);
  let hasilStres = $state<HasilStresJs | null>(null);
  let galatStres = $state<string | null>(null);
  let alasanPilihan = $state<AlasanLewati>('dilewati_pengguna');
  let sibuk = $state(false);
  const sudahDijalankan = new Set<string>();

  const aktif = $derived(langkahAktif(keadaan));
  const ringkasanAkhir = $derived(ringkasInspeksi(keadaan));
  const statusAktif = $derived(aktif ? keadaan.langkah[aktif.id].status : 'belum');
  const kurangAdapter = $derived(
    aktif !== null &&
      ((aktif.id === 'ringkasan' && !loadSnapshot) || (aktif.id === 'stres' && !runStress)),
  );

  function simpan(baru: KeadaanInspeksi): void {
    keadaan = baru;
    saveState?.(serialisasiKeadaan(baru));
  }

  async function jalankanRingkasan(): Promise<void> {
    if (!loadSnapshot || sibuk) {
      return;
    }
    sibuk = true;
    galatSnapshot = null;
    simpan(mulaiLangkah(keadaan, 'ringkasan'));
    try {
      const hasil = await loadSnapshot();
      hasilSnapshot = hasil;
      let baru = catatLulus(keadaan, 'ringkasan', 'snapshot_ok');
      baru = simpanRingkasan(baru, {
        nilai: hasil.penilaian.nilai,
        temuan: hasil.penilaian.temuan.length,
        kekosongan: hasil.penilaian.kekosongan.length,
      });
      simpan(baru);
    } catch (e) {
      galatSnapshot = e instanceof Error ? e.message : String(e);
      simpan(catatGagal(keadaan, 'ringkasan', 'snapshot_gagal'));
    } finally {
      sibuk = false;
    }
  }

  async function jalankanStres(): Promise<void> {
    if (!runStress || sibuk) {
      return;
    }
    sibuk = true;
    galatStres = null;
    simpan(mulaiLangkah(keadaan, 'stres'));
    try {
      const hasil = await runStress();
      hasilStres = hasil;
      const k = klasifikasiStres(hasil);
      simpan(
        k.status === 'lulus'
          ? catatLulus(keadaan, 'stres', k.kode)
          : catatGagal(keadaan, 'stres', k.kode),
      );
    } catch (e) {
      galatStres = e instanceof Error ? e.message : String(e);
      simpan(catatGagal(keadaan, 'stres', 'stres_tidak_dikenal'));
    } finally {
      sibuk = false;
    }
  }

  /** Tombol batal selalu tersedia selama stres CPU singkat berjalan. */
  async function batalkanStres(): Promise<void> {
    if (!runCancel) {
      return;
    }
    try {
      await runCancel();
    } catch {
      // Tes tetap berhenti sendiri pada durasi 10 detik atau batas suhu.
    }
  }

  // Langkah otomatis mulai sendiri saat menjadi langkah aktif dengan status belum.
  $effect(() => {
    const id = aktif?.id;
    if (!id) {
      return;
    }
    if (keadaan.langkah[id].status !== 'belum') {
      return;
    }
    const kunci = `${id}:${keadaan.indeks}`;
    if (sudahDijalankan.has(kunci)) {
      return;
    }
    if (sibuk) {
      return;
    }
    if (id === 'ringkasan' && loadSnapshot) {
      sudahDijalankan.add(kunci);
      void jalankanRingkasan();
    } else if (id === 'stres' && runStress) {
      sudahDijalankan.add(kunci);
      void jalankanStres();
    }
  });

  function maju(): void {
    simpan(majukan(keadaan));
  }

  function mundur(): void {
    simpan(mundurkan(keadaan));
  }

  function catatManual(id: IdLangkah, lulus: boolean): void {
    simpan(lulus ? catatLulus(keadaan, id) : catatGagal(keadaan, id));
    maju();
  }

  function lewati(id: IdLangkah): void {
    if (sibuk) {
      return;
    }
    simpan(lewatiLangkah(keadaan, id, alasanPilihan));
    maju();
  }

  function ulang(): void {
    if (aktif?.id === 'ringkasan') {
      sudahDijalankan.delete(`ringkasan:${keadaan.indeks}`);
      void jalankanRingkasan();
    } else if (aktif?.id === 'stres') {
      sudahDijalankan.delete(`stres:${keadaan.indeks}`);
      void jalankanStres();
    }
  }

  function mulaiUlang(): void {
    clearState?.();
    hasilSnapshot = null;
    galatSnapshot = null;
    hasilStres = null;
    galatStres = null;
    alasanPilihan = 'dilewati_pengguna';
    sudahDijalankan.clear();
    sibuk = false;
    keadaan = buatKeadaanAwal();
  }

  function kelasStatus(status: string): string {
    switch (status) {
      case 'lulus':
        return 'border-[var(--ca-success)]/50 bg-[var(--ca-success)]/10 text-[var(--ca-success)]';
      case 'gagal':
        return 'border-[var(--ca-danger)]/50 bg-[var(--ca-danger)]/10 text-[var(--ca-danger)]';
      case 'dilewati':
        return 'border-[var(--ca-warning)]/50 bg-[var(--ca-warning)]/10 text-[var(--ca-warning)]';
      case 'berjalan':
        return 'border-[var(--ca-info)]/50 bg-[var(--ca-info)]/10 text-[var(--ca-info)]';
      default:
        return 'border-[var(--ca-border)] bg-[var(--ca-surface-subtle)] text-[var(--ca-text-secondary)]';
    }
  }

  function nilaiStres<T>(nilai: NilaiStres<T>, format: (v: T) => string): string {
    if ('reason' in nilai) {
      return `${t(locale, 'unavailable')}: ${nilai.reason}`;
    }
    return `${format(nilai.value)} (${nilai.quality}, ${nilai.source})`;
  }

  function teksSebab(sebab: string): string {
    switch (sebab) {
      case 'waktu_habis':
        return t(locale, 'inspectionCauseTime');
      case 'suhu_batas':
        return t(locale, 'inspectionCauseTemp');
      case 'sensor_suhu_hilang':
        return t(locale, 'inspectionCauseSensor');
      case 'dibatalkan':
        return t(locale, 'inspectionCauseCancelled');
      default:
        return t(locale, 'inspectionCauseUnknown');
    }
  }

  function teksKode(kode: string): string {
    const kunci = KUNCI_KODE_CATATAN[kode as keyof typeof KUNCI_KODE_CATATAN];
    return kunci ? t(locale, kunci) : kode;
  }
</script>

<div class="h-full min-h-0 overflow-y-auto p-4" data-testid="inspeksi">
  <div class="mb-3">
    <h1 class="text-base font-semibold text-[var(--ca-text-primary)]">{t(locale, 'inspectionTitle')}</h1>
    <p class="mt-1 text-xs text-[var(--ca-text-secondary)]">{t(locale, 'inspectionSubtitle')}</p>
  </div>

  <div
    class="mb-3 flex flex-wrap items-center gap-3 rounded-lg border border-[var(--ca-border)] bg-[var(--ca-surface)] px-3 py-2 text-xs"
    data-testid="inspeksi-progress"
  >
    <span class="font-semibold text-[var(--ca-text-primary)]">
      {#if aktif}
        {t(locale, 'inspectionProgress')} {keadaan.indeks + 1} / {DAFTAR_LANGKAH.length}
      {:else}
        {t(locale, 'inspectionFinished')}
      {/if}
    </span>
    <span class="text-[var(--ca-text-secondary)]">
      {t(locale, 'inspectionCountPass')} {ringkasanAkhir.lulus} · {t(locale, 'inspectionCountFail')} {ringkasanAkhir.gagal} · {t(
        locale,
        'inspectionCountSkipped',
      )} {ringkasanAkhir.dilewati} · {t(locale, 'inspectionCountPending')} {ringkasanAkhir.belum + ringkasanAkhir.berjalan}
    </span>
  </div>

  <div class="grid grid-cols-1 gap-4 xl:grid-cols-[minmax(0,260px)_minmax(0,1fr)]">
    <Card class="border border-[var(--ca-border)] bg-[var(--ca-surface)]">
      <h2 class="text-xs font-semibold uppercase tracking-wider text-[var(--ca-text-muted)]">
        {t(locale, 'inspectionStepList')}
      </h2>
      <ol class="mt-2 grid gap-1" aria-label={t(locale, 'inspectionStepList')}>
        {#each DAFTAR_LANGKAH as langkah, i (langkah.id)}
          <li>
            <span
              class="inline-flex w-full"
              data-testid={`nav-langkah-${langkah.id}`}
              data-status={keadaan.langkah[langkah.id].status}
            >
              <Button
                variant={aktif?.id === langkah.id ? 'primary' : 'ghost'}
                size="sm"
                onclick={() => simpan(pindahKe(keadaan, i))}
              >
                {i + 1}. {t(locale, langkah.judul)} — {t(locale, KUNCI_STATUS[keadaan.langkah[langkah.id].status])}
              </Button>
            </span>
          </li>
        {/each}
      </ol>
    </Card>

    <div
      data-testid={aktif ? `langkah-${aktif.id}` : 'ringkasan-hasil'}
      data-status={aktif ? statusAktif : ringkasanAkhir.putusan}
      data-putusan={aktif ? undefined : ringkasanAkhir.putusan}
    >
      <Card class="border border-[var(--ca-border)] bg-[var(--ca-surface)]">
      {#if aktif}
        <div class="flex flex-wrap items-start justify-between gap-2 border-b border-[var(--ca-border)] pb-2">
          <div class="min-w-0">
            <h2 class="text-sm font-semibold text-[var(--ca-text-primary)]">{t(locale, aktif.judul)}</h2>
            <p class="mt-1 text-xs text-[var(--ca-text-secondary)]">{t(locale, aktif.deskripsi)}</p>
          </div>
          <span
            class="rounded-full border px-2 py-0.5 text-[11px] font-medium {kelasStatus(statusAktif)}"
            data-testid="status-langkah"
          >
            {t(locale, KUNCI_STATUS[statusAktif])}
          </span>
        </div>

        <div class="mt-3 grid gap-3">
          {#if kurangAdapter}
            <p
              class="rounded-md border border-[var(--ca-warning)]/50 bg-[var(--ca-warning)]/10 p-2 text-xs text-[var(--ca-text-primary)]"
              data-testid="tanpa-adapter"
            >
              {t(locale, 'inspectionNoAdapter')}
            </p>
          {/if}

          {#if aktif.id === 'ringkasan'}
            {#if sibuk && statusAktif === 'berjalan'}
              <p class="text-xs text-[var(--ca-text-secondary)]" data-testid="ringkasan-berjalan">
                {t(locale, 'inspectionRunningAuto')}
              </p>
            {/if}
            {#if galatSnapshot}
              <p class="text-xs text-[var(--ca-danger)]" role="alert" data-testid="galat-snapshot">
                {t(locale, 'inspectionNoteSnapshotFail')} {galatSnapshot}
              </p>
            {/if}
            {#if keadaan.ringkasanSnapshot}
              <dl class="grid grid-cols-1 gap-1 text-xs sm:grid-cols-[auto_minmax(0,1fr)] sm:gap-x-3">
                <dt class="text-[var(--ca-text-secondary)]">{t(locale, 'inspectionRating')}</dt>
                <dd class="font-mono text-[var(--ca-text-primary)]" data-testid="nilai-kesehatan">
                  {keadaan.ringkasanSnapshot.nilai}
                </dd>
                <dt class="text-[var(--ca-text-secondary)]">{t(locale, 'inspectionFindings')}</dt>
                <dd class="text-[var(--ca-text-primary)]">{keadaan.ringkasanSnapshot.temuan}</dd>
                <dt class="text-[var(--ca-text-secondary)]">{t(locale, 'inspectionGaps')}</dt>
                <dd class="text-[var(--ca-text-primary)]">{keadaan.ringkasanSnapshot.kekosongan}</dd>
              </dl>
              {#if hasilSnapshot}
                <p class="text-[11px] text-[var(--ca-text-muted)]">
                  {hasilSnapshot.snapshot.taken_at} · {t(locale, 'inspectionNoteSnapshotOk')}
                </p>
              {/if}
            {:else if statusAktif === 'lulus'}
              <p class="text-xs text-[var(--ca-text-secondary)]">{t(locale, 'inspectionNoteSnapshotOk')}</p>
            {/if}
            {#if statusAktif === 'gagal'}
              <p class="text-xs text-[var(--ca-danger)]">{t(locale, 'inspectionNoteSnapshotFail')}</p>
            {/if}
          {:else if aktif.id === 'layar'}
            <div class="grid gap-2">
              <p class="text-xs text-[var(--ca-text-secondary)]">{t(locale, 'inspectionScreenNote')}</p>
              {#if onOpenScreenTest}
                <span class="inline-flex" data-testid="buka-tes-layar">
                  <Button variant="secondary" size="sm" onclick={onOpenScreenTest}>
                    {t(locale, 'inspectionOpenScreenTest')}
                  </Button>
                </span>
              {/if}
            </div>
          {:else if aktif.id === 'audio'}
            <AudioTestPanel {locale} adaptor={audio ?? undefined} />
          {:else if aktif.id === 'keyboard'}
            <KeyboardTest {locale} />
          {:else if aktif.id === 'touchpad'}
            <TouchpadTest {locale} />
          {:else if aktif.id === 'kamera'}
            <CameraTest {locale} />
          {:else if aktif.id === 'stres'}
            {#if sibuk && statusAktif === 'berjalan'}
              <p class="text-xs text-[var(--ca-text-secondary)]" data-testid="stres-berjalan">
                {t(locale, 'inspectionStressRunning')}
              </p>
              {#if runCancel}
                <div class="flex flex-wrap items-center gap-2">
                  <span class="inline-flex" data-testid="stres-batal">
                    <Button variant="secondary" size="sm" onclick={() => void batalkanStres()}>
                      {t(locale, 'inspectionStressCancel')}
                    </Button>
                  </span>
                </div>
              {/if}
            {/if}
            {#if galatStres}
              <p class="text-xs text-[var(--ca-danger)]" role="alert" data-testid="galat-stres">
                {galatStres}
              </p>
            {/if}
            {#if hasilStres}
              <dl
                class="grid grid-cols-1 gap-1 text-xs sm:grid-cols-[auto_minmax(0,1fr)] sm:gap-x-3"
                data-testid="hasil-stres"
              >
                <dt class="text-[var(--ca-text-secondary)]">{t(locale, 'inspectionCause')}</dt>
                <dd class="text-[var(--ca-text-primary)]" data-testid="stres-sebab">
                  {teksSebab(hasilStres.sebab_berhenti)} ({hasilStres.sebab_berhenti})
                </dd>
                <dt class="text-[var(--ca-text-secondary)]">{t(locale, 'inspectionDuration')}</dt>
                <dd class="text-[var(--ca-text-primary)]">{hasilStres.durasi_ms} ms</dd>
                <dt class="text-[var(--ca-text-secondary)]">{t(locale, 'inspectionMaxTemp')}</dt>
                <dd class="text-[var(--ca-text-primary)]">
                  {nilaiStres(hasilStres.suhu_tertinggi_c, (v) => `${v.toFixed(2)} °C`)}
                </dd>
                <dt class="text-[var(--ca-text-secondary)]">{t(locale, 'inspectionAvgFreq')}</dt>
                <dd class="text-[var(--ca-text-primary)]">
                  {nilaiStres(hasilStres.frekuensi_rata_mhz, (v) => `${v.toFixed(1)} MHz`)}
                </dd>
                <dt class="text-[var(--ca-text-secondary)]">{t(locale, 'inspectionThrottling')}</dt>
                <dd class="text-[var(--ca-text-primary)]">
                  {nilaiStres(hasilStres.throttling, (v) => (v ? t(locale, 'yes') : t(locale, 'no')))}
                </dd>
                <dt class="text-[var(--ca-text-secondary)]">{t(locale, 'inspectionThreads')}</dt>
                <dd class="text-[var(--ca-text-primary)]">{hasilStres.jumlah_thread}</dd>
                <dt class="text-[var(--ca-text-secondary)]">{t(locale, 'inspectionSamples')}</dt>
                <dd class="text-[var(--ca-text-primary)]">{hasilStres.sampel}</dd>
              </dl>
            {/if}
            {#if keadaan.langkah.stres.kode}
              <p class="text-xs text-[var(--ca-text-secondary)]" data-testid="stres-catatan">
                {teksKode(keadaan.langkah.stres.kode)}
              </p>
            {/if}
          {/if}

          {#if aktif && (aktif.jenis === 'manual' || aktif.jenis === 'tautan')}
            <p class="text-[11px] text-[var(--ca-text-muted)]">{t(locale, 'inspectionManualNote')}</p>
            <div class="flex flex-wrap items-center gap-2">
              <span class="inline-flex" data-testid="tandai-lulus">
                <Button variant="primary" size="sm" disabled={sibuk} onclick={() => catatManual(aktif.id, true)}>
                  {t(locale, 'inspectionMarkPass')}
                </Button>
              </span>
              <span class="inline-flex" data-testid="tandai-gagal">
                <Button variant="secondary" size="sm" disabled={sibuk} onclick={() => catatManual(aktif.id, false)}>
                  {t(locale, 'inspectionMarkFail')}
                </Button>
              </span>
            </div>
          {/if}

          {#if aktif && aktif.jenis === 'otomatis' && statusAktif === 'gagal' && !kurangAdapter}
            <div class="flex flex-wrap items-center gap-2">
              <span class="inline-flex" data-testid="ulangi-otomatis">
                <Button variant="secondary" size="sm" disabled={sibuk} onclick={ulang}>
                  {t(locale, 'inspectionRetry')}
                </Button>
              </span>
            </div>
          {/if}

          {#if aktif && keadaan.langkah[aktif.id].kode && aktif.id === 'ringkasan'}
            <p class="text-[11px] text-[var(--ca-text-muted)]" data-testid="kode-catatan">
              {teksKode(keadaan.langkah[aktif.id].kode ?? '')}
            </p>
          {/if}

          <div class="flex flex-wrap items-center gap-2 border-t border-[var(--ca-border)] pt-2">
            <span class="inline-flex" data-testid="sebelumnya">
              <Button variant="ghost" size="sm" disabled={keadaan.indeks === 0 || sibuk} onclick={mundur}>
                {t(locale, 'inspectionPrev')}
              </Button>
            </span>

            <label class="flex items-center gap-1 text-xs text-[var(--ca-text-secondary)]" for="alasan-lewati">
              <span>{t(locale, 'inspectionSkipReason')}</span>
              <select
                id="alasan-lewati"
                class="rounded-md border border-[var(--ca-border)] bg-[var(--ca-surface-elevated)] px-1.5 py-1 text-xs text-[var(--ca-text-primary)]"
                bind:value={alasanPilihan}
                data-testid="alasan-lewati"
              >
                {#each DAFTAR_ALASAN_LEWATI as alasan (alasan)}
                  <option value={alasan}>{t(locale, KUNCI_ALASAN_LEWATI[alasan])}</option>
                {/each}
              </select>
            </label>

            <span class="inline-flex" data-testid="lewati">
              <Button variant="secondary" size="sm" disabled={sibuk} onclick={() => lewati(aktif.id)}>
                {t(locale, 'inspectionSkip')}
              </Button>
            </span>

            <span class="inline-flex" data-testid="lanjut">
              <Button
                variant="primary"
                size="sm"
                disabled={sibuk || statusAktif === 'belum' || statusAktif === 'berjalan'}
                onclick={maju}
              >
                {t(locale, 'inspectionNext')}
              </Button>
            </span>
          </div>
        </div>
      {:else}
        <div class="flex flex-wrap items-start justify-between gap-2 border-b border-[var(--ca-border)] pb-2">
          <h2 class="text-sm font-semibold text-[var(--ca-text-primary)]">
            {t(locale, 'inspectionSummaryTitle')}
          </h2>
          <span
            class="rounded-full border px-2 py-0.5 text-[11px] font-medium {kelasStatus(
              ringkasanAkhir.putusan === 'lulus'
                ? 'lulus'
                : ringkasanAkhir.putusan === 'gagal'
                  ? 'gagal'
                  : ringkasanAkhir.putusan === 'tidak_lengkap'
                    ? 'dilewati'
                    : 'belum',
            )}"
            data-testid="status-putusan"
          >
            {ringkasanAkhir.putusan === 'lulus'
              ? t(locale, 'inspectionCountPass')
              : ringkasanAkhir.putusan === 'gagal'
                ? t(locale, 'inspectionCountFail')
                : ringkasanAkhir.putusan === 'tidak_lengkap'
                  ? t(locale, 'inspectionCountSkipped')
                  : t(locale, 'inspectionStatusPending')}
          </span>
        </div>

        <p class="mt-3 text-xs text-[var(--ca-text-primary)]" data-testid="putusan-teks">
          {#if ringkasanAkhir.putusan === 'lulus'}
            {t(locale, 'inspectionVerdictPass')}
          {:else if ringkasanAkhir.putusan === 'gagal'}
            {t(locale, 'inspectionVerdictFail')}
          {:else if ringkasanAkhir.putusan === 'tidak_lengkap'}
            {t(locale, 'inspectionVerdictIncomplete')}
          {:else}
            {t(locale, 'inspectionVerdictPending')}
          {/if}
        </p>

        <div class="mt-3 grid grid-cols-2 gap-2 text-xs sm:grid-cols-4" data-testid="ringkasan-hitungan">
          <div class="rounded-md border border-[var(--ca-border)] p-2">
            <div class="text-[var(--ca-text-secondary)]">{t(locale, 'inspectionCountPass')}</div>
            <div class="font-semibold text-[var(--ca-text-primary)]" data-testid="hitungan-lulus">{ringkasanAkhir.lulus}</div>
          </div>
          <div class="rounded-md border border-[var(--ca-border)] p-2">
            <div class="text-[var(--ca-text-secondary)]">{t(locale, 'inspectionCountFail')}</div>
            <div class="font-semibold text-[var(--ca-text-primary)]" data-testid="hitungan-gagal">{ringkasanAkhir.gagal}</div>
          </div>
          <div class="rounded-md border border-[var(--ca-border)] p-2">
            <div class="text-[var(--ca-text-secondary)]">{t(locale, 'inspectionCountSkipped')}</div>
            <div class="font-semibold text-[var(--ca-text-primary)]" data-testid="hitungan-dilewati">{ringkasanAkhir.dilewati}</div>
          </div>
          <div class="rounded-md border border-[var(--ca-border)] p-2">
            <div class="text-[var(--ca-text-secondary)]">{t(locale, 'inspectionCountPending')}</div>
            <div class="font-semibold text-[var(--ca-text-primary)]" data-testid="hitungan-belum">
              {ringkasanAkhir.belum + ringkasanAkhir.berjalan}
            </div>
          </div>
        </div>

        {#if ringkasanAkhir.dilewati > 0}
          <p
            class="mt-3 rounded-md border border-[var(--ca-warning)]/50 bg-[var(--ca-warning)]/10 p-2 text-xs text-[var(--ca-text-primary)]"
            data-testid="catatan-dilewati"
          >
            {t(locale, 'inspectionSkippedNotHealthy')}
          </p>
        {/if}

        {#if keadaan.ringkasanSnapshot}
          <dl class="mt-3 grid grid-cols-1 gap-1 text-xs sm:grid-cols-[auto_minmax(0,1fr)] sm:gap-x-3">
            <dt class="text-[var(--ca-text-secondary)]">{t(locale, 'inspectionRating')}</dt>
            <dd class="font-mono text-[var(--ca-text-primary)]" data-testid="penilaian-nilai">
              {keadaan.ringkasanSnapshot.nilai}
            </dd>
            <dt class="text-[var(--ca-text-secondary)]">{t(locale, 'inspectionFindings')}</dt>
            <dd class="text-[var(--ca-text-primary)]">{keadaan.ringkasanSnapshot.temuan}</dd>
            <dt class="text-[var(--ca-text-secondary)]">{t(locale, 'inspectionGaps')}</dt>
            <dd class="text-[var(--ca-text-primary)]">{keadaan.ringkasanSnapshot.kekosongan}</dd>
          </dl>
        {:else if keadaan.langkah.ringkasan.status === 'dilewati'}
          <p class="mt-3 text-xs text-[var(--ca-text-secondary)]" data-testid="penilaian-dilewati">
            {t(locale, 'inspectionRatingSkipped')}
          </p>
        {/if}

        <ul class="mt-3 grid gap-1" data-testid="daftar-hasil">
          {#each ringkasanAkhir.baris as baris (baris.id)}
            <li
              class="flex flex-wrap items-center gap-2 rounded-md border border-[var(--ca-border)] px-2 py-1 text-xs"
              data-testid={`hasil-${baris.id}`}
              data-status={baris.status}
            >
              <span class="font-medium text-[var(--ca-text-primary)]">{t(locale, baris.judul)}</span>
              <span class="rounded-full border px-2 py-0.5 text-[11px] {kelasStatus(baris.status)}">
                {t(locale, KUNCI_STATUS[baris.status])}
              </span>
              {#if baris.status === 'dilewati' && baris.alasanLewati}
                <span class="text-[var(--ca-text-secondary)]" data-testid={`alasan-${baris.id}`}>
                  {t(locale, KUNCI_ALASAN_LEWATI[baris.alasanLewati])}
                </span>
              {/if}
              {#if baris.kode}
                <span class="text-[var(--ca-text-muted)]">{teksKode(baris.kode)}</span>
              {/if}
            </li>
          {/each}
        </ul>

        <div class="mt-4 flex flex-wrap items-center gap-2 border-t border-[var(--ca-border)] pt-2">
          <span class="inline-flex" data-testid="kembali-langkah">
            <Button
              variant="ghost"
              size="sm"
              onclick={() => simpan(pindahKe(keadaan, DAFTAR_LANGKAH.length - 1))}
            >
              {t(locale, 'inspectionPrev')}
            </Button>
          </span>
          <span class="inline-flex" data-testid="mulai-ulang">
            <Button variant="secondary" size="sm" onclick={mulaiUlang}>
              {t(locale, 'inspectionReset')}
            </Button>
          </span>
        </div>
      {/if}
      </Card>
    </div>
  </div>
</div>

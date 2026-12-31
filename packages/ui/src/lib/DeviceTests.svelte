<script lang="ts">
  import AudioTestPanel from './AudioTestPanel.svelte';
  import CameraTest from './CameraTest.svelte';
  import KeyboardTest from './KeyboardTest.svelte';
  import TouchpadTest from './TouchpadTest.svelte';
  import type { AdaptorAudio } from './device-tests.js';
  import { t, type Locale } from './i18n.js';

  let { locale, audio }: { locale: Locale; audio?: AdaptorAudio } = $props();
</script>

<div class="h-full min-h-0 overflow-y-auto p-4">
  <div class="mb-4">
    <h1 class="text-base font-semibold text-[var(--ca-text-primary)]">{t(locale, 'testsTitle')}</h1>
    <p class="text-xs text-[var(--ca-text-secondary)]">{t(locale, 'testsSubtitle')}</p>
    <p class="mt-2 rounded-md border border-[var(--ca-border)] bg-[var(--ca-surface)] p-2 text-xs text-[var(--ca-text-secondary)]">
      {t(locale, 'testsMemoryOnly')}
    </p>
  </div>

  <div class="grid grid-cols-1 items-start gap-4 2xl:grid-cols-2">
    <AudioTestPanel {locale} adaptor={audio} />
    <CameraTest {locale} />
    <div class="2xl:col-span-2">
      <KeyboardTest {locale} />
    </div>
    <div class="2xl:col-span-2">
      <TouchpadTest {locale} />
    </div>
  </div>
</div>

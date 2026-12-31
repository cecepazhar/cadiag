// Uji pemeriksa teks dua bahasa CADiag (FR-53, B6, AGENTS 18).
// Jalankan: node --test scripts/cek-bahasa.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import {
  bacaKamus,
  identikWajar,
  jalankan,
  kunciDipakai,
  periksaBahasa,
  periksaKamus,
  periksaTeksSvelte,
} from './cek-bahasa.mjs';

const KAMUS_CONTOH = `
export const STRINGS: Record<string, TeksPair> = {
  // komentar bukan entri
  sapa: { id: 'Halo', en: 'Hello' },
  tutup: { id: 'Tutup', en: 'Close' },
  tanpaEn: { id: 'Hanya Indonesia' },
  tanpaId: { en: 'English only' },
  sama: { id: 'Halo dunia', en: 'Halo dunia' },
  teknis: { id: 'Total RAM', en: 'Total RAM' },
};
`;

test('membaca kamus STRINGS beserta kunci yang tidak lengkap', () => {
  const kamus = bacaKamus(KAMUS_CONTOH);
  assert.equal(kamus.size, 6);
  assert.deepEqual(kamus.get('sapa'), { id: 'Halo', en: 'Hello' });
  assert.equal(kamus.get('tanpaEn')?.id, 'Hanya Indonesia');
  assert.equal(kamus.get('tanpaEn')?.en, undefined);
  assert.equal(kamus.get('tanpaId')?.id, undefined);
  assert.equal(kamus.get('tanpaId')?.en, 'English only');
});

test('kamus tanpa STRINGS terbaca kosong', () => {
  assert.equal(bacaKamus('const LAIN = { a: { id: "x", en: "y" } };').size, 0);
});

test('melaporkan kunci tanpa id, tanpa en, dan en sama dengan id', () => {
  const masalah = periksaKamus(bacaKamus(KAMUS_CONTOH), 'uji');
  const jenis = masalah.map((m) => `${m.jenis}:${m.kunci}`).sort();
  assert.deepEqual(jenis, [
    'kamus-en-sama-dengan-id:sama',
    'kamus-tanpa-en:tanpaEn',
    'kamus-tanpa-id:tanpaId',
  ]);
  // Istilah teknis identik wajar tidak dilaporkan.
  assert.equal(identikWajar('Total RAM', 'Total RAM'), true);
  assert.equal(identikWajar('Halo dunia', 'Halo dunia'), false);
});

test('kunci yang dipakai lewat t(locale, ...) terkumpul', () => {
  const kunci = kunciDipakai(`const a = t(locale, 'sapa'); t(locale, "tutup");`);
  assert.deepEqual(kunci.sort(), ['sapa', 'tutup']);
});

test('teks keras di markup dan atribut ditolak', () => {
  const sumber = `<button>Simpan</button>
<p aria-label="Cari perangkat"></p>
<p>{t(locale, 'sapa')}</p>
<button aria-label={t(locale, 'tutup')}></button>`;
  const masalah = periksaTeksSvelte(sumber, 'Contoh.svelte');
  const pesan = masalah.map((m) => m.pesan).join('\n');
  assert.match(pesan, /teks UI keras tanpa i18n: "Simpan"/);
  assert.match(pesan, /atribut aria-label berisi teks keras "Cari perangkat"/);
  assert.equal(masalah.length, 2);
});

test('teks dua bahasa keras di skrip komponen ditolak', () => {
  const sumber = `<script lang="ts">
  let locale = 'id';
  const a = locale === 'id' ? 'Simpan' : 'Save';
  const b = 'Tidak tersedia';
</script>
<p>{a}</p>`;
  const masalah = periksaTeksSvelte(sumber, 'Contoh.svelte');
  const jenis = masalah.map((m) => m.jenis).sort();
  assert.deepEqual(jenis, ['teks-dua-bahasa-keras', 'teks-indonesia-keras-skrip']);
});

test('periksaBahasa lulus untuk kamus lengkap dan kunci yang ada', () => {
  const akar = mkdtempSync(join(tmpdir(), 'cadiag-bahasa-'));
  try {
    mkdirSync(join(akar, 'src'), { recursive: true });
    const kamusFile = join(akar, 'src', 'i18n.ts');
    writeFileSync(kamusFile, KAMUS_CONTOH);
    writeFileSync(
      join(akar, 'src', 'Layar.svelte'),
      `<script lang="ts">import { t } from './i18n.ts'; let locale = 'id';</script>
<h1>{t(locale, 'sapa')}</h1>`,
    );
    const hasil = periksaBahasa({ akar, kamusFile, sumberDir: [join(akar, 'src')], label: 'uji' });
    // Masalah kamus contoh (tanpaEn/tanpaId/sama) tetap dilaporkan; kunci yang
    // dipakai ada sehingga tidak ada 'kunci-dipakai-tidak-ada'.
    assert.equal(hasil.masalah.some((m) => m.jenis === 'kunci-dipakai-tidak-ada'), false);
    assert.equal(hasil.dipakai, 1);
  } finally {
    rmSync(akar, { recursive: true, force: true });
  }
});

test('periksaBahasa melaporkan kunci dipakai yang tidak ada di kamus', () => {
  const akar = mkdtempSync(join(tmpdir(), 'cadiag-bahasa-'));
  try {
    mkdirSync(join(akar, 'src'), { recursive: true });
    const kamusFile = join(akar, 'src', 'i18n.ts');
    writeFileSync(kamusFile, `export const STRINGS = { sapa: { id: 'Halo', en: 'Hello' } };`);
    writeFileSync(
      join(akar, 'src', 'Layar.svelte'),
      `<script lang="ts">import { t } from './i18n.ts'; let locale = 'id';</script>
<h1>{t(locale, 'hilang')}</h1>`,
    );
    const hasil = periksaBahasa({ akar, kamusFile, sumberDir: [join(akar, 'src')], label: 'uji' });
    assert.equal(hasil.masalah.length, 1);
    assert.equal(hasil.masalah[0]?.jenis, 'kunci-dipakai-tidak-ada');
    assert.equal(hasil.masalah[0]?.kunci, 'hilang');
  } finally {
    rmSync(akar, { recursive: true, force: true });
  }
});

test('jalankan mengembalikan hasil dan lulus tanpa masalah', () => {
  const akar = mkdtempSync(join(tmpdir(), 'cadiag-bahasa-'));
  const kodeLama = process.exitCode;
  try {
    mkdirSync(join(akar, 'src'), { recursive: true });
    const kamusFile = join(akar, 'src', 'i18n.ts');
    writeFileSync(kamusFile, `export const STRINGS = { sapa: { id: 'Halo', en: 'Hello' } };`);
    writeFileSync(
      join(akar, 'src', 'Layar.svelte'),
      `<script lang="ts">import { t } from './i18n.ts'; let locale = 'id';</script>
<h1>{t(locale, 'sapa')}</h1>`,
    );
    const hasil = jalankan({ akar, kamusFile, sumberDir: [join(akar, 'src')], label: 'uji' });
    assert.equal(hasil.masalah.length, 0);
    assert.notEqual(process.exitCode, 1);
  } finally {
    process.exitCode = kodeLama;
    rmSync(akar, { recursive: true, force: true });
  }
});

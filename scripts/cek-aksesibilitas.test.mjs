// Uji pemeriksa aksesibilitas statis CADiag (FR-53, B7).
// Jalankan: node --test scripts/cek-aksesibilitas.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import {
  bacaToken,
  hitungKontras,
  periksaAksesibilitas,
  periksaCss,
  periksaKontras,
  periksaSvelteA11y,
  ringkasKontras,
} from './cek-aksesibilitas.mjs';

const CSS_CONTOH = `:root[data-theme="cadiag"] {
  --ca-brand: #0369a1 !important;
  --ca-canvas: #f8fafc !important;
  --ca-surface: #ffffff !important;
  --ca-surface-elevated: #f1f5f9 !important;
  --ca-surface-subtle: #e2e8f0 !important;
  --ca-text-primary: #0f172a !important;
  --ca-text-secondary: #475569 !important;
  --ca-text-muted: #56657a !important;
  --ca-danger: #be123c !important;
  --ca-success: #065f46 !important;
  --ca-warning: #92400e !important;
  --ca-info: #075985 !important;
}
html.dark[data-theme="cadiag"] {
  --ca-brand: #38bdf8 !important;
  --ca-canvas: #09090b !important;
  --ca-surface: #0a0a0c !important;
  --ca-surface-elevated: #121217 !important;
  --ca-surface-subtle: #18181f !important;
  --ca-text-primary: #ededed !important;
  --ca-text-secondary: #a1a1aa !important;
  --ca-text-muted: #8f8f9a !important;
  --ca-danger: #f43f5e !important;
  --ca-success: #10b981 !important;
  --ca-warning: #f59e0b !important;
  --ca-info: #06b6d4 !important;
}
:focus-visible { outline: 2px solid var(--ca-brand); }
`;

test('hitungKontras memakai rumus WCAG 2.x', () => {
  assert.equal(Number(hitungKontras('#000000', '#ffffff').toFixed(2)), 21);
  assert.equal(Number(hitungKontras('#ffffff', '#ffffff').toFixed(2)), 1);
  // Pasangan yang diketahui dari tabel token CADiag.
  assert.equal(Number(hitungKontras('#0369a1', '#e2e8f0').toFixed(2)), 4.81);
  assert.equal(Number(hitungKontras('#8f8f9a', '#18181f').toFixed(2)), 5.52);
  assert.equal(hitungKontras('bukan-hex', '#ffffff'), null);
});

test('bacaToken memisahkan tema terang dan gelap', () => {
  const token = bacaToken(CSS_CONTOH);
  assert.equal(token.light['--ca-brand'], '#0369a1');
  assert.equal(token.dark['--ca-brand'], '#38bdf8');
  assert.equal(token.light['--ca-canvas'], '#f8fafc');
});

test('periksaKontras menolak token yang di bawah 4.5:1 dan meloloskan yang cukup', () => {
  const token = bacaToken(CSS_CONTOH);
  const lulus = periksaKontras(token);
  assert.deepEqual(lulus.masalah, []);
  assert.equal(lulus.baris.length, 64);
  assert.equal(lulus.baris.every((b) => b.normalLulus), true);

  // Token lama yang gagal (brand sky-500 di atas canvas terang = 2.65:1).
  const rusak = bacaToken(CSS_CONTOH.replace('--ca-brand: #0369a1', '--ca-brand: #0ea5e9'));
  const gagal = periksaKontras(rusak);
  assert.equal(gagal.masalah.filter((m) => m.includes('--ca-brand') && m.includes('light')).length, 4);
  assert.match(gagal.masalah[0] ?? '', /4\.5:1/);
});

test('periksaKontras melaporkan token yang hilang', () => {
  const token = bacaToken(CSS_CONTOH.replace('  --ca-danger: #be123c !important;\n', ''));
  const hasil = periksaKontras(token);
  assert.equal(hasil.masalah.filter((m) => m.includes('--ca-danger') && m.includes('tidak ada')).length, 1);
});

test('ringkasKontras memberi rasio minimum per token teks', () => {
  const baris = [
    { tema: 'light', teks: '--ca-brand', latar: '--ca-canvas', rasio: 5.67, normalLulus: true, besarLulus: true },
    { tema: 'light', teks: '--ca-brand', latar: '--ca-surface-subtle', rasio: 4.81, normalLulus: true, besarLulus: true },
  ];
  const ringkas = ringkasKontras(baris);
  assert.equal(ringkas.length, 1);
  assert.equal(ringkas[0]?.min, 4.81);
  assert.equal(ringkas[0]?.latarMin, '--ca-surface-subtle');
  assert.deepEqual(ringkas[0]?.perLatar, { canvas: 5.67, 'surface-subtle': 4.81 });
});

test('tombol tanpa teks atau aria-label ditolak, tombol berlabel lulus', () => {
  const masalah = periksaSvelteA11y(
    `<button><svg></svg></button>
<button aria-label="Tutup"><svg></svg></button>
<button>Simpan</button>
<button>{t(locale, 'tutup')}</button>`,
    'Contoh.svelte',
  );
  assert.equal(masalah.length, 1);
  assert.match(masalah[0] ?? '', /<button> tanpa label/);
});

test('kontrol formulir wajib punya label', () => {
  const masalah = periksaSvelteA11y(
    `<input type="text" />
<input type="text" aria-label="Cari" />
<input type="hidden" id="rahasia" />
<label for="nama">Nama</label>
<input id="nama" />
<label>Kota <input type="text" /></label>
<select></select>`,
    'Form.svelte',
  );
  const pesan = masalah.join('\n');
  assert.match(pesan, /<input> tanpa label/);
  assert.match(pesan, /<select> tanpa label/);
  assert.equal(masalah.length, 2);
});

test('elemen dengan handler pointer wajib punya role dan tabindex', () => {
  const tanpa = periksaSvelteA11y(`<div onclick={klik}></div>`, 'A.svelte');
  assert.equal(tanpa.length, 2);
  assert.match(tanpa.join('\n'), /tanpa role/);
  assert.match(tanpa.join('\n'), /tanpa tabindex/);

  const roleSaja = periksaSvelteA11y(`<div role="application" aria-label="Pad" onclick={klik}></div>`, 'B.svelte');
  assert.equal(roleSaja.length, 1);
  assert.match(roleSaja[0] ?? '', /tanpa tabindex/);

  const lengkap = periksaSvelteA11y(
    `<div role="application" tabindex="0" aria-label="Pad" onclick={klik}></div>`,
    'C.svelte',
  );
  assert.deepEqual(lengkap, []);
});

test('tabindex positif dan tabindex -1 pada kontrol aktif ditolak', () => {
  const positif = periksaSvelteA11y(`<button tabindex="2">A</button>`, 'A.svelte');
  assert.match(positif.join('\n'), /tabindex positif/);

  const minus = periksaSvelteA11y(`<button tabindex="-1">A</button>`, 'B.svelte');
  assert.match(minus.join('\n'), /tabindex="-1"/);

  const nonaktif = periksaSvelteA11y(`<button tabindex="-1" disabled>A</button>`, 'C.svelte');
  assert.deepEqual(nonaktif, []);
});

test('warna status tanpa teks dan Badge kosong ditolak', () => {
  const masalah = periksaSvelteA11y(
    `<div class="h-2 w-2 bg-[var(--ca-danger)]"></div>
<Badge></Badge>
<span class="text-[var(--ca-success)]">Sehat</span>
<Badge>Online</Badge>`,
    'Status.svelte',
  );
  const pesan = masalah.join('\n');
  assert.match(pesan, /warna status di <div> tanpa teks/);
  assert.match(pesan, /<Badge> tanpa teks status/);
  assert.equal(masalah.length, 2);
});

test('@html dan img tanpa alt ditolak', () => {
  const html = periksaSvelteA11y(`<p>{@html isi}</p>`, 'A.svelte');
  assert.match(html.join('\n'), /@html/);
  const img = periksaSvelteA11y(`<img src="x.png" />\n<img src="y.png" alt="" />`, 'B.svelte');
  assert.equal(img.length, 1);
  assert.match(img[0] ?? '', /<img> tanpa atribut alt/);
});

test('tautan tanpa href ditolak', () => {
  const masalah = periksaSvelteA11y(`<a>Teks</a>\n<a href="/x">Teks</a>`, 'Tautan.svelte');
  assert.equal(masalah.length, 1);
  assert.match(masalah[0] ?? '', /<a> tanpa href/);
});

test('periksaCss menolak CSS tanpa fokus terlihat dan tanpa token tema', () => {
  const akar = mkdtempSync(join(tmpdir(), 'cadiag-a11y-'));
  try {
    mkdirSync(akar, { recursive: true });
    const tanpaFokus = join(akar, 'tanpa-fokus.css');
    writeFileSync(tanpaFokus, CSS_CONTOH.replace(':focus-visible { outline: 2px solid var(--ca-brand); }', ''));
    const a = periksaCss([tanpaFokus], akar);
    assert.match(a.masalah.join('\n'), /tidak ada gaya :focus-visible/);
    assert.equal(a.barisKontras.length, 64);

    const fokusSaja = join(akar, 'tema-saja.css');
    writeFileSync(fokusSaja, ':focus-visible { outline: 2px solid #0369a1; }');
    const b = periksaCss([fokusSaja], akar);
    assert.match(b.masalah.join('\n'), /token tema cadiag gelap\/terang tidak ditemukan/);

    const lengkap = join(akar, 'lengkap.css');
    writeFileSync(lengkap, CSS_CONTOH);
    const c = periksaCss([lengkap], akar);
    assert.deepEqual(c.masalah, []);
  } finally {
    rmSync(akar, { recursive: true, force: true });
  }
});

test('periksaAksesibilitas menggabungkan komponen dan CSS', () => {
  const akar = mkdtempSync(join(tmpdir(), 'cadiag-a11y-'));
  try {
    mkdirSync(join(akar, 'src'), { recursive: true });
    writeFileSync(join(akar, 'src', 'app.css'), CSS_CONTOH);
    writeFileSync(join(akar, 'src', 'App.svelte'), `<button>Simpan</button>`);
    const lulus = periksaAksesibilitas({ akar, sumberDir: ['src'], cssFiles: ['src/app.css'] });
    assert.deepEqual(lulus.masalah, []);
    assert.equal(lulus.berkasSvelte, 1);
    assert.equal(lulus.barisKontras.length, 64);

    writeFileSync(join(akar, 'src', 'Buruk.svelte'), `<button></button>`);
    const gagal = periksaAksesibilitas({ akar, sumberDir: ['src'], cssFiles: ['src/app.css'] });
    assert.equal(gagal.masalah.length, 1);
    assert.match(gagal.masalah[0] ?? '', /Buruk\.svelte/);
  } finally {
    rmSync(akar, { recursive: true, force: true });
  }
});

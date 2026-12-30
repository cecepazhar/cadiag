// Uji pemeriksa lisensi dependensi. Jalankan: node --test scripts/cek-lisensi.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  bacaTabel,
  dependensiPihakKetiga,
  lisensiTerlarang,
  periksaPaket,
} from './cek-lisensi.mjs';

const TABEL = [
  '# Lisensi Pihak Ketiga',
  '',
  '| Nama | Versi | Lisensi | Dipakai oleh |',
  '|---|---|---|---|',
  '| serde | 1.0.0 | MIT OR Apache-2.0 | cadiag-model |',
  '',
].join('\n');

test('menolak lisensi keluarga GPL dan lisensi sumber terbatas', () => {
  for (const x of [
    'GPL-3.0-only',
    'GPL-2.0-or-later',
    'LGPL-2.1-only',
    'AGPL-3.0-only',
    'MIT OR GPL-3.0-only',
    'MIT AND LGPL-3.0-or-later',
    'SSPL-1.0',
    'BUSL-1.1',
    'CPAL-1.0',
    'LicenseRef-Commons-Clause',
  ]) {
    assert.equal(lisensiTerlarang(x), true, x);
  }
});

test('menolak lisensi kosong atau tidak ada', () => {
  assert.equal(lisensiTerlarang(''), true);
  assert.equal(lisensiTerlarang(null), true);
  assert.equal(lisensiTerlarang(undefined), true);
  assert.equal(lisensiTerlarang('()'), true);
});

test('menerima lisensi lazim', () => {
  for (const x of [
    'MIT',
    'Apache-2.0',
    'MIT OR Apache-2.0',
    'BSD-3-Clause',
    'ISC',
    'MPL-2.0',
    'Unicode-3.0',
    'Zlib',
  ]) {
    assert.equal(lisensiTerlarang(x), false, x);
  }
});

test('membaca tabel markdown dan melewati kepala', () => {
  const tabel = bacaTabel(TABEL);
  assert.equal(tabel.size, 1);
  assert.equal(tabel.get('serde@1.0.0'), 'MIT OR Apache-2.0');
});

test('dependensi ruang kerja sendiri dilewati', () => {
  const daftar = dependensiPihakKetiga({
    packages: [
      { name: 'cadiag-model', version: '0.1.0', license: 'MIT', source: null },
      { name: 'serde', version: '1.0.0', license: 'MIT OR Apache-2.0', source: 'registry+https://github.com/rust-lang/crates.io-index' },
    ],
  });
  assert.deepEqual(daftar, [{ name: 'serde', version: '1.0.0', license: 'MIT OR Apache-2.0' }]);
});

test('dependensi yang tercatat cocok lulus', () => {
  const daftar = [{ name: 'serde', version: '1.0.0', license: 'MIT OR Apache-2.0' }];
  assert.deepEqual(periksaPaket(daftar, bacaTabel(TABEL)), []);
});

test('dependensi tanpa baris tabel ditolak', () => {
  const daftar = [{ name: 'tokio', version: '1.0.0', license: 'MIT' }];
  const masalah = periksaPaket(daftar, bacaTabel(TABEL));
  assert.equal(masalah.length, 1);
  assert.match(masalah[0] ?? '', /belum tercatat/);
});

test('versi berbeda ditolak walau nama sama', () => {
  const daftar = [{ name: 'serde', version: '1.0.1', license: 'MIT OR Apache-2.0' }];
  const masalah = periksaPaket(daftar, bacaTabel(TABEL));
  assert.equal(masalah.length, 1);
  assert.match(masalah[0] ?? '', /belum tercatat/);
});

test('lisensi metadata berbeda dari catatan ditolak', () => {
  const daftar = [{ name: 'serde', version: '1.0.0', license: 'MIT' }];
  const masalah = periksaPaket(daftar, bacaTabel(TABEL));
  assert.equal(masalah.length, 1);
  assert.match(masalah[0] ?? '', /berbeda dari catatan/);
});

test('dependensi GPL ditolak walau ada di tabel', () => {
  const teks = ['| Nama | Versi | Lisensi |', '|---|---|---|', '| alat | 2.0.0 | GPL-3.0-only |'].join('\n');
  const daftar = [{ name: 'alat', version: '2.0.0', license: 'GPL-3.0-only' }];
  const masalah = periksaPaket(daftar, bacaTabel(teks));
  assert.equal(masalah.length, 1);
  assert.match(masalah[0] ?? '', /tidak diizinkan/);
});

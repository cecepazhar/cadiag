import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

import {
  ID_UJI,
  TOMBOL_KEYBOARD,
  catatTouchpad,
  izinAwal,
  izinHasil,
  izinJelaskan,
  izinMinta,
  izinUlangi,
  klasifikasiGalat,
  kunciKanalAudio,
  kunciKeadaanIzin,
  kunciPesanGalat,
  kunciPromptUmpanBalik,
  lepasSemuaKeyboard,
  lepasTombolKeyboard,
  mintaDenganAlur,
  namaGalat,
  nilaiUmpanBalik,
  pilihTeksDua,
  persenKeyboardTeruji,
  ringkasanTouchpad,
  statusKeyboardAwal,
  statusTouchpadAwal,
  tekanTombolKeyboard,
  teksGalat,
  tombolDariKode,
  totalTombolKeyboard,
  umpanBalikAwal,
} from '../dist/device-tests.js';
import { STRINGS } from '../dist/i18n.js';

const here = dirname(fileURLToPath(import.meta.url));
const lib = join(here, '..', 'src', 'lib');

function dekat(nilai, target, toleransi) {
  assert.ok(Math.abs(nilai - target) <= toleransi, `${nilai} di luar ${target} ± ${toleransi}`);
}

test('izin perangkat wajib dijelaskan lebih dulu sebelum diminta', async () => {
  for (const perangkat of ['audio', 'kamera']) {
    const awal = izinAwal(perangkat);
    assert.equal(awal.keadaan, 'belum_dijelaskan');
    assert.equal(izinMinta(awal).keadaan, 'belum_dijelaskan');

    let dipanggil = 0;
    const ditolak = await mintaDenganAlur(awal, async () => {
      dipanggil += 1;
      return 'tidak boleh jalan';
    });
    assert.equal(dipanggil, 0, 'aksi perangkat tidak boleh dipanggil sebelum penjelasan');
    assert.equal(ditolak.alur.keadaan, 'belum_dijelaskan');
    assert.equal(ditolak.galat?.nama, 'IzinBelumDijelaskan');
    assert.equal(ditolak.hasil, undefined);

    const dijelaskan = izinJelaskan(awal);
    assert.equal(dijelaskan.keadaan, 'dijelaskan');
    assert.equal(izinJelaskan(dijelaskan).keadaan, 'dijelaskan');

    const berhasil = await mintaDenganAlur(dijelaskan, async () => {
      dipanggil += 1;
      return { ok: true };
    });
    assert.equal(dipanggil, 1);
    assert.equal(berhasil.alur.keadaan, 'diberi');
    assert.deepEqual(berhasil.hasil, { ok: true });
    assert.equal(berhasil.galat, undefined);

    // Setelah izin diberikan, permintaan berikutnya tidak perlu penjelasan ulang.
    const ulang = await mintaDenganAlur(berhasil.alur, async () => 'lagi');
    assert.equal(ulang.alur.keadaan, 'diberi');
    assert.equal(ulang.hasil, 'lagi');
  }
});

test('alur izin ditolak dan tidak tersedia tercatat jujur lalu bisa diulang', async () => {
  for (const perangkat of ['audio', 'kamera']) {
    const siap = izinJelaskan(izinAwal(perangkat));
    const error = new Error('Permission denied');
    error.name = 'NotAllowedError';
    const ditolak = await mintaDenganAlur(siap, async () => {
      throw error;
    });
    assert.equal(ditolak.alur.keadaan, 'ditolak');
    assert.equal(ditolak.galat?.keadaan, 'ditolak');
    assert.equal(ditolak.galat?.kode, 'izin_ditolak');
    assert.equal(ditolak.galat?.error, error);
    assert.equal(ditolak.hasil, undefined);
    assert.equal(kunciPesanGalat('izin_ditolak'), 'permissionDenied');
    assert.ok(STRINGS.permissionDenied.id.length > 0);
    assert.ok(STRINGS.permissionDenied.en.length > 0);

    const ulangi = izinUlangi(ditolak.alur);
    assert.equal(ulangi.keadaan, 'dijelaskan');
    const pulih = await mintaDenganAlur(ulangi, async () => 'kembali');
    assert.equal(pulih.alur.keadaan, 'diberi');
    assert.equal(pulih.hasil, 'kembali');

    const tidakAda = new Error('Requested device not found');
    tidakAda.name = 'NotFoundError';
    const hasil = await mintaDenganAlur(siap, async () => {
      throw tidakAda;
    });
    assert.equal(hasil.alur.keadaan, 'tidak_tersedia');
    assert.equal(hasil.galat?.kode, 'tidak_ada_perangkat');
  }
});

test('transisi izin tidak melompat tanpa penjelasan atau tanpa permintaan', () => {
  const awal = izinAwal('kamera');
  assert.equal(izinHasil(awal, 'diberi').keadaan, 'belum_dijelaskan');
  const dijelaskan = izinJelaskan(awal);
  assert.equal(izinHasil(dijelaskan, 'diberi').keadaan, 'dijelaskan');
  const diminta = izinMinta(dijelaskan);
  assert.equal(diminta.keadaan, 'diminta');
  assert.equal(izinUlangi(diminta).keadaan, 'diminta');
  assert.equal(izinHasil(diminta, 'ditolak').keadaan, 'ditolak');
  const d = izinAwal('audio');
  assert.equal(izinJelaskan(d).keadaan, 'dijelaskan');
  for (const keadaan of [
    'belum_dijelaskan',
    'dijelaskan',
    'diminta',
    'diberi',
    'ditolak',
    'tidak_tersedia',
  ]) {
    const kunci = kunciKeadaanIzin(keadaan);
    assert.ok(STRINGS[kunci].id.length > 0, `${kunci}.id kosong`);
    assert.ok(STRINGS[kunci].en.length > 0, `${kunci}.en kosong`);
  }
});

test('galat kamera/audio diklasifikasi jujur dan teksnya dua bahasa', () => {
  const kasus = [
    ['NotAllowedError', 'ditolak', 'izin_ditolak'],
    ['PermissionDeniedError', 'ditolak', 'izin_ditolak'],
    ['SecurityError', 'ditolak', 'tidak_aman'],
    ['NotFoundError', 'tidak_tersedia', 'tidak_ada_perangkat'],
    ['DevicesNotFoundError', 'tidak_tersedia', 'tidak_ada_perangkat'],
    ['NotReadableError', 'tidak_tersedia', 'dipakai_aplikasi_lain'],
    ['TrackStartError', 'tidak_tersedia', 'dipakai_aplikasi_lain'],
    ['OverconstrainedError', 'tidak_tersedia', 'tidak_didukung'],
    ['ConstraintNotSatisfiedError', 'tidak_tersedia', 'tidak_didukung'],
    ['TypeError', 'tidak_tersedia', 'tidak_didukung'],
    ['NotSupportedError', 'tidak_tersedia', 'tidak_didukung'],
    ['GalatAneh', 'tidak_tersedia', 'gagal'],
  ];
  for (const [nama, keadaan, kode] of kasus) {
    const error = new Error('uji');
    error.name = nama;
    assert.equal(namaGalat(error), nama);
    const klasifikasi = klasifikasiGalat(error);
    assert.equal(klasifikasi.keadaan, keadaan, nama);
    assert.equal(klasifikasi.kode, kode, nama);
    const kunci = kunciPesanGalat(klasifikasi.kode);
    assert.ok(STRINGS[kunci].id.length > 0, `${kunci}.id kosong`);
    assert.ok(STRINGS[kunci].en.length > 0, `${kunci}.en kosong`);
  }
  assert.equal(namaGalat('teks galat'), 'teks galat');
  assert.equal(namaGalat(null), '');

  const commandError = Object.assign(new Error('x'), {
    name: 'AudioCommandError',
    teks: { id: 'Durasi salah', en: 'Invalid duration' },
  });
  assert.equal(teksGalat(commandError, 'id'), 'Durasi salah');
  assert.equal(teksGalat(commandError, 'en'), 'Invalid duration');
  assert.equal(teksGalat(new Error('tanpa teks'), 'en'), null);
  assert.equal(teksGalat({ teks: { id: 1 } }, 'id'), null);

  assert.equal(pilihTeksDua({ id: 'kiri', en: 'left' }, 'id'), 'kiri');
  assert.equal(pilihTeksDua({ id: 'kiri', en: 'left' }, 'en'), 'left');
  for (const kanal of ['kiri', 'kanan', 'keduanya', 'lain']) {
    const kunci = kunciKanalAudio(kanal);
    assert.ok(STRINGS[kunci].id.length > 0);
    assert.ok(STRINGS[kunci].en.length > 0);
  }
});

test('keyboard mencatat tombol ditekan, disorot, dan teruji tanpa duplikat', () => {
  const total = totalTombolKeyboard();
  assert.ok(total > 70, `jumlah tombol terlalu sedikit: ${total}`);
  const ids = new Set();
  const kodes = new Set();
  for (const tombol of TOMBOL_KEYBOARD) {
    assert.ok(!ids.has(tombol.id), `id ganda: ${tombol.id}`);
    ids.add(tombol.id);
    assert.ok(tombol.baris >= 0 && tombol.baris <= 5);
    assert.ok(tombol.lebar > 0);
    for (const kode of tombol.kode) {
      assert.ok(!kodes.has(kode), `kode ganda: ${kode}`);
      kodes.add(kode);
    }
  }
  for (let baris = 0; baris <= 5; baris += 1) {
    assert.ok(
      TOMBOL_KEYBOARD.some((t) => t.baris === baris),
      `baris ${baris} kosong`,
    );
  }
  assert.equal(tombolDariKode('KeyA'), 'KeyA');
  assert.equal(tombolDariKode('Digit1'), 'Digit1');
  assert.equal(tombolDariKode('Space'), 'Space');
  assert.equal(tombolDariKode('Escape'), 'Escape');
  assert.equal(tombolDariKode('ArrowUp'), 'ArrowUp');
  assert.equal(tombolDariKode('ShiftLeft'), 'ShiftLeft');
  assert.equal(tombolDariKode('ShiftRight'), 'ShiftRight');
  assert.equal(tombolDariKode('OSLeft'), 'MetaLeft');
  assert.equal(tombolDariKode('F20'), null);

  const awal = statusKeyboardAwal();
  const ditekanA = tekanTombolKeyboard(awal, 'KeyA', 'a');
  assert.equal(awal.ditekan.length, 0, 'keadaan asal tidak boleh berubah');
  assert.deepEqual(ditekanA.ditekan, ['KeyA']);
  assert.deepEqual(ditekanA.teruji, ['KeyA']);
  assert.equal(ditekanA.terakhir, 'KeyA');
  assert.equal(ditekanA.terakhirKode, 'KeyA');

  const ditekanLagi = tekanTombolKeyboard(ditekanA, 'KeyA', 'A');
  assert.deepEqual(ditekanLagi.ditekan, ['KeyA']);
  assert.deepEqual(ditekanLagi.teruji, ['KeyA']);

  const lepas = lepasTombolKeyboard(ditekanLagi, 'KeyA');
  assert.deepEqual(lepas.ditekan, []);
  assert.deepEqual(lepas.teruji, ['KeyA']);
  assert.equal(lepasTombolKeyboard(lepas, 'KeyA').teruji.length, 1);

  const dua = tekanTombolKeyboard(tekanTombolKeyboard(awal, 'ShiftLeft', 'Shift'), 'ShiftRight', 'Shift');
  assert.deepEqual(dua.ditekan, ['ShiftLeft', 'ShiftRight']);
  assert.deepEqual(lepasSemuaKeyboard(dua).ditekan, []);
  assert.deepEqual(lepasSemuaKeyboard(dua).teruji, ['ShiftLeft', 'ShiftRight']);

  const asing = tekanTombolKeyboard(awal, 'F20', 'F20');
  assert.deepEqual(asing.teruji, []);
  assert.deepEqual(asing.lain, ['F20']);
  assert.equal(asing.terakhir, 'F20');
  const asingLagi = tekanTombolKeyboard(asing, 'F20', 'F20');
  assert.deepEqual(asingLagi.lain, ['F20']);

  assert.equal(persenKeyboardTeruji(awal), 0);
  dekat(persenKeyboardTeruji(ditekanA), Math.round((1 / total) * 100), 0);
});

test('touchpad mencatat gerak, klik kiri/kanan, gulir, dan multi-sentuh/cubit', () => {
  const awal = statusTouchpadAwal();
  const kosong = ringkasanTouchpad(awal);
  assert.deepEqual(kosong, {
    gerak: false,
    klikKiri: false,
    klikKanan: false,
    gulir: false,
    multiSentuh: false,
  });

  const gerak = catatTouchpad(awal, 'gerak', 12.5);
  assert.equal(awal.gerak, 0, 'keadaan asal tidak boleh berubah');
  assert.equal(gerak.gerak, 1);
  dekat(gerak.jarak, 12.5, 1e-9);
  assert.equal(gerak.klikKiri, 0);

  const negatif = catatTouchpad(awal, 'gerak', -4);
  dekat(negatif.jarak, 4, 1e-9);
  const nan = catatTouchpad(awal, 'gerak', Number.NaN);
  dekat(nan.jarak, 0, 1e-9);

  let s = catatTouchpad(awal, 'klik_kiri');
  s = catatTouchpad(s, 'klik_kanan');
  s = catatTouchpad(s, 'gulir_atas');
  s = catatTouchpad(s, 'gulir_bawah');
  s = catatTouchpad(s, 'gulir_bawah');
  s = catatTouchpad(s, 'multi_sentuh');
  s = catatTouchpad(s, 'cubit');
  s = catatTouchpad(s, 'gerak', 5);
  assert.equal(s.klikKiri, 1);
  assert.equal(s.klikKanan, 1);
  assert.equal(s.gulirAtas, 1);
  assert.equal(s.gulirBawah, 2);
  assert.equal(s.multiSentuh, 1);
  assert.equal(s.cubit, 1);
  assert.deepEqual(ringkasanTouchpad(s), {
    gerak: true,
    klikKiri: true,
    klikKanan: true,
    gulir: true,
    multiSentuh: true,
  });
  const cubitSaja = ringkasanTouchpad(catatTouchpad(awal, 'cubit'));
  assert.equal(cubitSaja.multiSentuh, true);
});

test('umpan balik pengguna hanya di memori dan per tes', () => {
  assert.equal(ID_UJI.length, 5);
  const awal = umpanBalikAwal();
  assert.deepEqual(Object.values(awal), ['belum', 'belum', 'belum', 'belum', 'belum']);
  const diubah = nilaiUmpanBalik(awal, 'audioKiri', 'ya');
  assert.equal(awal.audioKiri, 'belum', 'peta asal tidak boleh berubah');
  assert.equal(diubah.audioKiri, 'ya');
  assert.equal(diubah.audioKanan, 'belum');
  const lagi = nilaiUmpanBalik(nilaiUmpanBalik(diubah, 'audioKanan', 'tidak'), 'kamera', 'ya');
  assert.equal(lagi.audioKiri, 'ya');
  assert.equal(lagi.audioKanan, 'tidak');
  assert.equal(lagi.kamera, 'ya');
  assert.equal(lagi.audioSapuan, 'belum');
  assert.equal(lagi.audioMikrofon, 'belum');
  assert.deepEqual(nilaiUmpanBalik(lagi, 'tidakAda', 'ya'), lagi);
  for (const id of ID_UJI) {
    const kunci = kunciPromptUmpanBalik(id);
    assert.ok(STRINGS[kunci].id.length > 0, `${kunci}.id kosong`);
    assert.ok(STRINGS[kunci].en.length > 0, `${kunci}.en kosong`);
  }
});

test('berkas tes perangkat tidak menyimpan suara/gambar/ketikan ke disk atau jaringan', () => {
  const berkas = [
    'device-tests.ts',
    'DeviceTests.svelte',
    'AudioTestPanel.svelte',
    'KeyboardTest.svelte',
    'TouchpadTest.svelte',
    'CameraTest.svelte',
  ];
  const terlarang = [
    'toDataURL',
    'toBlob',
    'MediaRecorder',
    'captureStream',
    'indexedDB',
    'localStorage',
    'sessionStorage',
    'fetch(',
    'XMLHttpRequest',
    'FormData',
    'createObjectURL',
    'sendBeacon',
    'document.cookie',
    'download=',
    'requestFileSystem',
    '<canvas',
  ];
  for (const nama of berkas) {
    const isi = readFileSync(join(lib, nama), 'utf8');
    for (const token of terlarang) {
      assert.ok(
        !isi.includes(token),
        `${nama} memuat ${token}; tes perangkat tidak boleh menyimpan atau mengirim data`,
      );
    }
    assert.doesNotMatch(isi, /\bmock\b|\bdummy\b|fixture/i, `${nama} memuat kata data tiruan`);
  }
});

test('komponen tes perangkat memakai alur izin dan memuat keempat tes', () => {
  const baca = (nama) => readFileSync(join(lib, nama), 'utf8');
  const audio = baca('AudioTestPanel.svelte');
  const kamera = baca('CameraTest.svelte');
  const keyboard = baca('KeyboardTest.svelte');
  const touchpad = baca('TouchpadTest.svelte');
  const semua = baca('DeviceTests.svelte');

  assert.match(audio, /permissionExplainAudio/);
  assert.match(audio, /mintaDenganAlur\(izin, \(\) => adaptor\.jalankan\(permintaan\)\)/);
  assert.match(audio, /permissionAgreeAudio/);
  assert.match(audio, /kunciPromptUmpanBalik/);

  assert.match(kamera, /permissionExplainCamera/);
  assert.match(kamera, /mintaDenganAlur\(izin, \(\) =>\s*navigator\.mediaDevices\.getUserMedia/);
  assert.match(kamera, /getUserMedia/);
  assert.match(kamera, /permissionAgreeCamera/);
  assert.match(kamera, /izin\.keadaan === 'ditolak' \|\| izin\.keadaan === 'tidak_tersedia'/);
  assert.match(kamera, /permissionDeniedHelp/);

  assert.match(keyboard, /tekanTombolKeyboard/);
  assert.match(keyboard, /TOMBOL_KEYBOARD/);
  assert.match(touchpad, /catatTouchpad/);
  assert.match(touchpad, /onwheel/);
  assert.match(touchpad, /onpointerdown/);
  for (const komponen of ['AudioTestPanel', 'CameraTest', 'KeyboardTest', 'TouchpadTest']) {
    assert.match(semua, new RegExp(komponen));
  }
});

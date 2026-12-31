import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

import { STRINGS, t } from '../dist/i18n.js';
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
} from '../dist/inspection.js';

const here = dirname(fileURLToPath(import.meta.url));
const lib = join(here, '..', 'src', 'lib');

function selesaikanSemua(keadaan, lewati = {}) {
  let k = keadaan;
  for (const langkah of DAFTAR_LANGKAH) {
    if (lewati[langkah.id]) {
      k = lewatiLangkah(k, langkah.id, lewati[langkah.id]);
    } else {
      k = mulaiLangkah(k, langkah.id);
      k = catatLulus(k, langkah.id);
    }
  }
  return k;
}

test('urutan cepat inspeksi lengkap dan semua kunci teks dua bahasa ada', () => {
  assert.deepEqual(
    DAFTAR_LANGKAH.map((l) => l.id),
    ['ringkasan', 'layar', 'audio', 'keyboard', 'touchpad', 'kamera', 'stres'],
  );
  assert.equal(DAFTAR_LANGKAH[0].jenis, 'otomatis');
  assert.equal(DAFTAR_LANGKAH[DAFTAR_LANGKAH.length - 1].jenis, 'otomatis');
  assert.equal(new Set(DAFTAR_LANGKAH.map((l) => l.id)).size, DAFTAR_LANGKAH.length);
  const kunci = [
    ...DAFTAR_LANGKAH.flatMap((l) => [l.judul, l.deskripsi]),
    ...Object.values(KUNCI_STATUS),
    ...Object.values(KUNCI_ALASAN_LEWATI),
    ...Object.values(KUNCI_KODE_CATATAN),
  ];
  for (const k of kunci) {
    assert.ok(k in STRINGS, `kunci teks ${k} ada`);
    assert.ok(STRINGS[k].id.trim().length > 0, `${k}.id kosong`);
    assert.ok(STRINGS[k].en.trim().length > 0, `${k}.en kosong`);
  }
  assert.deepEqual([...DAFTAR_ALASAN_LEWATI], [
    'dilewati_pengguna',
    'tidak_ada_perangkat',
    'perangkat_tidak_didukung',
    'tidak_sempat',
  ]);
});

test('keadaan awal mulai dari langkah pertama dan belum sehat', () => {
  const awal = buatKeadaanAwal();
  assert.equal(awal.versi, 1);
  assert.equal(awal.indeks, 0);
  assert.equal(langkahAktif(awal)?.id, 'ringkasan');
  for (const l of DAFTAR_LANGKAH) {
    assert.equal(awal.langkah[l.id].status, 'belum');
  }
  const r = ringkasInspeksi(awal);
  assert.equal(r.total, 7);
  assert.equal(r.belum, 7);
  assert.equal(r.lulus, 0);
  assert.equal(r.lengkap, false);
  assert.equal(r.sehat, false);
  assert.equal(r.putusan, 'belum_selesai');
  assert.equal(r.baris.length, 7);
});

test('semua langkah lulus menghasilkan putusan lulus dan sehat', () => {
  let k = buatKeadaanAwal();
  k = mulaiLangkah(k, 'ringkasan');
  assert.equal(k.langkah.ringkasan.status, 'berjalan');
  k = catatLulus(k, 'ringkasan', 'snapshot_ok');
  k = simpanRingkasan(k, { nilai: 'B', temuan: 1, kekosongan: 0 });
  for (const l of DAFTAR_LANGKAH.slice(1)) {
    k = mulaiLangkah(k, l.id);
    k = catatLulus(k, l.id);
  }
  const r = ringkasInspeksi(k);
  assert.equal(r.lulus, 7);
  assert.equal(r.gagal, 0);
  assert.equal(r.dilewati, 0);
  assert.equal(r.lengkap, true);
  assert.equal(r.sehat, true);
  assert.equal(r.putusan, 'lulus');
  assert.equal(r.baris.find((b) => b.id === 'ringkasan')?.kode, 'snapshot_ok');

  // Navigasi sampai ringkasan akhir lalu kembali.
  let akhir = k;
  for (let i = 0; i < 10; i += 1) {
    akhir = majukan(akhir);
  }
  assert.equal(akhir.indeks, 7);
  assert.equal(langkahAktif(akhir), null);
  assert.equal(mundurkan(akhir).indeks, 6);
});

test('bagian dilewati membawa alasan, lengkap, tetapi TIDAK dihitung sehat', () => {
  let k = selesaikanSemua(buatKeadaanAwal(), {
    layar: 'tidak_ada_perangkat',
    audio: 'tidak_sempat',
  });
  const r = ringkasInspeksi(k);
  assert.equal(r.total, 7);
  assert.equal(r.lulus, 5);
  assert.equal(r.dilewati, 2);
  assert.equal(r.gagal, 0);
  assert.equal(r.lengkap, true);
  assert.equal(r.sehat, false, 'langkah dilewati tidak boleh membuat inspeksi sehat');
  assert.equal(r.putusan, 'tidak_lengkap');
  const layar = r.baris.find((b) => b.id === 'layar');
  assert.equal(layar?.status, 'dilewati');
  assert.equal(layar?.alasanLewati, 'tidak_ada_perangkat');
  const audio = r.baris.find((b) => b.id === 'audio');
  assert.equal(audio?.alasanLewati, 'tidak_sempat');

  // Alasan asing jatuh ke alasan pengguna, tidak pernah tanpa alasan.
  const asing = lewatiLangkah(buatKeadaanAwal(), 'layar', 'aneh');
  assert.equal(asing.langkah.layar.status, 'dilewati');
  assert.equal(asing.langkah.layar.alasanLewati, 'dilewati_pengguna');

  // Meluluskan langkah yang tadinya dilewati menghapus alasan lewat.
  const pulih = catatLulus(k, 'layar');
  assert.deepEqual(pulih.langkah.layar, { status: 'lulus' });
  assert.equal(ringkasInspeksi(pulih).dilewati, 1);
});

test('satu langkah gagal membuat putusan gagal walau ada yang dilewati', () => {
  let k = selesaikanSemua(buatKeadaanAwal(), { kamera: 'perangkat_tidak_didukung' });
  k = catatGagal(k, 'stres', 'stres_throttling');
  const r = ringkasInspeksi(k);
  assert.equal(r.gagal, 1);
  assert.equal(r.dilewati, 1);
  assert.equal(r.lulus, 5);
  assert.equal(r.lengkap, true);
  assert.equal(r.sehat, false);
  assert.equal(r.putusan, 'gagal');
  assert.equal(r.baris.find((b) => b.id === 'stres')?.kode, 'stres_throttling');
});

test('bersambung setelah ditutup: serialisasi dan baca ulang mempertahankan keadaan', () => {
  let k = buatKeadaanAwal();
  k = mulaiLangkah(k, 'ringkasan');
  k = catatLulus(k, 'ringkasan', 'snapshot_ok');
  k = simpanRingkasan(k, { nilai: 'A', temuan: 0, kekosongan: 2 });
  k = lewatiLangkah(k, 'layar', 'tidak_sempat');
  k = pindahKe(k, 2);
  k = mulaiLangkah(k, 'audio');
  assert.equal(k.langkah.audio.status, 'berjalan');

  const teks = serialisasiKeadaan(k);
  assert.doesNotMatch(teks, /machine|serial|mac|ip/i, 'simpanan tidak memuat identitas mesin');

  const dibaca = bacaKeadaan(teks);
  assert.deepEqual(dibaca, k);
  assert.equal(langkahAktif(dibaca)?.id, 'audio');
  assert.equal(dibaca.langkah.ringkasan.status, 'lulus');
  assert.equal(dibaca.langkah.layar.status, 'dilewati');
  assert.equal(dibaca.langkah.layar.alasanLewati, 'tidak_sempat');
  assert.deepEqual(dibaca.ringkasanSnapshot, { nilai: 'A', temuan: 0, kekosongan: 2 });

  // Lanjut setelah dibuka lagi: langkah berjalan bisa diselesaikan.
  const lanjut = catatLulus(dibaca, 'audio');
  assert.equal(ringkasInspeksi(lanjut).lulus, 2);

  // Sesi terputus saat langkah otomatis berjalan: dikembalikan ke belum agar dijalankan ulang.
  const terputus = pulihkanKeadaan(k);
  assert.deepEqual(terputus.langkah.audio, { status: 'belum' });
  assert.equal(terputus.langkah.ringkasan.status, 'lulus');
  assert.equal(terputus.langkah.layar.status, 'dilewati');
  assert.equal(terputus.langkah.layar.alasanLewati, 'tidak_sempat');
  const utuh = pulihkanKeadaan(terputus);
  assert.equal(utuh.langkah.audio.status, 'belum');
});

test('simpanan rusak atau versi asing ditolak dan mulai dari awal', () => {
  const sah = buatKeadaanAwal();
  const dasar = JSON.parse(serialisasiKeadaan(sah));
  const kandidat = [
    null,
    undefined,
    '',
    '   ',
    'bukan json',
    '{}',
    JSON.stringify({ ...dasar, versi: 2 }),
    JSON.stringify({ ...dasar, indeks: -1 }),
    JSON.stringify({ ...dasar, indeks: 8 }),
    JSON.stringify({ ...dasar, indeks: 1.5 }),
    JSON.stringify({ ...dasar, indeks: '2' }),
    JSON.stringify({ ...dasar, langkah: null }),
    JSON.stringify({ ...dasar, langkah: { ...dasar.langkah, layar: { status: 'aneh' } } }),
    JSON.stringify({ ...dasar, langkah: { ...dasar.langkah, layar: { status: 'dilewati' } } }),
    JSON.stringify({
      ...dasar,
      langkah: { ...dasar.langkah, layar: { status: 'dilewati', alasanLewati: 'ngawur' } },
    }),
    JSON.stringify({
      ...dasar,
      langkah: { ...dasar.langkah, layar: { status: 'lulus', alasanLewati: 'tidak_sempat' } },
    }),
    JSON.stringify({ ...dasar, langkah: { ...dasar.langkah, stres: { status: 'lulus', kode: 'x' } } }),
    JSON.stringify({ ...dasar, ringkasanSnapshot: { nilai: 'E', temuan: 0, kekosongan: 0 } }),
    JSON.stringify({ ...dasar, ringkasanSnapshot: { nilai: 'A', temuan: -1, kekosongan: 0 } }),
    JSON.stringify({ ...dasar, ringkasanSnapshot: { nilai: 'A', temuan: 0 } }),
  ];
  for (const teks of kandidat) {
    assert.equal(bacaKeadaan(teks), null, `harus ditolak: ${String(teks).slice(0, 80)}`);
  }

  // Langkah yang belum ada di simpanan memakai bawaan belum; kunci asing diabaikan.
  const sebagian = JSON.stringify({
    versi: 1,
    indeks: 1,
    langkah: {
      ringkasan: { status: 'lulus', kode: 'snapshot_ok' },
      asing: { status: 'lulus' },
    },
  });
  const hasil = bacaKeadaan(sebagian);
  assert.ok(hasil);
  assert.equal(hasil.langkah.ringkasan.status, 'lulus');
  assert.equal(hasil.langkah.stres.status, 'belum');
  assert.equal(hasil.indeks, 1);
});

test('hasil stres diklasifikasi jujur menurut sebab dan throttling', () => {
  const absen = { value: null, reason: 'tidak tersedia' };
  const benar = { value: true, quality: 'dilaporkan', source: 'uji' };
  const salah = { value: false, quality: 'dilaporkan', source: 'uji' };

  assert.deepEqual(klasifikasiStres({ sebab_berhenti: 'waktu_habis', throttling: salah }), {
    status: 'lulus',
    kode: 'stres_lulus',
  });
  assert.deepEqual(klasifikasiStres({ sebab_berhenti: 'waktu_habis', throttling: absen }), {
    status: 'lulus',
    kode: 'stres_lulus',
  });
  assert.deepEqual(klasifikasiStres({ sebab_berhenti: 'waktu_habis', throttling: benar }), {
    status: 'gagal',
    kode: 'stres_throttling',
  });
  assert.deepEqual(klasifikasiStres({ sebab_berhenti: 'suhu_batas', throttling: salah }), {
    status: 'gagal',
    kode: 'stres_suhu_batas',
  });
  assert.deepEqual(klasifikasiStres({ sebab_berhenti: 'sensor_suhu_hilang', throttling: absen }), {
    status: 'gagal',
    kode: 'stres_sensor_hilang',
  });
  assert.deepEqual(klasifikasiStres({ sebab_berhenti: 'dibatalkan', throttling: salah }), {
    status: 'gagal',
    kode: 'stres_dibatalkan',
  });
  assert.deepEqual(klasifikasiStres({ sebab_berhenti: 'entah', throttling: salah }), {
    status: 'gagal',
    kode: 'stres_tidak_dikenal',
  });
  assert.equal(t('id', KUNCI_KODE_CATATAN.stres_lulus), 'Stres selesai tanpa throttling.');
});

test('komponen inspeksi memakai CAUI, menyediakan tombol lewati, dan tanpa data tiruan', () => {
  const komponen = readFileSync(join(lib, 'GuidedInspection.svelte'), 'utf8');
  assert.match(komponen, /from '@cecepazhar\/caui'/);
  assert.match(komponen, /data-testid="inspeksi"/);
  assert.match(komponen, /data-testid="lewati"/);
  assert.match(komponen, /data-testid="alasan-lewati"/);
  assert.match(komponen, /data-testid="mulai-ulang"/);
  assert.match(komponen, /data-testid="daftar-hasil"/);
  assert.match(komponen, /inspectionSkippedNotHealthy/);
  assert.match(komponen, /KUNCI_ALASAN_LEWATI/);
  assert.match(komponen, /<AudioTestPanel/);
  assert.match(komponen, /<KeyboardTest/);
  assert.match(komponen, /<TouchpadTest/);
  assert.match(komponen, /<CameraTest/);
  assert.match(komponen, /bacaKeadaan/);
  assert.match(komponen, /serialisasiKeadaan/);
  assert.doesNotMatch(komponen, /localStorage|fetch\(|XMLHttpRequest/);
  assert.doesNotMatch(komponen, /Contoh CPU|ContohVendor|mock|dummy|fixture/i);

  const logika = readFileSync(join(lib, 'inspection.ts'), 'utf8');
  assert.doesNotMatch(logika, /localStorage|document|window|fetch\(/);
  assert.doesNotMatch(logika, /mock|dummy/i);
});

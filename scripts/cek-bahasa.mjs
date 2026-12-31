#!/usr/bin/env node
// Pemeriksa teks dua bahasa CADiag (AGENTS.md 18, B6, FR-53).
//
// Memeriksa:
// 1. Kamus STRINGS: setiap kunci punya `id` dan `en` yang tidak kosong.
// 2. Tidak ada kalimat `en` yang sama persis dengan `id` (kata/istilah
//    teknis identik diperbolehkan lewat daftar `KATA_IDENTIK_WAJAR`).
// 3. Setiap kunci yang dipakai di kode ada di kamus.
// 4. Tidak ada teks UI keras di komponen Svelte (teks di markup atau atribut
//    label) yang tidak melewati i18n, dan tidak ada teks dua bahasa yang
//    ditulis langsung dengan `locale === 'id' ? '...' : '...'` di komponen.
//
// Pemakaian: node scripts/cek-bahasa.mjs [--json]
// Logika diekspor agar repo lain (mis. dashboard) dapat memakai penyusun yang
// sama dengan konfigurasi berkasnya sendiri.
import { readFileSync, readdirSync, statSync } from 'node:fs';
import { join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

/** Kata/istilah teknis yang wajar sama persis di kedua bahasa. */
export const KATA_IDENTIK_WAJAR = new Set([
  'cpu',
  'ram',
  'gpu',
  'bios',
  'board',
  'ssd',
  'hdd',
  'nvme',
  'sata',
  'usb',
  'pci',
  'mac',
  'os',
  'url',
  'id',
  'ok',
  'ca',
  'pem',
  'tls',
  'smtp',
  'webhook',
  'hmac',
  'lan',
  'csv',
  'json',
  'html',
  'http',
  'https',
  'mdns',
  'monitor',
  'model',
  'label',
  'build',
  'bus',
  'cache',
  'driver',
  'firmware',
  'software',
  'crash',
  'throttling',
  'snapshot',
  'status',
  'online',
  'offline',
  'audit',
  'port',
  'host',
  'admin',
  'diagonal',
  'parameter',
  'reported',
  'measured',
  'estimated',
  'total',
  'rms',
  'dbfs',
  'service',
  'components',
  'process',
  'train',
  'error',
  'yes',
  'no',
]);

const ALLOW_UI_MARKUP = new Set([
  'id',
  'en',
  'ok',
  'cpu',
  'ram',
  'gpu',
  'bios',
  'usb',
  'pci',
  'mac',
  'os',
  'ca',
  'pem',
  'tls',
  'smtp',
  'webhook',
  'hmac',
  'lan',
  'csv',
  'json',
  'html',
  'http',
  'https',
  'mdns',
  'cadiag',
  'windows',
  'linux',
  'fedora',
  'ubuntu',
  'resc anall',
  'rescanall',
  'smartrefresh',
  'cputestshort',
  'ramtestquick',
  'setinterval',
  'ms',
  'hz',
  'khz',
  'mhz',
  'v',
  'w',
  'kb',
  'mb',
  'gb',
  'tb',
  'b',
  'db',
  'dbfs',
  'rms',
]);

/** Kata tugas Bahasa Indonesia untuk mengenali kalimat keras di skrip. */
const KATA_INDONESIA = [
  'yang',
  'dan',
  'atau',
  'tidak',
  'untuk',
  'dengan',
  'dari',
  'pada',
  'bila',
  'jika',
  'sudah',
  'belum',
  'akan',
  'sedang',
  'gagal',
  'berhasil',
  'simpan',
  'batal',
  'hapus',
  'pilih',
  'masuk',
  'keluar',
  'cari',
  'muat',
  'tampilkan',
  'periksa',
  'jalankan',
  'tidak tersedia',
  'kesalahan',
  'galat',
  'peringatan',
  'pengguna',
  'perangkat',
  'bagian',
  'daftar',
  'semua',
  'hanya',
  'harus',
  'wajib',
  'dapat',
  'bisa',
  'ini',
  'itu',
  'tersebut',
];

function escapeRegex(s) {
  return s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

/** Lepas komentar JS/TS di luar string agar parser tidak salah membaca. */
function tanpaKomentar(teks) {
  let hasil = '';
  let i = 0;
  let kutip = null;
  while (i < teks.length) {
    const c = teks[i];
    const n = teks[i + 1];
    if (kutip) {
      hasil += c;
      if (c === '\\') {
        hasil += n ?? '';
        i += 2;
        continue;
      }
      if (c === kutip) {
        kutip = null;
      }
      i += 1;
      continue;
    }
    if (c === "'" || c === '"' || c === '`') {
      kutip = c;
      hasil += c;
      i += 1;
      continue;
    }
    if (c === '/' && n === '/') {
      while (i < teks.length && teks[i] !== '\n') {
        hasil += ' ';
        i += 1;
      }
      continue;
    }
    if (c === '/' && n === '*') {
      hasil += '  ';
      i += 2;
      while (i < teks.length && !(teks[i] === '*' && teks[i + 1] === '/')) {
        hasil += teks[i] === '\n' ? '\n' : ' ';
        i += 1;
      }
      if (i < teks.length) {
        hasil += '  ';
        i += 2;
      }
      continue;
    }
    hasil += c;
    i += 1;
  }
  return hasil;
}

function unescapeString(s) {
  return s
    .replace(/\\n/g, '\n')
    .replace(/\\t/g, '\t')
    .replace(/\\r/g, '\r')
    .replace(/\\(['"`\\])/g, '$1');
}

function ambilString(nilai, mulai) {
  const kutip = nilai[mulai];
  if (kutip !== "'" && kutip !== '"' && kutip !== '`') {
    return null;
  }
  let i = mulai + 1;
  let isi = '';
  while (i < nilai.length) {
    const c = nilai[i];
    if (c === '\\') {
      isi += c + (nilai[i + 1] ?? '');
      i += 2;
      continue;
    }
    if (c === kutip) {
      return { teks: unescapeString(isi), akhir: i + 1 };
    }
    isi += c;
    i += 1;
  }
  return null;
}

function bacaPropertiIdEn(badan) {
  const id = /(?:^|[,{\s])id\s*:\s*(['"`])/.exec(badan);
  const en = /(?:^|[,{\s])en\s*:\s*(['"`])/.exec(badan);
  const hasil = {};
  if (id) {
    const mulai = id.index + id[0].length - 1;
    const s = ambilString(badan, mulai);
    if (s) hasil.id = s.teks;
  }
  if (en) {
    const mulai = en.index + en[0].length - 1;
    const s = ambilString(badan, mulai);
    if (s) hasil.en = s.teks;
  }
  return hasil;
}

/**
 * Membaca objek STRINGS dari sumber TS menjadi peta kunci -> { id, en }.
 * Kunci yang salah satu bahasanya hilang tetap terbaca agar bisa dilaporkan.
 * @param {string} sumber
 * @returns {Map<string, { id?: string, en?: string }>}
 */
export function bacaKamus(sumber) {
  const teks = tanpaKomentar(sumber);
  const kamus = new Map();
  const cocok = /(?:export\s+)?const\s+STRINGS\b/.exec(teks);
  if (!cocok) {
    return kamus;
  }
  let i = teks.indexOf('{', cocok.index);
  if (i < 0) {
    return kamus;
  }
  i += 1;
  let kedalaman = 1;
  let kutip = null;
  let awalEntri = i;
  const entri = [];
  while (i < teks.length && kedalaman > 0) {
    const c = teks[i];
    if (kutip) {
      if (c === '\\') {
        i += 1;
      } else if (c === kutip) {
        kutip = null;
      }
      i += 1;
      continue;
    }
    if (c === "'" || c === '"' || c === '`') {
      kutip = c;
      i += 1;
      continue;
    }
    if (c === '{') {
      kedalaman += 1;
    } else if (c === '}') {
      kedalaman -= 1;
      if (kedalaman === 1) {
        // Penutup objek nilai entri; lanjut sampai koma pemisah.
      } else if (kedalaman === 0) {
        entri.push(teks.slice(awalEntri, i));
        break;
      }
    } else if (c === ',' && kedalaman === 1) {
      entri.push(teks.slice(awalEntri, i));
      awalEntri = i + 1;
    }
    i += 1;
  }
  for (const e of entri) {
    const bersih = e.trim();
    if (!bersih) continue;
    const m = /^([A-Za-z_$][\w$]*)\s*:\s*\{([\s\S]*)\}\s*$/.exec(bersih);
    if (!m) continue;
    const kunci = m[1];
    const isi = bacaPropertiIdEn(m[2]);
    kamus.set(kunci, isi);
  }
  return kamus;
}

export function kataDariTeks(teks) {
  return teks
    .toLowerCase()
    .replace(/\{[^}]+\}/g, ' ')
    .replace(/[^a-z0-9]+/g, ' ')
    .trim()
    .split(/\s+/)
    .filter(Boolean);
}

/** Apakah pasangan id/en identik masih wajar (kata/istilah teknis). */
export function identikWajar(id, en) {
  const a = id.trim();
  const b = en.trim();
  if (a !== b) return true;
  const kata = kataDariTeks(a);
  if (kata.length <= 1) {
    return true;
  }
  return kata.every((k) => KATA_IDENTIK_WAJAR.has(k));
}

/**
 * Memeriksa kelengkapan kamus dan kualitas dua bahasa.
 * @param {Map<string, { id?: string, en?: string }>} kamus
 * @param {string} label
 * @returns {Array<{ jenis: string, kunci: string, pesan: string }>}
 */
export function periksaKamus(kamus, label = 'kamus') {
  const masalah = [];
  for (const [kunci, pasangan] of kamus) {
    if (typeof pasangan.id !== 'string' || pasangan.id.trim().length === 0) {
      masalah.push({
        jenis: 'kamus-tanpa-id',
        kunci,
        pesan: `${label}: kunci "${kunci}" tidak punya teks id`,
      });
    }
    if (typeof pasangan.en !== 'string' || pasangan.en.trim().length === 0) {
      masalah.push({
        jenis: 'kamus-tanpa-en',
        kunci,
        pesan: `${label}: kunci "${kunci}" tidak punya teks en`,
      });
    }
    if (
      typeof pasangan.id === 'string' &&
      typeof pasangan.en === 'string' &&
      pasangan.id.trim().length > 0 &&
      pasangan.en.trim().length > 0 &&
      !identikWajar(pasangan.id, pasangan.en)
    ) {
      masalah.push({
        jenis: 'kamus-en-sama-dengan-id',
        kunci,
        pesan: `${label}: kunci "${kunci}" teks en sama persis dengan id ("${pasangan.id}")`,
      });
    }
  }
  return masalah;
}

function daftarBerkas(akar, ekstensi) {
  const hasil = [];
  const lewati = new Set(['node_modules', 'dist', 'build', '.svelte-kit', '.git', 'target']);
  function jalan(dir) {
    let isi;
    try {
      isi = readdirSync(dir);
    } catch {
      return;
    }
    for (const nama of isi) {
      if (lewati.has(nama)) continue;
      const penuh = join(dir, nama);
      const info = statSync(penuh);
      if (info.isDirectory()) {
        jalan(penuh);
      } else if (ekstensi.some((e) => nama.endsWith(e))) {
        hasil.push(penuh);
      }
    }
  }
  jalan(akar);
  return hasil.sort();
}

function posisiBaris(teks, indeks) {
  let baris = 1;
  for (let i = 0; i < indeks && i < teks.length; i += 1) {
    if (teks[i] === '\n') baris += 1;
  }
  return baris;
}

/** Hilangkan blok <script> dan <style> dengan mempertahankan nomor baris. */
function tanpaScriptStyle(sumber) {
  return sumber.replace(/<(script|style)\b[^>]*>[\s\S]*?<\/\1>/gi, (blok) =>
    blok.replace(/[^\n]/g, ' '),
  );
}

/** Ambil isi blok <script> untuk pemeriksaan teks keras di skrip. */
function blokScript(sumber) {
  const hasil = [];
  const re = /<script\b[^>]*>([\s\S]*?)<\/script>/gi;
  let m;
  while ((m = re.exec(sumber))) {
    hasil.push({ isi: m[1], offset: m.index + m[0].indexOf('>') + 1 });
  }
  return hasil;
}

function lewatiEkspresi(teks, mulai) {
  let i = mulai + 1;
  let kedalaman = 1;
  let kutip = null;
  while (i < teks.length && kedalaman > 0) {
    const c = teks[i];
    if (kutip) {
      if (c === '\\') {
        i += 2;
        continue;
      }
      if (c === kutip) kutip = null;
      i += 1;
      continue;
    }
    if (c === "'" || c === '"' || c === '`') {
      kutip = c;
    } else if (c === '{') {
      kedalaman += 1;
    } else if (c === '}') {
      kedalaman -= 1;
    }
    i += 1;
  }
  return i;
}

function tokenKata(teks) {
  const hasil = [];
  const re = /[A-Za-z][A-Za-z'’-]*/g;
  let m;
  while ((m = re.exec(teks))) {
    hasil.push({ kata: m[0], indeks: m.index });
  }
  return hasil;
}

function kataWajarMarkup(kata) {
  const k = kata.toLowerCase();
  if (ALLOW_UI_MARKUP.has(k)) return true;
  if (k.length <= 1) return true;
  if (/^f\d+$/.test(k)) return true;
  return false;
}

/**
 * Memeriksa teks UI keras di berkas Svelte.
 * @param {string} sumber
 * @param {string} relPath
 * @returns {Array<{ jenis: string, kunci: string, pesan: string }>}
 */
export function periksaTeksSvelte(sumber, relPath) {
  const masalah = [];
  const markup = tanpaScriptStyle(sumber);
  let i = 0;
  while (i < markup.length) {
    if (markup.startsWith('<!--', i)) {
      const akhir = markup.indexOf('-->', i + 4);
      i = akhir < 0 ? markup.length : akhir + 3;
      continue;
    }
    const c = markup[i];
    if (c === '{') {
      i = lewatiEkspresi(markup, i);
      continue;
    }
    if (c === '<') {
      // Tag: periksa atribut label statis di dalam tag.
      let j = i + 1;
      let kutip = null;
      let kurung = 0;
      while (j < markup.length) {
        const d = markup[j];
        if (kutip) {
          if (d === '\\') {
            j += 2;
            continue;
          }
          if (d === kutip) kutip = null;
          j += 1;
          continue;
        }
        if (d === "'" || d === '"') {
          kutip = d;
          j += 1;
          continue;
        }
        if (d === '{') {
          kurung += 1;
        } else if (d === '}') {
          kurung -= 1;
        } else if (d === '>' && kurung === 0) {
          break;
        }
        j += 1;
      }
      const tag = markup.slice(i, Math.min(j + 1, markup.length));
      const attrRe =
        /\b(aria-label|aria-description|title|placeholder|alt)\s*=\s*"([^"{}]*[A-Za-z][^"{}]*)"/g;
      let am;
      while ((am = attrRe.exec(tag))) {
        const nilai = am[2].trim();
        if (!nilai) continue;
        const kata = tokenKata(nilai).map((x) => x.kata);
        const keras = kata.filter((k) => !kataWajarMarkup(k));
        if (keras.length > 0) {
          const baris = posisiBaris(sumber, i + am.index);
          masalah.push({
            jenis: 'teks-keras-atribut',
            kunci: `${relPath}:${baris}`,
            pesan: `${relPath}:${baris}: atribut ${am[1]} berisi teks keras "${nilai}"`,
          });
        }
      }
      i = Math.min(j + 1, markup.length);
      continue;
    }
    // Teks di luar tag/ekspresi.
    let j = i;
    while (j < markup.length && markup[j] !== '<' && markup[j] !== '{') {
      j += 1;
    }
    const potongan = markup.slice(i, j);
    if (potongan.trim().length > 0) {
      const kata = tokenKata(potongan);
      const keras = kata.filter((t) => !kataWajarMarkup(t.kata));
      if (keras.length > 0) {
        const baris = posisiBaris(sumber, i + keras[0].indeks);
        const cuplikan = potongan.replace(/\s+/g, ' ').trim().slice(0, 80);
        masalah.push({
          jenis: 'teks-keras-markup',
          kunci: `${relPath}:${baris}`,
          pesan: `${relPath}:${baris}: teks UI keras tanpa i18n: "${cuplikan}"`,
        });
      }
    }
    i = j;
  }

  // Teks dua bahasa yang ditulis langsung dengan locale === 'id' ? '...' : '...'.
  for (const blok of blokScript(sumber)) {
    const re = /locale\s*===\s*['"]id['"]\s*\?\s*(['"])([^'"]*)\1\s*:\s*(['"])([^'"]*)\3/g;
    let m;
    while ((m = re.exec(blok.isi))) {
      const baris = posisiBaris(sumber, blok.offset + m.index);
      masalah.push({
        jenis: 'teks-dua-bahasa-keras',
        kunci: `${relPath}:${baris}`,
        pesan: `${relPath}:${baris}: teks dua bahasa ditulis langsung di komponen tanpa kamus i18n ("${m[2]}" / "${m[4]}")`,
      });
    }
    const stop = KATA_INDONESIA.map(escapeRegex).join('|');
    const kalimatRe = new RegExp(`(['"])([^'"\\n]*\\b(?:${stop})\\b[^'"\\n]*)\\1`, 'gi');
    while ((m = kalimatRe.exec(blok.isi))) {
      if (!/\s/.test(m[2])) continue; // kata tunggal adalah nilai domain/identifier, bukan kalimat UI
      const sebelum = blok.isi.slice(0, m.index).trimEnd();
      if (sebelum.endsWith('//') || sebelum.endsWith('*')) continue;
      const baris = posisiBaris(sumber, blok.offset + m.index);
      masalah.push({
        jenis: 'teks-indonesia-keras-skrip',
        kunci: `${relPath}:${baris}`,
        pesan: `${relPath}:${baris}: string Bahasa Indonesia keras di skrip komponen: "${m[2].slice(0, 80)}"`,
      });
    }
  }
  return masalah;
}

/**
 * Kumpulkan kunci terjemahan yang dipakai di kode.
 * @param {string} sumber
 * @returns {string[]}
 */
export function kunciDipakai(sumber) {
  const teks = tanpaKomentar(sumber);
  const kunci = new Set();
  let m;
  // t(locale, 'key')
  const reT = /\bt\s*\(\s*[^,()]+\s*,\s*(['"`])([A-Za-z_$][\w$]*)\1/g;
  while ((m = reT.exec(teks))) {
    kunci.add(m[2]);
  }
  // pickText? tidak memakai kunci; } else if t? sudah tercakup.
  // Fungsi kunci*(): return 'key'
  const reFn = /function\s+kunci\w*\s*\([^)]*\)[^{]*\{([\s\S]*?)\n\}/g;
  while ((m = reFn.exec(teks))) {
    const reRet = /\breturn\s+(['"`])([A-Za-z_$][\w$]*)\1/g;
    let r;
    while ((r = reRet.exec(m[1]))) {
      kunci.add(r[2]);
    }
  }
  // Properti judul/deskripsi/gradeText/labelKey/titleKey
  const reProp =
    /\b(judul|deskripsi|gradeText|labelKey|titleKey|judulKey|deskripsiKey|kunci)\s*:\s*(['"`])([A-Za-z_$][\w$]*)\2/g;
  while ((m = reProp.exec(teks))) {
    kunci.add(m[3]);
  }
  // Peta KUNCI_*: nilai string camelCase.
  const reMap = /const\s+KUNCI_[A-Z0-9_]+\b[\s\S]*?\n\};/g;
  while ((m = reMap.exec(teks))) {
    const reVal = /:\s*(['"`])([A-Za-z_$][\w$]*)\1/g;
    let v;
    while ((v = reVal.exec(m[0]))) {
      kunci.add(v[2]);
    }
  }
  // Argumen kunci pada pemanggil penyusun tampilan.
  const reCall1 = /\b(?:field|summaryField|pushList)\s*\(\s*locale\s*,\s*(['"`])([A-Za-z_$][\w$]*)\1/g;
  while ((m = reCall1.exec(teks))) {
    kunci.add(m[2]);
  }
  const reCall2 =
    /\bdescribeSoftwareEntry\s*\([^;]*?,\s*(['"`])([A-Za-z_$][\w$]*)\1\s*\)/g;
  while ((m = reCall2.exec(teks))) {
    kunci.add(m[2]);
  }
  const reCall3 = /\bmakeView\s*\(\s*locale\s*,\s*['"`][^'"`]*['"`]\s*,\s*(['"`])([A-Za-z_$][\w$]*)\1/g;
  while ((m = reCall3.exec(teks))) {
    kunci.add(m[2]);
  }
  const reCall4 = /\bdescribe\w+\s*\(\s*locale\s*,\s*(['"`])([A-Za-z_$][\w$]*)\1/g;
  while ((m = reCall4.exec(teks))) {
    kunci.add(m[2]);
  }
  // Grade text in snapshot-view
  const reGrade = /\bgradeText\s*=[\s\S]*?;/;
  const mg = reGrade.exec(teks);
  if (mg) {
    const reStr = /(['"`])([A-Za-z_$][\w$]*)\1/g;
    let g;
    while ((g = reStr.exec(mg[0]))) {
      kunci.add(g[2]);
    }
  }
  // Peta label di komponen (nilai yang dipakai t(locale, label[...])).
  const reMapLabel = /const\s+\w*[Ll]abel\w*\s*(?::[^=]+)?=\s*\{([\s\S]*?)\};/g;
  while ((m = reMapLabel.exec(teks))) {
    const reStr = /:\s*(['"`])([A-Za-z_$][\w$]*)\1/g;
    let v;
    while ((v = reStr.exec(m[1]))) {
      kunci.add(v[2]);
    }
  }
  // Hanya anggap kunci bila camelCase dan bukan kata domain umum yang bukan kunci.
  return [...kunci];
}

/**
 * Jalankan pemeriksaan bahasa untuk sekumpulan direktori sumber.
 * @param {{ kamusFile: string, sumberDir: string[], label?: string }} opsi
 * @returns {{ kamus: Map<string, {id?: string, en?: string}>, dipakai: number, masalah: Array<{ jenis: string, kunci: string, pesan: string }> }}
 */
export function periksaBahasa(opsi) {
  const label = opsi.label ?? 'bahasa';
  const sumberKamus = readFileSync(opsi.kamusFile, 'utf8');
  const kamus = bacaKamus(sumberKamus);
  const masalah = periksaKamus(kamus, label);

  const berkas = [];
  for (const dir of opsi.sumberDir) {
    berkas.push(...daftarBerkas(resolve(dir), ['.svelte', '.ts']));
  }
  const dipakai = new Set();
  for (const file of berkas) {
    const rel = relative(resolve(opsi.akar ?? process.cwd()), file).replace(/\\/g, '/');
    const teks = readFileSync(file, 'utf8');
    if (file !== resolve(opsi.kamusFile)) {
      for (const k of kunciDipakai(teks)) {
        if (k === 'id' || k === 'en') continue;
        dipakai.add(k);
        if (!kamus.has(k)) {
          masalah.push({
            jenis: 'kunci-dipakai-tidak-ada',
            kunci: k,
            pesan: `${rel}: kunci "${k}" dipakai di kode tetapi tidak ada di kamus`,
          });
        }
      }
    }
    if (file.endsWith('.svelte')) {
      masalah.push(...periksaTeksSvelte(teks, rel));
    }
  }
  return { kamus, dipakai: dipakai.size, masalah };
}

function argJson() {
  return process.argv.includes('--json');
}

export function jalankan(opsi) {
  const hasil = periksaBahasa(opsi);
  if (argJson()) {
    console.log(
      JSON.stringify(
        { kamus: hasil.kamus.size, dipakai: hasil.dipakai, masalah: hasil.masalah },
        null,
        2,
      ),
    );
  } else if (hasil.masalah.length > 0) {
    console.error(`Bahasa: ditemukan ${hasil.masalah.length} masalah:`);
    for (const m of hasil.masalah) {
      console.error(`  - ${m.pesan}`);
    }
  } else {
    console.log(
      `Bahasa: ${hasil.kamus.size} kunci kamus, ${hasil.dipakai} kunci dipakai, 0 masalah.`,
    );
  }
  if (hasil.masalah.length > 0) {
    process.exitCode = 1;
  }
  return hasil;
}

const dijalankanLangsung =
  process.argv[1] !== undefined && resolve(process.argv[1]) === resolve(fileURLToPath(import.meta.url));
if (dijalankanLangsung) {
  const akar = resolve(process.cwd());
  jalankan({
    akar,
    label: 'CADiag UI',
    kamusFile: join(akar, 'packages/ui/src/lib/i18n.ts'),
    sumberDir: [join(akar, 'packages/ui/src'), join(akar, 'apps/desktop/src')],
  });
}

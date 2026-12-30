#!/usr/bin/env node
// Pemeriksa lisensi dependensi CADiag.
//
// Membaca `cargo metadata` ruang kerja di direktori yang diminta, menolak
// lisensi keluarga GPL dan lisensi yang tidak diketahui, lalu memastikan
// setiap dependensi pihak ketiga punya baris yang cocok (nama, versi, lisensi)
// di LICENSES-THIRD-PARTY.md.
//
// Pemakaian: node scripts/cek-lisensi.mjs [direktori-ruang-kerja]
import { existsSync, readFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const OPERATOR = new Set(['AND', 'OR', 'WITH']);
const TERLARANG = [/GPL/i, /^SSPL/i, /^BUSL/i, /^CPAL/i, /Commons-Clause/i];

/**
 * Benar bila ekspresi lisensi kosong, tidak dikenal, atau memuat lisensi terlarang.
 * @param {string | null | undefined} ekspresi
 * @returns {boolean}
 */
export function lisensiTerlarang(ekspresi) {
  if (typeof ekspresi !== 'string') return true;
  const token = ekspresi
    .split(/[\s()]+/)
    .filter((t) => t.length > 0 && !OPERATOR.has(t.toUpperCase()));
  if (token.length === 0) return true;
  return token.some((t) => TERLARANG.some((pola) => pola.test(t)));
}

/**
 * Membaca tabel markdown LICENSES-THIRD-PARTY.md menjadi peta "nama@versi" -> lisensi.
 * Baris yang bukan tabel atau baris pemisah diabaikan.
 * @param {string} teks
 * @returns {Map<string, string>}
 */
export function bacaTabel(teks) {
  const tabel = new Map();
  const baris = teks.split(/\r?\n/);
  for (const b of baris) {
    const t = b.trim();
    if (!t.startsWith('|')) continue;
    const sel = t
      .split('|')
      .slice(1, -1)
      .map((s) => s.trim());
    if (sel.length < 3) continue;
    if (sel.every((s) => /^:?-{2,}:?$/.test(s.replace(/\s/g, '')) || s.length === 0)) continue;
    if (sel[0].toLowerCase() === 'nama') continue;
    tabel.set(`${sel[0]}@${sel[1]}`, sel[2]);
  }
  return tabel;
}

/**
 * Daftar dependensi pihak ketiga dari keluaran `cargo metadata`.
 * Paket ruang kerja sendiri (source null) dilewati.
 * @param {{ packages?: Array<{ name: string, version: string, license: string | null, source: string | null }> }} metadata
 * @returns {Array<{ name: string, version: string, license: string | null }>}
 */
export function dependensiPihakKetiga(metadata) {
  const paket = Array.isArray(metadata && metadata.packages) ? metadata.packages : [];
  return paket
    .filter((p) => p.source !== null && p.source !== undefined)
    .map((p) => ({ name: p.name, version: p.version, license: p.license ?? null }));
}

/**
 * Memeriksa daftar dependensi terhadap tabel lisensi. Mengembalikan daftar masalah.
 * @param {Array<{ name: string, version: string, license: string | null }>} daftar
 * @param {Map<string, string>} tabel
 * @returns {string[]}
 */
export function periksaPaket(daftar, tabel) {
  const masalah = [];
  for (const p of daftar) {
    if (lisensiTerlarang(p.license)) {
      masalah.push(
        `${p.name}@${p.version}: lisensi tidak diizinkan atau tidak diketahui (${p.license ?? 'tidak ada'})`,
      );
      continue;
    }
    const kunci = `${p.name}@${p.version}`;
    const tercatat = tabel.get(kunci);
    if (tercatat === undefined) {
      masalah.push(`${p.name}@${p.version}: belum tercatat di LICENSES-THIRD-PARTY.md`);
    } else if (tercatat !== p.license) {
      masalah.push(
        `${p.name}@${p.version}: lisensi metadata "${p.license}" berbeda dari catatan "${tercatat}"`,
      );
    }
  }
  return masalah;
}

/**
 * Menjalankan pemeriksaan lisensi untuk satu ruang kerja Cargo.
 * @param {string} [akar] direktori ruang kerja; bawaan direktori kerja sekarang
 * @returns {boolean} benar bila lulus
 */
export function jalankan(akar = process.cwd()) {
  const dir = resolve(akar);
  const berkas = join(dir, 'LICENSES-THIRD-PARTY.md');
  if (!existsSync(berkas)) {
    console.error(`Lisensi: LICENSES-THIRD-PARTY.md tidak ada di ${dir}`);
    process.exitCode = 1;
    return false;
  }
  let metadata;
  try {
    const teks = execFileSync('cargo', ['metadata', '--format-version', '1', '--locked'], {
      cwd: dir,
      encoding: 'utf8',
      maxBuffer: 64 * 1024 * 1024,
      stdio: ['ignore', 'pipe', 'pipe'],
    });
    metadata = JSON.parse(teks);
  } catch (e) {
    const pesan = e && e.stderr ? String(e.stderr).trim() : String(e);
    console.error(`Lisensi: cargo metadata gagal: ${pesan}`);
    process.exitCode = 1;
    return false;
  }
  const tabel = bacaTabel(readFileSync(berkas, 'utf8'));
  const daftar = dependensiPihakKetiga(metadata);
  const masalah = periksaPaket(daftar, tabel);
  if (masalah.length > 0) {
    console.error('Lisensi: ditemukan masalah:');
    for (const m of masalah) console.error(`  - ${m}`);
    process.exitCode = 1;
    return false;
  }
  console.log(`Lisensi: ${daftar.length} dependensi pihak ketiga diperiksa, 0 masalah.`);
  return true;
}

const dijalankanLangsung =
  process.argv[1] !== undefined && resolve(process.argv[1]) === resolve(fileURLToPath(import.meta.url));
if (dijalankanLangsung) {
  jalankan(process.argv[2] ?? process.cwd());
}

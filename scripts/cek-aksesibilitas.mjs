#!/usr/bin/env node
// Pemeriksa aksesibilitas statis CADiag (FR-53, B7).
//
// Memeriksa:
// 1. Elemen interaktif punya label (teks, aria-label, aria-labelledby, atau
//    label yang terhubung untuk input/select/textarea).
// 2. Tombol/tautan dapat difokus; tidak ada tabindex positif atau -1 pada
//    elemen interaktif; elemen dengan handler pointer punya role dan tabindex.
// 3. Gaya fokus terlihat (:focus-visible dengan outline) ada di CSS.
// 4. Rasio kontras token CAUI teks/latar untuk tema gelap dan terang dihitung
//    nyata terhadap ambang WCAG AA 4.5:1 (teks normal) / 3:1 (teks besar).
// 5. Warna status selalu disertai teks (tidak ada indikator status hanya warna).
// 6. Tidak ada {@html} di komponen.
//
// Pemakaian: node scripts/cek-aksesibilitas.mjs [--json]
import { readFileSync, readdirSync, statSync } from 'node:fs';
import { join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

/** Rasio kontras WCAG 2.x antara dua warna hex. */
export function hitungKontras(hexA, hexB) {
  const lum = (hex) => {
    const m = /^#([0-9a-fA-F]{6})$/.exec(hex.trim());
    if (!m) return null;
    const n = Number.parseInt(m[1], 16);
    const kanal = [(n >> 16) & 255, (n >> 8) & 255, n & 255].map((v) => {
      const c = v / 255;
      return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
    });
    return 0.2126 * kanal[0] + 0.7152 * kanal[1] + 0.0722 * kanal[2];
  };
  const a = lum(hexA);
  const b = lum(hexB);
  if (a === null || b === null) {
    return null;
  }
  return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
}

/** Baca blok token tema `cadiag` gelap dan terang dari app.css. */
export function bacaToken(css) {
  const token = {};
  const blokLight = /:root\[data-theme=["']cadiag["']\]\s*\{([\s\S]*?)\}/.exec(css);
  const blokDark = /html\.dark\[data-theme=["']cadiag["']\]\s*\{([\s\S]*?)\}/.exec(css);
  const parse = (blok) => {
    const hasil = {};
    if (!blok) return hasil;
    const re = /(--ca-[a-z0-9-]+)\s*:\s*(#[0-9a-fA-F]{6})\s*!?/g;
    let m;
    while ((m = re.exec(blok[1]))) {
      hasil[m[1]] = m[2].toLowerCase();
    }
    return hasil;
  };
  token.light = parse(blokLight);
  token.dark = parse(blokDark);
  return token;
}

export const TOKEN_TEKS = [
  '--ca-text-primary',
  '--ca-text-secondary',
  '--ca-text-muted',
  '--ca-brand',
  '--ca-danger',
  '--ca-success',
  '--ca-warning',
  '--ca-info',
];

export const TOKEN_LATAR = [
  '--ca-canvas',
  '--ca-surface',
  '--ca-surface-elevated',
  '--ca-surface-subtle',
];

/**
 * Hitung tabel rasio kontras semua pasangan teks/latar.
 * @returns {{ baris: Array<{ tema: string, teks: string, latar: string, rasio: number, normalLulus: boolean, besarLulus: boolean }>, masalah: string[] }}
 */
export function periksaKontras(token) {
  const baris = [];
  const masalah = [];
  for (const tema of ['light', 'dark']) {
    const peta = token[tema];
    for (const teks of TOKEN_TEKS) {
      const warnaTeks = peta[teks];
      if (!warnaTeks) {
        masalah.push(`Kontras: token ${teks} tidak ada di tema ${tema}`);
        continue;
      }
      for (const latar of TOKEN_LATAR) {
        const warnaLatar = peta[latar];
        if (!warnaLatar) {
          masalah.push(`Kontras: token ${latar} tidak ada di tema ${tema}`);
          continue;
        }
        const rasio = hitungKontras(warnaTeks, warnaLatar);
        if (rasio === null) {
          masalah.push(`Kontras: token ${teks}/${latar} tema ${tema} bukan hex 6 digit`);
          continue;
        }
        const normalLulus = rasio >= 4.5;
        const besarLulus = rasio >= 3.0;
        baris.push({
          tema,
          teks,
          latar,
          rasio,
          normalLulus,
          besarLulus,
        });
        if (!normalLulus) {
          masalah.push(
            `Kontras: ${tema} ${teks} (${warnaTeks}) di atas ${latar} (${warnaLatar}) = ${rasio.toFixed(2)}:1 < 4.5:1 (normal); < 3:1 besar juga ${besarLulus ? 'lulus' : 'gagal'}`,
          );
        }
      }
    }
  }
  return { baris, masalah };
}

/** Ringkas baris kontras per tema dan token teks (rasio minimum). */
export function ringkasKontras(baris) {
  const hasil = [];
  for (const tema of ['light', 'dark']) {
    for (const teks of TOKEN_TEKS) {
      const sub = baris.filter((b) => b.tema === tema && b.teks === teks);
      if (sub.length === 0) continue;
      const min = sub.reduce((a, b) => (b.rasio < a.rasio ? b : a));
      hasil.push({
        tema,
        teks,
        perLatar: Object.fromEntries(
          sub.map((b) => [b.latar.replace('--ca-', ''), Number(b.rasio.toFixed(2))]),
        ),
        min: Number(min.rasio.toFixed(2)),
        latarMin: min.latar,
        normalLulus: min.normalLulus,
        besarLulus: min.besarLulus,
      });
    }
  }
  return hasil;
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

function tanpaScriptStyle(sumber) {
  return sumber
    .replace(/<(script|style)\b[^>]*>[\s\S]*?<\/\1>/gi, (blok) => blok.replace(/[^\n]/g, ' '))
    .replace(/<!--[\s\S]*?-->/g, (blok) => blok.replace(/[^\n]/g, ' '));
}

const VOID = new Set(['area', 'base', 'br', 'col', 'embed', 'hr', 'img', 'input', 'link', 'meta', 'param', 'source', 'track', 'wbr']);

function parseAttr(teksAttr) {
  const attr = {};
  const re = /([:@\w-]+)(?:\s*=\s*(?:"([^"]*)"|'([^']*)'|\{([\s\S]*?)\}|([^\s>]+)))?/g;
  let m;
  while ((m = re.exec(teksAttr))) {
    attr[m[1]] = m[2] ?? m[3] ?? (m[4] !== undefined ? `{${m[4]}}` : m[5] ?? '');
  }
  return attr;
}

/** Daftar tag pembuka/penutup pada markup Svelte (script/style diabaikan). */
function daftarTag(sumber) {
  const markup = tanpaScriptStyle(sumber);
  const tag = [];
  let i = 0;
  while (i < markup.length) {
    if (markup[i] === '{') {
      // Lewati ekspresi/block Svelte agar '>' di dalamnya tidak dianggap tag.
      let j = i + 1;
      let kedalaman = 1;
      let kutip = null;
      while (j < markup.length && kedalaman > 0) {
        const c = markup[j];
        if (kutip) {
          if (c === '\\') {
            j += 2;
            continue;
          }
          if (c === kutip) kutip = null;
          j += 1;
          continue;
        }
        if (c === "'" || c === '"' || c === '`') {
          kutip = c;
        } else if (c === '{') {
          kedalaman += 1;
        } else if (c === '}') {
          kedalaman -= 1;
        }
        j += 1;
      }
      i = j;
      continue;
    }
    if (markup[i] !== '<') {
      i += 1;
      continue;
    }
    // Cari penutup tag dengan menghormati kutip dan ekspresi.
    let j = i + 1;
    let kutip = null;
    let kurung = 0;
    while (j < markup.length) {
      const c = markup[j];
      if (kutip) {
        if (c === '\\') {
          j += 2;
          continue;
        }
        if (c === kutip) kutip = null;
        j += 1;
        continue;
      }
      if (c === "'" || c === '"') {
        kutip = c;
        j += 1;
        continue;
      }
      if (c === '{') {
        kurung += 1;
      } else if (c === '}') {
        kurung -= 1;
      } else if (c === '>' && kurung === 0) {
        break;
      }
      j += 1;
    }
    if (j >= markup.length) break;
    const isi = markup.slice(i + 1, j);
    if (isi.startsWith('!') || isi.startsWith('svelte:') || isi.startsWith('/')) {
      const tutup = /^\/\s*([A-Za-z][\w:.-]*)/.exec(isi);
      if (tutup) {
        tag.push({
          nama: tutup[1],
          attr: {},
          mulai: i,
          akhir: j + 1,
          buka: false,
          tutupSendiri: false,
          mentah: markup.slice(i, j + 1),
        });
      }
      i = j + 1;
      continue;
    }
    const m = /^([A-Za-z][\w:.-]*)([\s\S]*?)\/?$/.exec(isi.trim());
    if (!m) {
      i = j + 1;
      continue;
    }
    const nama = m[1];
    const sisa = m[2];
    const tutupSendiri = /\/\s*$/.test(isi.trim()) || VOID.has(nama.toLowerCase());
    const attr = parseAttr(sisa);
    tag.push({
      nama,
      attr,
      mulai: i,
      akhir: j + 1,
      buka: true,
      tutupSendiri,
      mentah: markup.slice(i, j + 1),
    });
    i = j + 1;
  }
  return tag;
}

function punyaLabelDariIsi(mentah) {
  const bersih = mentah
    .replace(/<!--[\s\S]*?-->/g, ' ')
    .replace(/\{[#/:][\s\S]*?\}/g, ' ')
    .replace(/<[^>]*>/g, ' ');
  if (/\p{L}/u.test(bersih)) return true;
  // Ekspresi Svelte seperti {t(locale, 'key')} adalah teks berlabel.
  return /\{\s*[^#/:]/.test(mentah.replace(/<[^>]*>/g, ' '));
}

const LABEL_ATTR = ['aria-label', 'aria-labelledby', 'title'];

function atributLabel(attr) {
  return LABEL_ATTR.some((k) => typeof attr[k] === 'string' && attr[k].trim().length > 0);
}

function nilaiId(attr) {
  const id = attr.id;
  if (typeof id !== 'string') return null;
  const bersih = id.trim();
  if (!bersih || bersih.startsWith('{')) return null;
  return bersih;
}

/**
 * Periksa satu berkas Svelte.
 */
export function periksaSvelteA11y(sumber, relPath) {
  const masalah = [];
  const tags = daftarTag(sumber);
  const petaLabelFor = new Set();
  for (const t of tags) {
    if (t.buka && t.nama.toLowerCase() === 'label' && typeof t.attr.for === 'string') {
      let v = t.attr.for.trim();
      if (v.startsWith('{') && v.endsWith('}')) v = v.slice(1, -1).trim();
      petaLabelFor.add(v.replace(/^['"]|['"]$/g, ''));
    }
  }
  if (/\{@html\b/.test(sumber)) {
    masalah.push(`${relPath}: memakai {@html} (dilarang aturan 5)`);
  }

  // Bangun peta pasangan buka/tutup untuk label isi.
  const stack = [];
  const elemen = [];
  for (const t of tags) {
    if (t.buka) {
      const item = { ...t, dalamLabel: stack.some((s) => s.nama.toLowerCase() === 'label') };
      elemen.push(item);
      if (!t.tutupSendiri) {
        stack.push(item);
      }
      continue;
    }
    // Tag penutup: cari pembuka teratas dengan nama sama.
    let idx = -1;
    for (let k = stack.length - 1; k >= 0; k -= 1) {
      if (stack[k].nama === t.nama) {
        idx = k;
        break;
      }
    }
    if (idx >= 0) {
      const item = stack[idx];
      item.isiMentah = tanpaScriptStyle(sumber).slice(item.akhir, t.mulai);
      stack.splice(idx);
    }
  }

  for (const el of elemen) {
    const nama = el.nama;
    const kecil = nama.toLowerCase();
    const attr = el.attr;
    const baris = posisiBaris(sumber, el.mulai);
    const lokasi = `${relPath}:${baris}`;
    const isKomponen = /^[A-Z]/.test(nama);
    const isiMentah = el.isiMentah ?? '';
    const labelIsi = punyaLabelDariIsi(isiMentah);
    const adaLabelAttr = atributLabel(attr);
    const id = nilaiId(attr);
    const adaLabelFor = id !== null && petaLabelFor.has(id);
    const dalamLabel = Boolean(el.dalamLabel);

    // Label untuk kontrol formulir.
    if (['input', 'select', 'textarea', 'Input'].includes(nama)) {
      const tipe = (attr.type ?? '').replace(/^['"]|['"]$/g, '').toLowerCase();
      if (!(nama === 'input' && tipe === 'hidden')) {
        const punya =
          adaLabelAttr ||
          adaLabelFor ||
          dalamLabel ||
          (nama === 'Input' && typeof attr['aria-label'] === 'string');
        if (!punya) {
          masalah.push(`${lokasi}: <${nama}> tanpa label (label for/aria-label/pembungkus label)`);
        }
      }
    }

    // Label untuk tombol/tautan (native maupun komponen CAUI).
    if (['button', 'a', 'Button'].includes(nama)) {
      if (!labelIsi && !adaLabelAttr && !(nama === 'a' && labelIsi)) {
        masalah.push(`${lokasi}: <${nama}> tanpa label teks atau aria-label`);
      }
    }

    // Tautan harus punya href agar dapat difokus.
    if (kecil === 'a' && !('href' in attr)) {
      masalah.push(`${lokasi}: <a> tanpa href tidak dapat difokus`);
    }

    // Gaya visual status harus disertai teks.
    const kelas = typeof attr.class === 'string' ? attr.class : '';
    const memuatWarnaStatus = /--ca-(danger|success|warning|info)\b/.test(kelas);
    const ariaHidden = (attr['aria-hidden'] ?? '').replace(/^['"]|['"]$/g, '') === 'true';
    if (memuatWarnaStatus && !ariaHidden && !labelIsi) {
      // Elemen kosong/self-closing dengan warna status tanpa teks.
      if (el.tutupSendiri || isiMentah.trim() === '') {
        masalah.push(`${lokasi}: warna status di <${nama}> tanpa teks pendamping`);
      }
    }
    if (nama === 'Badge' && !labelIsi) {
      masalah.push(`${lokasi}: <Badge> tanpa teks status`);
    }

    // Focusability & tab order.
    const tabindex = attr.tabindex;
    if (tabindex !== undefined) {
      const v = String(tabindex).replace(/^['"]|['"]$/g, '');
      if (/^[1-9]\d*$/.test(v)) {
        masalah.push(`${lokasi}: tabindex positif (${v}) merusak urutan tab`);
      }
      if (v === '-1' && ['button', 'a', 'input', 'select', 'textarea', 'Button', 'Input'].includes(nama)) {
        const disabled = 'disabled' in attr || attr['aria-disabled'] === 'true';
        if (!disabled) {
          masalah.push(`${lokasi}: elemen interaktif <${nama}> memakai tabindex="-1" sehingga tidak dapat difokus`);
        }
      }
    }

    // Elemen non-interaktif dengan handler pointer harus punya role dan tabindex.
    const punyaHandler = ['onclick', 'onpointerdown', 'onpointerup', 'onwheel', 'oncontextmenu', 'onkeydown'].some(
      (k) => k in attr,
    );
    if (punyaHandler && !['button', 'a', 'input', 'select', 'textarea'].includes(kecil) && !isKomponen) {
      if (!('role' in attr)) {
        masalah.push(`${lokasi}: <${nama}> dengan handler interaksi tanpa role`);
      }
      // role tidak membuat elemen dapat difokus; tabindex tetap wajib.
      if (!('tabindex' in attr)) {
        masalah.push(`${lokasi}: <${nama}> dengan handler interaksi tidak dapat difokus (tanpa tabindex)`);
      }
    }

    // Role yang butuh label.
    const role = attr.role;
    if (typeof role === 'string' && ['application', 'group', 'dialog', 'region', 'navigation', 'tablist'].includes(role)) {
      if (!adaLabelAttr) {
        masalah.push(`${lokasi}: <${nama} role="${role}"> tanpa aria-label`);
      }
    }

    // Gambar wajib punya alt (boleh kosong bila dekoratif).
    if (kecil === 'img' && !('alt' in attr)) {
      masalah.push(`${lokasi}: <img> tanpa atribut alt`);
    }
  }
  return masalah;
}

/**
 * Periksa CSS: gaya fokus terlihat dan token kontras.
 */
export function periksaCss(berkasCss, akar) {
  const masalah = [];
  const barisKontras = [];
  let token = null;
  for (const file of berkasCss) {
    const css = readFileSync(file, 'utf8');
    const rel = relative(akar, file).replace(/\\/g, '/');
    if (!/:focus-visible[^{]*\{[^}]*outline\s*:\s*(?!none)/s.test(css)) {
      masalah.push(`CSS ${rel}: tidak ada gaya :focus-visible dengan outline`);
    }
    const t = bacaToken(css);
    if (Object.keys(t.light).length > 0 || Object.keys(t.dark).length > 0) {
      token = t;
      const kontras = periksaKontras(t);
      masalah.push(...kontras.masalah.map((m) => `${rel}: ${m}`));
      barisKontras.push(...kontras.baris);
    }
  }
  if (!token) {
    masalah.push('CSS: blok token tema cadiag gelap/terang tidak ditemukan');
  }
  return { masalah, barisKontras, token };
}

/**
 * Jalankan pemeriksaan aksesibilitas statis.
 */
export function periksaAksesibilitas(opsi) {
  const akar = resolve(opsi.akar ?? process.cwd());
  const masalah = [];
  const berkas = [];
  for (const dir of opsi.sumberDir) {
    berkas.push(...daftarBerkas(resolve(akar, dir), ['.svelte']));
  }
  for (const file of berkas) {
    const rel = relative(akar, file).replace(/\\/g, '/');
    const teks = readFileSync(file, 'utf8');
    masalah.push(...periksaSvelteA11y(teks, rel));
  }
  const cssFiles = opsi.cssFiles.map((f) => resolve(akar, f));
  const css = periksaCss(cssFiles, akar);
  masalah.push(...css.masalah);
  return {
    masalah,
    barisKontras: css.barisKontras,
    ringkasanKontras: ringkasKontras(css.barisKontras),
    berkasSvelte: berkas.length,
  };
}

export function jalankan(opsi) {
  const hasil = periksaAksesibilitas(opsi);
  if (process.argv.includes('--json')) {
    console.log(JSON.stringify(hasil, null, 2));
  } else {
    console.log(`Aksesibilitas: ${hasil.berkasSvelte} komponen Svelte, ${hasil.barisKontras.length} pasangan kontras diperiksa.`);
    for (const r of hasil.ringkasanKontras) {
      const rasio = Object.entries(r.perLatar)
        .map(([k, v]) => `${k}=${v.toFixed(2)}`)
        .join(' ');
      console.log(
        `  kontras ${r.tema.padEnd(5)} ${r.teks.padEnd(20)} min=${r.min.toFixed(2)} (${r.latarMin}) [normal 4.5:${r.normalLulus ? 'lulus' : 'GAGAL'}, besar 3.0:${r.besarLulus ? 'lulus' : 'GAGAL'}] ${rasio}`,
      );
    }
    if (hasil.masalah.length > 0) {
      console.error(`Aksesibilitas: ditemukan ${hasil.masalah.length} masalah:`);
      for (const m of hasil.masalah) console.error(`  - ${m}`);
    } else {
      console.log('Aksesibilitas: 0 masalah.');
    }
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
    sumberDir: ['packages/ui/src', 'apps/desktop/src'],
    cssFiles: ['apps/desktop/src/app.css'],
  });
}

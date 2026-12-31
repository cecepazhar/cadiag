#!/usr/bin/env node
// Verifikasi nyata tes layar penuh CADiag (FR-10) di aplikasi desktop Windows.
//
// Skrip ini menjalankan binary desktop Tauri yang sudah dibangun, terhubung ke
// WebView2 lewat CDP, menjalankan alur UI (peringatan fotosensitif, pemilihan
// monitor, layar penuh, Esc), mengambil tangkapan layar tiap pola, lalu
// membandingkan piksel dengan warna yang diminta.
//
// Hanya memakai modul bawaan Node (tanpa dependensi npm baru).
//
// Pemakaian:
//   node apps/desktop/scripts/verifikasi-tes-layar.mjs --exe <cadiag-desktop.exe> \
//     [--out <folder-tangkapan>] [--port 9333] [--keep-open]
//
// Keluar 0 bila semua pemeriksaan cocok; 1 bila ada yang gagal.

import { spawn, spawnSync } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { inflateSync } from 'node:zlib';

const args = process.argv.slice(2);
function argValue(name, fallback) {
  const i = args.indexOf(name);
  if (i >= 0 && i + 1 < args.length) {
    return args[i + 1];
  }
  return fallback;
}
const exe = argValue('--exe', process.env.CADIAG_DESKTOP_EXE);
const outDir = argValue('--out', null);
const port = Number(argValue('--port', '9333'));
const keepOpen = args.includes('--keep-open');
const osCapture = args.includes('--os-capture');

if (!exe) {
  console.error('Pakai: --exe <path ke cadiag-desktop.exe> [--out folder] [--port 9333]');
  process.exit(2);
}
if (outDir) {
  mkdirSync(outDir, { recursive: true });
}

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

// ---------------------------------------------------------------------------
// Harapan independen: urutan dan warna yang diminta (bukan diimpor dari kode
// aplikasi, supaya skrip ini benar-benar pembanding luar).
// ---------------------------------------------------------------------------
const EXPECTED = [
  { id: 'solid-merah', kind: 'solid', rgb: [255, 0, 0] },
  { id: 'solid-hijau', kind: 'solid', rgb: [0, 255, 0] },
  { id: 'solid-biru', kind: 'solid', rgb: [0, 0, 255] },
  { id: 'solid-putih', kind: 'solid', rgb: [255, 255, 255] },
  { id: 'solid-hitam', kind: 'solid', rgb: [0, 0, 0] },
  { id: 'solid-cyan', kind: 'solid', rgb: [0, 255, 255] },
  { id: 'solid-magenta', kind: 'solid', rgb: [255, 0, 255] },
  { id: 'solid-kuning', kind: 'solid', rgb: [255, 255, 0] },
  { id: 'gradasi-abu', kind: 'gradient', channel: 'gray' },
  { id: 'gradasi-merah', kind: 'gradient', channel: 'red' },
  { id: 'gradasi-hijau', kind: 'gradient', channel: 'green' },
  { id: 'gradasi-biru', kind: 'gradient', channel: 'blue' },
  { id: 'kebocoran-hitam', kind: 'solid', rgb: [0, 0, 0] },
  { id: 'kebocoran-putih', kind: 'solid', rgb: [255, 255, 255] },
  { id: 'kebocoran-abu', kind: 'solid', rgb: [128, 128, 128] },
  { id: 'gerak-kotak', kind: 'motion' },
];

const TOLERANSI_GRADASI = 2;
const GERAK_PERIODE_MS = 4000;
const GERAK_BLOK_FRASI = 0.125;

const laporan = {
  waktu: new Date().toISOString(),
  langkah: [],
  pola: [],
  gagal: [],
  lulus: true,
};

function catat(ok, nama, detail) {
  laporan.langkah.push({ nama, ok, detail });
  if (!ok) {
    laporan.lulus = false;
    laporan.gagal.push(`${nama}: ${detail}`);
  }
  console.log(`${ok ? 'LULUS' : 'GAGAL'} ${nama}${detail ? ` — ${detail}` : ''}`);
}

// ---------------------------------------------------------------------------
// Dekoder PNG 8-bit (RGB/RGBA/abu, non-interlaced) dengan zlib bawaan Node.
// ---------------------------------------------------------------------------
function decodePng(buf) {
  const sig = [137, 80, 78, 71, 13, 10, 26, 10];
  for (let i = 0; i < sig.length; i += 1) {
    if (buf[i] !== sig[i]) {
      throw new Error('bukan berkas PNG');
    }
  }
  let off = 8;
  let width = 0;
  let height = 0;
  let bitDepth = 0;
  let colorType = 0;
  let interlace = 0;
  const idat = [];
  while (off + 8 <= buf.length) {
    const len = buf.readUInt32BE(off);
    const type = buf.toString('ascii', off + 4, off + 8);
    const data = buf.subarray(off + 8, off + 8 + len);
    off += 12 + len;
    if (type === 'IHDR') {
      width = data.readUInt32BE(0);
      height = data.readUInt32BE(4);
      bitDepth = data[8];
      colorType = data[9];
      interlace = data[12];
    } else if (type === 'IDAT') {
      idat.push(data);
    } else if (type === 'IEND') {
      break;
    }
  }
  if (bitDepth !== 8 || interlace !== 0) {
    throw new Error(`PNG tidak didukung: bitDepth=${bitDepth} interlace=${interlace}`);
  }
  const kanal = colorType === 6 ? 4 : colorType === 2 ? 3 : colorType === 0 ? 1 : 0;
  if (kanal === 0) {
    throw new Error(`tipe warna PNG tidak didukung: ${colorType}`);
  }
  const mentah = inflateSync(Buffer.concat(idat));
  const baris = width * kanal;
  const keluar = new Uint8Array(width * height * kanal);
  let pos = 0;
  for (let y = 0; y < height; y += 1) {
    const filter = mentah[pos];
    pos += 1;
    const mulai = y * baris;
    const sebelum = y > 0 ? (y - 1) * baris : -1;
    for (let x = 0; x < baris; x += 1) {
      const mentahByte = mentah[pos];
      pos += 1;
      const kiri = x >= kanal ? keluar[mulai + x - kanal] : 0;
      const atas = y > 0 ? keluar[sebelum + x] : 0;
      const kiriAtas = y > 0 && x >= kanal ? keluar[sebelum + x - kanal] : 0;
      let nilai;
      if (filter === 0) {
        nilai = mentahByte;
      } else if (filter === 1) {
        nilai = mentahByte + kiri;
      } else if (filter === 2) {
        nilai = mentahByte + atas;
      } else if (filter === 3) {
        nilai = mentahByte + ((kiri + atas) >> 1);
      } else if (filter === 4) {
        const p = kiri + atas - kiriAtas;
        const pa = Math.abs(p - kiri);
        const pb = Math.abs(p - atas);
        const pc = Math.abs(p - kiriAtas);
        const pred = pa <= pb && pa <= pc ? kiri : pb <= pc ? atas : kiriAtas;
        nilai = mentahByte + pred;
      } else {
        throw new Error(`filter PNG tidak dikenal: ${filter}`);
      }
      keluar[mulai + x] = nilai & 0xff;
    }
  }
  return {
    width,
    height,
    channels: kanal,
    data: keluar,
    pixel(x, y) {
      const i = (y * width + x) * kanal;
      return [keluar[i], keluar[i + 1] ?? keluar[i], keluar[i + 2] ?? keluar[i]];
    },
  };
}

// ---------------------------------------------------------------------------
// Klien CDP minimal di atas WebSocket bawaan Node.
// ---------------------------------------------------------------------------
class Cdp {
  constructor(url) {
    this.url = url;
    this.pending = new Map();
    this.nextId = 1;
  }
  async connect() {
    this.ws = new WebSocket(this.url);
    await new Promise((resolve, reject) => {
      this.ws.addEventListener('open', () => resolve(), { once: true });
      this.ws.addEventListener('error', (e) => reject(new Error(`WebSocket gagal: ${e.message ?? e}`)), {
        once: true,
      });
    });
    this.ws.addEventListener('message', (ev) => {
      let teks;
      if (typeof ev.data === 'string') {
        teks = ev.data;
      } else {
        teks = Buffer.from(ev.data).toString('utf8');
      }
      let msg;
      try {
        msg = JSON.parse(teks);
      } catch {
        return;
      }
      if (typeof msg.id === 'number' && this.pending.has(msg.id)) {
        const { resolve, reject, timer } = this.pending.get(msg.id);
        clearTimeout(timer);
        this.pending.delete(msg.id);
        if (msg.error) {
          reject(new Error(`CDP ${msg.error.message ?? JSON.stringify(msg.error)}`));
        } else {
          resolve(msg.result);
        }
      }
    });
  }
  send(method, params = {}, timeoutMs = 30000) {
    return new Promise((resolve, reject) => {
      const id = this.nextId;
      this.nextId += 1;
      const timer = setTimeout(() => {
        this.pending.delete(id);
        reject(new Error(`CDP timeout: ${method}`));
      }, timeoutMs);
      this.pending.set(id, { resolve, reject, timer });
      this.ws.send(JSON.stringify({ id, method, params }));
    });
  }
  close() {
    try {
      this.ws.close();
    } catch {
      // abaikan
    }
  }
}

let cdp = null;

async function evaluate(expression, { awaitPromise = false } = {}) {
  const res = await cdp.send('Runtime.evaluate', {
    expression,
    returnByValue: true,
    awaitPromise,
  });
  if (res.exceptionDetails) {
    const desc = res.exceptionDetails.exception?.description ?? res.exceptionDetails.text ?? 'exception';
    throw new Error(`evaluate gagal: ${desc}`);
  }
  return res.result?.value;
}

async function invoke(cmd, payload = {}) {
  const expr = `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(cmd)}, ${JSON.stringify(payload)})`;
  return evaluate(expr, { awaitPromise: true });
}

async function waitFor(fn, timeoutMs, label, intervalMs = 100) {
  const mulai = Date.now();
  let terakhir;
  while (Date.now() - mulai < timeoutMs) {
    try {
      terakhir = await fn();
      if (terakhir) {
        return terakhir;
      }
    } catch (e) {
      terakhir = e;
    }
    await sleep(intervalMs);
  }
  throw new Error(`waitFor habis (${label}): ${terakhir instanceof Error ? terakhir.message : JSON.stringify(terakhir)}`);
}

async function tekanTombol(nama) {
  const peta = {
    Escape: { key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27 },
    ArrowRight: { key: 'ArrowRight', code: 'ArrowRight', windowsVirtualKeyCode: 39 },
    ArrowLeft: { key: 'ArrowLeft', code: 'ArrowLeft', windowsVirtualKeyCode: 37 },
  };
  const info = peta[nama];
  if (!info) {
    throw new Error(`tombol tidak dikenal: ${nama}`);
  }
  await cdp.send('Input.dispatchKeyEvent', { type: 'keyDown', ...info });
  await cdp.send('Input.dispatchKeyEvent', { type: 'keyUp', ...info });
}

async function tangkap() {
  const res = await cdp.send('Page.captureScreenshot', { format: 'png', fromSurface: true });
  const buf = Buffer.from(res.data, 'base64');
  return { buf, png: decodePng(buf) };
}

function klikSelector(selector) {
  return evaluate(`(() => {
    const el = document.querySelector(${JSON.stringify(selector)});
    if (!el) return false;
    el.click();
    return true;
  })()`);
}

function klikTombolDalam(wadahTestId) {
  return evaluate(`(() => {
    const w = document.querySelector('[data-testid="${wadahTestId}"]');
    if (!w) return false;
    const b = w.querySelector('button') ?? w;
    b.click();
    return true;
  })()`);
}

function pathSekarang() {
  return evaluate('location.pathname');
}

async function keDasbor() {
  await waitFor(async () => (await pathSekarang()) === '/', 15000, 'kembali ke dasbor');
  await waitFor(
    () => evaluate(`!!document.querySelector('[data-testid="screen-test-open"]')`),
    15000,
    'tombol tes layar di dasbor',
  );
}

async function bukaTesLayar() {
  await keDasbor();
  const ok = await klikSelector('[data-testid="screen-test-open"] button');
  if (!ok) {
    throw new Error('tombol tes layar tidak ditemukan');
  }
  await waitFor(async () => (await pathSekarang()) === '/tes-layar', 15000, 'rute tes layar');
  await waitFor(
    () => evaluate(`!!document.querySelector('[data-testid="layar-siap"]')`),
    60000,
    'layar siap tes',
  );
}

async function statusLayar() {
  return invoke('screen_status');
}

async function pilihMonitor(index) {
  return evaluate(`(() => {
    const sel = document.querySelector('[data-testid="pilih-monitor"]');
    if (!sel) return false;
    sel.value = ${JSON.stringify(String(index))};
    sel.dispatchEvent(new Event('change', { bubbles: true }));
    return sel.value;
  })()`);
}

async function setKonfirmasi() {
  await evaluate(`(() => {
    const cb = document.querySelector('[data-testid="konfirmasi-fotosensitif"]');
    if (!cb) return 'tidak-ada';
    if (!cb.checked) cb.click();
    return cb.checked;
  })()`);
}

async function mulaiTes() {
  await setKonfirmasi();
  const ok = await klikTombolDalam('mulai-tes');
  if (!ok) {
    throw new Error('tombol mulai tidak ditemukan');
  }
  await waitFor(
    () => evaluate(`!!document.querySelector('[data-testid="pola"]')`),
    15000,
    'pola tampil',
  );
}

async function tungguPola(id) {
  await waitFor(
    async () =>
      (await evaluate(`(() => {
        const el = document.querySelector('[data-testid="pola"]');
        return el ? el.getAttribute('data-pola') : null;
      })()`)) === id,
    15000,
    `pola ${id}`,
  );
  await waitFor(
    () => evaluate(`!document.querySelector('[data-testid="pola-petunjuk"]')`),
    8000,
    'petunjuk pola tersembunyi',
    100,
  );
}

function warnaGradasiHarapan(kanal, x, lebar) {
  const posisi = lebar <= 1 ? 0 : Math.min(Math.max(x, 0), lebar - 1) / (lebar - 1);
  const n = Math.round(posisi * 255);
  if (kanal === 'gray') return [n, n, n];
  if (kanal === 'red') return [n, 0, 0];
  if (kanal === 'green') return [0, n, 0];
  return [0, 0, n];
}

function periksaSolid(png, rgb) {
  const [tr, tg, tb] = rgb;
  let salah = 0;
  let contoh = null;
  for (let y = 0; y < png.height; y += 1) {
    for (let x = 0; x < png.width; x += 1) {
      const i = (y * png.width + x) * png.channels;
      const r = png.data[i];
      const g = png.data[i + 1] ?? r;
      const b = png.data[i + 2] ?? r;
      if (r !== tr || g !== tg || b !== tb) {
        salah += 1;
        if (!contoh) {
          contoh = { x, y, rgb: [r, g, b] };
        }
      }
    }
  }
  const titik = [
    [2, 2],
    [png.width - 3, 2],
    [2, png.height - 3],
    [png.width - 3, png.height - 3],
    [png.width >> 1, png.height >> 1],
  ].map(([x, y]) => ({ x, y, rgb: png.pixel(x, y) }));
  return {
    totalPiksel: png.width * png.height,
    pikselSalah: salah,
    contohSalah: contoh,
    titikSampel: titik,
    deltaMaks: salah === 0 ? 0 : null,
    ok: salah === 0,
  };
}

function periksaGradasi(png, kanal, toleransi) {
  let deltaMaks = 0;
  let salah = 0;
  let contoh = null;
  const kolom = new Map();
  for (let x = 0; x < png.width; x += 1) {
    kolom.set(x, warnaGradasiHarapan(kanal, x, png.width));
  }
  for (let y = 0; y < png.height; y += 1) {
    for (let x = 0; x < png.width; x += 1) {
      const i = (y * png.width + x) * png.channels;
      const aktual = [png.data[i], png.data[i + 1] ?? png.data[i], png.data[i + 2] ?? png.data[i]];
      const harap = kolom.get(x);
      const d = Math.max(
        Math.abs(aktual[0] - harap[0]),
        Math.abs(aktual[1] - harap[1]),
        Math.abs(aktual[2] - harap[2]),
      );
      if (d > deltaMaks) {
        deltaMaks = d;
      }
      if (d > toleransi) {
        salah += 1;
        if (!contoh) {
          contoh = { x, y, rgb: aktual, harapan: harap, delta: d };
        }
      }
    }
  }
  const xSampel = [0, Math.floor(png.width / 4), png.width >> 1, Math.floor((png.width * 3) / 4), png.width - 1];
  const titik = xSampel.map((x) => ({
    x,
    y: png.height >> 1,
    rgb: png.pixel(x, png.height >> 1),
    harapan: warnaGradasiHarapan(kanal, x, png.width),
  }));
  return {
    totalPiksel: png.width * png.height,
    pikselSalah: salah,
    contohSalah: contoh,
    titikSampel: titik,
    deltaMaks,
    toleransi,
    ok: salah === 0,
  };
}

function analisisGerak(png) {
  let putih = 0;
  let lain = 0;
  let minX = png.width;
  let maxX = -1;
  let minY = png.height;
  let maxY = -1;
  let contohLain = null;
  for (let y = 0; y < png.height; y += 1) {
    for (let x = 0; x < png.width; x += 1) {
      const i = (y * png.width + x) * png.channels;
      const r = png.data[i];
      const g = png.data[i + 1] ?? r;
      const b = png.data[i + 2] ?? r;
      if (r === 255 && g === 255 && b === 255) {
        putih += 1;
        if (x < minX) minX = x;
        if (x > maxX) maxX = x;
        if (y < minY) minY = y;
        if (y > maxY) maxY = y;
      } else if (r === 0 && g === 0 && b === 0) {
        // latar hitam sah
      } else {
        lain += 1;
        if (!contohLain) contohLain = { x, y, rgb: [r, g, b] };
      }
    }
  }
  const sudut = [
    png.pixel(1, 1),
    png.pixel(png.width - 2, 1),
    png.pixel(1, png.height - 2),
    png.pixel(png.width - 2, png.height - 2),
  ];
  return {
    putih,
    pikselLain: lain,
    contohLain,
    bbox: putih > 0 ? { minX, maxX, minY, maxY, lebar: maxX - minX + 1, tinggi: maxY - minY + 1 } : null,
    sudut,
    ukuranHarapan: Math.max(8, Math.round(png.height * GERAK_BLOK_FRASI)),
  };
}

// ---------------------------------------------------------------------------
// Tangkapan layar OS (GDI CopyFromScreen) opsional: membuktikan piksel yang
// benar-benar ada di monitor, bukan hanya tangkapan halaman WebView.
// ---------------------------------------------------------------------------
const OS_CAPTURE_IDS = new Set(['solid-merah', 'solid-hijau', 'solid-biru', 'solid-putih', 'solid-hitam']);

function tangkapLayarOS(path, monitor, rgb) {
  const titik = [
    [monitor.x + 4, monitor.y + 4],
    [monitor.x + monitor.width - 5, monitor.y + 4],
    [monitor.x + 4, monitor.y + monitor.height - 5],
    [monitor.x + monitor.width - 5, monitor.y + monitor.height - 5],
    [monitor.x + Math.floor(monitor.width / 2), monitor.y + Math.floor(monitor.height / 2)],
  ];
  const pathPs = path.replace(/'/g, "''");
  const perintah = [
    'Add-Type -AssemblyName System.Windows.Forms,System.Drawing',
    '$vs=[System.Windows.Forms.SystemInformation]::VirtualScreen',
    `$bmp=New-Object System.Drawing.Bitmap $vs.Width,$vs.Height`,
    '$g=[System.Drawing.Graphics]::FromImage($bmp)',
    '$g.CopyFromScreen($vs.X,$vs.Y,0,0,$bmp.Size)',
    `$bmp.Save('${pathPs}',[System.Drawing.Imaging.ImageFormat]::Png)`,
    ...titik.map(([x, y]) => `$p=$bmp.GetPixel(${x}-$vs.X,${y}-$vs.Y); Write-Output ("{0},{1},{2}" -f $p.R,$p.G,$p.B)`),
    '$g.Dispose(); $bmp.Dispose()',
  ].join('; ');
  const hasil = spawnSync('powershell.exe', ['-NoProfile', '-Command', perintah], { encoding: 'utf8' });
  const baris = (hasil.stdout ?? '')
    .split(/\r?\n/)
    .map((s) => s.trim())
    .filter((s) => /^\d+,\d+,\d+$/.test(s))
    .map((s) => s.split(',').map(Number));
  const cocok = baris.length === titik.length && baris.every((p) => p[0] === rgb[0] && p[1] === rgb[1] && p[2] === rgb[2]);
  return {
    ok: hasil.status === 0 && cocok,
    berkas: path,
    titik: titik.map(([x, y], i) => ({ x, y, rgb: baris[i] ?? null })),
    harapan: rgb,
    galat: hasil.status === 0 ? null : (hasil.stderr ?? '').slice(0, 200),
  };
}

async function jalankan() {
  if (!exe) {
    throw new Error('path exe kosong');
  }
  console.log(`Menjalankan: ${exe}`);
  const child = spawn(exe, [], {
    env: {
      ...process.env,
      CADIAG_CDP_PORT: String(port),
    },
    stdio: 'ignore',
  });
  let sudahDitutup = false;
  try {
    const target = await waitFor(
      async () => {
        const res = await fetch(`http://127.0.0.1:${port}/json/list`).catch(() => null);
        if (!res || !res.ok) return null;
        const daftar = await res.json();
        return daftar.find((t) => t.type === 'page' && typeof t.webSocketDebuggerUrl === 'string') ?? null;
      },
      60000,
      'target CDP WebView2',
      400,
    );
    cdp = new Cdp(target.webSocketDebuggerUrl);
    await cdp.connect();
    await cdp.send('Runtime.enable');
    await cdp.send('Page.enable');

    await waitFor(
      () => evaluate(`document.readyState === 'complete'`),
      30000,
      'halaman siap',
    );
    await keDasbor();

    // --- 1. Daftar monitor dari OS + validasi perintah ---------------------
    const monitors = await invoke('screen_monitors');
    const daftarOk =
      Array.isArray(monitors) &&
      monitors.length >= 1 &&
      monitors.every(
        (m) =>
          Number.isInteger(m.index) &&
          Number.isInteger(m.width) &&
          m.width > 0 &&
          Number.isInteger(m.height) &&
          m.height > 0 &&
          typeof m.primary === 'boolean',
      );
    catat(daftarOk, 'monitor OS terbaca', `${Array.isArray(monitors) ? monitors.length : '?'} monitor`);
    laporan.monitor = (monitors ?? []).map((m) => ({
      index: m.index,
      width: m.width,
      height: m.height,
      primary: m.primary,
      scale_factor: m.scale_factor,
      has_name: typeof m.name === 'string' && m.name.length > 0,
    }));

    let tolakDiLuar = null;
    try {
      const hasilTolak = await evaluate(
        `window.__TAURI_INTERNALS__.invoke('screen_fullscreen', { monitor: 9999 })
          .then(() => null)
          .catch((e) => String(e))`,
        { awaitPromise: true },
      );
      tolakDiLuar = hasilTolak === null ? false : String(hasilTolak);
    } catch (e) {
      tolakDiLuar = String(e.message ?? e);
    }
    catat(
      typeof tolakDiLuar === 'string' && tolakDiLuar.includes('9999'),
      'indeks monitor di luar daftar ditolak',
      typeof tolakDiLuar === 'string' ? `galat: ${tolakDiLuar.slice(0, 160)}` : 'tidak ditolak',
    );

    // --- 2. Buka rute, dua bahasa, peringatan fotosensitif ----------------
    await bukaTesLayar();

    await klikTombolDalam('locale-id');
    await sleep(150);
    const teksId = await evaluate(`document.body.innerText`);
    const adaPeringatanId =
      typeof teksId === 'string' && teksId.includes('Peringatan pengguna fotosensitif');
    await klikTombolDalam('locale-en');
    await sleep(150);
    const teksEn = await evaluate(`document.body.innerText`);
    const adaPeringatanEn =
      typeof teksEn === 'string' && teksEn.includes('Photosensitivity warning');
    catat(
      adaPeringatanId && adaPeringatanEn,
      'peringatan fotosensitif dua bahasa tampil',
      `id=${adaPeringatanId} en=${adaPeringatanEn}`,
    );
    const escTeks = typeof teksEn === 'string' && teksEn.includes('Press Esc at any time to exit');
    catat(escTeks, 'teks Esc selalu keluar tampil', '');

    const monitorTampil = await evaluate(`(() => {
      const sel = document.querySelector('[data-testid="pilih-monitor"]');
      if (sel) return { mode: 'pilih', jumlah: sel.options.length, labelKosong: [...sel.options].filter(o => !o.textContent.trim()).length };
      const satu = document.querySelector('[data-testid="monitor-tunggal"]');
      if (satu) return { mode: 'tunggal', jumlah: 1, labelKosong: satu.textContent.trim() ? 0 : 1 };
      return { mode: 'tidak-ada', jumlah: 0, labelKosong: 0 };
    })()`);
    catat(
      monitorTampil && monitorTampil.jumlah === monitors.length && monitorTampil.labelKosong === 0,
      'daftar monitor tampil sesuai jumlah OS',
      `mode=${monitorTampil?.mode} jumlah=${monitorTampil?.jumlah} labelKosong=${monitorTampil?.labelKosong}`,
    );
    if (monitors.length > 1) {
      catat(monitorTampil?.mode === 'pilih', 'pemilih monitor muncul saat >1 monitor', '');
    }

    // --- 3. Esc dari layar siap keluar ke dasbor ----------------------------
    await tekanTombol('Escape');
    await keDasbor();
    const stSiapEsc = await statusLayar();
    catat(stSiapEsc.fullscreen === false, 'Esc di layar siap keluar ke dasbor tanpa layar penuh', '');

    // --- 4. Esc saat pola berjalan (monitor utama) -------------------------
    await bukaTesLayar();
    await mulaiTes();
    await tungguPola(EXPECTED[0].id);
    const stMulai = await statusLayar();
    const metrikPertama = await evaluate(`({
      innerWidth: window.innerWidth,
      innerHeight: window.innerHeight,
      dpr: window.devicePixelRatio,
      transform: getComputedStyle(document.querySelector('[data-testid="pola-warna"]') ?? document.body).transform,
      zoom: getComputedStyle(document.querySelector('[data-testid="pola-warna"]') ?? document.body).zoom,
      htmlTransform: getComputedStyle(document.documentElement).transform,
      htmlZoom: getComputedStyle(document.documentElement).zoom,
    })`);
    laporan.viewport = metrikPertama;
    const utama = monitors.find((m) => m.primary) ?? monitors[0];
    const fisikW = Math.round(metrikPertama.innerWidth * metrikPertama.dpr);
    const fisikH = Math.round(metrikPertama.innerHeight * metrikPertama.dpr);
    catat(
      stMulai.fullscreen === true &&
        stMulai.width === utama.width &&
        stMulai.height === utama.height &&
        fisikW === utama.width &&
        fisikH === utama.height,
      'layar penuh native di ukuran fisik monitor utama',
      `status=${stMulai.width}x${stMulai.height} viewportFisik=${fisikW}x${fisikH} monitor=${utama.width}x${utama.height} dpr=${metrikPertama.dpr}`,
    );
    catat(
      metrikPertama.transform === 'none' &&
        metrikPertama.htmlTransform === 'none' &&
        (metrikPertama.zoom === '1' || metrikPertama.zoom === 'normal') &&
        (metrikPertama.htmlZoom === '1' || metrikPertama.htmlZoom === 'normal'),
      'tanpa CSS transform atau zoom pada pola',
      `transform=${metrikPertama.transform} zoom=${metrikPertama.zoom} html=${metrikPertama.htmlTransform}/${metrikPertama.htmlZoom}`,
    );
    await tekanTombol('Escape');
    await keDasbor();
    const stEscPola = await statusLayar();
    catat(stEscPola.fullscreen === false, 'Esc saat pola berjalan keluar layar penuh', '');

    // --- 5. Monitor pilihan bila >1 ----------------------------------------
    if (monitors.length > 1) {
      const sekunder = monitors.find((m) => !m.primary) ?? monitors.find((m) => m.index !== utama.index);
      await bukaTesLayar();
      const nilai = await pilihMonitor(sekunder.index);
      catat(
        String(nilai) === String(sekunder.index),
        'monitor sekunder terpilih di pemilih',
        `indeks=${sekunder.index}`,
      );
      await mulaiTes();
      await tungguPola(EXPECTED[0].id);
      const stSek = await statusLayar();
      const metrikSek = await evaluate(`({ innerWidth: window.innerWidth, innerHeight: window.innerHeight, dpr: window.devicePixelRatio })`);
      const fisikSekW = Math.round(metrikSek.innerWidth * metrikSek.dpr);
      const fisikSekH = Math.round(metrikSek.innerHeight * metrikSek.dpr);
      const shotSek = await tangkap();
      if (outDir) writeFileSync(join(outDir, 'monitor-sekunder-solid-merah.png'), shotSek.buf);
      const cekSek = periksaSolid(shotSek.png, EXPECTED[0].rgb);
      catat(
        stSek.fullscreen === true &&
          stSek.width === sekunder.width &&
          stSek.height === sekunder.height &&
          fisikSekW === sekunder.width &&
          fisikSekH === sekunder.height &&
          cekSek.ok,
        'layar penuh di monitor pilihan (bukan utama) dan piksel merah cocok',
        `monitor=${sekunder.width}x${sekunder.height} status=${stSek.width}x${stSek.height} pikselSalah=${cekSek.pikselSalah}`,
      );
      laporan.monitorSekunder = {
        indeks: sekunder.index,
        ukuran: [sekunder.width, sekunder.height],
        pikselSalah: cekSek.pikselSalah,
        totalPiksel: cekSek.totalPiksel,
      };
      await tekanTombol('Escape');
      await keDasbor();
      const stSekKeluar = await statusLayar();
      catat(stSekKeluar.fullscreen === false, 'keluar layar penuh monitor sekunder', '');
    } else {
      catat(true, 'hanya satu monitor; pemilihan monitor diuji lewat unit', '');
    }

    // --- 6. Rangkaian lengkap semua pola di monitor utama ------------------
    await bukaTesLayar();
    await mulaiTes();
    let polaPertama = true;
    for (let i = 0; i < EXPECTED.length; i += 1) {
      const harap = EXPECTED[i];
      await tungguPola(harap.id);
      if (polaPertama) {
        polaPertama = false;
        const gaya = await evaluate(`(() => {
          const el = document.querySelector('[data-testid="pola-warna"]');
          if (!el) return null;
          const cs = getComputedStyle(el);
          return { transform: cs.transform, zoom: cs.zoom };
        })()`);
        catat(
          gaya && gaya.transform === 'none' && (gaya.zoom === '1' || gaya.zoom === 'normal'),
          'pola pertama tanpa transform/zoom CSS',
          gaya ? `transform=${gaya.transform} zoom=${gaya.zoom}` : 'elemen tidak ada',
        );
      }
      if (harap.kind === 'motion') {
        // Pastikan waktu tengah siklus tidak menabrak tepi saat dua bingkai diambil.
        const mulaiTunggu = Date.now();
        const shotA = await tangkap();
        if (outDir) writeFileSync(join(outDir, `pola-${String(i + 1).padStart(2, '0')}-${harap.id}-a.png`), shotA.buf);
        await sleep(350);
        const shotB = await tangkap();
        if (outDir) writeFileSync(join(outDir, `pola-${String(i + 1).padStart(2, '0')}-${harap.id}-b.png`), shotB.buf);
        const a = analisisGerak(shotA.png);
        const b = analisisGerak(shotB.png);
        const ukuran = a.ukuranHarapan;
        const bentukOk =
          a.putih > 0 &&
          b.putih > 0 &&
          a.pikselLain === 0 &&
          b.pikselLain === 0 &&
          a.bbox &&
          b.bbox &&
          a.bbox.lebar === ukuran &&
          a.bbox.tinggi === ukuran &&
          b.bbox.lebar === ukuran &&
          b.bbox.tinggi === ukuran &&
          a.putih === a.bbox.lebar * a.bbox.tinggi &&
          b.putih === b.bbox.lebar * b.bbox.tinggi;
        const gerakOk = bentukOk && b.bbox.minX > a.bbox.minX;
        const hasil = {
          id: harap.id,
          jenis: harap.kind,
          ok: gerakOk,
          ukuranHarapan: ukuran,
          bingkaiA: a,
          bingkaiB: b,
          jedaMs: 350,
          waktuTungguMs: Date.now() - mulaiTunggu,
        };
        laporan.pola.push(hasil);
        catat(
          gerakOk,
          `${harap.id}: latar hitam, blok putih ${ukuran}px bergerak ke kanan`,
          `A.pos=${a.bbox?.minX},B.pos=${b.bbox?.minX} putihA=${a.putih} putihB=${b.putih} lain=${a.pikselLain}/${b.pikselLain}`,
        );
      } else {
        const shot = await tangkap();
        if (outDir) {
          writeFileSync(join(outDir, `pola-${String(i + 1).padStart(2, '0')}-${harap.id}.png`), shot.buf);
        }
        let hasil;
        if (harap.kind === 'solid') {
          const cek = periksaSolid(shot.png, harap.rgb);
          hasil = {
            id: harap.id,
            jenis: harap.kind,
            warnaDiminta: harap.rgb,
            lebar: shot.png.width,
            tinggi: shot.png.height,
            ...cek,
          };
          catat(
            cek.ok,
            `${harap.id}: semua piksel cocok rgb(${harap.rgb.join(',')})`,
            `${cek.totalPiksel - cek.pikselSalah}/${cek.totalPiksel} piksel cocok, ${shot.png.width}x${shot.png.height}`,
          );
          if (osCapture && outDir && OS_CAPTURE_IDS.has(harap.id)) {
            const berkasOs = join(outDir, `tangkapan-os-${harap.id}.png`);
            const os = tangkapLayarOS(berkasOs, utama, harap.rgb);
            hasil.tangkapanLayarOS = os;
            catat(
              os.ok,
              `${harap.id}: piksel layar OS monitor utama cocok rgb(${harap.rgb.join(',')})`,
              `${os.titik.filter((t) => t.rgb && t.rgb[0] === harap.rgb[0] && t.rgb[1] === harap.rgb[1] && t.rgb[2] === harap.rgb[2]).length}/${os.titik.length} titik cocok${os.galat ? `; ${os.galat}` : ''}`,
            );
          }
        } else {
          const cek = periksaGradasi(shot.png, harap.channel, TOLERANSI_GRADASI);
          hasil = {
            id: harap.id,
            jenis: harap.kind,
            kanal: harap.channel,
            lebar: shot.png.width,
            tinggi: shot.png.height,
            ...cek,
          };
          catat(
            cek.ok,
            `${harap.id}: gradasi ${harap.channel} cocok (delta maks ${cek.deltaMaks}, toleransi ${TOLERANSI_GRADASI})`,
            `${cek.totalPiksel - cek.pikselSalah}/${cek.totalPiksel} piksel dalam toleransi`,
          );
        }
        laporan.pola.push(hasil);
      }

      await tekanTombol('ArrowRight');
    }

    // --- 7. Selesai: kembali ke jendela biasa, Esc ke dasbor ---------------
    await waitFor(
      () => evaluate(`!!document.querySelector('[data-testid="layar-selesai"]')`),
      15000,
      'layar selesai',
    );
    const stSelesai = await statusLayar();
    catat(stSelesai.fullscreen === false, 'pola terakhir kembali ke jendela biasa', '');
    await tekanTombol('Escape');
    await keDasbor();
    catat(true, 'Esc di layar selesai kembali ke dasbor', '');
  } finally {
    if (cdp) cdp.close();
    if (!keepOpen && !sudahDitutup) {
      sudahDitutup = true;
      if (process.platform === 'win32') {
        spawnSync('taskkill', ['/PID', String(child.pid), '/T', '/F'], { stdio: 'ignore' });
      } else {
        child.kill();
      }
    }
  }
  return sudahDitutup;
}

jalankan()
  .then(() => {
    if (outDir) {
      writeFileSync(join(outDir, 'hasil-verifikasi-piksel.json'), JSON.stringify(laporan, null, 2));
    }
    console.log(`\nRingkasan: ${laporan.langkah.filter((l) => l.ok).length}/${laporan.langkah.length} langkah lulus`);
    if (!laporan.lulus) {
      console.log(`Gagal: ${laporan.gagal.join(' | ')}`);
      process.exit(1);
    }
    process.exit(0);
  })
  .catch((e) => {
    laporan.lulus = false;
    laporan.gagal.push(String(e.message ?? e));
    console.error(`GAGAL: ${e.message ?? e}`);
    if (outDir) {
      writeFileSync(join(outDir, 'hasil-verifikasi-piksel.json'), JSON.stringify(laporan, null, 2));
    }
    process.exit(1);
  });

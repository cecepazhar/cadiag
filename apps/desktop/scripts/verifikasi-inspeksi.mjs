#!/usr/bin/env node
// Verifikasi nyata inspeksi terpandu CADiag (FR-17, CD-029) di desktop Windows.
//
// Menjalankan binary desktop Tauri (fitur custom-protocol,cdp-test), mengendalikan
// WebView2 lewat CDP, lalu memeriksa alur berurutan: langkah otomatis berjalan,
// tiap langkah dilewati dengan alasan, keadaan bersambung setelah aplikasi
// ditutup dan dibuka lagi, dan ringkasan akhir menampilkan "dilewati" beserta
// alasannya tanpa menghitungnya sehat.
//
// Hanya modul bawaan Node (tanpa dependensi npm baru).
//
// Pemakaian:
//   node apps/desktop/scripts/verifikasi-inspeksi.mjs --exe <cadiag-desktop.exe> \
//     [--out <folder>] [--port 9341] [--keep-open]

import { spawn, spawnSync } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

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
const port = Number(argValue('--port', '9341'));
const keepOpen = args.includes('--keep-open');

if (!exe) {
  console.error('Pakai: --exe <path ke cadiag-desktop.exe> [--out folder] [--port 9341]');
  process.exit(2);
}
if (outDir) {
  mkdirSync(outDir, { recursive: true });
}

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const laporan = { waktu: new Date().toISOString(), langkah: [], bukti: {}, gagal: [], lulus: true };

function catat(ok, nama, detail = '') {
  laporan.langkah.push({ nama, ok, detail });
  if (!ok) {
    laporan.lulus = false;
    laporan.gagal.push(`${nama}: ${detail}`);
  }
  console.log(`${ok ? 'LULUS' : 'GAGAL'} ${nama}${detail ? ` — ${detail}` : ''}`);
}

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
      const teks = typeof ev.data === 'string' ? ev.data : Buffer.from(ev.data).toString('utf8');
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
let child = null;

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

async function waitFor(fn, timeoutMs, label, intervalMs = 150) {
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

function klikTombolDalam(wadahTestId) {
  return evaluate(`(() => {
    const w = document.querySelector('[data-testid="${wadahTestId}"]');
    if (!w) return false;
    const b = w.querySelector('button') ?? w;
    if (b.disabled) return false;
    b.click();
    return true;
  })()`);
}

async function klikDanTunggu(wadahTestId, label) {
  const ok = await waitFor(async () => {
    const bisa = await evaluate(`(() => {
      const w = document.querySelector('[data-testid="${wadahTestId}"]');
      if (!w) return false;
      const b = w.querySelector('button') ?? w;
      return !b.disabled;
    })()`);
    if (!bisa) return false;
    return klikTombolDalam(wadahTestId);
  }, 15000, `klik ${label}`);
  if (!ok) {
    throw new Error(`gagal klik ${label}`);
  }
}

function pilihAlasan(nilai) {
  return evaluate(`(() => {
    const el = document.querySelector('[data-testid="alasan-lewati"]');
    if (!(el instanceof HTMLSelectElement)) return false;
    el.value = ${JSON.stringify(nilai)};
    el.dispatchEvent(new Event('change', { bubbles: true }));
    return el.value === ${JSON.stringify(nilai)};
  })()`);
}

function teksWadah(testId) {
  return evaluate(`document.querySelector('[data-testid="${testId}"]')?.innerText ?? null`);
}

function statusWadah(testId) {
  return evaluate(`document.querySelector('[data-testid="${testId}"]')?.getAttribute('data-status') ?? null`);
}

async function tangkapKe(path) {
  const res = await cdp.send('Page.captureScreenshot', { format: 'png', fromSurface: true }, 30000);
  writeFileSync(path, Buffer.from(res.data, 'base64'));
}

async function bukaAplikasi() {
  console.log(`Menjalankan: ${exe} (CDP ${port})`);
  child = spawn(exe, [], {
    env: { ...process.env, CADIAG_CDP_PORT: String(port) },
    stdio: 'ignore',
  });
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
  await waitFor(() => evaluate(`document.readyState === 'complete'`), 30000, 'halaman siap');
  await waitFor(
    () => evaluate(`!!document.querySelector('[data-testid="nav-inspeksi"]')`),
    30000,
    'tombol nav inspeksi',
  );
}

async function tutupAplikasi() {
  // Coba tutup lewat tombol jendela agar WebView menutup rapi dan localStorage
  // tersimpan ke disk; bila tidak, baru hentikan proses.
  try {
    await evaluate(`(() => {
      const btn = document.querySelector('header button[aria-label="Close"], header button[aria-label="Tutup"]');
      if (btn) { btn.click(); return true; }
      return false;
    })()`);
  } catch {
    // halaman mungkin sudah tertutup
  }
  await sleep(1500);
  if (cdp) {
    cdp.close();
    cdp = null;
  }
  if (child && child.pid) {
    spawnSync('taskkill', ['/PID', String(child.pid), '/T', '/F'], { stdio: 'ignore' });
  }
  child = null;
  await sleep(700);
}

async function bukaInspeksiDariDasbor(bersihkanSimpanan = false) {
  if (bersihkanSimpanan) {
    await evaluate(`(() => {
      try { localStorage.removeItem('cadiag-inspeksi-v1'); } catch { /* abaikan */ }
      return true;
    })()`);
  }
  const sudah = await evaluate(
    `location.pathname === '/inspeksi' && !!document.querySelector('[data-testid="inspeksi"]')`,
  );
  if (!sudah) {
    await klikDanTunggu('nav-inspeksi', 'nav inspeksi');
  }
  await waitFor(
    () => evaluate(`location.pathname === '/inspeksi' && !!document.querySelector('[data-testid="inspeksi"]')`),
    15000,
    'rute /inspeksi',
  );
}

async function lewatiLangkah(idBerikut, alasan) {
  const terpilih = await pilihAlasan(alasan);
  if (!terpilih) {
    throw new Error(`gagal memilih alasan ${alasan}`);
  }
  await klikDanTunggu('lewati', `lewati ${alasan}`);
  await waitFor(
    () => evaluate(`!!document.querySelector('[data-testid="langkah-${idBerikut}"]')`),
    10000,
    `langkah berikut ${idBerikut}`,
  );
}

async function bacaSimpanan() {
  return evaluate(`(() => {
    try {
      return JSON.parse(localStorage.getItem('cadiag-inspeksi-v1') ?? 'null');
    } catch {
      return 'rusak';
    }
  })()`);
}

async function jalankan() {
  let hasil = null;
  try {
    await bukaAplikasi();

    await bukaInspeksiDariDasbor(true);
    // Bahasa Inggris dulu agar teks deterministik; periksa juga nanti bahasa Indonesia.
    await klikTombolDalam('locale-en');
    await sleep(250);
    const judul = await evaluate(`document.body.innerText.includes('Guided inspection')`);
    catat(judul === true, 'rute inspeksi tampil berbahasa Inggris', '');

    // --- 1. Langkah ringkasan otomatis berjalan -----------------------------
    const statusRingkasan = await waitFor(
      async () => {
        const s = await statusWadah('langkah-ringkasan');
        return s === 'lulus' || s === 'gagal' ? s : null;
      },
      90000,
      'langkah ringkasan selesai otomatis',
      300,
    );
    catat(statusRingkasan === 'lulus', 'langkah ringkasan otomatis lulus', `status=${statusRingkasan}`);
    const nilai = await evaluate(
      `document.querySelector('[data-testid="nilai-kesehatan"]')?.innerText?.trim() ?? null`,
    );
    catat(
      typeof nilai === 'string' && nilai.length > 0,
      'penilaian kesehatan nyata tampil di langkah ringkasan',
      `nilai=${nilai}`,
    );
    const teksRingkasan = await teksWadah('langkah-ringkasan');
    catat(typeof teksRingkasan === 'string' && teksRingkasan.includes('Snapshot and assessment read'), 'catatan snapshot terbaca');

    // --- 2. Lanjut ke layar, lewati dengan alasan ----------------------------
    await klikDanTunggu('lanjut', 'lanjut ke layar');
    await waitFor(
      () => evaluate(`!!document.querySelector('[data-testid="langkah-layar"]')`),
      10000,
      'langkah layar',
    );
    const jumlahAlasan = await evaluate(
      `document.querySelector('[data-testid="alasan-lewati"]')?.options?.length ?? 0`,
    );
    catat(jumlahAlasan === 4, 'pilihan alasan lewati tersedia', `jumlah=${jumlahAlasan}`);

    await lewatiLangkah('audio', 'tidak_ada_perangkat');
    const navLayar = await evaluate(
      `document.querySelector('[data-testid="nav-langkah-layar"]')?.getAttribute('data-status')`,
    );
    catat(navLayar === 'dilewati', 'langkah layar tampil dilewati', `status=${navLayar}`);
    const simpanan1 = await bacaSimpanan();
    laporan.bukti.simpananSetelahLewatiLayar = simpanan1;
    catat(
      simpanan1 && simpanan1.versi === 1 && simpanan1.langkah?.layar?.status === 'dilewati' &&
        simpanan1.langkah?.layar?.alasanLewati === 'tidak_ada_perangkat' &&
        simpanan1.langkah?.ringkasan?.status === 'lulus',
      'simpanan berisi status lulus dan dilewati beralasan',
      JSON.stringify(simpanan1?.langkah?.layar ?? null),
    );
    const teksSimpanan = JSON.stringify(simpanan1);
    catat(
      !/machine_id|serial|"mac"|ip_address/i.test(teksSimpanan),
      'simpanan tidak memuat identitas mesin',
      '',
    );

    // --- 3. Tutup dan buka lagi: lanjutkan dari langkah audio ----------------
    await tutupAplikasi();
    await bukaAplikasi();
    await bukaInspeksiDariDasbor();
    await klikTombolDalam('locale-en');
    await sleep(250);
    await waitFor(
      () => evaluate(`!!document.querySelector('[data-testid="langkah-audio"]')`),
      15000,
      'lanjut di langkah audio setelah dibuka ulang',
    );
    const navLayarResume = await evaluate(
      `document.querySelector('[data-testid="nav-langkah-layar"]')?.getAttribute('data-status')`,
    );
    const navRingkasanResume = await evaluate(
      `document.querySelector('[data-testid="nav-langkah-ringkasan"]')?.getAttribute('data-status')`,
    );
    catat(
      navLayarResume === 'dilewati' && navRingkasanResume === 'lulus',
      'keadaan bersambung setelah aplikasi ditutup dan dibuka lagi',
      `ringkasan=${navRingkasanResume} layar=${navLayarResume}`,
    );
    const progressResume = await teksWadah('inspeksi-progress');
    laporan.bukti.progressResume = progressResume;
    catat(
      typeof progressResume === 'string' && progressResume.includes('Step 3 / 7'),
      'kemajuan kembali ke langkah 3 dari 7',
      progressResume?.split('\n')[0] ?? '',
    );

    // --- 4. Lewati langkah manual lainnya dengan alasan berbeda --------------
    await lewatiLangkah('keyboard', 'tidak_sempat');
    await lewatiLangkah('touchpad', 'dilewati_pengguna');
    await lewatiLangkah('kamera', 'dilewati_pengguna');
    await lewatiLangkah('stres', 'perangkat_tidak_didukung');
    const statusStresAkhir = await waitFor(
      async () => {
        const s = await statusWadah('langkah-stres');
        return s === 'lulus' || s === 'gagal' ? s : null;
      },
      40000,
      'langkah stres selesai',
      400,
    );
    const teksStres = await teksWadah('langkah-stres');
    laporan.bukti.teksStres = teksStres;
    const sebabCocok = teksStres?.match(/Stop cause[\s\S]*?\((\w+)\)/);
    const sebab = sebabCocok ? sebabCocok[1] : null;
    const throttlingYa = /Throttling\s*\n?\s*Yes/.test(teksStres ?? '') || teksStres?.includes('throttling recorded');
    const harapanStres =
      sebab === 'waktu_habis' && !throttlingYa ? 'lulus' : 'gagal';
    catat(
      statusStresAkhir === harapanStres,
      'langkah stres otomatis selesai dan status sesuai hasil nyata',
      `sebab=${sebab} status=${statusStresAkhir} harapan=${harapanStres}`,
    );
    catat(
      typeof teksStres === 'string' && teksStres.includes('Max temperature') && /Samples/.test(teksStres),
      'hasil stres menampilkan nilai nyata dan alasan bila kosong',
      '',
    );
    const simpanan2 = await bacaSimpanan();
    laporan.bukti.simpananSebelumRingkasan = simpanan2;
    catat(
      simpanan2?.langkah?.audio?.alasanLewati === 'tidak_sempat' &&
        simpanan2?.langkah?.keyboard?.alasanLewati === 'dilewati_pengguna' &&
        simpanan2?.langkah?.touchpad?.alasanLewati === 'dilewati_pengguna' &&
        simpanan2?.langkah?.kamera?.alasanLewati === 'perangkat_tidak_didukung',
      'empat langkah dilewati menyimpan alasan masing-masing',
      '',
    );

    // --- 5. Ringkasan akhir ---------------------------------------------------
    await klikDanTunggu('lanjut', 'lanjut ke ringkasan akhir');
    await waitFor(
      () => evaluate(`!!document.querySelector('[data-testid="ringkasan-hasil"]')`),
      15000,
      'ringkasan hasil',
    );
    const putusan = await evaluate(
      `document.querySelector('[data-testid="ringkasan-hasil"]')?.getAttribute('data-putusan') ?? null`,
    );
    laporan.bukti.putusan = putusan;
    catat(
      putusan === 'tidak_lengkap' || putusan === 'gagal',
      'putusan akhir bukan lulus karena ada langkah dilewati',
      `putusan=${putusan}`,
    );
    const hitungan = await evaluate(`(() => {
      const t = (id) => document.querySelector('[data-testid="' + id + '"]')?.innerText?.trim() ?? null;
      return { lulus: t('hitungan-lulus'), gagal: t('hitungan-gagal'), dilewati: t('hitungan-dilewati'), belum: t('hitungan-belum') };
    })()`);
    laporan.bukti.hitungan = hitungan;
    const lulusN = Number(hitungan.lulus);
    const gagalN = Number(hitungan.gagal);
    const dilewatiN = Number(hitungan.dilewati);
    const belumN = Number(hitungan.belum);
    catat(
      lulusN + gagalN + dilewatiN === 7 && dilewatiN === 5 && belumN === 0 && lulusN >= 1,
      'hitungan ringkasan akhir konsisten (5 dilewati, 0 belum)',
      JSON.stringify(hitungan),
    );
    const putusanTeks = await teksWadah('putusan-teks');
    catat(
      typeof putusanTeks === 'string' && putusanTeks.includes('not counted as healthy'),
      'ringkasan menyatakan langkah dilewati tidak dihitung sehat',
      putusanTeks ?? '',
    );
    const catatanDilewati = await teksWadah('catatan-dilewati');
    catat(
      typeof catatanDilewati === 'string' && catatanDilewati.includes('Skipped is not counted as healthy'),
      'catatan dilewati tidak dihitung sehat tampil',
      '',
    );

    const barisDiharapkan = [
      ['layar', 'dilewati', 'device not present'],
      ['audio', 'dilewati', 'no time in the quick flow'],
      ['keyboard', 'dilewati', 'skipped by the user'],
      ['touchpad', 'dilewati', 'skipped by the user'],
      ['kamera', 'dilewati', 'device not supported'],
      ['ringkasan', 'lulus', null],
      ['stres', statusStresAkhir, null],
    ];
    const barisAktual = {};
    let barisCocok = true;
    for (const [id, status, alasan] of barisDiharapkan) {
      const st = await statusWadah(`hasil-${id}`);
      const al = alasan ? await teksWadah(`alasan-${id}`) : null;
      barisAktual[id] = { status: st, alasan: al };
      if (st !== status) {
        barisCocok = false;
      }
      if (alasan && (!al || !al.includes(alasan))) {
        barisCocok = false;
      }
    }
    laporan.bukti.baris = barisAktual;
    catat(barisCocok, 'setiap langkah tampil lulus/gagal/dilewati dengan alasannya', JSON.stringify(barisAktual));

    const nilaiAkhir = await teksWadah('penilaian-nilai');
    catat(nilaiAkhir === nilai, 'penilaian kesehatan di ringkasan sama dengan langkah snapshot', `${nilaiAkhir}`);

    // --- 6. Dua bahasa, tema gelap/terang, tangkapan layar -------------------
    if (outDir) {
      await tangkapKe(join(outDir, 'inspeksi-hasil-gelap-en.png'));
    }
    await klikTombolDalam('locale-id');
    await sleep(200);
    const teksId = await evaluate(`document.body.innerText`);
    catat(
      typeof teksId === 'string' &&
        teksId.includes('Ringkasan hasil inspeksi') &&
        teksId.includes('tidak dihitung sehat') &&
        teksId.includes('dilewati'),
      'ringkasan tampil dalam Bahasa Indonesia',
      '',
    );
    laporan.bukti.teksRingkasanId = teksId;
    // Ganti tema lewat tombol tema di TitleBar (tombol pertama di bilah judul).
    await evaluate(`(() => {
      const bar = document.querySelector('header') ?? document.body;
      const tombol = [...bar.querySelectorAll('button')].find((b) => /Tema|theme/i.test(b.innerText));
      if (tombol) { tombol.click(); return true; }
      return false;
    })()`);
    await sleep(300);
    if (outDir) {
      await tangkapKe(join(outDir, 'inspeksi-hasil-terang-id.png'));
    }
    const gelapSekarang = await evaluate(`document.documentElement.classList.contains('dark')`);
    catat(gelapSekarang === false, 'tema terang berganti lewat tombol tema', `dark=${gelapSekarang}`);

    // --- 7. Mulai ulang membersihkan keadaan ---------------------------------
    await klikTombolDalam('locale-en');
    await sleep(150);
    await klikDanTunggu('mulai-ulang', 'mulai ulang');
    await waitFor(() => evaluate(`!!document.querySelector('[data-testid="langkah-ringkasan"]')`), 10000, 'kembali ke langkah ringkasan');
    const navLayarReset = await evaluate(
      `document.querySelector('[data-testid="nav-langkah-layar"]')?.getAttribute('data-status')`,
    );
    catat(navLayarReset === 'belum', 'mulai ulang mengosongkan status langkah', `status=${navLayarReset}`);
  } catch (e) {
    catat(false, 'eksekusi alur E2E', e instanceof Error ? e.message : String(e));
  } finally {
    if (outDir) {
      hasil = join(outDir, 'hasil-cd029.json');
      writeFileSync(hasil, JSON.stringify(laporan, null, 2));
    }
    if (!keepOpen) {
      await tutupAplikasi();
    } else if (cdp) {
      cdp.close();
    }
  }
  console.log(`\nRingkasan: ${laporan.langkah.filter((x) => x.ok).length}/${laporan.langkah.length} langkah lulus`);
  if (!laporan.lulus) {
    process.exitCode = 1;
  }
}

await jalankan();

// Logika murni tes layar penuh (FR-10): daftar pola, urutan, konversi warna,
// nilai gradasi, pemilihan monitor, dan tombol pintas. Tanpa DOM dan tanpa
// Tauri agar bisa diuji langsung di Node maupun dipakai komponen Svelte.
//
// Semua pola digambar pada ukuran fisik jendela layar penuh; tidak ada CSS
// transform atau zoom yang mengubah warna atau menskalakan pilhan piksel.

import type { TextPair } from './i18n.js';

/** Satu warna 8-bit sRGB. */
export interface WarnaRgb {
  r: number;
  g: number;
  b: number;
}

export type JenisPola = 'solid' | 'kebocoran' | 'gradasi' | 'gerak';
export type KanalGradasi = 'abu' | 'merah' | 'hijau' | 'biru';

export interface PolaWarna {
  jenis: 'solid' | 'kebocoran';
  id: string;
  nama: TextPair;
  /** Warna sRGB `#RRGGBB` huruf besar. */
  hex: string;
}

export interface PolaGradasi {
  jenis: 'gradasi';
  id: string;
  nama: TextPair;
  kanal: KanalGradasi;
}

export interface PolaGerak {
  jenis: 'gerak';
  id: string;
  nama: TextPair;
}

export type Pola = PolaWarna | PolaGradasi | PolaGerak;

/** Warna latar pola gerak. */
export const WARNA_HITAM = '#000000';
/** Warna blok yang bergerak pada pola gerak. */
export const WARNA_PUTIH = '#FFFFFF';

/** Lama petunjuk pola tampil sebelum pola bersih tanpa tumpukan UI. */
export const JEDA_PETUNJUK_MS = 2500;
/** Satu putaran gerak blok (ms). */
export const GERAK_PERIODE_MS = 4000;
/** Ukuran sisi blok sebagai pecahan tinggi layar. */
export const GERAK_BLOK_FRASI = 0.125;

/** Kebocoran cahaya/keseragaman: hitam murni, putih murni, dan abu 50%. */
const KEBOCOOLAN: readonly PolaWarna[] = [
  {
    jenis: 'kebocoran',
    id: 'kebocoran-hitam',
    nama: { id: 'Hitam — kebocoran cahaya', en: 'Black — backlight bleed' },
    hex: '#000000',
  },
  {
    jenis: 'kebocoran',
    id: 'kebocoran-putih',
    nama: { id: 'Putih — keseragaman', en: 'White — uniformity' },
    hex: '#FFFFFF',
  },
  {
    jenis: 'kebocoran',
    id: 'kebocoran-abu',
    nama: { id: 'Abu 50% — keseragaman', en: 'Gray 50% — uniformity' },
    hex: '#808080',
  },
];

const POLA_SOLID: readonly PolaWarna[] = [
  {
    jenis: 'solid',
    id: 'solid-merah',
    nama: { id: 'Merah pekat', en: 'Solid red' },
    hex: '#FF0000',
  },
  {
    jenis: 'solid',
    id: 'solid-hijau',
    nama: { id: 'Hijau pekat', en: 'Solid green' },
    hex: '#00FF00',
  },
  {
    jenis: 'solid',
    id: 'solid-biru',
    nama: { id: 'Biru pekat', en: 'Solid blue' },
    hex: '#0000FF',
  },
  {
    jenis: 'solid',
    id: 'solid-putih',
    nama: { id: 'Putih pekat', en: 'Solid white' },
    hex: '#FFFFFF',
  },
  {
    jenis: 'solid',
    id: 'solid-hitam',
    nama: { id: 'Hitam pekat', en: 'Solid black' },
    hex: '#000000',
  },
  {
    jenis: 'solid',
    id: 'solid-cyan',
    nama: { id: 'Cyan pekat', en: 'Solid cyan' },
    hex: '#00FFFF',
  },
  {
    jenis: 'solid',
    id: 'solid-magenta',
    nama: { id: 'Magenta pekat', en: 'Solid magenta' },
    hex: '#FF00FF',
  },
  {
    jenis: 'solid',
    id: 'solid-kuning',
    nama: { id: 'Kuning pekat', en: 'Solid yellow' },
    hex: '#FFFF00',
  },
];

const POLA_GRADASI: readonly PolaGradasi[] = [
  {
    jenis: 'gradasi',
    id: 'gradasi-abu',
    nama: { id: 'Gradasi abu-abu', en: 'Grayscale gradient' },
    kanal: 'abu',
  },
  {
    jenis: 'gradasi',
    id: 'gradasi-merah',
    nama: { id: 'Gradasi merah', en: 'Red gradient' },
    kanal: 'merah',
  },
  {
    jenis: 'gradasi',
    id: 'gradasi-hijau',
    nama: { id: 'Gradasi hijau', en: 'Green gradient' },
    kanal: 'hijau',
  },
  {
    jenis: 'gradasi',
    id: 'gradasi-biru',
    nama: { id: 'Gradasi biru', en: 'Blue gradient' },
    kanal: 'biru',
  },
];

const POLA_GERAK: readonly PolaGerak[] = [
  {
    jenis: 'gerak',
    id: 'gerak-kotak',
    nama: { id: 'Kotak bergerak', en: 'Moving block' },
  },
];

/** Urutan baku: warna solid, gradasi, kebocoran, lalu gerak. */
export const URUTAN_POLA: readonly Pola[] = [
  ...POLA_SOLID,
  ...POLA_GRADASI,
  ...KEBOCOOLAN,
  ...POLA_GERAK,
];

/** Pola pada indeks tertentu; `null` bila indeks di luar urutan. */
export function polaPada(urutan: readonly Pola[], indeks: number): Pola | null {
  if (!Number.isInteger(indeks) || indeks < 0 || indeks >= urutan.length) {
    return null;
  }
  return urutan[indeks] ?? null;
}

/** Ubah `#RRGGBB` menjadi RGB; `null` bila bukan enam digit heksadesimal. */
export function hexKeRgb(hex: string): WarnaRgb | null {
  if (!/^#[0-9a-fA-F]{6}$/.test(hex)) {
    return null;
  }
  const r = Number.parseInt(hex.slice(1, 3), 16);
  const g = Number.parseInt(hex.slice(3, 5), 16);
  const b = Number.parseInt(hex.slice(5, 7), 16);
  if (Number.isNaN(r) || Number.isNaN(g) || Number.isNaN(b)) {
    return null;
  }
  return { r, g, b };
}

/** RGB sebagai daftar tiga bilangan bulat 0–255. */
export function rgbKeArray(warna: WarnaRgb): [number, number, number] {
  return [warna.r, warna.g, warna.b];
}

/** Warna kanal gradasi pada nilai 0–255. */
function kanalKeRgb(kanal: KanalGradasi, nilai: number): WarnaRgb {
  switch (kanal) {
    case 'abu':
      return { r: nilai, g: nilai, b: nilai };
    case 'merah':
      return { r: nilai, g: 0, b: 0 };
    case 'hijau':
      return { r: 0, g: nilai, b: 0 };
    case 'biru':
      return { r: 0, g: 0, b: nilai };
  }
}

/**
 * Warna gradasi horizontal yang diminta pada piksel fisik `x` dari `lebar`
 * piksel: 0 di tepi kiri sampai 255 di tepi kanan, linear pada sRGB 8-bit.
 */
export function warnaGradasi(kanal: KanalGradasi, x: number, lebar: number): WarnaRgb {
  if (!Number.isFinite(lebar) || lebar <= 1) {
    return kanalKeRgb(kanal, 0);
  }
  const posisi = Math.min(Math.max(x, 0), lebar - 1) / (lebar - 1);
  const nilai = Math.round(posisi * 255);
  return kanalKeRgb(kanal, nilai);
}

/** Nilai CSS `linear-gradient` kiri ke kanan untuk pola gradasi. */
export function cssGradasi(kanal: KanalGradasi): string {
  const kiri = warnaGradasi(kanal, 0, 256);
  const kanan = warnaGradasi(kanal, 255, 256);
  return `linear-gradient(to right, rgb(${kiri.r}, ${kiri.g}, ${kiri.b}), rgb(${kanan.r}, ${kanan.g}, ${kanan.b}))`;
}

/** Posisi blok gerak (piksel fisik) pada waktu `waktuMs` di layar `lebarPx` × `tinggiPx`. */
export function posisiBlokGerak(
  waktuMs: number,
  lebarPx: number,
  tinggiPx: number,
): { x: number; y: number; ukuran: number } {
  const lebar = Math.max(1, Math.floor(lebarPx));
  const tinggi = Math.max(1, Math.floor(tinggiPx));
  const ukuran = Math.max(8, Math.round(tinggi * GERAK_BLOK_FRASI));
  const siklus = ((waktuMs % GERAK_PERIODE_MS) + GERAK_PERIODE_MS) % GERAK_PERIODE_MS;
  const fase = siklus / GERAK_PERIODE_MS;
  const x = Math.round(fase * (lebar + ukuran) - ukuran);
  const y = Math.round((tinggi - ukuran) / 2);
  return { x, y, ukuran };
}

/** Monitor dari OS (perintah Tauri `screen_monitors`). */
export interface LayarMonitor {
  index: number;
  name: string | null;
  width: number;
  height: number;
  x: number;
  y: number;
  scale_factor: number;
  primary: boolean;
}

/** Monitor dari snapshot EDID (`gpu.monitors`). */
export interface EdidMonitor {
  name: string | null;
  width: number | null;
  height: number | null;
}

/** Monitor yang bisa dipilih untuk tes. */
export interface PilihanMonitor {
  index: number;
  /** Nama EDID bila tepat satu monitor EDID cocok dengan resolusinya. */
  edidName: string | null;
  width: number;
  height: number;
  scaleFactor: number;
  primary: boolean;
}

/**
 * Gabungkan monitor OS (untuk menempatkan jendela) dengan nama monitor EDID
 * dari snapshot. Nama EDID hanya dipakai bila resolusinya cocok dengan tepat
 * satu monitor EDID; bila tidak cocok atau ambigu, `edidName` = `null` agar
 * tidak menebak identitas.
 */
export function gabungMonitor(layar: readonly LayarMonitor[], edid: readonly EdidMonitor[]): PilihanMonitor[] {
  const jumlahResolusi = new Map<string, number>();
  for (const m of layar) {
    const kunci = `${m.width}x${m.height}`;
    jumlahResolusi.set(kunci, (jumlahResolusi.get(kunci) ?? 0) + 1);
  }
  return [...layar]
    .sort((a, b) => a.index - b.index)
    .map((m) => {
      // Nama EDID hanya dipakai bila resolusi OS ini tunggal (tidak ada dua
      // monitor OS dengan resolusi sama) dan tepat satu EDID cocok.
      const kunci = `${m.width}x${m.height}`;
      const resolusiTunggal = (jumlahResolusi.get(kunci) ?? 0) === 1;
      const cocok = resolusiTunggal
        ? edid.filter(
            (e) =>
              e.width === m.width &&
              e.height === m.height &&
              typeof e.name === 'string' &&
              e.name.trim().length > 0,
          )
        : [];
      const satu = cocok.length === 1 ? cocok[0] : undefined;
      const edidName = satu && typeof satu.name === 'string' ? satu.name.trim() : null;
      return {
        index: m.index,
        edidName: edidName && edidName.length > 0 ? edidName : null,
        width: m.width,
        height: m.height,
        scaleFactor: m.scale_factor,
        primary: m.primary,
      };
    });
}

export type StatusTes = 'siap' | 'pola' | 'selesai';

export type AksiTombol = 'keluar' | 'berikutnya' | 'sebelumnya' | 'tidak';

/**
 * Aksi tombol papan tik. Escape selalu `keluar` pada status apa pun; panah
 * hanya berpindah pola saat tes sedang berjalan.
 */
export function aksiTombol(tombol: string, status: StatusTes): AksiTombol {
  if (tombol === 'Escape' || tombol === 'Esc') {
    return 'keluar';
  }
  if (status !== 'pola') {
    return 'tidak';
  }
  if (
    tombol === 'ArrowRight' ||
    tombol === ' ' ||
    tombol === 'Spacebar' ||
    tombol === 'Enter' ||
    tombol === 'PageDown'
  ) {
    return 'berikutnya';
  }
  if (tombol === 'ArrowLeft' || tombol === 'PageUp') {
    return 'sebelumnya';
  }
  return 'tidak';
}

/** Indeks pola berikutnya, atau -1 bila semua pola sudah habis. */
export function indeksBerikut(indeks: number, jumlah: number): number {
  if (jumlah <= 0) {
    return -1;
  }
  const dasar = Number.isInteger(indeks) ? indeks : 0;
  return dasar + 1 < jumlah ? dasar + 1 : -1;
}

/** Indeks pola sebelumnya, dijepit ke 0. */
export function indeksSebelum(indeks: number, jumlah: number): number {
  if (jumlah <= 0) {
    return 0;
  }
  const dasar = Number.isInteger(indeks) ? indeks : 0;
  return Math.min(Math.max(dasar - 1, 0), jumlah - 1);
}

import { invoke } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';
import type {
  DiagnosticResult,
  HasilAudioJs,
  HasilSensorLangsung,
  HasilStresJs,
  KetersediaanAudio,
  LayarMonitor,
  PermintaanAudio,
  TeksDua,
} from '@cadiag/ui';

/** Benar bila halaman berjalan di dalam WebView Tauri. */
export function isTauri(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

/** Ambil snapshot nyata dari perintah Rust `snapshot`. */
export async function fetchSnapshot(): Promise<DiagnosticResult> {
  return invoke<DiagnosticResult>('snapshot');
}

/** Baca sensor langsung dari perintah Rust `sensor_langsung` (hanya baca). */
export async function fetchLiveSensors(): Promise<HasilSensorLangsung> {
  return invoke<HasilSensorLangsung>('sensor_langsung');
}

function bungkusGalat(error: unknown): unknown {
  if (typeof error === 'object' && error !== null) {
    const calon = error as Partial<TeksDua>;
    if (typeof calon.id === 'string' && typeof calon.en === 'string') {
      const galat = new Error(calon.en) as Error & { teks: TeksDua };
      galat.name = 'AudioCommandError';
      galat.teks = { id: calon.id, en: calon.en };
      return galat;
    }
  }
  return error;
}

/** Periksa ketersediaan perangkat audio tanpa membuka aliran. */
export async function audioKetersediaan(): Promise<KetersediaanAudio> {
  if (!isTauri()) {
    const galat = new Error('hanya tersedia di aplikasi desktop');
    galat.name = 'NotSupportedError';
    throw galat;
  }
  return invoke<KetersediaanAudio>('audio_ketersediaan');
}

/** Jalankan satu tes audio di perintah Rust `audio_jalankan`. */
export async function audioJalankan(permintaan: PermintaanAudio): Promise<HasilAudioJs> {
  if (!isTauri()) {
    const galat = new Error('hanya tersedia di aplikasi desktop');
    galat.name = 'NotSupportedError';
    throw galat;
  }
  try {
    return await invoke<HasilAudioJs>('audio_jalankan', { permintaan });
  } catch (error) {
    throw bungkusGalat(error);
  }
}

export async function minimizeWindow(): Promise<void> {
  await getCurrentWindow().minimize();
}

export async function toggleMaximizeWindow(): Promise<void> {
  await getCurrentWindow().toggleMaximize();
}

export async function closeWindow(): Promise<void> {
  await getCurrentWindow().close();
}

/** Daftar monitor dari OS untuk memilih monitor tes layar. */
export async function fetchMonitors(): Promise<LayarMonitor[]> {
  return invoke<LayarMonitor[]>('screen_monitors');
}

/** Masuk layar penuh pada monitor pilihan (indeks dari `screen_monitors`). */
export async function enterScreenTest(monitor: number | null): Promise<void> {
  await invoke('screen_fullscreen', { monitor });
}

/** Kembali ke jendela biasa setelah tes layar. */
export async function leaveScreenTest(): Promise<void> {
  await invoke('screen_windowed');
}

/** Status jendela untuk verifikasi: layar penuh dan ukuran fisiknya. */
export async function screenStatus(): Promise<{
  fullscreen: boolean;
  width: number;
  height: number;
  scale_factor: number;
}> {
  return invoke('screen_status');
}

/** Jalankan stres CPU singkat 10 detik di perintah Rust `stres_cpu`. */
export async function stresCpu(): Promise<HasilStresJs> {
  if (!isTauri()) {
    const galat = new Error('hanya tersedia di aplikasi desktop');
    galat.name = 'NotSupportedError';
    throw galat;
  }
  return invoke<HasilStresJs>('stres_cpu');
}

/** Batalkan stres CPU singkat yang sedang berjalan lewat `stres_batal`. */
export async function stresBatal(): Promise<boolean> {
  if (!isTauri()) {
    return false;
  }
  return invoke<boolean>('stres_batal');
}

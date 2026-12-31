import { invoke } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';
import type { DiagnosticResult, LayarMonitor } from '@cadiag/ui';

/** Benar bila halaman berjalan di dalam WebView Tauri. */
export function isTauri(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

/** Ambil snapshot nyata dari perintah Rust `snapshot`. */
export async function fetchSnapshot(): Promise<DiagnosticResult> {
  return invoke<DiagnosticResult>('snapshot');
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

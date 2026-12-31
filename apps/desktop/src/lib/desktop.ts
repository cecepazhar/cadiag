import { invoke } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';
import type { DiagnosticResult } from '@cadiag/ui';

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

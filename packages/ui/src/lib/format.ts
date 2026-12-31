// Pemformatan angka dan nilai snapshot dua bahasa.
// Modul murni tanpa DOM, diuji lewat tests/format.test.mjs.

import type { Quality, Value } from './bindings/cadiag-model.js';
import { t, type Locale } from './i18n.js';

export type DisplayValue =
  | { kind: 'present'; text: string; quality: Quality; source: string }
  | { kind: 'absent'; reason: string };

const UNITS = ['B', 'KB', 'MB', 'GB', 'TB', 'PB'] as const;

/** Ukuran byte menjadi satuan biner yang mudah dibaca. */
export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes < 0) {
    return t('en', 'unavailable');
  }
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit < UNITS.length - 1) {
    value /= 1024;
    unit += 1;
  }
  const label = UNITS[unit] ?? 'B';
  const rounded = unit === 0 ? value.toFixed(0) : value.toFixed(1);
  return `${rounded} ${label}`;
}

/** Angka dengan pemisah ribuan sesuai bahasa. */
export function formatNumber(value: number, locale: Locale, digits = 0): string {
  if (!Number.isFinite(value)) {
    return '';
  }
  const tag = locale === 'id' ? 'id-ID' : 'en-US';
  return new Intl.NumberFormat(tag, {
    minimumFractionDigits: digits,
    maximumFractionDigits: digits,
  }).format(value);
}

export function formatMhz(value: number, locale: Locale): string {
  return `${formatNumber(value, locale)} MHz`;
}

export function formatCelsius(value: number, locale: Locale): string {
  return `${formatNumber(value, locale, 1)} °C`;
}

export function formatMts(value: number, locale: Locale): string {
  return `${formatNumber(value, locale)} MT/s`;
}

export function formatPercent(value: number, locale: Locale): string {
  return `${formatNumber(value, locale, 1)}%`;
}

export function formatMwh(value: number, locale: Locale): string {
  return `${formatNumber(value, locale)} mWh`;
}

export function formatMw(value: number, locale: Locale): string {
  return `${formatNumber(value, locale)} mW`;
}

export function formatVolts(value: number, locale: Locale): string {
  return `${formatNumber(value, locale, 3)} V`;
}

export function formatRpm(value: number, locale: Locale): string {
  return `${formatNumber(value, locale)} RPM`;
}

export function formatMbps(value: number, locale: Locale): string {
  return `${formatNumber(value, locale)} Mbps`;
}

export function formatBool(value: boolean, locale: Locale): string {
  return value ? t(locale, 'yes') : t(locale, 'no');
}

/** Mutu nilai dalam bahasa tampilan. */
export function qualityLabel(quality: Quality, locale: Locale): string {
  switch (quality) {
    case 'terukur':
      return t(locale, 'qualityMeasured');
    case 'dilaporkan':
      return t(locale, 'qualityReported');
    case 'perkiraan':
      return t(locale, 'qualityEstimated');
  }
}

/** Ubah `Value<T>` model menjadi nilai tampilan; nilai kosong tetap membawa alasan. */
export function toDisplay<T>(value: Value<T>, format: (raw: T) => string): DisplayValue {
  if ('reason' in value) {
    return { kind: 'absent', reason: value.reason };
  }
  return {
    kind: 'present',
    text: format(value.value),
    quality: value.quality,
    source: value.source,
  };
}

/** Nilai kosong karena daftar kosong yang sah, bukan kegagalan. */
export function emptyDisplay(locale: Locale): DisplayValue {
  return {
    kind: 'present',
    text: t(locale, 'emptyList'),
    quality: 'terukur',
    source: '-',
  };
}

/** Nilai yang tidak ada sama sekali (bagian belum punya pembaca). */
export function absentDisplay(reason: string): DisplayValue {
  return { kind: 'absent', reason };
}

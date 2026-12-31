import type { Penilaian } from './bindings/cadiag-rules.js';
import type { Section, Sensors, Snapshot } from './bindings/cadiag-model.js';

/** Jawaban perintah `snapshot` dari kerangka desktop. */
export interface DiagnosticResult {
  snapshot: Snapshot;
  penilaian: Penilaian;
}

/** Jawaban perintah `sensor_langsung`: bacaan sensor saat ini dan waktunya. */
export interface HasilSensorLangsung {
  taken_at: string;
  sensors: Section<Sensors>;
}

/** Adaptor bacaan sensor langsung; diisi kerangka desktop, tanpa data tiruan. */
export interface SensorAdapter {
  baca: () => Promise<HasilSensorLangsung>;
}

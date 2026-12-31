import type { Penilaian } from './bindings/cadiag-rules.js';
import type { Snapshot } from './bindings/cadiag-model.js';

/** Jawaban perintah `snapshot` dari kerangka desktop. */
export interface DiagnosticResult {
  snapshot: Snapshot;
  penilaian: Penilaian;
}

// A snapshot of the live simulation: what changes every tick, as the backend
// packs it (tauri/backend/src/session.rs). The header is fixed; where each
// section of numbers is comes with the session's description, so nothing here
// knows how many flies, things or sensor values there are.

export const MAGIC = 0x594c4644;
export const VERSION = 2;

export interface Section {
  name: string;
  offset: number;
  count: number;
  width: number;
}

export interface Snapshot {
  tick: number;
  /** The description this snapshot was made under. */
  structure: number;
  seconds: number;
  /** Simulated seconds for each second of wall time. */
  factor: number;
  computeMs: number;
  /** The whole network's spikes per second. */
  spikes: number;
  dropped: number;
  running: boolean;
  ended: boolean;
  failed: boolean;
  fast: boolean;
  /** The pace asked for: a fraction of real time, 0 paused, -1 as fast as it runs. */
  pace: number;
  flyCount: number;
  thingCount: number;
  /** The sections, by name: `flies`, `things`, `acted`, `gauges`, `sensed`, `parts`. */
  values: Record<string, Float32Array>;
}

/** The header alone, which needs no description to be read. */
export function header(bytes: ArrayBuffer): Omit<Snapshot, "values"> {
  const view = new DataView(bytes);
  if (bytes.byteLength < 64 || view.getUint32(0, true) !== MAGIC) {
    throw new Error("not a snapshot");
  }
  const version = view.getUint32(4, true);
  if (version !== VERSION) {
    throw new Error(`a snapshot of version ${version}; this page reads version ${VERSION}`);
  }
  const flags = view.getUint32(48, true);
  return {
    tick: Number(view.getBigUint64(8, true)),
    structure: Number(view.getBigUint64(16, true)),
    seconds: view.getFloat64(24, true),
    factor: view.getFloat32(32, true),
    computeMs: view.getFloat32(36, true),
    spikes: view.getFloat32(40, true),
    dropped: view.getUint32(44, true),
    running: (flags & 1) !== 0,
    ended: (flags & 2) !== 0,
    failed: (flags & 4) !== 0,
    fast: (flags & 8) !== 0,
    pace: view.getFloat32(52, true),
    flyCount: view.getUint32(56, true),
    thingCount: view.getUint32(60, true),
  };
}

/** The whole snapshot, with its sections where the description says they are. */
export function decode(bytes: ArrayBuffer, sections: Section[]): Snapshot {
  const values: Record<string, Float32Array> = {};
  const view = new DataView(bytes);
  for (const section of sections) {
    const floats = section.count * section.width;
    if (section.offset + floats * 4 > bytes.byteLength) {
      throw new Error(`the snapshot ends before its section ${section.name}`);
    }
    const out = new Float32Array(floats);
    for (let index = 0; index < floats; index += 1) {
      out[index] = view.getFloat32(section.offset + index * 4, true);
    }
    values[section.name] = out;
  }
  return { ...header(bytes), values };
}

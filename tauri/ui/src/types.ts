// What the backend sends, as the frontend uses it. The shapes are those of the
// core's own types (`drosophila_core::bench`), serialised.

export type Selector = Record<string, string[]>;

export interface Summary {
  mean: number;
  spread: number;
}

export interface Expectation {
  measure: string;
  variant: string;
  is: "higher" | "lower" | "same" | "above" | "below";
  than?: string | null;
  by: number;
  value: number;
  in_fly: string;
  source: string;
}

export interface Outcome {
  expectation: Expectation;
  met: boolean;
  found: number;
  against: number;
  noise: number;
}

export interface Arm {
  name: string;
  changes: string[];
  measures: Record<string, Summary>;
  runs: Record<string, number>[];
}

export interface Report {
  experiment: string;
  about: string;
  source: string;
  held_out: boolean;
  graph: string;
  harness: string;
  seeds: number;
  base: string[];
  base_changes: string[];
  engineered: string[];
  arms: Arm[];
  outcomes: Outcome[];
}

export interface Meta {
  /** For a simulation, `seeds` is its seed and `path` its scenario file. */
  kind: "experiment" | "screen" | "simulation";
  name: string;
  path: string;
  when: number;
  seeds: number;
  flies: number;
  met: number;
  expected: number;
  graph: string;
  harness: string;
  took: number;
  fly_seconds: number;
  /** For a recorded simulation: the presets it ran under, and what a check of it found. */
  base?: string[];
  replays?: string | null;
}

export interface Last {
  run: string;
  meta: Meta;
}

export interface ProtocolInfo {
  kind: "brain" | "world";
  seconds: number | null;
  window: [number, number] | null;
  scenario?: string | null;
  scenario_file?: string | null;
}

export interface LibraryExperiment {
  path: string;
  error?: string;
  name: string;
  about: string;
  source: string;
  base: string[];
  protocol: ProtocolInfo;
  seeds: number;
  arms: number;
  expectations: number;
  held_out: boolean;
  last: Last | null;
}

export interface LibraryScreen {
  path: string;
  error?: string;
  name: string;
  about: string;
  measure: string;
  on: string | null;
  seeds: number;
  last: Last | null;
}

export interface Library {
  experiments: LibraryExperiment[];
  screens: LibraryScreen[];
}

export interface ArmInfo {
  name: string;
  about: string;
  extends: string[] | null;
  changes: string[];
}

export interface ExperimentFile {
  name: string;
  about: string;
  source: string;
  base: string[];
  read: Record<string, Selector>;
  expect: Expectation[];
  seeds: number;
  tick_ms: number;
  held_out: boolean;
}

export interface ExperimentDetail {
  path: string;
  experiment: ExperimentFile;
  protocol: ProtocolInfo;
  base_changes: string[];
  arms: ArmInfo[];
  last: Last | null;
  report: Report | null;
}

export interface Job {
  id: number;
  kind: "experiment" | "screen";
  name: string;
  path: string;
  standing: "waiting" | "running" | "done" | "failed" | "cancelled";
  done: number;
  total: number;
  elapsed: number | null;
  fly_seconds_per_second: number | null;
  seconds_left: number | null;
  message: string;
  run: string | null;
}

export interface Status {
  dataset: string;
  graph: string;
  neurons: number;
  connections: number;
  harness: string;
  harness_name: string;
  senses: number;
  actions: number;
  presets: Preset[];
  /** The preset `latest` points to now: the most recent of them. */
  latest: string;
  history: string;
}

export interface Pose {
  position: [number, number, number];
  yaw: number;
  pitch: number;
  roll: number;
  airborne: boolean;
  proboscis: number;
  leg_phase: number;
  speed: number;
}

export interface Frame {
  flies: Pose[];
  things: [number, [number, number, number]][];
  /** For each fly whose body has parts, where each is: x, y, z and a turn (w, x, y, z).
   * Absent if no fly's body has parts. */
  parts?: number[][][];
}

/** One constant of the neuron model: what it is, its value as the simulation runs,
 * the published value, and the value the presets alone give. */
export interface ModelConstant {
  name: string;
  unit: string;
  about: string;
  value: number;
  published: number;
  preset: number;
}

/** A preset of the model: a named set of changes to the published one. */
export interface Preset {
  name: string;
  about: string;
  changes: string[];
}

/** Which body a fly has: the reduced one, which is one piece, or the one with jointed legs. */
export type BodyKind = "reduced" | "jointed";

/** One surface of the fly as it is drawn: the triangles of one material on one part. */
export interface Surface {
  name: string;
  /** The link whose frame the surface is in; empty for the root's. */
  link: string;
  /** What says where a part with places is: the wings, or how far out the proboscis is. */
  moved_by?: "wings" | "proboscis";
  /** The places such a part can be in, in the root's frame: x, y, z and a turn (w, x, y, z). */
  places?: number[][];
  material: string;
  /** x, y, z of each corner in turn, in whole numbers of the figure's unit. */
  vertices: number[];
  triangles: number[];
}

/** The fly as it is drawn, from the core, and how the jointed body stands. */
export interface FigureData {
  figure: {
    name: string;
    about: string;
    /** Millimetres to one of the whole numbers that vertices are given in. */
    unit: number;
    materials: Record<string, [number, number, number, number]>;
    parts: Surface[];
  };
  stance: {
    /** How high the root's origin is above the floor. */
    height: number;
    /** Each link in the order of a body's parts, with its origin in the root's frame. */
    links: { name: string; at: [number, number, number] }[];
  };
}

export interface Mark {
  tick: number;
  kind: "world" | "leap" | "struck" | "intake";
  label: string;
}

export type Form =
  | { sphere: { radius: number } }
  | { cylinder: { radius: number; height: number } }
  | { patch: { radius: number } };

export interface Thing {
  name: string;
  form: Form;
  position: [number, number, number];
  luminance: number;
  solid: boolean;
  taste: Record<string, number>;
  amount: number | null;
}

export type WallPattern =
  | { plain: { luminance: number } }
  | { stripes: { pairs: number; dark: number; bright: number; turn_rate: number } };

export interface Scenario {
  name: string;
  about: string;
  seconds: number;
  world: {
    arena: { radius: number; wall_height: number; wall: WallPattern; floor: number };
  };
  window: [number, number] | null;
  tether: "free" | "pivot" | "fixed";
  primary: string;
}

export interface Film {
  experiment: string;
  arm: string;
  seed: number;
  tick_ms: number;
  seconds: number;
  changes: string[];
  scenario: Scenario | null;
  things: Thing[];
  frames: Frame[];
  marks: Mark[];
  trace: { tick_ms: number; series: Record<string, number[]> };
  measures: Record<string, number>;
  engineered: string[];
}

export type HistoryEntry = [string, Meta];

// ---- Simulate: the live simulation ----------------------------------------

export interface ScenarioEntry {
  path: string;
  /** Saved from the app, not one of the core's. */
  saved: boolean;
  name?: string;
  about?: string;
  seconds?: number;
  primary?: string;
  flies?: number;
  things?: number;
  error?: string;
}

export interface LiveThing extends Thing {
  velocity: [number, number, number];
  odour: Record<string, number>;
  reach: number;
}

export interface Gauge {
  name: string;
  /** The actuator value read from these neurons, or null for a watched group. */
  slot: number | null;
  /** How many neurons on the left, on the right and on neither side. */
  neurons: [number, number, number];
}

export interface SensorChannel {
  name: string;
  unit: string;
  low: number;
  high: number;
  offset: number;
  count: number;
  elements: string[] | null;
}

export interface LogLine {
  tick: number;
  kind: "act" | "world" | "refused" | "leap" | "struck" | "intake" | "watch" | "end" | "error";
  text: string;
}

export interface Part {
  name: string;
  stand_in: boolean;
  on: boolean;
  value: number | null;
}

/** The description of the live simulation: what changes rarely. */
export interface SessionInfo {
  structure: number;
  /** The scenario's file; null for the simulation with no scenario. */
  path: string | null;
  open: boolean;
  /** The simulated seconds it runs for before it stops by itself; null for until it is paused. */
  limit: number | null;
  /** Whether every tick is kept to look back at, and how much that takes of the most it may. */
  record: boolean;
  kept_bytes: number;
  kept_most: number;
  base: string[];
  /** The constants of the model set by hand, over the presets of `base`. */
  set: Record<string, number>;
  /** Every constant of the model as it runs. */
  model: ModelConstant[];
  changes: string[];
  scenario: {
    name: string;
    about: string;
    seconds: number;
    primary: string;
    window: [number, number] | null;
  };
  seed: number;
  tick_ms: number;
  arena: Scenario["world"]["arena"];
  things: LiveThing[];
  flies: number;
  /** The body the flies have. */
  body: BodyKind;
  /** For each fly, how many parts its body is drawn as: none for a body that gives none.
   * Their places are in a snapshot's `parts`, one fly's after another's. */
  bodies: number[];
  /** The switches that act on this body. */
  parts: Part[];
  /** What stands in for a part of the fly in this body and has no switch: a name and what it is. */
  fixed: [string, string][];
  inputs: Record<string, number>;
  tether: "free" | "pivot" | "fixed";
  unheard: string[];
  engineered: string[];
  gauges: Gauge[];
  window: number;
  terms: Record<string, number>;
  /** For each actuator value that is an event and has fired: the tick it last fired at. */
  fired: Record<string, number>;
  /** Each stretch of ticks whose snapshots have one shape, to read a past snapshot with. */
  eras: { from: number; things: LiveThing[]; gauges: Gauge[]; sections: import("./snapshot").Section[] }[];
  /** The first and the last tick whose snapshot is kept, to look back at. */
  kept: [number, number] | null;
  log: LogLine[];
  error: string | null;
  names: {
    actuators: string[];
    /** The lowest and highest value of each actuator, in the same order. */
    actuator_ranges: [number, number][];
    events: string[];
    sensors: SensorChannel[];
    /** For each eye, each ommatidium: its two hex coordinates and its sensor value's place. */
    eyes: [number, number, number | null][][];
    fly_fields: string[];
    thing_fields: string[];
  };
  snapshot: { magic: number; version: number; header: number; sections: import("./snapshot").Section[] };
}

/** Something done to the live simulation by hand, as the core reads it. */
export type Act =
  | { edit: { add: Partial<LiveThing> & { name: string; form: Form; position: [number, number, number] } } }
  | { edit: { remove: string } }
  | { edit: { place: { name: string; position: [number, number, number]; velocity?: [number, number, number] } } }
  | { input: { name: string; value?: number } }
  | { part: { name: string; on: boolean; value?: number } }
  | { tether: "free" | "pivot" | "fixed" };

export type Pace = "paused" | "fast" | { times: number };

/** How long a simulation runs before it stops by itself. */
export type RunFor = "scenario" | "indefinite" | { seconds: number };

export interface WatchSpec {
  name: string;
  selector: Record<string, string[]>;
}

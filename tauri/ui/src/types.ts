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
  kind: "experiment" | "screen";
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
  presets: { name: string; about: string; changes: string[] }[];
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

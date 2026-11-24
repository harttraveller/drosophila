// The one way the frontend reaches the backend: a command as JSON, a reply as
// JSON. In the app's window the command goes through Tauri. In a browser, while
// the frontend is being worked on, it goes over HTTP to the backend's `serve`
// binary on this machine.

import type {
  Act,
  BodyKind,
  ExperimentDetail,
  FigureData,
  Film,
  HistoryEntry,
  Job,
  Library,
  Pace,
  Report,
  RunFor,
  ScenarioEntry,
  SessionInfo,
  Status,
  WatchSpec,
} from "./types";

interface Tauri {
  core: { invoke: (name: string, args: Record<string, unknown>) => Promise<unknown> };
}

declare global {
  interface Window {
    __TAURI__?: Tauri;
  }
}

const HTTP = "http://127.0.0.1:7878/command";
const HTTP_SNAPSHOT = "http://127.0.0.1:7878/snapshot";

/** The live simulation's latest snapshot as bytes, or the one of a tick it has
 * made; null if there is none. */
async function snapshot(tick?: number): Promise<ArrayBuffer | null> {
  if (window.__TAURI__) {
    const bytes = (await window.__TAURI__.core.invoke("snapshot", { tick: tick ?? null })) as ArrayBuffer;
    return bytes.byteLength > 0 ? bytes : null;
  }
  const address = tick === undefined ? HTTP_SNAPSHOT : `${HTTP_SNAPSHOT}?tick=${tick}`;
  const response = await fetch(address, { cache: "no-store" });
  if (response.status !== 200) return null;
  return response.arrayBuffer();
}

async function send(command: Record<string, unknown>): Promise<unknown> {
  const request = JSON.stringify(command);
  let text: string;
  if (window.__TAURI__) {
    text = (await window.__TAURI__.core.invoke("command", { request })) as string;
  } else {
    const response = await fetch(HTTP, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: request,
    });
    text = await response.text();
  }
  const reply = JSON.parse(text) as { ok?: unknown; error?: string };
  if (reply.error !== undefined) {
    throw new Error(reply.error);
  }
  return reply.ok;
}

/** The fly as it is drawn. It does not change, so it is asked for once. */
let drawn: Promise<FigureData> | null = null;
function figure(): Promise<FigureData> {
  drawn ??= (send({ cmd: "figure" }) as Promise<FigureData>).catch((error: unknown) => {
    drawn = null;
    throw error;
  });
  return drawn;
}

export const backend = {
  figure,
  status: () => send({ cmd: "status" }) as Promise<Status>,
  library: () => send({ cmd: "library" }) as Promise<Library>,
  experiment: (path: string) => send({ cmd: "experiment", path }) as Promise<ExperimentDetail>,
  run: (path: string, seeds?: number) =>
    send({ cmd: "run", path, seeds: seeds ?? null }) as Promise<{ job: number }>,
  runScreen: (path: string) => send({ cmd: "run_screen", path }) as Promise<{ job: number }>,
  jobs: () => send({ cmd: "jobs" }) as Promise<Job[]>,
  cancel: (job: number) => send({ cmd: "cancel", job }) as Promise<{ job: number }>,
  film: (path: string, arm: string, seed: number) =>
    send({ cmd: "film", path, arm, seed }) as Promise<Film>,
  history: () => send({ cmd: "history" }) as Promise<HistoryEntry[]>,
  report: (run: string) => send({ cmd: "report", run }) as Promise<Report>,

  scenarios: () => send({ cmd: "scenarios" }) as Promise<ScenarioEntry[]>,
  /** `body` is the body every fly is given; null leaves the one the scenario names.
   * `tickMs` is the length of a tick; null is the experiments' 20 ms. `base` is the
   * presets of the model; null is `latest`, the most recent preset. `model` is constants set by hand over them. */
  openSession: (
    path: string | null,
    seed: number,
    watch: WatchSpec[],
    runFor: RunFor,
    record: boolean,
    body: BodyKind | null,
    tickMs: number | null,
    base: string[] | null,
    model: Record<string, number>,
  ) =>
    send({
      cmd: "open_session",
      path,
      seed,
      watch,
      run_for: runFor,
      record,
      body,
      tick_ms: tickMs,
      base,
      model,
    }) as Promise<SessionInfo>,
  runFor: (runFor: RunFor) => send({ cmd: "run_for", run_for: runFor }),
  record: (on: boolean) => send({ cmd: "record", on }),
  session: () => send({ cmd: "session" }) as Promise<SessionInfo | null>,
  closeSession: () => send({ cmd: "close_session" }) as Promise<{ closed: boolean }>,
  pace: (pace: Pace) => send({ cmd: "pace", pace }),
  step: (ticks: number) => send({ cmd: "step", ticks }),
  act: (act: Act) => send({ cmd: "act", act }),
  watch: (spec: WatchSpec) => send({ cmd: "watch", ...spec }),
  saveSession: () =>
    send({ cmd: "save_session" }) as Promise<{ run: string; ticks: number; hashes: number }>,
  saveScenario: (name: string) =>
    send({ cmd: "save_scenario", name }) as Promise<{ path: string; name: string }>,
  checkRecording: (run: string) =>
    send({ cmd: "check_recording", run }) as Promise<{ run: string; replays: string; hashes: number }>,
  snapshot,
};

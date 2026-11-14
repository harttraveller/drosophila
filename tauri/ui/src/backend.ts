// The one way the frontend reaches the backend: a command as JSON, a reply as
// JSON. In the app's window the command goes through Tauri. In a browser, while
// the frontend is being worked on, it goes over HTTP to the backend's `serve`
// binary on this machine.

import type {
  ExperimentDetail,
  Film,
  HistoryEntry,
  Job,
  Library,
  Report,
  Status,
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

export const backend = {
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
};

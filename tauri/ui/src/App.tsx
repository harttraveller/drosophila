// The window: the top bar, the two screens, the History panel. What is open is
// kept, so that the app reopens where it was closed.

import { useCallback, useEffect, useRef, useState } from "react";

import { backend } from "./backend";
import { HistoryPanel } from "./components/History";
import { short } from "./format";
import { Playback } from "./screens/Playback";
import { Results } from "./screens/Results";
import { FIRST_WATCH, Simulate, type KeptSimulation } from "./screens/Simulate";
import type { ExperimentDetail, Job, Library, SessionInfo, Status } from "./types";

type Screen = "simulate" | "experiment";
type View = "results" | "playback";

interface Kept extends KeptSimulation {
  screen: Screen;
  view: View;
  path: string | null;
  seed: number;
  arms: string[];
  /** Only from the address, for a screenshot: where playback's clock starts. */
  at?: number;
}

const KEY = "drosophila.app.v1";

function kept(): Kept {
  const first: Kept = {
    screen: "simulate",
    view: "results",
    path: null,
    seed: 0,
    arms: [],
    scenario: null,
    simSeed: 0,
    camera: "follow",
    record: true,
    watch: FIRST_WATCH,
  };
  let found = first;
  try {
    const text = localStorage.getItem(KEY);
    if (text) found = { ...found, ...(JSON.parse(text) as Partial<Kept>) };
  } catch {
    // Nothing kept: the app opens as it does the first time.
  }
  // For a test or a screenshot the address can say what to open:
  // `#{"screen":"experiment","view":"playback"}`.
  try {
    const hash = decodeURIComponent(window.location.hash.slice(1));
    if (hash.startsWith("{")) found = { ...found, ...(JSON.parse(hash) as Partial<Kept>) };
  } catch {
    // An address that says nothing readable is ignored.
  }
  // What an earlier version of the app kept under another name.
  if ((found.camera as string) === "orbit") found = { ...found, camera: "free" };
  return found;
}

export function App() {
  const [state, setState] = useState<Kept>(kept);
  const [status, setStatus] = useState<Status | null>(null);
  const [library, setLibrary] = useState<Library | null>(null);
  const [detail, setDetail] = useState<ExperimentDetail | null>(null);
  const [jobs, setJobs] = useState<Job[]>([]);
  const [problem, setProblem] = useState<string | null>(null);
  const [history, setHistory] = useState(false);
  const [session, setSession] = useState<SessionInfo | null>(null);
  const finished = useRef(0);

  const change = useCallback((part: Partial<Kept>) => {
    setState((before) => {
      const after = { ...before, ...part };
      try {
        // What the address asked for once is not kept.
        localStorage.setItem(KEY, JSON.stringify({ ...after, at: undefined, steps: undefined }));
      } catch {
        // Nothing is lost but where the app reopens.
      }
      return after;
    });
  }, []);

  const fail = useCallback((error: unknown) => {
    setProblem(error instanceof Error ? error.message : String(error));
  }, []);

  const loadLibrary = useCallback(() => {
    backend.library().then(setLibrary).catch(fail);
  }, [fail]);

  const loadDetail = useCallback(
    (path: string | null) => {
      if (path === null) {
        setDetail(null);
        return;
      }
      backend
        .experiment(path)
        .then((found) => {
          setDetail(found);
          setProblem(null);
        })
        .catch(fail);
    },
    [fail],
  );

  useEffect(() => {
    backend.status().then(setStatus).catch(fail);
    loadLibrary();
  }, [fail, loadLibrary]);

  // The experiment that was open, or the first in the library.
  useEffect(() => {
    if (library === null) return;
    const paths = library.experiments.map((entry) => entry.path);
    if (state.path === null || !paths.includes(state.path)) {
      change({ path: paths[0] ?? null });
    }
  }, [library, state.path, change]);

  useEffect(() => {
    loadDetail(state.path);
  }, [state.path, loadDetail]);

  // The queue is asked about while anything in it is running or waiting, and
  // what is on screen is read again whenever a job ends.
  const busy = jobs.some((job) => job.standing === "running" || job.standing === "waiting");
  useEffect(() => {
    const ask = () =>
      backend
        .jobs()
        .then((found) => {
          setJobs(found);
          const ended = found.filter(
            (job) => job.standing !== "running" && job.standing !== "waiting",
          ).length;
          if (ended !== finished.current) {
            finished.current = ended;
            loadLibrary();
            loadDetail(state.path);
          }
        })
        .catch(fail);
    ask();
    if (!busy) return;
    const timer = window.setInterval(ask, 400);
    return () => window.clearInterval(timer);
  }, [busy, fail, loadLibrary, loadDetail, state.path]);

  const run = useCallback(
    (path: string, seeds?: number) => {
      backend
        .run(path, seeds)
        .then(() => backend.jobs().then(setJobs))
        .catch(fail);
    },
    [fail],
  );
  const runScreen = useCallback(
    (path: string) => {
      backend
        .runScreen(path)
        .then(() => backend.jobs().then(setJobs))
        .catch(fail);
    },
    [fail],
  );
  const cancel = useCallback(
    (job: number) => {
      backend.cancel(job).catch(fail);
    },
    [fail],
  );

  const base = detail?.experiment.base.join(", ") || "published";
  const experiment = state.screen === "experiment";

  return (
    <div className="app">
      <div className="top">
        <div className="brand">
          {/* The mark of the design: an ommatidium and the six around it. */}
          <svg width="20" height="20" viewBox="0 0 24 24" role="img" aria-label="drosophila">
            <circle cx="12" cy="12" r="2.6" fill="#f4904a" />
            {[
              [18, 12],
              [6, 12],
              [15, 17.2],
              [9, 17.2],
              [15, 6.8],
              [9, 6.8],
            ].map(([x, y]) => (
              <circle key={`${x}:${y}`} cx={x} cy={y} r="2.6" fill="#c4513b" />
            ))}
          </svg>
          drosophila
        </div>
        <div className="tabs">
          <div
            className={`tab ${experiment ? "" : "on"}`}
            onClick={() => change({ screen: "simulate" })}
          >
            Simulate
          </div>
          <div
            className={`tab ${experiment ? "on" : ""}`}
            onClick={() => change({ screen: "experiment" })}
          >
            Experiment
          </div>
        </div>
        {experiment ? (
          <div className="switch">
            <span
              className={state.view === "results" ? "on" : ""}
              onClick={() => change({ view: "results" })}
            >
              Results
            </span>
            <span
              className={state.view === "playback" ? "on" : ""}
              onClick={() => change({ view: "playback" })}
            >
              Playback
            </span>
            <span className="off" title="Not built yet">
              Brain
            </span>
          </div>
        ) : (
          <div className="switch">
            <span className="on">World</span>
            <span className="off" title="Not built yet">
              Brain
            </span>
          </div>
        )}
        <div className="spacer" />
        {status && (
          <>
            <span className="chip" title={status.graph}>
              graph {status.dataset} · {short(status.graph)}
            </span>
            <span className="chip">
              model {experiment ? base : session ? session.base.join(", ") || "published" : "–"}
              {!experiment && session && Object.keys(session.set ?? {}).length > 0 && (
                <span className="byhand"> + {Object.keys(session.set).length} by hand</span>
              )}
            </span>
            <span className="chip" title={status.harness}>
              harness {status.harness_name} · {short(status.harness)}
            </span>
          </>
        )}
        <button onClick={() => setHistory((open) => !open)}>History</button>
      </div>

      {problem !== null && (
        <div className="error selectable" style={{ padding: "8px 12px", position: "absolute", top: 44, left: 0, right: 0, zIndex: 9, background: "#1a0d11" }} onClick={() => setProblem(null)}>
          {problem}
        </div>
      )}

      {!experiment && (
        <Simulate
          presets={status?.presets ?? []}
          latest={status?.latest ?? null}
          kept={state}
          onKeep={change}
          onFail={fail}
          onInfo={setSession}
        />
      )}
      {experiment && state.view === "results" && (
        <Results
          library={library}
          detail={detail}
          jobs={jobs}
          selected={state.path}
          onSelect={(path) => change({ path })}
          onRun={run}
          onRunScreen={runScreen}
          onCancel={cancel}
          onPlay={(arms, seed) => change({ view: "playback", arms, seed })}
        />
      )}
      {experiment && state.view === "playback" && (
        <Playback
          detail={detail}
          arms={state.arms}
          seed={state.seed}
          onArms={(arms) => change({ arms })}
          onSeed={(seed) => change({ seed })}
          onFail={fail}
          startAt={state.at}
        />
      )}

      {history && (
        <HistoryPanel
          onClose={() => setHistory(false)}
          onOpen={(meta) => {
            if (meta.kind === "simulation") {
              change({ screen: "simulate", scenario: meta.path || null, simSeed: meta.seeds });
            } else {
              change({ screen: "experiment", view: "results", path: meta.path });
            }
            setHistory(false);
          }}
          onFail={fail}
        />
      )}
    </div>
  );
}

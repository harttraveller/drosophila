// History: every run saved to disk, newest first. Opening one goes to the
// experiment it was a run of, or to Simulate with the scenario and seed of a
// recorded simulation.

import { useEffect, useState } from "react";

import { backend } from "../backend";
import { duration, short, when } from "../format";
import type { HistoryEntry, Meta } from "../types";

export function HistoryPanel(props: {
  onClose: () => void;
  onOpen: (meta: Meta) => void;
  onFail: (error: unknown) => void;
}) {
  const [runs, setRuns] = useState<HistoryEntry[] | null>(null);
  const [checking, setChecking] = useState<string | null>(null);
  const { onFail } = props;
  useEffect(() => {
    backend.history().then(setRuns).catch(onFail);
  }, [onFail]);
  const check = (run: string) => {
    setChecking(run);
    backend
      .checkRecording(run)
      .then(() => backend.history().then(setRuns))
      .catch(onFail)
      .finally(() => setChecking(null));
  };

  return (
    <div className="panel history">
      <header>
        History
        <button className="small" onClick={props.onClose}>
          Close
        </button>
      </header>
      <div className="body" style={{ padding: 0 }}>
        {runs === null && <div className="empty">Reading…</div>}
        {runs !== null && runs.length === 0 && (
          <div className="empty">Nothing has been run yet. A finished experiment is saved here.</div>
        )}
        {runs?.map(([run, meta]) => (
          <div key={run} className="item" onClick={() => props.onOpen(meta)}>
            <div style={{ fontSize: 13, fontWeight: 600 }}>{meta.name}</div>
            <div className="mono dim">{when(meta.when)}</div>
            <div className="mono dimmer">
              {meta.kind === "simulation" ? (
                <>
                  simulation recorded · seed {meta.seeds} · {meta.fly_seconds.toFixed(2)} s ·{" "}
                  {(meta.base ?? []).join(", ") || "published"}
                </>
              ) : (
                <>
                  {meta.kind} · {meta.flies} flies · {meta.seeds} seeds · {duration(meta.took)} ·{" "}
                  {(meta.fly_seconds / Math.max(meta.took, 1e-9)).toFixed(1)} fly-s/s
                </>
              )}
            </div>
            <div className="mono">
              {meta.kind === "simulation" ? (
                meta.replays ? (
                  <span style={{ color: meta.replays === "exact" ? "var(--accent)" : "var(--not-met)" }}>
                    {meta.replays === "exact" ? "replays exactly" : meta.replays}
                  </span>
                ) : (
                  <button
                    className="small"
                    disabled={checking !== null}
                    onClick={(event) => {
                      event.stopPropagation();
                      check(run);
                    }}
                  >
                    {checking === run ? "checking…" : "check it replays"}
                  </button>
                )
              ) : meta.kind === "experiment" && meta.expected > 0 ? (
                <span style={{ color: meta.met === meta.expected ? "var(--accent)" : "var(--not-met)" }}>
                  {meta.met} of {meta.expected}
                </span>
              ) : (
                <span className="dimmer">–</span>
              )}
            </div>
            <div className="mono dimmer" style={{ gridColumn: "1 / 3" }}>
              graph {short(meta.graph)} · harness {short(meta.harness)}
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}

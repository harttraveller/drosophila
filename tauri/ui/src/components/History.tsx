// History: every run saved to disk, newest first. Opening one goes to the
// experiment it was a run of.

import { useEffect, useState } from "react";

import { backend } from "../backend";
import { duration, short, when } from "../format";
import type { HistoryEntry } from "../types";

export function HistoryPanel(props: {
  onClose: () => void;
  onOpen: (path: string) => void;
  onFail: (error: unknown) => void;
}) {
  const [runs, setRuns] = useState<HistoryEntry[] | null>(null);
  const { onFail } = props;
  useEffect(() => {
    backend.history().then(setRuns).catch(onFail);
  }, [onFail]);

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
          <div key={run} className="item" onClick={() => props.onOpen(meta.path)}>
            <div style={{ fontSize: 13, fontWeight: 600 }}>{meta.name}</div>
            <div className="mono dim">{when(meta.when)}</div>
            <div className="mono dimmer">
              {meta.kind} · {meta.flies} flies · {meta.seeds} seeds · {duration(meta.took)} ·{" "}
              {(meta.fly_seconds / Math.max(meta.took, 1e-9)).toFixed(1)} fly-s/s
            </div>
            <div className="mono">
              {meta.kind === "experiment" && meta.expected > 0 ? (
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

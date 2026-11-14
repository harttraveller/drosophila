// Experiment, Results: the library, one experiment, and what its last run gave.

import { useMemo, useState } from "react";

import { change as plain, claim, duration, measureLabel, number } from "../format";
import type { ExperimentDetail, Job, Library, LibraryExperiment, Report } from "../types";

interface Picked {
  arm: string;
  seed: number;
  measure: string;
}

/** The measures of a report in the order they are shown: what was read, what
 * the scenario scored, the whole brain, then the commands. Measures that are
 * zero in every arm are left out. */
function measures(report: Report, reads: string[]): string[] {
  const names = Object.keys(report.arms[0]?.measures ?? {});
  const live = names.filter((name) =>
    report.arms.some((arm) => {
      const summary = arm.measures[name];
      return summary.mean !== 0 || summary.spread !== 0;
    }),
  );
  const rank = (name: string) =>
    reads.includes(name) ? 0 : name === "spikes" ? 2 : name.startsWith("act:") ? 3 : 1;
  return live.sort((a, b) => rank(a) - rank(b) || a.localeCompare(b));
}

function Ticks(props: { met: number; expected: number }) {
  return (
    <div className="ticks">
      {Array.from({ length: props.expected }, (_, index) => (
        <i key={index} className={index < props.met ? "met" : "not"} />
      ))}
    </div>
  );
}

function Entry(props: { entry: LibraryExperiment; on: boolean; onClick: () => void }) {
  const { entry } = props;
  if (entry.error) {
    return (
      <div className="entry" onClick={props.onClick}>
        <div className="name">{entry.path.split("/").pop()}</div>
        <div className="error">{entry.error}</div>
      </div>
    );
  }
  const last = entry.last?.meta;
  return (
    <div className={`entry ${props.on ? "on" : ""}`} onClick={props.onClick}>
      <div className="name">
        <span>{entry.name}</span>
        {last && last.expected > 0 && (
          <span
            className="mono"
            style={{ color: last.met === last.expected ? "var(--accent)" : "var(--not-met)" }}
          >
            {last.met} of {last.expected}
          </span>
        )}
      </div>
      {last && last.expected > 0 && <Ticks met={last.met} expected={last.expected} />}
      <div className="facts">
        {entry.protocol.kind} · {entry.arms} arms · {entry.seeds} seeds
        {!last && " · not run"}
        {entry.held_out && " · held out"}
      </div>
    </div>
  );
}

function Running(props: { jobs: Job[]; onCancel: (job: number) => void }) {
  const open = props.jobs.filter((job) => job.standing === "running" || job.standing === "waiting");
  const failed = props.jobs.filter((job) => job.standing === "failed").slice(-1);
  if (open.length === 0 && failed.length === 0) return null;
  const running = open.filter((job) => job.standing === "running");
  const waiting = open.filter((job) => job.standing === "waiting");
  return (
    <div className="panel">
      <header>
        Running
        <span className="note">
          {running.length} running · {waiting.length} waiting
        </span>
      </header>
      <div className="body">
        {running.map((job) => (
          <div key={job.id}>
            <div className="row" style={{ justifyContent: "space-between" }}>
              <b style={{ fontSize: 13 }}>{job.name}</b>
              <span className="mono">
                {job.total > 0 ? `${Math.round((100 * job.done) / job.total)}%` : "…"}
              </span>
            </div>
            <div className="progress">
              <i style={{ width: `${job.total > 0 ? (100 * job.done) / job.total : 0}%` }} />
            </div>
            <div className="mono dim" style={{ fontSize: 11 }}>
              {job.done} of {job.total} flies
              {job.fly_seconds_per_second !== null &&
                ` · ${job.fly_seconds_per_second.toFixed(1)} fly-seconds per second`}
              {job.seconds_left !== null && ` · about ${duration(job.seconds_left)} left`}
            </div>
            <div className="row" style={{ marginTop: 8 }}>
              <button className="small" onClick={() => props.onCancel(job.id)}>
                Cancel
              </button>
            </div>
          </div>
        ))}
        {waiting.map((job) => (
          <div key={job.id} className="row dim" style={{ marginTop: 8, justifyContent: "space-between" }}>
            <span>Next: {job.name}</span>
            <button className="small" onClick={() => props.onCancel(job.id)}>
              Remove
            </button>
          </div>
        ))}
        {failed.map((job) => (
          <div key={job.id} className="error selectable" style={{ marginTop: 8 }}>
            {job.name}: {job.message}
          </div>
        ))}
      </div>
    </div>
  );
}

export function Results(props: {
  library: Library | null;
  detail: ExperimentDetail | null;
  jobs: Job[];
  selected: string | null;
  onSelect: (path: string) => void;
  onRun: (path: string, seeds?: number) => void;
  onRunScreen: (path: string) => void;
  onCancel: (job: number) => void;
  onPlay: (arms: string[], seed: number) => void;
}) {
  const { library, detail } = props;
  const [picked, setPicked] = useState<Picked | null>(null);
  const [every, setEvery] = useState(false);

  const totals = useMemo(() => {
    let met = 0;
    let expected = 0;
    for (const entry of library?.experiments ?? []) {
      met += entry.last?.meta.met ?? 0;
      expected += entry.last?.meta.expected ?? 0;
    }
    return { met, expected };
  }, [library]);

  const report = detail?.report ?? null;
  const reads = Object.keys(detail?.experiment.read ?? {});
  const names = useMemo(() => {
    if (!report) return [];
    const all = measures(report, reads);
    return every ? all : all.filter((name) => !name.startsWith("act:") || reads.length === 0);
    // The list of readings is fixed for a report.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [report, every]);
  const commands = report ? measures(report, reads).filter((name) => name.startsWith("act:")).length : 0;

  // Cells an expectation that was not met is about.
  const unmet = new Set<string>();
  for (const outcome of report?.outcomes ?? []) {
    if (!outcome.met) {
      unmet.add(`${outcome.expectation.measure}|${outcome.expectation.variant}`);
    }
  }
  const busy = props.jobs.some(
    (job) => job.path === props.selected && (job.standing === "running" || job.standing === "waiting"),
  );
  const world = detail?.protocol.kind === "world";

  return (
    <div className="screen results">
      <div className="column">
        <Running jobs={props.jobs} onCancel={props.onCancel} />
        <div className="panel grow">
          <header>Library</header>
          <div className="body">
            {library === null && <div className="dim">Reading the library…</div>}
            {library !== null && (
              <>
                <div className="total">
                  {totals.expected > 0 ? (
                    <>
                      <b>
                        {totals.met} of {totals.expected}
                      </b>
                      <div className="dim">expectations met in the last run of each</div>
                      <Ticks met={totals.met} expected={totals.expected} />
                    </>
                  ) : (
                    <div className="dim">Nothing has been run yet.</div>
                  )}
                </div>
                {library.experiments.map((entry) => (
                  <Entry
                    key={entry.path}
                    entry={entry}
                    on={entry.path === props.selected}
                    onClick={() => {
                      setPicked(null);
                      props.onSelect(entry.path);
                    }}
                  />
                ))}
                {library.screens.length > 0 && (
                  <div className="label" style={{ margin: "14px 10px 6px" }}>
                    Screens
                  </div>
                )}
                {library.screens.map((screen) => (
                  <div key={screen.path} className="entry" style={{ cursor: "default" }}>
                    <div className="name">
                      <span>{screen.name ?? screen.path.split("/").pop()}</span>
                    </div>
                    {screen.error ? (
                      <div className="error">{screen.error}</div>
                    ) : (
                      <>
                        <div className="facts">
                          ranked by {screen.measure}
                          {screen.on ? ` · from ${screen.on}` : ""} · {screen.seeds} seeds
                          {screen.last ? ` · run ${duration(screen.last.meta.took)}` : " · not run"}
                        </div>
                        <div className="row" style={{ marginTop: 6 }}>
                          <button className="small" onClick={() => props.onRunScreen(screen.path)}>
                            Run the screen
                          </button>
                        </div>
                      </>
                    )}
                  </div>
                ))}
              </>
            )}
          </div>
          <div className="row" style={{ padding: 10, borderTop: "1px solid var(--line)" }}>
            <button
              disabled={!library}
              onClick={() => library?.experiments.forEach((entry) => !entry.error && props.onRun(entry.path))}
            >
              Run all
            </button>
          </div>
        </div>
      </div>

      <div className="column scroll">
        {detail === null ? (
          <div className="panel grow">
            <div className="empty">Pick an experiment from the library.</div>
          </div>
        ) : (
          <>
            <div className="panel">
              <div className="body">
                <div className="title">
                  <h1>{detail.experiment.name}</h1>
                  <span className="mono dimmer selectable">{detail.path.split("/").slice(-2).join("/")}</span>
                  <div className="spacer" />
                  <button
                    disabled={!report}
                    onClick={() =>
                      props.onPlay(
                        (report?.arms ?? []).slice(0, 3).map((arm) => arm.name),
                        0,
                      )
                    }
                  >
                    Play the arms side by side
                  </button>
                </div>
                <div className="row" style={{ margin: "10px 0" }}>
                  <button className="primary" disabled={busy} onClick={() => props.onRun(detail.path)}>
                    ▶ Run · {detail.experiment.seeds} seeds
                  </button>
                  {detail.last && (
                    <span className="mono dim">
                      last run: {detail.last.meta.flies} flies in {duration(detail.last.meta.took)} ·{" "}
                      {(detail.last.meta.fly_seconds / Math.max(detail.last.meta.took, 1e-9)).toFixed(1)}{" "}
                      fly-seconds per second
                    </span>
                  )}
                </div>
                <div className="dim selectable" style={{ maxWidth: 820 }}>
                  {detail.experiment.about}
                </div>
                <div className="chips" style={{ marginTop: 10 }}>
                  {detail.experiment.source && <span className="chip">source · {detail.experiment.source}</span>}
                  <span className="chip">base · {detail.experiment.base.join(", ") || "the published model"}</span>
                  <span className="chip">
                    protocol ·{" "}
                    {world
                      ? `world, ${detail.protocol.scenario}, ${detail.protocol.seconds} s`
                      : `brain alone, ${detail.protocol.seconds} s`}
                  </span>
                  {detail.protocol.window && (
                    <span className="chip">
                      measured over · {detail.protocol.window[0]} to {detail.protocol.window[1]} s
                    </span>
                  )}
                  <span className="chip">reads · {reads.length} groups</span>
                </div>
              </div>
            </div>

            <div className="panel">
              <header>
                Arms: each is one hypothesis, written before it is run
                <span className="note">name · starts from · what it changes</span>
              </header>
              <div className="body">
                <table className="arms">
                  <tbody>
                    {detail.arms.map((arm) => (
                      <tr key={arm.name}>
                        <td className="name">{arm.name}</td>
                        <td className="mono dimmer">
                          {arm.extends
                            ?.filter((name) => !detail.experiment.base.includes(name))
                            .join(", ") || (arm.name === "intact" ? "" : "intact")}
                        </td>
                        <td>
                          <div className="chips">
                            {arm.changes.length === 0 && <span className="chip">the base, nothing else</span>}
                            {arm.changes.map((change) => (
                              <span
                                key={change}
                                className={`chip ${/^(sense held|held at)/.test(change) ? "violet" : ""}`}
                                title={change}
                              >
                                {plain(change).length > 78 ? `${plain(change).slice(0, 76)}…` : plain(change)}
                              </span>
                            ))}
                          </div>
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            </div>

            <div className="panel">
              <header>
                {report
                  ? `Results: mean ± sd, and one dot for each of ${report.seeds} flies`
                  : "Results"}
                {report && commands > 0 && reads.length > 0 && (
                  <button className="small" onClick={() => setEvery((on) => !on)}>
                    {every ? "Readings only" : `Every measure (+${commands} commands)`}
                  </button>
                )}
              </header>
              <div className="body">
                {!report && (
                  <div className="dim">
                    This experiment has not been run. Running it simulates {detail.arms.length} arms ×{" "}
                    {detail.experiment.seeds} seeds.
                  </div>
                )}
                {report && (
                  <table className="measures">
                    <thead>
                      <tr>
                        <th>Measure</th>
                        {report.arms.map((arm) => (
                          <th key={arm.name}>{arm.name}</th>
                        ))}
                      </tr>
                    </thead>
                    <tbody>
                      {names.map((name) => {
                        const values = report.arms.flatMap((arm) => arm.runs.map((run) => run[name]));
                        const low = Math.min(...values);
                        const high = Math.max(...values);
                        return (
                          <tr key={name}>
                            <td title={name}>
                              {measureLabel(name)}
                              {name.startsWith("act:") && <span className="dimmer"> command</span>}
                            </td>
                            {report.arms.map((arm) => {
                              const summary = arm.measures[name];
                              return (
                                <td key={arm.name} className={unmet.has(`${name}|${arm.name}`) ? "rose" : ""}>
                                  {number(summary.mean)}
                                  {summary.spread !== 0 && <span className="sd"> ± {number(summary.spread)}</span>}
                                  <div className="dots">
                                    {arm.runs.map((run, seed) => (
                                      <i
                                        key={seed}
                                        title={`seed ${seed}: ${number(run[name])}`}
                                        className={
                                          picked && picked.arm === arm.name && picked.seed === seed ? "picked" : ""
                                        }
                                        style={{
                                          left: `${high > low ? 4 + (92 * (run[name] - low)) / (high - low) : 50}%`,
                                        }}
                                        onClick={() => setPicked({ arm: arm.name, seed, measure: name })}
                                      />
                                    ))}
                                  </div>
                                </td>
                              );
                            })}
                          </tr>
                        );
                      })}
                    </tbody>
                  </table>
                )}
              </div>
            </div>

            {report && (
              <div className="panel">
                <header>
                  One fly
                  <span className="note">click a dot in the table to pick a fly</span>
                </header>
                <div className="body">
                  {picked === null ? (
                    <div className="dim">
                      Nothing is stored for each fly but its seed and its inputs. Picking a dot simulates
                      that fly again, exactly as it ran.
                    </div>
                  ) : (
                    <div className="row" style={{ flexWrap: "wrap" }}>
                      <span className="chip">arm · {picked.arm}</span>
                      <span className="chip">
                        seed {picked.seed} of {report.seeds}
                      </span>
                      <span className="chip">
                        {measureLabel(picked.measure)} ·{" "}
                        {number(report.arms.find((arm) => arm.name === picked.arm)?.runs[picked.seed][picked.measure] ?? NaN)}
                      </span>
                      <div className="spacer" />
                      <button className="primary" onClick={() => props.onPlay([picked.arm], picked.seed)}>
                        ▶ Play this fly
                      </button>
                      {picked.arm !== "intact" && (
                        <button onClick={() => props.onPlay(["intact", picked.arm], picked.seed)}>
                          Play it beside intact
                        </button>
                      )}
                    </div>
                  )}
                </div>
              </div>
            )}
          </>
        )}
      </div>

      <div className="column">
        <div className="panel grow">
          <header>
            Expectations
            {report && report.outcomes.length > 0 && (
              <span className="note">
                {report.outcomes.filter((outcome) => outcome.met).length} of {report.outcomes.length} met
              </span>
            )}
          </header>
          <div className="body">
            <Expectations detail={detail} />
          </div>
        </div>
      </div>
    </div>
  );
}

export function Expectations(props: { detail: ExperimentDetail | null }) {
  const { detail } = props;
  if (!detail) return null;
  const report = detail.report;
  if (!report) {
    if (detail.experiment.expect.length === 0) {
      return <div className="dim">This experiment states no expectation.</div>;
    }
    return (
      <>
        {detail.experiment.expect.map((expectation, index) => (
          <div key={index} className="expectation">
            <div className="mark" style={{ borderColor: "var(--line-strong)", color: "var(--text-3)" }}>
              ?
            </div>
            <div>
              <div>
                <b className="mono">{measureLabel(expectation.measure)}</b>{" "}
                <span className="dim">{claim(expectation)}</span>
              </div>
              <div className="why selectable">
                {expectation.in_fly} <span className="dimmer">{expectation.source}</span>
              </div>
            </div>
          </div>
        ))}
      </>
    );
  }
  if (report.outcomes.length === 0) {
    return <div className="dim">This experiment states no expectation.</div>;
  }
  return (
    <>
      <div className="dimmer" style={{ marginBottom: 8, fontSize: 11 }}>
        judged over {report.seeds} seeds, against twice the standard error
      </div>
      {report.outcomes.map((outcome, index) => {
        const expectation = outcome.expectation;
        const compared = expectation.is !== "above" && expectation.is !== "below";
        return (
          <div key={index} className={`expectation ${outcome.met ? "" : "not"}`}>
            <div className="mark">{outcome.met ? "✓" : "◇"}</div>
            <div>
              <div>
                <b className="mono">{measureLabel(expectation.measure)}</b>{" "}
                <span className="dim">{claim(expectation)}</span>
              </div>
              <div className="found">
                {number(outcome.found)}
                {compared && ` against ${number(outcome.against)}`}
                {outcome.noise > 0 && ` · noise ${number(outcome.noise)}`}
                {"  "}
                {outcome.met ? "met" : "not met: a finding"}
              </div>
              <div className="why selectable">
                {expectation.in_fly} <span className="dimmer">{expectation.source}</span>
              </div>
            </div>
          </div>
        );
      })}
    </>
  );
}

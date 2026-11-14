// Experiment, Playback: chosen flies of an experiment simulated again and played
// side by side, one view for each arm, on one clock.

import { useCallback, useEffect, useMemo, useRef, useState } from "react";

import { backend } from "../backend";
import { Traces } from "../components/Traces";
import { Transport } from "../components/Transport";
import { Viewport, type CameraMode } from "../components/Viewport";
import { ARM_COLOURS, change as plain, measureLabel, number } from "../format";
import type { ExperimentDetail, Film } from "../types";
import { Expectations } from "./Results";

const MOST = 4;

export function Playback(props: {
  detail: ExperimentDetail | null;
  arms: string[];
  seed: number;
  onArms: (arms: string[]) => void;
  onSeed: (seed: number) => void;
  onFail: (error: unknown) => void;
  /** Where the clock starts the first time flies are shown: for a screenshot. */
  startAt?: number;
}) {
  const { detail, onFail } = props;
  const report = detail?.report ?? null;
  const [films, setFilms] = useState<Record<string, Film>>({});
  const [loading, setLoading] = useState(false);
  const [playing, setPlaying] = useState(false);
  const [speed, setSpeed] = useState(1);
  const [camera, setCamera] = useState<CameraMode>("follow");
  const clock = useRef(0);
  const first = useRef(true);

  // The arms to show: the ones asked for that the report has, or its first few.
  // Keyed by the names themselves, so that reading the same report again does
  // not look like a new choice of flies.
  const key = report?.arms.map((arm) => arm.name).join("\n") ?? "";
  const names = useMemo(() => (key === "" ? [] : key.split("\n")), [key]);
  const arms = useMemo(() => {
    const wanted = props.arms.filter((name) => names.includes(name));
    return (wanted.length > 0 ? wanted : names.slice(0, 3)).slice(0, MOST);
    // By value, for the same reason.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [props.arms.join("\n"), names]);
  const seed = report ? Math.min(props.seed, report.seeds - 1) : 0;
  const path = detail?.path ?? null;

  // Each fly shown is simulated again by the backend.
  useEffect(() => {
    if (path === null || arms.length === 0) return;
    let stale = false;
    setLoading(true);
    setPlaying(false);
    clock.current = first.current ? (props.startAt ?? 0) : 0;
    Promise.all(arms.map((arm) => backend.film(path, arm, seed)))
      .then((found) => {
        if (stale) return;
        setFilms(Object.fromEntries(found.map((film) => [film.arm, film])));
        first.current = false;
        setLoading(false);
      })
      .catch((error) => {
        if (stale) return;
        setLoading(false);
        onFail(error);
      });
    return () => {
      stale = true;
    };
    // Where the clock starts is read once, when the screen first shows flies.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [path, arms, seed, onFail]);

  const shown = useMemo(
    () =>
      arms
        .filter((arm) => films[arm] && films[arm].seed === seed)
        .map((arm) => ({ film: films[arm], colour: ARM_COLOURS[names.indexOf(arm) % ARM_COLOURS.length] })),
    [arms, films, names, seed],
  );
  const seconds = shown.length > 0 ? Math.max(...shown.map(({ film }) => film.seconds)) : 0;
  const tickMs = shown[0]?.film.tick_ms ?? 20;

  // The one clock every view reads.
  useEffect(() => {
    if (!playing) return;
    let before = performance.now();
    let handle = 0;
    const step = (now: number) => {
      clock.current += ((now - before) / 1000) * speed;
      before = now;
      if (clock.current >= seconds) {
        clock.current = seconds;
        setPlaying(false);
        return;
      }
      handle = requestAnimationFrame(step);
    };
    handle = requestAnimationFrame(step);
    return () => cancelAnimationFrame(handle);
  }, [playing, speed, seconds]);

  const seek = useCallback((time: number) => {
    clock.current = time;
  }, []);

  if (detail === null) {
    return (
      <div className="screen">
        <div className="panel">
          <div className="empty">Pick an experiment under Results.</div>
        </div>
      </div>
    );
  }
  if (report === null) {
    return (
      <div className="screen">
        <div className="panel">
          <div className="empty">
            {detail.experiment.name} has not been run. Run it under Results, then play its flies here.
          </div>
        </div>
      </div>
    );
  }

  const world = detail.protocol.kind === "world";
  const window_ = shown[0]?.film.scenario?.window ?? detail.protocol.window ?? null;
  const marks = shown[0]?.film.marks ?? [];
  // A fly simulated again must be the fly the report counted.
  const same = shown.every(({ film }) => {
    const run = report.arms.find((arm) => arm.name === film.arm)?.runs[film.seed];
    return run !== undefined && Object.entries(run).every(([name, value]) => film.measures[name] === value);
  });
  const reads = Object.keys(detail.experiment.read);
  const primary = shown[0]?.film.scenario?.primary;
  const facts = [...(primary ? [primary] : []), ...reads].slice(0, 3);
  const met = report.outcomes.filter((outcome) => outcome.met).length;

  const toggle = (arm: string) => {
    const next = arms.includes(arm) ? arms.filter((name) => name !== arm) : [...arms, arm].slice(-MOST);
    if (next.length > 0) props.onArms(names.filter((name) => next.includes(name)));
  };

  return (
    <>
      <div className="screen playback">
        <div className="column">
          <div className="panel">
            <div className="body">
              <div className="title">
                <h1>{detail.experiment.name}</h1>
                <span className="dim">each fly is simulated again from its seed</span>
                <div className="spacer" />
                {world && (
                  <div className="switch">
                    <span className={camera === "follow" ? "on" : ""} onClick={() => setCamera("follow")}>
                      Follow
                    </span>
                    <span className={camera === "top" ? "on" : ""} onClick={() => setCamera("top")}>
                      Top
                    </span>
                  </div>
                )}
              </div>
              <div className="chips" style={{ marginTop: 10 }}>
                <span className="chip">base {detail.experiment.base.join(", ") || "published"}</span>
                {world && <span className="chip">world · {detail.protocol.scenario}</span>}
                <span className="chip">{seconds} s</span>
                <span className="dim">fly shown, by seed</span>
                <div className="switch">
                  {Array.from({ length: report.seeds }, (_, index) => (
                    <span key={index} className={index === seed ? "on" : ""} onClick={() => props.onSeed(index)}>
                      {index}
                    </span>
                  ))}
                </div>
                {report.outcomes.length > 0 && (
                  <span className={`chip ${met === report.outcomes.length ? "accent" : "rose"}`}>
                    {met} of {report.outcomes.length} expectations met
                  </span>
                )}
              </div>
              <div className="chips" style={{ marginTop: 8 }}>
                <span className="dim">arms shown</span>
                {names.map((name, index) => (
                  <span
                    key={name}
                    className="chip"
                    style={{
                      cursor: "pointer",
                      color: arms.includes(name) ? "var(--text)" : "var(--text-3)",
                      borderColor: arms.includes(name) ? ARM_COLOURS[index % ARM_COLOURS.length] : "var(--line)",
                    }}
                    onClick={() => toggle(name)}
                  >
                    <i className="swatch" style={{ margin: 0, background: ARM_COLOURS[index % ARM_COLOURS.length], opacity: arms.includes(name) ? 1 : 0.3 }} />
                    {name}
                  </span>
                ))}
              </div>
            </div>
          </div>

          {world && (
            <div className="views">
              {arms.map((arm) => {
                const film = films[arm]?.seed === seed ? films[arm] : undefined;
                const colour = ARM_COLOURS[names.indexOf(arm) % ARM_COLOURS.length];
                const summary = report.arms.find((one) => one.name === arm);
                return (
                  <div key={arm} className="panel view">
                    <header style={{ textTransform: "none", letterSpacing: 0, fontSize: 13, color: "var(--text)" }}>
                      <span>
                        <i className="swatch" style={{ background: colour }} />
                        {arm}
                      </span>
                      <span className="chip" title={summary?.changes.join("\n")}>
                        {summary && summary.changes.length > 0
                          ? plain(summary.changes[0]).slice(0, 30) + (summary.changes.length > 1 ? ` +${summary.changes.length - 1}` : "")
                          : "the base, nothing else"}
                      </span>
                    </header>
                    <div className="stage">
                      {film ? (
                        <Viewport film={film} colour={colour} clock={clock} camera={camera} />
                      ) : (
                        <div className="empty">{loading ? "Simulating this fly again…" : ""}</div>
                      )}
                      <div className="over">1 square = 5 mm</div>
                    </div>
                    <div className="facts">
                      {facts.map((name) => (
                        <div key={name} className="fact">
                          <div className="label">{measureLabel(name)}</div>
                          <b>{film ? number(film.measures[name] ?? NaN) : "–"}</b>
                          {summary?.measures[name] && (
                            <span className="mono dimmer">
                              {" "}
                              arm {number(summary.measures[name].mean)} ± {number(summary.measures[name].spread)}
                            </span>
                          )}
                        </div>
                      ))}
                    </div>
                  </div>
                );
              })}
            </div>
          )}

          <div className="panel grow traces">
            <header>
              Traces of the flies shown
              <span className="note">
                {shown.map(({ film, colour }) => (
                  <span key={film.arm} style={{ marginLeft: 12 }}>
                    <i className="swatch" style={{ background: colour, height: 2, width: 14, marginRight: 5, verticalAlign: "middle" }} />
                    {film.arm}
                  </span>
                ))}
              </span>
            </header>
            <div className="body" style={{ flex: 1, overflow: "hidden" }}>
              {shown.length > 0 ? (
                <Traces shown={shown} clock={clock} window={window_} onSeek={seek} />
              ) : (
                <div className="empty">{loading ? "Simulating these flies again…" : "No fly to show."}</div>
              )}
              {!world && shown.length > 0 && (
                <div className="dimmer" style={{ position: "absolute" }}>
                  The brain alone: there is no world to draw.
                </div>
              )}
            </div>
          </div>
        </div>

        <div className="column">
          <div className="panel" style={{ maxHeight: "48%" }}>
            <header>
              Expectations
              <span className="note">of the whole run, not of these flies</span>
            </header>
            <div className="body">
              <Expectations detail={detail} />
            </div>
          </div>
          <div className="panel grow">
            <header>
              Measures
              <span className="note">this fly · arm mean ± sd</span>
            </header>
            <div className="body">
              <table className="measures">
                <thead>
                  <tr>
                    <th />
                    {shown.map(({ film, colour }) => (
                      <th key={film.arm}>
                        <i className="swatch" style={{ background: colour }} />
                        {film.arm}
                      </th>
                    ))}
                  </tr>
                </thead>
                <tbody>
                  {Object.keys(shown[0]?.film.measures ?? {})
                    .filter((name) => shown.some(({ film }) => film.measures[name] !== 0))
                    .sort((a, b) => Number(a.startsWith("act:")) - Number(b.startsWith("act:")) || a.localeCompare(b))
                    .map((name) => (
                      <tr key={name}>
                        <td title={name}>{measureLabel(name)}</td>
                        {shown.map(({ film }) => {
                          const summary = report.arms.find((arm) => arm.name === film.arm)?.measures[name];
                          return (
                            <td key={film.arm}>
                              {number(film.measures[name] ?? NaN)}
                              {summary && (
                                <div className="sd">
                                  {number(summary.mean)} ± {number(summary.spread)}
                                </div>
                              )}
                            </td>
                          );
                        })}
                      </tr>
                    ))}
                </tbody>
              </table>
            </div>
          </div>
        </div>
      </div>
      <Transport
        clock={clock}
        seconds={seconds}
        tickMs={tickMs}
        playing={playing}
        speed={speed}
        marks={marks}
        window={window_}
        note={
          shown.length === 0
            ? null
            : same
              ? { text: "✓ each fly is the one the report counted", good: true }
              : { text: "these flies differ from the report: run it again", good: false }
        }
        onPlaying={setPlaying}
        onSpeed={setSpeed}
        onSeek={seek}
      />
    </>
  );
}

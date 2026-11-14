// Simulate: one fly, running now, in its world. The simulation runs in the
// backend on a thread of its own; this screen fetches its latest snapshot every
// frame and its description when that changes, and sends what the user does as
// requests that take effect between two ticks.

import { useCallback, useEffect, useMemo, useRef, useState } from "react";

import { backend } from "../backend";
import { LiveViewport, type LiveCamera } from "../components/LiveViewport";
import { decode, header } from "../snapshot";
import type { Act, LiveThing, Pace, ScenarioEntry, SessionInfo, WatchSpec } from "../types";
import {
  Commands,
  Eyes,
  LiveTransport,
  NotTheFly,
  Senses,
  SessionLog,
  Watched,
  type LiveFeed,
} from "./SimulatePanels";

export interface KeptSimulation {
  scenario: string | null;
  simSeed: number;
  camera: LiveCamera;
  watch: WatchSpec[];
  /** Only from the address, for a test or a screenshot: ticks to make on opening. */
  steps?: number;
}

/** The groups watched the first time: neurons this project's experiments read. */
export const FIRST_WATCH: WatchSpec[] = [
  { name: "Leg sugar", selector: { type: ["LgLG3", "LgLG4", "LgAG2"] } },
  { name: "AN01B004", selector: { type: ["AN01B004"] } },
  { name: "DNg103", selector: { type: ["DNg103"] } },
  { name: "MN9", selector: { type: ["MN9"] } },
  { name: "Giant Fiber", selector: { type: ["DNp01"] } },
];

type Tool = "food" | "drop" | "post" | "loom";

const TOOLS: { tool: Tool | null; label: string; glyph: string; about: string }[] = [
  { tool: "food", label: "Food", glyph: "◍", about: "A patch of sugar on the floor, 4 mm across, 1 µl" },
  { tool: "drop", label: "Drop", glyph: "●", about: "A drop of sugar, 0.2 µl" },
  { tool: "post", label: "Post", glyph: "▮", about: "A dark post, 2 mm wide and 6 mm high" },
  { tool: "loom", label: "Loom", glyph: "◉", about: "A dark ball that comes at the fly at 100 mm/s from where you click" },
  { tool: null, label: "Odour", glyph: "≈", about: "Not built yet" },
  { tool: null, label: "Light", glyph: "✳", about: "Not built yet" },
  { tool: null, label: "Wind", glyph: "⇶", about: "Not built yet" },
  { tool: null, label: "Fly", glyph: "✣", about: "Not built yet: a fly cannot be added to a running world" },
];

const empty = (): LiveFeed => ({ info: null, snap: null, now: null, live: null, history: {} });

function formOf(thing: LiveThing): string {
  if ("patch" in thing.form) return `patch · r ${thing.form.patch.radius} mm`;
  if ("sphere" in thing.form) return `ball · r ${thing.form.sphere.radius} mm`;
  return `post · r ${thing.form.cylinder.radius} mm`;
}

export function Simulate(props: {
  kept: KeptSimulation;
  onKeep: (part: Partial<KeptSimulation>) => void;
  onFail: (error: unknown) => void;
  onInfo: (info: SessionInfo | null) => void;
}) {
  const { kept, onKeep, onFail, onInfo } = props;
  const feed = useRef<LiveFeed>(empty());
  const [info, setInfo] = useState<SessionInfo | null>(null);
  const [scenarios, setScenarios] = useState<ScenarioEntry[]>([]);
  const [opening, setOpening] = useState<string | null>(null);
  const [opened, setOpened] = useState(0);
  const [tool, setTool] = useState<Tool | null>(null);
  const [selected, setSelected] = useState<string | null>(null);
  const [tab, setTab] = useState<"brain" | "log">("log");
  const [pace, setPace] = useState<Pace>({ times: 1 });
  const [saving, setSaving] = useState<string | null>(null);
  const [saved, setSaved] = useState<{ run: string; verdict: string | null } | null>(null);
  const [status, setStatus] = useState("");
  // The tick being looked back at, or null when what is shown is now.
  const [looking, setLooking] = useState<number | null>(null);
  const look = useRef<number | null>(null);
  const [toast, setToast] = useState<string | null>(null);
  const say = useCallback((text: string) => setToast(text), []);
  useEffect(() => {
    if (toast === null) return;
    const timer = window.setTimeout(() => setToast(null), 3200);
    return () => window.clearTimeout(timer);
  }, [toast]);
  const lookAt = useCallback((tick: number | null) => {
    look.current = tick;
    setLooking(tick);
  }, []);

  const adopt = useCallback(
    (found: SessionInfo | null) => {
      feed.current.now = found;
      feed.current.info = found;
      setInfo(found);
      onInfo(found);
    },
    [onInfo],
  );

  const open = useCallback(
    (path: string, seed: number, steps?: number) => {
      setOpening(path);
      setSaved(null);
      setSelected(null);
      setTool(null);
      lookAt(null);
      backend
        .openSession(path, seed, kept.watch)
        .then((found) => {
          feed.current = empty();
          adopt(found);
          setOpened((count) => count + 1);
          onKeep({ scenario: path, simSeed: seed });
          if (steps) return backend.step(steps);
        })
        .catch(onFail)
        .finally(() => setOpening(null));
    },
    [adopt, kept.watch, lookAt, onFail, onKeep],
  );

  // On arriving: the simulation that is open, or the scenario last open, or
  // the first there is.
  const arrived = useRef(false);
  useEffect(() => {
    if (arrived.current) return;
    arrived.current = true;
    Promise.all([backend.scenarios(), backend.session()])
      .then(([list, session]) => {
        setScenarios(list);
        if (session && kept.steps === undefined) {
          adopt(session);
          setOpened((count) => count + 1);
          return;
        }
        const usable = list.filter((entry) => entry.error === undefined);
        const first =
          usable.find((entry) => entry.path === kept.scenario) ??
          usable.find((entry) => entry.name === "feed") ??
          usable[0];
        if (first) open(first.path, kept.simSeed, kept.steps);
      })
      .catch(onFail);
  }, [adopt, kept, onFail, open]);

  // The snapshot every frame; the description when the snapshot says it has
  // changed, and twice a second for the log and the scores.
  useEffect(() => {
    let stop = false;
    let busy = false;
    let asking = false;
    let asked = 0;
    let failed = 0;
    let lastTick = -1;
    // The tick being looked back at whose snapshot is in hand.
    let shown = -1;
    const describe = () => {
      if (asking) return;
      asking = true;
      asked = performance.now();
      backend
        .session()
        .then((found) => {
          if (!stop && found) {
            feed.current.now = found;
            if (look.current === null) feed.current.info = found;
            setInfo(found);
          }
        })
        .catch(() => undefined)
        .finally(() => {
          asking = false;
        });
    };
    const loop = async () => {
      if (stop) return;
      requestAnimationFrame(loop);
      if (busy || performance.now() < failed) return;
      busy = true;
      try {
        const back = look.current;
        const known = feed.current.now;
        if (back !== null && known) {
          // Looking back: the snapshot of that tick, read with the things and
          // gauges there were then. The simulation stays where it is.
          if (performance.now() - asked > 500) describe();
          if (shown !== back) {
            const bytes = await backend.snapshot(back);
            const era = [...known.eras].reverse().find((one) => one.from <= back);
            if (bytes && era && !stop) {
              const snap = decode(bytes, era.sections);
              feed.current.info = {
                ...known,
                structure: snap.structure,
                things: era.things,
                gauges: era.gauges,
                snapshot: { ...known.snapshot, sections: era.sections },
              };
              feed.current.snap = snap;
              shown = back;
            }
          }
          return;
        }
        const bytes = await backend.snapshot();
        if (bytes && !stop) {
          const head = header(bytes);
          if (!known || head.structure !== known.structure || performance.now() - asked > 500) describe();
          if (known) {
            const snap = decode(bytes, known.snapshot.sections);
            if (snap.tick !== lastTick && snap.structure === known.structure) {
              known.gauges.forEach((gauge, index) => {
                if (gauge.slot !== null) return;
                const points = (feed.current.history[gauge.name] ??= []);
                if (points.length > 0 && points[points.length - 1][0] >= snap.tick) return;
                points.push([snap.tick, snap.values.gauges[index * 3], snap.values.gauges[index * 3 + 1]]);
                if (points.length > 300) points.shift();
              });
            }
            lastTick = snap.tick;
            shown = -1;
            feed.current.info = known;
            feed.current.live = snap;
            feed.current.snap = snap;
          }
        }
      } catch {
        // The backend did not answer, or the snapshot was of another shape
        // than the description in hand: try again shortly.
        failed = performance.now() + 250;
      } finally {
        busy = false;
      }
    };
    loop();
    return () => {
      stop = true;
    };
  }, [opened]);

  // Hidden means paused: a simulation nobody sees does not run on.
  useEffect(() => {
    let resume: Pace | null = null;
    const hidden = () => {
      const snap = feed.current.live;
      if (document.hidden) {
        if (snap && snap.running) {
          resume = snap.pace < 0 ? "fast" : { times: snap.pace };
          backend.pace("paused").catch(() => undefined);
        }
      } else if (resume) {
        backend.pace(resume).catch(() => undefined);
        resume = null;
      }
    };
    document.addEventListener("visibilitychange", hidden);
    return () => {
      document.removeEventListener("visibilitychange", hidden);
      backend.pace("paused").catch(() => undefined);
    };
  }, []);

  // The line under the view, five times a second.
  useEffect(() => {
    const timer = window.setInterval(() => {
      const snap = feed.current.snap;
      const flies = snap?.values.flies;
      if (!snap || !flies || flies.length < 12) return;
      const heading = ((flies[3] * 180) / Math.PI) % 360;
      setStatus(
        `x ${flies[0].toFixed(1)} · y ${flies[1].toFixed(1)} mm   heading ${heading.toFixed(0)}°   ` +
          `${flies[9].toFixed(1)} mm/s   ${flies[6] > 0.5 ? "in the air" : "on the ground"}`,
      );
    }, 200);
    return () => window.clearInterval(timer);
  }, []);

  const act = useCallback(
    (what: Act) => {
      if (look.current !== null) {
        say(`You are looking back at tick ${look.current}. Go to now to change anything.`);
        return;
      }
      backend.act(what).catch(onFail);
    },
    [onFail, say],
  );

  // Looks at a time on the timeline: one that has been simulated, or now.
  const seek = useCallback(
    (seconds: number) => {
      const now = feed.current.now;
      const live = feed.current.live;
      if (!now || !live) return;
      if (!Number.isFinite(seconds)) {
        lookAt(null);
        return;
      }
      const tick = Math.round((seconds * 1000) / now.tick_ms);
      if (tick >= live.tick) {
        if (tick > live.tick) say("Cannot go forward: that has not been simulated yet. Run the simulation to get there.");
        lookAt(null);
        return;
      }
      if (live.running) backend.pace("paused").catch(onFail);
      if (tick < now.kept[0]) say(`Ticks before ${now.kept[0]} are no longer kept.`);
      lookAt(Math.max(tick, now.kept[0]));
    },
    [lookAt, onFail, say],
  );

  const place = useCallback(
    (x: number, y: number) => {
      const things = feed.current.info?.things ?? [];
      if (tool === null) return;
      let number = 1;
      while (things.some((thing) => thing.name === `${tool}-${number}`)) number += 1;
      const name = `${tool}-${number}`;
      const at = (z: number): [number, number, number] => [x, y, z];
      if (tool === "food") {
        act({ edit: { add: { name, form: { patch: { radius: 4 } }, position: at(0), luminance: 0.6, taste: { sugar: 1 }, amount: 1 } } });
      } else if (tool === "drop") {
        act({ edit: { add: { name, form: { sphere: { radius: 0.4 } }, position: at(0.4), luminance: 0.7, taste: { sugar: 1 }, amount: 0.2 } } });
      } else if (tool === "post") {
        act({ edit: { add: { name, form: { cylinder: { radius: 1, height: 6 } }, position: at(0), luminance: 0.1, solid: true } } });
      } else {
        // A ball from where the click was, straight at where the fly is now.
        const flies = feed.current.snap?.values.flies;
        const [fx, fy] = flies ? [flies[0], flies[1]] : [0, 0];
        const far = Math.max(Math.hypot(fx - x, fy - y), 1e-6);
        act({
          edit: {
            add: {
              name,
              form: { sphere: { radius: 4 } },
              position: at(2),
              velocity: [(100 * (fx - x)) / far, (100 * (fy - y)) / far, 0],
              luminance: 0.05,
              solid: true,
            },
          },
        });
      }
      setSelected(name);
      setTool(null);
    },
    [act, tool],
  );

  const drag = useCallback(
    (name: string, x: number, y: number) => {
      const thing = feed.current.info?.things.find((one) => one.name === name);
      if (thing) act({ edit: { place: { name, position: [x, y, thing.position[2]] } } });
    },
    [act],
  );

  const run = (running: boolean) => {
    // Running goes on from now, whatever was being looked at.
    if (running) lookAt(null);
    backend.pace(running ? pace : "paused").catch(onFail);
  };
  // The pace is how fast it runs when it runs; choosing one does not start it.
  const choose = (next: Pace) => {
    setPace(next);
    if (look.current === null && feed.current.live?.running) backend.pace(next).catch(onFail);
  };
  const step = () => {
    const back = look.current;
    const live = feed.current.live;
    if (back !== null && live) {
      // One tick on through what has been simulated, up to now.
      lookAt(back + 1 >= live.tick ? null : back + 1);
      return;
    }
    backend.step(1).catch(onFail);
  };
  const watch = (name: string, selector: Record<string, string[]>) => {
    backend.watch({ name, selector }).catch(onFail);
    onKeep({ watch: [...kept.watch.filter((one) => one.name !== name), { name, selector }] });
  };
  const record = () => {
    backend
      .saveSession()
      .then((found) => setSaved({ run: found.run, verdict: null }))
      .catch(onFail);
  };
  const check = () => {
    if (!saved) return;
    setSaved({ run: saved.run, verdict: "checking…" });
    backend
      .checkRecording(saved.run)
      .then((found) => setSaved({ run: found.run, verdict: found.replays }))
      .catch((error) => {
        setSaved({ run: saved.run, verdict: null });
        onFail(error);
      });
  };

  const scene = useMemo(() => `${info?.path ?? ""}#${opened}`, [info?.path, opened]);
  const entry = scenarios.find((one) => one.path === info?.path);
  const chosen = info?.things.find((thing) => thing.name === selected) ?? null;

  if (!info) {
    return (
      <div className="screen">
        <div className="panel">
          <div className="empty">
            {opening !== null ? "Opening the scenario: building the brain…" : "No simulation is open."}
          </div>
        </div>
      </div>
    );
  }

  const standIns = info.parts.filter((part) => part.on);
  const primary = info.terms[info.scenario.primary];

  return (
    <>
      <div className="screen simulate">
        <div className="column scroll">
          <div className="panel">
            <header>Scenario</header>
            <div className="body rows">
              <select
                className="text"
                value={info.path}
                disabled={opening !== null}
                onChange={(event) => open(event.target.value, info.seed)}
              >
                {scenarios
                  .filter((one) => one.error === undefined)
                  .map((one) => (
                    <option key={one.path} value={one.path}>
                      {one.name}
                      {one.saved ? " (saved)" : ""}
                    </option>
                  ))}
                {!entry && <option value={info.path}>{info.scenario.name}</option>}
              </select>
              <div className="dim small">{info.scenario.about}</div>
              <div className="chips">
                <span className="chip">{info.scenario.seconds} s</span>
                <label className="chip">
                  seed{" "}
                  <input
                    className="seed"
                    type="number"
                    min={0}
                    defaultValue={info.seed}
                    key={`${info.path}:${info.seed}:${opened}`}
                    onKeyDown={(event) => {
                      if (event.key === "Enter") open(info.path, Math.max(0, Number(event.currentTarget.value) || 0));
                    }}
                  />
                </label>
                <span className="chip" title="The score term this scenario is about, as things stand">
                  {info.scenario.primary} {primary === undefined ? "–" : primary.toFixed(3)}
                </span>
              </div>
              <div className="row">
                <button disabled={opening !== null} onClick={() => open(info.path, info.seed)}>
                  ⏮ Restart
                </button>
                <button onClick={() => setSaving(saving === null ? "" : null)}>Save as scenario</button>
              </div>
              {saving !== null && (
                <form
                  className="switchrow"
                  onSubmit={(event) => {
                    event.preventDefault();
                    backend
                      .saveScenario(saving)
                      .then(() => backend.scenarios().then(setScenarios))
                      .then(() => setSaving(null))
                      .catch(onFail);
                  }}
                >
                  <input
                    className="text"
                    autoFocus
                    placeholder="a name for the world as it stands"
                    value={saving}
                    onChange={(event) => setSaving(event.target.value)}
                  />
                  <button className="small" type="submit" disabled={saving.trim() === ""}>
                    Save
                  </button>
                </form>
              )}
              {opening !== null && <div className="dim small">Opening: building the brain…</div>}
              {info.error && <div className="error small">Stopped: {info.error}</div>}
            </div>
          </div>

          <div className="panel">
            <header>In the world</header>
            <div className="body rows">
              <div className="thing">
                <span>Arena</span>
                <span className="mono dimmer">radius {info.arena.radius} mm</span>
              </div>
              {info.things.map((thing) => (
                <div
                  key={thing.name}
                  className={`thing pick ${thing.name === selected ? "on" : ""}`}
                  onClick={() => setSelected(thing.name === selected ? null : thing.name)}
                >
                  <span>{thing.name}</span>
                  <span className="mono dimmer">
                    {formOf(thing)}
                    {Object.entries(thing.taste).map(([taste, level]) => ` · ${taste} ${level}`)}
                  </span>
                </div>
              ))}
              <div className="thing">
                <span>{info.flies === 1 ? "Fly 1" : `${info.flies} flies`}</span>
                <span className="mono dimmer">MaleCNS · {info.base.join(", ") || "published"}</span>
              </div>
              {chosen && (
                <div className="facts mono small">
                  <div>
                    <span className="dimmer">position </span>
                    {chosen.position.map((value) => value.toFixed(1)).join(", ")}
                  </div>
                  <div>
                    <span className="dimmer">amount </span>
                    {chosen.amount === null ? "does not run out" : `${chosen.amount.toFixed(3)} µl`}
                    <span className="dimmer"> luminance </span>
                    {chosen.luminance}
                    {chosen.solid && <span className="dimmer"> solid</span>}
                  </div>
                  {Object.keys(chosen.odour).length > 0 && (
                    <div>
                      <span className="dimmer">odour </span>
                      {Object.entries(chosen.odour)
                        .map(([name, level]) => `${name} ${level}`)
                        .join(", ")}
                    </div>
                  )}
                  <div className="row" style={{ marginTop: 4 }}>
                    <button
                      className="small"
                      onClick={() => {
                        act({ edit: { remove: chosen.name } });
                        setSelected(null);
                      }}
                    >
                      Take out
                    </button>
                    <span className="dimmer">drag it in the view to move it</span>
                  </div>
                </div>
              )}
            </div>
          </div>

          <div className="panel">
            <header>Place</header>
            <div className="body">
              <div className="tools">
                {TOOLS.map((one) => (
                  <div
                    key={one.label}
                    title={one.about}
                    className={`tool ${one.tool === null ? "off" : ""} ${one.tool !== null && one.tool === tool ? "on" : ""}`}
                    onClick={() => one.tool !== null && setTool(tool === one.tool ? null : one.tool)}
                  >
                    <b>{one.glyph}</b>
                    {one.label}
                  </div>
                ))}
              </div>
              <div className="dim small" style={{ marginTop: 8 }}>
                {tool === null
                  ? "Choose what to place, then click the floor. It takes effect at the next tick and is written to the recording."
                  : TOOLS.find((one) => one.tool === tool)?.about}
              </div>
            </div>
          </div>

          <div className="panel grow" style={{ minHeight: 150 }}>
            <header>
              <div className="switch">
                <span className={tab === "brain" ? "on" : ""} onClick={() => setTab("brain")}>
                  Brain
                </span>
                <span className={tab === "log" ? "on" : ""} onClick={() => setTab("log")}>
                  Session log
                </span>
              </div>
            </header>
            <div className="body">
              {tab === "log" ? (
                <SessionLog log={info.log} />
              ) : (
                <div className="dim small">The soma cloud is not built yet.</div>
              )}
            </div>
          </div>
        </div>

        <div className="column">
          <div className="panel grow stagepanel">
            <LiveViewport
              feed={feed}
              scene={scene}
              camera={kept.camera}
              selected={selected}
              placing={tool !== null}
              onFloor={place}
              onPick={setSelected}
              onDrag={drag}
            />
            {looking !== null && <div className="lookingback">looking back · tick {looking}</div>}
            <div className="over top">
              <div className="switch">
                {(["follow", "orbit", "top"] as const).map((camera) => (
                  <span key={camera} className={kept.camera === camera ? "on" : ""} onClick={() => onKeep({ camera })}>
                    {camera[0].toUpperCase() + camera.slice(1)}
                  </span>
                ))}
                <span className="off" title="Not built yet">
                  Through the eyes
                </span>
              </div>
              <div className="moving">
                <span className="dim">Moving the body:</span>
                <span className="chip">brain</span>
                {standIns.map((part) => (
                  <span key={part.name} className="chip hatch">
                    {part.name}
                    {part.value !== null ? ` ${part.value}` : ""} {part.stand_in ? "stand-in" : "supplied"}
                  </span>
                ))}
                {Object.entries(info.inputs).map(([name, value]) => (
                  <span key={name} className="chip violet">
                    {name} {value}
                  </span>
                ))}
                {info.tether !== "free" && <span className="chip hatch">tethered: {info.tether}</span>}
              </div>
            </div>
            <div className="over bottom mono">
              <span>{status}</span>
              <span className="dimmer">
                {kept.camera === "orbit" ? "drag turns · " : ""}⌘-drag slides · scroll zooms · double-click centres · 5 mm lines
              </span>
            </div>
          </div>
          <div className="lower">
            <Eyes feed={feed} />
            <Watched feed={feed} onWatch={watch} />
          </div>
        </div>

        <div className="column scroll">
          <Commands feed={feed} />
          <Senses feed={feed} />
          <NotTheFly info={info} onAct={act} />
        </div>
      </div>
      {toast !== null && (
        <div className="toast" onClick={() => setToast(null)}>
          {toast}
        </div>
      )}
      <LiveTransport
        feed={feed}
        pace={pace}
        onPace={choose}
        onRun={run}
        onStep={step}
        onRestart={() => open(info.path, info.seed)}
        onSeek={seek}
        looking={looking}
        recording={
          saved === null ? (
            <button title="Save everything done so far, to make this run again" onClick={record}>
              <i className="dot" /> Save recording
            </button>
          ) : saved.verdict === null ? (
            <button title={saved.run} onClick={check}>
              Saved · check it replays
            </button>
          ) : (
            <span
              className={`chip ${saved.verdict === "exact" ? "accent" : saved.verdict === "checking…" ? "" : "rose"}`}
              title={saved.run}
              onClick={() => saved.verdict !== "checking…" && setSaved(null)}
            >
              {saved.verdict === "exact" ? "replays exactly: every hash matched" : saved.verdict}
            </span>
          )
        }
      />
    </>
  );
}

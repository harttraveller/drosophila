// The panels of Simulate. Each reads the live simulation's description and its
// latest snapshot and shows what the core computed; none of them works anything
// out about the fly. They follow the snapshot ten times a second, which is
// often enough for numbers to be read.

import { useEffect, useRef, useState } from "react";

import type { Feed } from "../components/LiveViewport";
import type { Snapshot } from "../snapshot";
import type { Act, Gauge, LogLine, Pace, Preset, SessionInfo } from "../types";

/** `info` and `snap` are what is shown: the simulation as it is now, or an
 * earlier tick of it that is being looked back at. */
export interface LiveFeed extends Feed {
  /** The simulation as it is now: its description and its latest snapshot. */
  now: SessionInfo | null;
  live: Snapshot | null;
  /** For each watched group: the tick, and its left and right rates then, for the last ticks seen. */
  history: Record<string, [number, number, number][]>;
}

export type FeedRef = { current: LiveFeed };

/** Draws again every so many milliseconds. */
function useBeat(ms: number): number {
  const [beat, setBeat] = useState(0);
  useEffect(() => {
    const timer = window.setInterval(() => setBeat((before) => before + 1), ms);
    return () => window.clearInterval(timer);
  }, [ms]);
  return beat;
}

/** The snapshot, if it was made under the description in hand. */
function current(feed: LiveFeed): Snapshot | null {
  return feed.snap !== null && feed.info !== null && feed.snap.structure === feed.info.structure
    ? feed.snap
    : null;
}

const fixed = (value: number, digits = 2) => (Object.is(value, -0) ? 0 : value).toFixed(digits);

/** The rates of one gauge as the text "L 6.0 R 5.1", for the sides it has neurons on. */
function Rates(props: { gauge: Gauge; rates: Float32Array | null; index: number }) {
  const { gauge, rates, index } = props;
  const sides: [string, string][] = [
    ["L", "var(--left)"],
    ["R", "var(--right)"],
    ["M", "var(--text-2)"],
  ];
  return (
    <>
      {sides.map(([label, colour], side) =>
        gauge.neurons[side] > 0 ? (
          <span key={label} style={{ color: colour, marginLeft: 6 }}>
            {label} {rates ? (rates[index * 3 + side] === 0 ? "–" : rates[index * 3 + side].toFixed(1)) : "…"}
          </span>
        ) : null,
      )}
    </>
  );
}

function silent(gauge: Gauge, rates: Float32Array | null, index: number): boolean {
  if (!rates) return false;
  return [0, 1, 2].every((side) => gauge.neurons[side] === 0 || rates[index * 3 + side] === 0);
}

/** What the brain commands: each value the harness reads, beside the rates of
 * the neurons it is read from. */
export function Commands(props: { feed: FeedRef }) {
  useBeat(100);
  const feed = props.feed.current;
  const info = feed.info;
  if (!info) return null;
  const snap = current(feed);
  const rates = snap ? snap.values.gauges : null;
  const acted = feed.snap ? feed.snap.values.acted : null;
  const rows = info.gauges
    .map((gauge, index) => ({ gauge, index }))
    .filter(({ gauge }) => gauge.slot !== null);
  const unread = info.names.actuators.length - rows.length;
  return (
    <div className="panel">
      <header>
        What the brain commands
        <span className="note">decoded · raw rates, Hz</span>
      </header>
      <div className="body rows">
        {rows.map(({ gauge, index }) => {
          const slot = gauge.slot as number;
          const [low, high] = info.names.actuator_ranges[slot] ?? [0, 1];
          const value = acted ? acted[slot] : 0;
          const quiet = silent(gauge, rates, index);
          const event = info.names.events.includes(gauge.name.split(".")[0]);
          const last = info.fired[String(slot)];
          const share = Math.min(Math.max((value - low) / Math.max(high - low, 1e-9), 0), 1);
          const zero = Math.min(Math.max((0 - low) / Math.max(high - low, 1e-9), 0), 1);
          return (
            <div key={gauge.name} className="command">
              <div>
                <div className="mono">
                  {gauge.name}
                  {event && <span className="dimmer"> event</span>}
                </div>
                <div className="mono dimmer small">
                  reads {gauge.neurons[0] + gauge.neurons[1] + gauge.neurons[2]}
                  <Rates gauge={gauge} rates={rates} index={index} />
                </div>
              </div>
              <div className="meter" title={`${low} to ${high}`}>
                {!quiet && !event && (
                  <i
                    style={{
                      left: `${100 * Math.min(share, zero)}%`,
                      width: `${Math.max(100 * Math.abs(share - zero), 1.5)}%`,
                    }}
                  />
                )}
              </div>
              <div className="mono value">
                {event ? (
                  last === undefined ? (
                    <span className="dimmer">{quiet ? "no signal" : "not fired"}</span>
                  ) : feed.snap && last > feed.snap.tick ? (
                    <span className="dimmer" title="It last fired after the tick being looked at">
                      later, at {last}
                    </span>
                  ) : (
                    <span title="The tick it last fired at">at {last}</span>
                  )
                ) : quiet ? (
                  <span className="dimmer">no signal</span>
                ) : (
                  fixed(value)
                )}
              </div>
            </div>
          );
        })}
        <div className="dimmer small" style={{ padding: "6px 0 2px" }}>
          {unread} of the {info.names.actuators.length} actuator values have no reader in this harness.
          Rates are per neuron over the last {info.window} s.
        </div>
      </div>
    </div>
  );
}

/** What the body senses: every sensor channel, with the elements that are not
 * zero. */
export function Senses(props: { feed: FeedRef }) {
  useBeat(150);
  const feed = props.feed.current;
  const info = feed.info;
  if (!info) return null;
  const sensed = feed.snap ? feed.snap.values.sensed : null;
  const rows = info.names.sensors
    .filter((channel) => channel.elements !== null)
    .map((channel) => {
      const values = sensed ? Array.from(sensed.subarray(channel.offset, channel.offset + channel.count)) : [];
      const active = values
        .map((value, index) => ({ value, label: channel.elements?.[index] ?? "" }))
        .filter((one) => one.value !== 0);
      return { channel, active };
    })
    .sort((a, b) => Number(b.active.length > 0) - Number(a.active.length > 0));
  const quiet = rows.filter((row) => row.active.length === 0);
  return (
    <div className="panel grow">
      <header>
        What the body senses
        <span className="note">sensor values now</span>
      </header>
      <div className="body rows">
        {rows
          .filter((row) => row.active.length > 0)
          .map(({ channel, active }) => {
            const held = Object.keys(info.inputs).some((name) => name.split(".")[0] === channel.name);
            const unheard = info.unheard.includes(channel.name);
            return (
              <div key={channel.name} className="sense">
                <div className="mono">
                  {channel.name}
                  {held && <span className="chip violet tiny">held</span>}
                  {unheard && <span className="chip hatch tiny">not sent to the brain</span>}
                </div>
                <div className="mono small values">
                  {active.slice(0, 8).map((one) => (
                    <span key={one.label}>
                      <span className="dimmer">{one.label} </span>
                      {fixed(one.value)}
                    </span>
                  ))}
                  {active.length > 8 && <span className="dimmer">and {active.length - 8} more</span>}
                </div>
              </div>
            );
          })}
        <div className="dimmer small" style={{ padding: "6px 0 2px" }}>
          Nothing on {quiet.length} channels: {quiet.map((row) => row.channel.name).join(", ")}.
        </div>
      </div>
    </div>
  );
}

const PARTS: Record<string, [string, string, number | undefined]> = {
  gait: ["Gait", "legs step at the speed commanded", undefined],
  stabiliser: ["Flight stabiliser", "holds pitch and roll", undefined],
  energy: ["Energy account", "reserve falls with activity", undefined],
  hover: ["Hover", "wings beat with no command", undefined],
  flight_seconds: ["Flight limit", "ends a flight after 2 s", 2],
  walk_urge: ["Walking urge", "body reports walk_drive 0.5", 0.5],
  jump_steering: ["Steered jump", "jump goes to the turning side", undefined],
};

function Toggle(props: { on: boolean; violet?: boolean; onChange: (on: boolean) => void }) {
  return (
    <span
      className={`toggle ${props.on ? "on" : ""} ${props.violet ? "violet" : ""}`}
      onClick={() => props.onChange(!props.on)}
    >
      <i />
    </span>
  );
}

/** The model the brain runs under: one of the core's presets, and the model's
 * constants, any of which can be set by hand over the preset. Nothing is
 * changed in a running simulation: choosing opens it again from its start. */
export function ModelChoice(props: {
  info: SessionInfo;
  presets: Preset[];
  /** The preset `latest` points to: the most recent one. */
  latest: string | null;
  busy: boolean;
  onOpen: (base: string[], set: Record<string, number>) => void;
}) {
  const { info, presets, latest, busy, onOpen } = props;
  // What is typed and not yet applied, by constant.
  const [edits, setEdits] = useState<Record<string, string>>({});
  const chosen = presets.find((one) => info.base.length === 1 && info.base[0] === one.name);
  const byHand = Object.keys(info.set).length;
  // What would be set by hand if what is typed were applied. A constant typed
  // back to what the preset gives is no longer set by hand.
  const wanted: Record<string, number> = { ...info.set };
  let pending = false;
  let bad = false;
  for (const constant of info.model) {
    const text = edits[constant.name];
    if (text === undefined) continue;
    const value = Number(text);
    if (text.trim() === "" || !Number.isFinite(value)) {
      bad = true;
      continue;
    }
    if (value !== constant.value) pending = true;
    if (value === constant.preset) delete wanted[constant.name];
    else wanted[constant.name] = value;
  }
  return (
    <>
      <div className="switchrow">
        <span className="dim">Model</span>
        <div className="switch">
          {presets.map((preset) => (
            <span
              key={preset.name}
              className={chosen?.name === preset.name ? "on" : ""}
              title={preset.about}
              onClick={() => {
                if (!busy && (chosen?.name !== preset.name || byHand > 0)) onOpen([preset.name], {});
              }}
            >
              {preset.name}
            </span>
          ))}
          {latest && (
            <span
              className={chosen?.name === latest ? "on pointer" : "pointer"}
              title={`The most recent preset, now ${latest}. A simulation opened under it is kept as ${latest}.`}
              onClick={() => {
                if (!busy && (chosen?.name !== latest || byHand > 0)) onOpen(["latest"], {});
              }}
            >
              latest
            </span>
          )}
        </div>
      </div>
      <div className="dimmer small">
        {chosen && chosen.name === latest && <span className="dim">latest is {latest}. </span>}
        {chosen ? chosen.about : `Presets: ${info.base.join(", ") || "none, the published model"}.`}
      </div>
      <details className="constants">
        <summary>
          Constants
          {byHand > 0 && <span className="byhand"> · {byHand} set by hand</span>}
        </summary>
        {info.model.map((constant) => {
          const set = constant.name in info.set;
          return (
            <div className="constant" key={constant.name} title={constant.about}>
              <span className="mono">{constant.name}</span>
              <input
                className="seed number"
                type="number"
                step="any"
                value={edits[constant.name] ?? String(constant.value)}
                onChange={(event) => setEdits({ ...edits, [constant.name]: event.target.value })}
              />
              <span className="dim">{constant.unit}</span>
              <span className={set ? "byhand small" : "dimmer small"}>
                {set
                  ? `by hand, preset ${constant.preset}`
                  : constant.value !== constant.published
                    ? `published ${constant.published}`
                    : ""}
              </span>
            </div>
          );
        })}
        <div className="switchrow">
          <button className="small" disabled={busy || bad || !pending} onClick={() => onOpen(info.base, wanted)}>
            Apply
          </button>
          <button className="small" disabled={busy || byHand === 0} onClick={() => onOpen(info.base, {})}>
            Back to the preset
          </button>
        </div>
        <div className="dimmer small">
          Applying opens the simulation again from its start. A constant set by hand is a change to the model:
          it is listed with the run and saved with it.
        </div>
      </details>
    </>
  );
}

/** Everything that is not the fly, as switches: the stand-ins, the supplied
 * behaviours, the inputs the experimenter holds, the tether. */
export function NotTheFly(props: { info: SessionInfo; onAct: (act: Act) => void }) {
  const { info, onAct } = props;
  const [name, setName] = useState("");
  const names = info.names.sensors.flatMap((channel) =>
    channel.elements === null
      ? []
      : channel.elements.map((element) => (element === "" ? channel.name : `${channel.name}.${element}`)),
  );
  const part = (which: SessionInfo["parts"][number]) => {
    const [label, about, value] = PARTS[which.name] ?? [which.name, "", undefined];
    return (
      <div key={which.name} className="switchrow">
        <Toggle on={which.on} onChange={(on) => onAct({ part: { name: which.name, on, value } })} />
        <span>{label}</span>
        <span className="dimmer small">{about}</span>
      </div>
    );
  };
  return (
    <div className="panel">
      <header>
        Not the fly
        <span className="chip hatch">labelled in every result</span>
      </header>
      <div className="body rows">
        <div className="label">Stand-ins: carry out what the brain asks</div>
        {info.fixed.map(([name, about]) => (
          <div key={name} className="switchrow" title="Part of this body: it has no switch">
            <span className="chip hatch">always</span>
            <span>{name[0].toUpperCase() + name.slice(1)}</span>
            <span className="dimmer small">{about}</span>
          </div>
        ))}
        {info.parts.filter((one) => one.stand_in).map(part)}
        <div className="label">Supplied behaviours: decide for the fly</div>
        {info.parts.filter((one) => !one.stand_in).map(part)}
        <div className="label">Experimenter inputs</div>
        {Object.entries(info.inputs).map(([input, value]) => (
          <div key={input} className="switchrow">
            <Toggle on violet onChange={() => onAct({ input: { name: input } })} />
            <span className="mono" style={{ color: "var(--experimenter)" }}>
              {input}
            </span>
            <input
              type="range"
              min={0}
              max={1}
              step={0.05}
              defaultValue={value}
              key={`${input}:${value}`}
              onPointerUp={(event) =>
                onAct({ input: { name: input, value: Number((event.target as HTMLInputElement).value) } })
              }
            />
            <span className="mono">{fixed(value)}</span>
          </div>
        ))}
        <form
          className="switchrow"
          onSubmit={(event) => {
            event.preventDefault();
            if (name.trim() !== "") onAct({ input: { name: name.trim(), value: 0.5 } });
            setName("");
          }}
        >
          <input
            className="text"
            list="sensor-values"
            placeholder="hold a sensor value at 0.5…"
            value={name}
            onChange={(event) => setName(event.target.value)}
          />
          <datalist id="sensor-values">
            {names.map((one) => (
              <option key={one} value={one} />
            ))}
          </datalist>
          <button className="small" type="submit">
            Hold
          </button>
        </form>
        <div className="label">Preparation</div>
        <div className="switchrow">
          <div className="switch">
            {(["free", "pivot", "fixed"] as const).map((tether) => (
              <span
                key={tether}
                className={info.tether === tether ? "on" : ""}
                onClick={() => onAct({ tether })}
              >
                {tether}
              </span>
            ))}
          </div>
          <span className="dimmer small">how the fly is held</span>
        </div>
      </div>
    </div>
  );
}

/** The two eyes: the light on each ommatidium, as the eye model computed it. */
export function Eyes(props: { feed: FeedRef }) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const beat = useBeat(100);
  const feed = props.feed.current;
  const info = feed.info;
  useEffect(() => {
    const element = canvas.current;
    if (!element || !info) return;
    const sensed = feed.snap ? feed.snap.values.sensed : null;
    const ratio = Math.min(window.devicePixelRatio, 2);
    const width = element.clientWidth;
    const height = element.clientHeight;
    if (element.width !== width * ratio || element.height !== height * ratio) {
      element.width = width * ratio;
      element.height = height * ratio;
    }
    const context = element.getContext("2d");
    if (!context) return;
    context.setTransform(ratio, 0, 0, ratio, 0, 0);
    context.clearRect(0, 0, width, height);
    // Which way each eye faces: the front of the fly is between the two.
    context.fillStyle = "#808c96";
    context.font = "10px 'IBM Plex Mono', monospace";
    context.textAlign = "center";
    context.fillText("→ front ←", width / 2, height - 2);
    info.names.eyes.forEach((eye, which) => {
      if (eye.length === 0) return;
      // The two hex coordinates run up and forwards and up and backwards:
      // their sum is height on the eye, their difference front to back.
      const across = eye.map(([a, b]) => a - b);
      const upward = eye.map(([a, b]) => a + b);
      const [left, right] = [Math.min(...across), Math.max(...across)];
      const [low, high] = [Math.min(...upward), Math.max(...upward)];
      const half = width / 2;
      const scale = Math.min((half - 16) / (right - left + 1), (height - 10) / ((high - low + 1) * 0.58));
      const dot = Math.max(scale * 0.62, 1);
      // The core's eye looks further forwards as the difference rises, on
      // both sides. Drawn as the fly's field of view, the front is between
      // the two eyes: the right eye is the left one's mirror image.
      const forwards = which === 0 ? 1 : -1;
      eye.forEach(([a, b, slot]) => {
        const x = which * half + half / 2 + forwards * (a - b - (left + right) / 2) * scale;
        const y = height / 2 - (a + b - (low + high) / 2) * scale * 0.58;
        const light = sensed && slot !== null ? sensed[slot] : 0;
        const level = Math.round(38 + 217 * Math.min(Math.max(light, 0), 1));
        context.fillStyle = `rgb(${level},${level},${level})`;
        context.beginPath();
        context.arc(x, y, dot / 2, 0, 2 * Math.PI);
        context.fill();
      });
    });
  }, [beat, feed, info]);
  if (!info) return null;
  const flow = info.names.sensors.find((channel) => channel.name === "flow_yaw");
  const sensed = feed.snap ? feed.snap.values.sensed : null;
  const unheard = info.unheard.includes("ommatidium");
  return (
    <div className="panel eyes">
      <header>
        Eyes
        <span className="note">light on each ommatidium</span>
      </header>
      <div className="body">
        <canvas ref={canvas} />
        <div className="mono small eyefoot">
          <span style={{ color: "var(--left)" }}>left</span>
          {flow && sensed && (
            <span>
              <span className="dimmer">flow_yaw </span>
              <span style={{ color: "var(--left)" }}>L {fixed(sensed[flow.offset])}</span>{" "}
              <span style={{ color: "var(--right)" }}>R {fixed(sensed[flow.offset + 1])}</span>
            </span>
          )}
          <span style={{ color: "var(--right)" }}>right</span>
        </div>
        {unheard && (
          <div className="chip hatch tiny" style={{ margin: "4px 0 0" }} title="The brain is given the measured features of the image instead">
            the ommatidia are not sent to the brain
          </div>
        )}
      </div>
    </div>
  );
}

/** `type:DNp01,DNp02 side:L` as a selector; a bare word is a type. */
export function selector(text: string): Record<string, string[]> | null {
  const out: Record<string, string[]> = {};
  for (const clause of text.trim().split(/\s+/)) {
    if (clause === "") continue;
    const [column, values] = clause.includes(":") ? clause.split(":", 2) : ["type", clause];
    const list = values.split(",").filter((value) => value !== "");
    if (column === "" || list.length === 0) return null;
    out[column] = [...(out[column] ?? []), ...list];
  }
  return Object.keys(out).length > 0 ? out : null;
}

function Spark(props: { points: [number, number, number][]; upTo: number }) {
  // Up to the tick that is shown.
  const points = props.points.filter(([tick]) => tick <= props.upTo).map(([, left, right]) => [left, right]);
  const top = Math.max(1, ...points.map(([left, right]) => Math.max(left, right)));
  const path = (side: 0 | 1) =>
    points
      .map((point, index) => `${(index / Math.max(points.length - 1, 1)) * 100},${18 - (point[side] / top) * 16}`)
      .join(" ");
  return (
    <svg viewBox="0 0 100 20" preserveAspectRatio="none" className="spark">
      <polyline points={path(0)} fill="none" stroke="var(--left)" strokeWidth="1" vectorEffect="non-scaling-stroke" />
      <polyline points={path(1)} fill="none" stroke="var(--right)" strokeWidth="1" vectorEffect="non-scaling-stroke" />
    </svg>
  );
}

/** Watched neurons: named groups, with their left and right rates. */
export function Watched(props: {
  feed: FeedRef;
  onWatch: (name: string, selector: Record<string, string[]>) => void;
}) {
  useBeat(200);
  const [adding, setAdding] = useState(false);
  const [name, setName] = useState("");
  const [text, setText] = useState("");
  const feed = props.feed.current;
  const info = feed.info;
  if (!info) return null;
  const snap = current(feed);
  const rates = snap ? snap.values.gauges : null;
  const rows = info.gauges
    .map((gauge, index) => ({ gauge, index }))
    .filter(({ gauge }) => gauge.slot === null);
  const picked = selector(text);
  return (
    <div className="panel grow">
      <header>
        Watched neurons
        <span className="note">Hz per neuron, last {info.window} s</span>
        <button className="small" onClick={() => setAdding((open) => !open)}>
          +
        </button>
      </header>
      <div className="body">
        {adding && (
          <form
            className="switchrow"
            onSubmit={(event) => {
              event.preventDefault();
              if (picked && name.trim() !== "") {
                props.onWatch(name.trim(), picked);
                setAdding(false);
                setName("");
                setText("");
              }
            }}
          >
            <input className="text" placeholder="name" value={name} onChange={(event) => setName(event.target.value)} style={{ width: 110 }} />
            <input
              className="text"
              placeholder="type:DNp01 side:L"
              value={text}
              onChange={(event) => setText(event.target.value)}
            />
            <button className="small" type="submit" disabled={!picked || name.trim() === ""}>
              Watch
            </button>
          </form>
        )}
        <div className="watched">
          {rows.map(({ gauge, index }) => {
            const quiet = silent(gauge, rates, index);
            return (
              <div key={gauge.name} className="watch">
                <div>
                  <div>{gauge.name}</div>
                  <div className="mono dimmer small">
                    {gauge.neurons[0] + gauge.neurons[1] + gauge.neurons[2]} neurons
                  </div>
                </div>
                <Spark points={feed.history[gauge.name] ?? []} upTo={feed.snap ? feed.snap.tick : 0} />
                <div className="mono value">
                  {quiet ? <span className="dimmer">no signal</span> : <Rates gauge={gauge} rates={rates} index={index} />}
                </div>
              </div>
            );
          })}
          {rows.length === 0 && <div className="dimmer">No group is watched. Add one with +.</div>}
        </div>
      </div>
    </div>
  );
}

const KIND_COLOUR: Record<LogLine["kind"], string> = {
  act: "var(--experimenter)",
  world: "var(--text)",
  refused: "var(--not-met)",
  error: "var(--not-met)",
  leap: "var(--spike)",
  struck: "var(--spike)",
  intake: "var(--spike)",
  watch: "var(--text-2)",
  end: "var(--text-2)",
};

/** Everything done and everything that happened, newest first, each with the
 * tick it came before. */
export function SessionLog(props: { log: LogLine[] }) {
  const lines = [...props.log].reverse();
  return (
    <div className="log selectable">
      {lines.length === 0 && <div className="dimmer">Nothing has been done or has happened yet.</div>}
      {lines.map((line, index) => (
        <div key={index}>
          <span className="mono dimmer">{String(line.tick).padStart(5, " ")}</span>
          <span style={{ color: KIND_COLOUR[line.kind] }}>{line.text}</span>
        </div>
      ))}
    </div>
  );
}

const PACES: [string, Pace][] = [
  ["0.1×", { times: 0.1 }],
  ["0.25×", { times: 0.25 }],
  ["1×", { times: 1 }],
  ["As fast as it runs", "fast"],
];

/** The transport bar of the live simulation, with its clocks. */
export function LiveTransport(props: {
  feed: FeedRef;
  pace: Pace;
  onPace: (pace: Pace) => void;
  onRun: (running: boolean) => void;
  onStep: () => void;
  onRestart: () => void;
  /** Asks to look at a time: one already simulated, or now. */
  onSeek: (seconds: number) => void;
  /** The tick being looked back at, or null when what is shown is now. */
  looking: number | null;
  recording: React.ReactNode;
}) {
  useBeat(100);
  const line = useRef<HTMLDivElement>(null);
  const held = useRef(false);
  const feed = props.feed.current;
  const info = feed.now;
  const snap = feed.snap;
  const live = feed.live;
  if (!info) return <div className="transport tall" />;
  const tick = info.tick_ms / 1000;
  // The time that is shown, and the time the simulation has reached.
  const now = snap ? snap.seconds : 0;
  const reached = live ? live.seconds : now;
  // The timeline is as long as the run is set to be; with no end set, as long
  // as what has been simulated.
  const seconds = Math.max(info.limit ?? 0, reached, 1);
  const seek = (event: React.PointerEvent) => {
    const box = line.current?.getBoundingClientRect();
    if (!box) return;
    props.onSeek(Math.min(Math.max((event.clientX - box.left) / box.width, 0), 1) * seconds);
  };
  const share = (time: number) => `${(100 * Math.min(Math.max(time / Math.max(seconds, 1e-9), 0), 1)).toFixed(3)}%`;
  const marks = info.log.filter((line) => line.kind !== "watch" && line.kind !== "refused");
  const labelled = marks.filter(
    (mark, index, all) => index === 0 || (mark.tick - all[index - 1].tick) * tick > seconds / 8,
  );
  const running = props.looking === null && (live?.running ?? false);
  const asked = live ? (live.pace < 0 ? Infinity : live.pace) : 0;
  const slow = running && Number.isFinite(asked) && live !== null && live.factor < 0.9 * asked;
  const same = (a: Pace, b: Pace) => JSON.stringify(a) === JSON.stringify(b);
  return (
    <div className="transport tall">
      <div
        className={`timeline ${info.record ? "" : "off"}`}
        ref={line}
        title={
          info.record
            ? "Drag to look back at what has been simulated"
            : "Recording is off: nothing is kept to look back at"
        }
        onPointerDown={(event) => {
          // Nothing else on the page is to be selected by the drag.
          event.preventDefault();
          held.current = true;
          event.currentTarget.setPointerCapture(event.pointerId);
          seek(event);
        }}
        onPointerMove={(event) => held.current && seek(event)}
        onPointerUp={() => {
          held.current = false;
        }}
      >
        <div className="track" />
        {info.scenario.window && !info.open && (
          <div
            className="window"
            style={{
              left: share(info.scenario.window[0]),
              width: `calc(${share(info.scenario.window[1])} - ${share(info.scenario.window[0])})`,
            }}
          />
        )}
        <div className="played" style={{ width: share(reached) }} />
        {marks.map((mark, index) => (
          <div
            key={index}
            className="mark"
            style={{ left: share(mark.tick * tick), background: KIND_COLOUR[mark.kind] }}
            title={`${mark.tick}: ${mark.text}`}
          >
            {labelled.includes(mark) && <span style={{ color: KIND_COLOUR[mark.kind] }}>{mark.text}</span>}
          </div>
        ))}
        <div className="head" style={{ left: share(now) }} />
      </div>
      <div className="controls">
      <div className="row">
        <button title="Start the scenario again" onClick={props.onRestart}>
          ⏮
        </button>
        <button
          className="primary"
          style={{ width: 84 }}
          title={running ? "Pause the simulation" : "Run the simulation at the pace chosen"}
          onClick={() => props.onRun(!running)}
        >
          {running ? "❚❚ Pause" : "▶ Run"}
        </button>
        <button title="One tick" onClick={props.onStep}>
          ⏭
        </button>
      </div>
      <div className="switch">
        {PACES.map(([label, pace]) => (
          <span key={label} className={same(props.pace, pace) ? "on" : ""} onClick={() => props.onPace(pace)}>
            {label}
          </span>
        ))}
      </div>
      <div className="readout">
        <div className="label">Sim time</div>
        <b>{now.toFixed(3)} s</b>
      </div>
      <div className="readout">
        <div className="label">Tick</div>
        <b>{snap ? snap.tick : 0}</b>
      </div>
      <div className="readout">
        <div className="label">Real-time factor</div>
        <b>
          {running && live ? `${live.factor.toFixed(2)}×` : "paused"}
          {slow && <span className="dimmer"> slow motion</span>}
        </b>
      </div>
      <div className="readout">
        <div className="label">Compute</div>
        <b>{snap ? snap.computeMs.toFixed(2) : "–"} ms/tick</b>
      </div>
      <div className="readout">
        <div className="label">Whole brain</div>
        <b>{snap ? (snap.spikes / 1000).toFixed(1) : "–"} k spikes/s</b>
      </div>
      <div className="readout">
        <div className="label">Snapshots dropped</div>
        <b>{live ? live.dropped : 0}</b>
      </div>
      {/* Always there, so that the timeline keeps its width while it is dragged. */}
      <button
        title="Show the simulation as it is now"
        style={{ visibility: props.looking === null ? "hidden" : "visible" }}
        onClick={() => props.onSeek(Infinity)}
      >
        To now ⏵
      </button>
      <div className="spacer" />
      {props.recording}
      </div>
    </div>
  );
}

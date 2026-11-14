// The transport bar: play, pause, one tick at a time, speed, and a timeline with
// what happened marked on it. In playback the clock is the film's, and nothing
// is simulated while it plays.

import { useEffect, useRef, useState } from "react";

import type { Mark } from "../types";

export const SPEEDS = [0.1, 0.25, 1, 4];

export function Transport(props: {
  clock: { current: number };
  seconds: number;
  tickMs: number;
  playing: boolean;
  speed: number;
  marks: Mark[];
  window: [number, number] | null;
  note: { text: string; good: boolean } | null;
  onPlaying: (playing: boolean) => void;
  onSpeed: (speed: number) => void;
  onSeek: (seconds: number) => void;
}) {
  const { clock, seconds, tickMs } = props;
  const [now, setNow] = useState(0);
  const line = useRef<HTMLDivElement>(null);

  // The readouts follow the clock ten times a second; the pictures follow it
  // every frame without passing through here.
  useEffect(() => {
    const timer = window.setInterval(() => setNow(clock.current), 100);
    return () => window.clearInterval(timer);
  }, [clock]);

  const share = (time: number) => `${(100 * Math.min(Math.max(time / Math.max(seconds, 1e-9), 0), 1)).toFixed(3)}%`;
  const tick = tickMs / 1000;
  const seek = (event: React.MouseEvent) => {
    const box = line.current?.getBoundingClientRect();
    if (!box) return;
    props.onSeek(Math.min(Math.max((event.clientX - box.left) / box.width, 0), 1) * seconds);
  };
  // Marks closer together than a label is wide share one line of text.
  const labelled = props.marks.filter(
    (mark, index, all) => index === 0 || (mark.tick - all[index - 1].tick) * tick > seconds / 9,
  );

  return (
    <div className="transport">
      <div className="row">
        <button title="Back to the start" onClick={() => props.onSeek(0)}>
          ⏮
        </button>
        <button className="primary" style={{ width: 34 }} onClick={() => props.onPlaying(!props.playing)}>
          {props.playing ? "❚❚" : "▶"}
        </button>
        <button
          title="One tick"
          onClick={() => {
            props.onPlaying(false);
            props.onSeek(Math.min(clock.current + tick, seconds));
          }}
        >
          ⏭
        </button>
      </div>
      <div className="switch">
        {SPEEDS.map((speed) => (
          <span key={speed} className={props.speed === speed ? "on" : ""} onClick={() => props.onSpeed(speed)}>
            {speed}×
          </span>
        ))}
      </div>
      <div className="timeline" ref={line} onClick={seek}>
        <div className="track" />
        {props.window && (
          <div
            className="window"
            style={{ left: share(props.window[0]), width: `calc(${share(props.window[1])} - ${share(props.window[0])})` }}
          />
        )}
        <div className="played" style={{ width: share(now) }} />
        {props.marks.map((mark, index) => (
          <div key={index} className="mark" style={{ left: share(mark.tick * tick) }} title={mark.label}>
            {labelled.includes(mark) && <span>{mark.label}</span>}
          </div>
        ))}
        <div className="head" style={{ left: share(now) }} />
      </div>
      <div className="readout">
        <div className="label">Sim time</div>
        <b>{now.toFixed(3)} s</b>
      </div>
      <div className="readout">
        <div className="label">Tick</div>
        <b>{Math.round(now / tick)}</b>
      </div>
      <div className="readout">
        <div className="label">Speed</div>
        <b>{props.playing ? `${props.speed}×` : "paused"}</b>
      </div>
      {props.note && <span className={`chip ${props.note.good ? "accent" : "rose"}`}>{props.note.text}</span>}
    </div>
  );
}

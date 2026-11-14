// The readings of the flies shown, tick by tick, one row for each reading and
// one line for each fly, with the scoring window shaded and the playhead on it.

import { useEffect, useRef } from "react";

import { measureLabel, number } from "../format";
import type { Film } from "../types";

export interface Shown {
  film: Film;
  colour: string;
}

const LABELS = 170;

/** The series to draw: every group read, then the commands that are ever not
 * zero, then the fly's height above the floor if there is a world. */
function rows(shown: Shown[]): string[] {
  const names = new Set<string>();
  for (const { film } of shown) {
    for (const [name, series] of Object.entries(film.trace.series)) {
      if (series.some((value) => value !== 0)) names.add(name);
    }
  }
  const sorted = [...names].sort((a, b) => {
    const rank = (name: string) => (name.startsWith("act:") ? 1 : 0);
    return rank(a) - rank(b) || a.localeCompare(b);
  });
  const reads = sorted.filter((name) => !name.startsWith("act:"));
  const commands = sorted.filter((name) => name.startsWith("act:")).slice(0, 6);
  const out = [...reads, ...commands];
  if (shown.some(({ film }) => film.frames.length > 0)) out.push("height above the floor");
  return out;
}

function series(film: Film, name: string): number[] {
  if (name === "height above the floor") {
    return film.frames.map((frame) => frame.flies[0].position[2]);
  }
  return film.trace.series[name] ?? [];
}

export function Traces(props: {
  shown: Shown[];
  clock: { current: number };
  window: [number, number] | null;
  onSeek: (seconds: number) => void;
}) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const { shown, clock } = props;
  const window_ = props.window;

  useEffect(() => {
    const element = canvas.current;
    if (!element || shown.length === 0) return;
    const context = element.getContext("2d")!;
    const names = rows(shown);
    const seconds = Math.max(...shown.map(({ film }) => film.seconds), 1e-9);
    let handle = 0;
    const draw = () => {
      handle = requestAnimationFrame(draw);
      const ratio = Math.min(window.devicePixelRatio, 2);
      const width = element.clientWidth;
      const height = element.clientHeight;
      if (element.width !== Math.round(width * ratio) || element.height !== Math.round(height * ratio)) {
        element.width = Math.round(width * ratio);
        element.height = Math.round(height * ratio);
      }
      context.setTransform(ratio, 0, 0, ratio, 0, 0);
      context.clearRect(0, 0, width, height);
      const plot = width - LABELS - 12;
      const axis = 22;
      const each = Math.max(26, Math.min(64, (height - axis) / Math.max(names.length, 1)));
      const x = (time: number) => LABELS + (plot * time) / seconds;

      if (window_) {
        context.fillStyle = "rgba(197,240,74,0.07)";
        context.fillRect(x(window_[0]), 0, x(window_[1]) - x(window_[0]), each * names.length);
        context.strokeStyle = "rgba(197,240,74,0.35)";
        context.setLineDash([2, 3]);
        for (const edge of window_) {
          context.beginPath();
          context.moveTo(x(edge), 0);
          context.lineTo(x(edge), each * names.length);
          context.stroke();
        }
        context.setLineDash([]);
      }

      names.forEach((name, row) => {
        const top = row * each;
        const all = shown.map(({ film }) => series(film, name));
        let high = 0;
        let low = 0;
        for (const one of all) {
          for (const value of one) {
            if (value > high) high = value;
            if (value < low) low = value;
          }
        }
        const span = high - low || 1;
        const base = top + each - 8;
        const reach = each - 16;
        const y = (value: number) => base - (reach * (value - low)) / span;

        context.fillStyle = "#E7EBEE";
        context.font = "500 12px 'IBM Plex Sans', system-ui, sans-serif";
        context.textBaseline = "top";
        context.fillText(measureLabel(name).slice(0, 24), 0, top + 6);
        context.fillStyle = "#808C96";
        context.font = "10px 'IBM Plex Mono', ui-monospace, monospace";
        const unit = name.startsWith("act:")
          ? "command"
          : name === "height above the floor"
            ? "mm"
            : name === "spikes"
              ? "spikes/s"
              : "Hz";
        context.fillText(`${unit} · to ${number(high)}`, 0, top + 23);

        context.strokeStyle = "#232930";
        context.lineWidth = 1;
        context.beginPath();
        context.moveTo(LABELS, Math.round(y(0)) + 0.5);
        context.lineTo(LABELS + plot, Math.round(y(0)) + 0.5);
        context.stroke();

        all.forEach((one, which) => {
          if (one.length === 0) return;
          const tick = shown[which].film.tick_ms / 1000;
          context.strokeStyle = shown[which].colour;
          context.lineWidth = 1.4;
          context.globalAlpha = 0.9;
          if (which > 0) context.setLineDash(which % 2 === 1 ? [5, 3] : []);
          context.beginPath();
          // A reading covers the tick that ends at its time.
          one.forEach((value, index) => {
            const px = x((index + 1) * tick);
            if (index === 0) context.moveTo(px, y(value));
            else context.lineTo(px, y(value));
          });
          context.stroke();
          context.setLineDash([]);
          context.globalAlpha = 1;
        });
      });

      // The time axis and the playhead.
      const bottom = each * names.length;
      context.fillStyle = "#808C96";
      context.font = "10px 'IBM Plex Mono', ui-monospace, monospace";
      context.textBaseline = "top";
      const step = seconds <= 2 ? 0.25 : seconds <= 6 ? 0.5 : seconds <= 12 ? 1 : 2;
      for (let time = 0; time <= seconds + 1e-9; time += step) {
        context.fillText(time.toFixed(step < 1 ? 2 : 0), x(time) - 8, bottom + 6);
      }
      context.strokeStyle = "#C5F04A";
      context.lineWidth = 1.5;
      context.beginPath();
      context.moveTo(x(Math.min(clock.current, seconds)), 0);
      context.lineTo(x(Math.min(clock.current, seconds)), bottom);
      context.stroke();
    };
    draw();
    return () => cancelAnimationFrame(handle);
  }, [shown, clock, window_]);

  const seek = (event: React.MouseEvent<HTMLCanvasElement>) => {
    const element = canvas.current;
    if (!element || shown.length === 0) return;
    const seconds = Math.max(...shown.map(({ film }) => film.seconds));
    const box = element.getBoundingClientRect();
    const plot = box.width - LABELS - 12;
    const at = ((event.clientX - box.left - LABELS) / plot) * seconds;
    props.onSeek(Math.min(Math.max(at, 0), seconds));
  };

  return <canvas ref={canvas} onClick={seek} style={{ cursor: "pointer" }} />;
}

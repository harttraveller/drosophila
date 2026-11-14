// How numbers and names are written everywhere in the app.

/** A number with about three figures, as the bench's reports write them. */
export function number(value: number): string {
  const size = Math.abs(value);
  if (!Number.isFinite(value)) return "–";
  if (value === 0) return "0";
  if (size >= 100) return value.toFixed(0);
  if (size >= 10) return value.toFixed(1);
  if (size >= 1) return value.toFixed(2);
  return value.toFixed(3);
}

/** The first eight characters of a hash. */
export function short(hash: string): string {
  return hash.slice(0, 8);
}

/** A measure's name as a label: `act:walk_forward` reads as the command it is. */
export function measureLabel(name: string): string {
  return name.startsWith("act:") ? name.slice(4) : name;
}

/** Seconds as a short duration. */
export function duration(seconds: number): string {
  if (seconds < 60) return `${seconds < 10 ? seconds.toFixed(1) : seconds.toFixed(0)} s`;
  const minutes = Math.floor(seconds / 60);
  return `${minutes} min ${Math.round(seconds - minutes * 60)} s`;
}

/** A moment as a date and a time of day. */
export function when(milliseconds: number): string {
  const date = new Date(milliseconds);
  const pad = (value: number) => String(value).padStart(2, "0");
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())} ${pad(
    date.getHours(),
  )}:${pad(date.getMinutes())}`;
}

/** What an expectation claims, in words. */
export function claim(expectation: {
  variant: string;
  is: string;
  than?: string | null;
  value: number;
  by: number;
}): string {
  const { variant, is, than, value, by } = expectation;
  if (is === "above" || is === "below") {
    return `${variant} is ${is} ${number(value)}`;
  }
  const other = than ?? "intact";
  const margin = by > 0 ? ` by ${number(by)}` : "";
  if (is === "same") return `${variant} is no different from ${other}`;
  return `${variant} is ${is} than ${other}${margin}`;
}

/** A change as the bench words it, with its selectors written plainly:
 * `{"type":["A","B"]}` reads as `type A, B`. */
export function change(text: string): string {
  return text
    .replace(/\{[^{}]*\}/g, (found) => {
      try {
        const selector = JSON.parse(found) as Record<string, unknown>;
        return Object.entries(selector)
          .map(([column, values]) =>
            Array.isArray(values) ? `${column} ${values.join(", ")}` : `${column} ${JSON.stringify(values)}`,
          )
          .join(" · ");
      } catch {
        return found;
      }
    })
    .replace(/^neurons /, "")
    .replace(/^held at (\S+) events per second: (.*)$/, "hold $2 at $1 / s")
    .replace(/^held at a current of (\S+) mV: (.*)$/, "hold $2 at $1 mV")
    .replace(/^silenced: /, "silence ")
    .replace(/^muted: /, "mute ")
    .replace(/^sense held: /, "")
    .replace(/^model: /, "model ");
}

/** The colours the arms are drawn in, in order. The first arm is always white. */
export const ARM_COLOURS = [
  "#E7EBEE",
  "#C5F04A",
  "#B9A2FF",
  "#5CCBE6",
  "#F4904A",
  "#FF7D9C",
  "#FFE08A",
  "#8FD6A8",
  "#D8A0E8",
  "#A7B1BA",
];

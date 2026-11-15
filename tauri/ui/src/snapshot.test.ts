// The same bytes the backend's own test pins, read by this page's decoder
// (tauri/backend/tests/snapshot.rs writes both files).

import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

import { expect, test } from "vitest";

import { decode, MAGIC, VERSION, type Section } from "./snapshot";

const fixture = (name: string) =>
  fileURLToPath(new URL(`../../backend/tests/fixtures/${name}`, import.meta.url));

test("a snapshot from the backend is read as the backend says", () => {
  const said = JSON.parse(readFileSync(fixture("snapshot-v2.json"), "utf8")) as {
    magic: number;
    version: number;
    sections: Section[];
    expect: Record<string, unknown>;
  };
  const file = readFileSync(fixture("snapshot-v2.bin"));
  const bytes = file.buffer.slice(file.byteOffset, file.byteOffset + file.byteLength);
  expect([said.magic, said.version]).toEqual([MAGIC, VERSION]);

  const found = decode(bytes, said.sections);
  const want = said.expect;
  expect(found.tick).toBe(want.tick);
  expect(found.structure).toBe(want.structure);
  expect(found.seconds).toBe(want.seconds);
  expect(found.dropped).toBe(want.dropped);
  expect([found.running, found.ended, found.failed, found.fast]).toEqual([
    want.running,
    want.ended,
    want.failed,
    want.fast,
  ]);
  const single = (value: unknown) => Math.fround(value as number);
  expect(found.factor).toBe(single(want.factor));
  expect(found.computeMs).toBe(single(want.compute_ms));
  expect(found.spikes).toBe(single(want.spikes));
  expect(found.pace).toBe(single(want.pace));

  // Every section, number for number. An amount that is absent is null in the
  // description and not a number in the bytes.
  for (const section of said.sections) {
    const flat = (want[section.name] as unknown[]).flat() as (number | null)[];
    const got = Array.from(found.values[section.name]);
    expect(got.length).toBe(section.count * section.width);
    expect(got.map((value) => (Number.isNaN(value) ? null : value))).toEqual(
      flat.map((value) => (value === null ? null : Math.fround(value))),
    );
  }
  expect([found.flyCount, found.thingCount]).toEqual([1, 2]);
});

test("what is not a snapshot is refused", () => {
  expect(() => decode(new ArrayBuffer(8), [])).toThrow("not a snapshot");
  const file = readFileSync(fixture("snapshot-v2.bin"));
  const bytes = file.buffer.slice(file.byteOffset, file.byteOffset + file.byteLength);
  expect(() => decode(bytes, [{ name: "sensed", offset: 64, count: 4000, width: 1 }])).toThrow(
    "ends before",
  );
});

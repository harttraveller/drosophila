// The drawn fly: that a body in one piece is drawn standing at its place and
// heading as the core turns it, that a body with parts is drawn where its
// parts are said to be, and that a wing or the proboscis is between its places.

import { expect, test } from "vitest";
import * as THREE from "three";

import type { FigureData, Pose } from "../types";
import { between, blend, heading, makeFly, makeKit, poseFly } from "./FlyFigure";

const triangle = { vertices: [0, 0, 0, 100, 0, 0, 0, 100, 0], triangles: [0, 1, 2] };
const data: FigureData = {
  figure: {
    name: "a test figure",
    about: "",
    unit: 0.001,
    materials: { body: [0.6, 0.4, 0.2, 1], membrane: [0.5, 0.7, 0.8, 0.4] },
    parts: [
      { name: "body", link: "", material: "body", ...triangle },
      { name: "L.a", link: "L.a", material: "body", ...triangle },
      { name: "L.b", link: "L.b", material: "body", ...triangle },
      {
        name: "wing",
        link: "",
        moved_by: "wings",
        places: [
          [0, 0, 0, 1, 0, 0, 0],
          [0, 2, 0, Math.SQRT1_2, 0, 0, Math.SQRT1_2],
        ],
        material: "membrane",
        ...triangle,
      },
      {
        name: "mouth",
        link: "",
        moved_by: "proboscis",
        places: [
          [1, 0, 0, 1, 0, 0, 0],
          [1, 0, -1, 1, 0, 0, 0],
          [2, 0, -1, 1, 0, 0, 0],
        ],
        material: "body",
        ...triangle,
      },
    ],
  },
  stance: {
    height: 1.25,
    links: [
      { name: "L.a", at: [0.5, 0.25, -0.25] },
      { name: "L.b", at: [1.0, 0.5, -1.0] },
    ],
  },
};
const standing: Pose = {
  position: [3, -2, 0],
  yaw: 0,
  pitch: 0,
  roll: 0,
  airborne: false,
  proboscis: 0,
  leg_phase: 0,
  speed: 0,
};
const near = (found: THREE.Vector3, want: [number, number, number]) => {
  expect(found.x).toBeCloseTo(want[0], 6);
  expect(found.y).toBeCloseTo(want[1], 6);
  expect(found.z).toBeCloseTo(want[2], 6);
};

test("a heading is the core's: yaw to the left, pitch nose down, roll left side down", () => {
  const ahead = new THREE.Vector3(1, 0, 0);
  const left = new THREE.Vector3(0, 1, 0);
  near(ahead.clone().applyQuaternion(heading(Math.PI / 2, 0, 0)), [0, 1, 0]);
  near(ahead.clone().applyQuaternion(heading(0, Math.PI / 2, 0)), [0, 0, -1]);
  near(left.clone().applyQuaternion(heading(0, 0, Math.PI / 2)), [0, 0, -1]);
  // Yaw first, then pitch about the body's own left.
  near(ahead.clone().applyQuaternion(heading(Math.PI / 2, Math.PI / 2, 0)), [0, 0, -1]);
  near(left.clone().applyQuaternion(heading(Math.PI / 2, Math.PI / 2, 0)), [-1, 0, 0]);
});

test("a body in one piece is drawn standing at its place and heading", () => {
  const fly = makeFly(makeKit(data), "#c5f04a");
  expect(fly.parts.length).toBe(3);
  poseFly(fly, standing);
  near(fly.parts[0].position, [3, -2, 1.25]);
  near(fly.parts[1].position, [3.5, -1.75, 1.0]);
  near(fly.parts[2].position, [4.0, -1.5, 0.25]);
  // The picture has y up: the fly's place there, for the camera and the ring.
  near(fly.group.position, [3, 0, 2]);
  expect(fly.ring.visible).toBe(true);
  // A body that has sunk on its legs keeps its ring on the floor.
  poseFly(fly, { ...standing, position: [3, -2, -0.3] });
  expect(fly.group.position.y + fly.ring.position.y).toBeCloseTo(0.02, 6);
  poseFly(fly, standing);

  // Turned a quarter to the left, its links go round with it.
  poseFly(fly, { ...standing, yaw: Math.PI / 2 });
  near(fly.parts[1].position, [3 - 0.25, -2 + 0.5, 1.0]);
  near(new THREE.Vector3(1, 0, 0).applyQuaternion(fly.parts[1].quaternion), [0, 1, 0]);
});

test("a body with parts is drawn where its parts are said to be", () => {
  const fly = makeFly(makeKit(data), "#c5f04a");
  const quarter = [Math.SQRT1_2, 0, 0, Math.SQRT1_2];
  // Another fly's parts come first: this one's start 21 numbers in.
  const placed = [
    ...new Array<number>(21).fill(9),
    ...[1, 2, 3, 1, 0, 0, 0],
    ...[4, 5, 6, ...quarter],
    ...[7, 8, 9, 1, 0, 0, 0],
  ];
  poseFly(fly, standing, placed, 21);
  near(fly.parts[0].position, [1, 2, 3]);
  near(fly.parts[1].position, [4, 5, 6]);
  near(new THREE.Vector3(1, 0, 0).applyQuaternion(fly.parts[1].quaternion), [0, 1, 0]);
  near(fly.parts[2].position, [7, 8, 9]);
  // Too few numbers for this body: it is drawn standing.
  poseFly(fly, standing, placed.slice(0, 30), 21);
  near(fly.parts[0].position, [3, -2, 1.25]);
});

test("the wings are folded on the ground and spread in the air; the proboscis is as far out as said", () => {
  const fly = makeFly(makeKit(data), "#c5f04a");
  const wing = fly.moved.find((part) => part.by === "wings")!.object;
  const mouth = fly.moved.find((part) => part.by === "proboscis")!.object;
  poseFly(fly, standing);
  near(wing.position, [0, 0, 0]);
  near(mouth.position, [1, 0, 0]);
  poseFly(fly, { ...standing, airborne: true, proboscis: 0.75 });
  near(wing.position, [0, 2, 0]);
  near(new THREE.Vector3(1, 0, 0).applyQuaternion(wing.quaternion), [0, 1, 0]);
  near(mouth.position, [1.5, 0, -1]);
  expect(fly.ring.visible).toBe(false);

  near(between(data.figure.parts[4].places!, 0.25).at, [1, 0, -0.5]);
  near(between(data.figure.parts[4].places!, 7).at, [2, 0, -1]);
});

test("between two ticks the parts are part of the way", () => {
  const from = [0, 0, 0, 1, 0, 0, 0];
  const to = [2, 4, 6, 0, 0, 0, 1];
  const half = blend(from, to, 0.5);
  expect(Array.from(half.slice(0, 3))).toEqual([1, 2, 3]);
  // Half of a half turn about z.
  near(new THREE.Vector3(1, 0, 0).applyQuaternion(new THREE.Quaternion(half[4], half[5], half[6], half[3])), [0, 1, 0]);
});

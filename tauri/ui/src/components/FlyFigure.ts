// The fly as it is drawn: the figure the core holds (the surfaces of the
// flybody model, each in the frame of a part of the jointed body), put where
// the core says each part is.
//
// The core says where a body's root and each of its 48 links are, and they
// are drawn there. For the body with jointed legs that is where the physics
// has them. The reduced body has no legs: what the core gives for it is a
// picture of its gait stand-in's stepping on the jointed body's legs. A body
// that gives no places is drawn standing at its place and heading, as the
// jointed body stands when it is made.
//
// Nothing here works out a pose of its own. The two things it does decide are
// how to draw two values the core gives: the wings are drawn spread while the
// body is in the air and folded otherwise, and the proboscis as far out as the
// core says it is, between the places the figure gives for it.

import { useEffect, useState } from "react";
import * as THREE from "three";

import { backend } from "../backend";
import type { FigureData, Pose } from "../types";

/** The simulation's axes are x east, y north, z up, in millimetres. three.js
 * has y up, so a point (x, y, z) is drawn at (x, z, -y). */
export const place = (x: number, y: number, z: number) => new THREE.Vector3(x, z, -y);

/** The eyes' colour, which nothing else in the app has. */
const EYE = 0xc4513b;

/** A figure's geometry and materials, made once for a scene and shared by its flies. */
export interface FigureKit {
  data: FigureData;
  surfaces: { geometry: THREE.BufferGeometry; material: THREE.Material }[];
}

export interface FlyModel {
  /** Everything of the fly, to put in a scene. */
  whole: THREE.Group;
  /** At the fly's place, on the picture's axes: what a camera follows. It carries the ring. */
  group: THREE.Group;
  /** The root and then each link, placed on the simulation's axes. */
  parts: THREE.Group[];
  /** Each link's origin in the root's frame while the body stands. */
  rest: THREE.Vector3[];
  height: number;
  /** The parts drawn in a place of their own. */
  moved: { by: "wings" | "proboscis"; object: THREE.Object3D; places: number[][] }[];
  ring: THREE.Mesh;
}

/** The figure, once the backend has given it; null until then. */
export function useFigure(onFail?: (error: unknown) => void): FigureData | null {
  const [data, setData] = useState<FigureData | null>(null);
  useEffect(() => {
    let live = true;
    backend
      .figure()
      .then((found) => {
        if (live) setData(found);
      })
      .catch((error: unknown) => onFail?.(error));
    return () => {
      live = false;
    };
    // Asked once.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  return data;
}

export function makeKit(data: FigureData): FigureKit {
  const materials = new Map<string, THREE.Material>();
  const materialOf = (name: string): THREE.Material => {
    const known = materials.get(name);
    if (known) return known;
    const [red, green, blue, opaque] = data.figure.materials[name] ?? [0.6, 0.6, 0.6, 1];
    const colour = name === "red" ? new THREE.Color(EYE) : new THREE.Color().setRGB(red, green, blue, THREE.SRGBColorSpace);
    const made =
      opaque < 1
        ? // The wing's membrane: thin, lit from both sides alike.
          new THREE.MeshBasicMaterial({
            color: colour,
            transparent: true,
            opacity: 0.28,
            side: THREE.DoubleSide,
            depthWrite: false,
          })
        : new THREE.MeshLambertMaterial({ color: colour, side: THREE.DoubleSide });
    materials.set(name, made);
    return made;
  };
  const unit = data.figure.unit;
  const surfaces = data.figure.parts.map((part) => {
    const corners = new Float32Array(part.vertices.length);
    for (let index = 0; index < corners.length; index += 1) corners[index] = part.vertices[index] * unit;
    const geometry = new THREE.BufferGeometry();
    geometry.setAttribute("position", new THREE.BufferAttribute(corners, 3));
    geometry.setIndex(part.triangles);
    geometry.computeVertexNormals();
    return { geometry, material: materialOf(part.material) };
  });
  return { data, surfaces };
}

/** A fly, standing at the middle of the floor until it is posed. `colour` is its ring's. */
export function makeFly(kit: FigureKit, colour: string): FlyModel {
  const { figure, stance } = kit.data;
  const whole = new THREE.Group();
  const group = new THREE.Group();
  // Inside `axes` everything is on the simulation's axes, z up.
  const axes = new THREE.Group();
  axes.rotation.x = -Math.PI / 2;
  whole.add(group, axes);

  const parts = [new THREE.Group(), ...stance.links.map(() => new THREE.Group())];
  parts.forEach((part) => axes.add(part));
  const places = new Map(stance.links.map((link, index) => [link.name, index + 1]));
  const moved: FlyModel["moved"] = [];
  const carried = new Map<string, THREE.Group>();
  figure.parts.forEach((part, index) => {
    const { geometry, material } = kit.surfaces[index];
    const mesh = new THREE.Mesh(geometry, material);
    const owner = parts[part.link === "" ? 0 : (places.get(part.link) ?? 0)];
    if (part.moved_by && part.places) {
      // The surfaces of one such part move as one.
      let holder = carried.get(part.name);
      if (!holder) {
        holder = new THREE.Group();
        carried.set(part.name, holder);
        owner.add(holder);
        moved.push({ by: part.moved_by, object: holder, places: part.places });
      }
      holder.add(mesh);
    } else {
      owner.add(mesh);
    }
  });

  // A ring on the floor in the fly's colour, so that flies can be told apart.
  const ring = new THREE.Mesh(
    new THREE.RingGeometry(2.6, 2.75, 48),
    new THREE.MeshBasicMaterial({ color: colour, transparent: true, opacity: 0.55, side: THREE.DoubleSide }),
  );
  ring.rotation.x = -Math.PI / 2;
  ring.position.y = 0.02;
  group.add(ring);

  const fly: FlyModel = {
    whole,
    group,
    parts,
    rest: stance.links.map((link) => new THREE.Vector3(...link.at)),
    height: stance.height,
    moved,
    ring,
  };
  poseFly(fly, {
    position: [0, 0, 0],
    yaw: 0,
    pitch: 0,
    roll: 0,
    airborne: false,
    proboscis: 0,
    leg_phase: 0,
    speed: 0,
  });
  return fly;
}

/** The turn of a body that faces along `yaw`, is pitched nose down by `pitch`
 * and rolled left side down by `roll`, as the core's `rotation` has it: on the
 * simulation's axes. */
export function heading(yaw: number, pitch: number, roll: number): THREE.Quaternion {
  const [sy, cy] = [Math.sin(yaw), Math.cos(yaw)];
  const [sp, cp] = [Math.sin(pitch), Math.cos(pitch)];
  const [sr, cr] = [Math.sin(roll), Math.cos(roll)];
  const forward = new THREE.Vector3(cy * cp, sy * cp, -sp);
  const left = new THREE.Vector3(-sy * cr - cy * sp * sr, cy * cr - sy * sp * sr, -cp * sr);
  const up = new THREE.Vector3(-sy * sr + cy * sp * cr, cy * sr + sy * sp * cr, cp * cr);
  return new THREE.Quaternion().setFromRotationMatrix(new THREE.Matrix4().makeBasis(forward, left, up));
}

/** Where a part is that has places to be in, for a value from 0 (the first
 * place) to 1 (the last): between the two places nearest. */
export function between(places: number[][], value: number): { at: THREE.Vector3; turn: THREE.Quaternion } {
  const last = places.length - 1;
  const along = Math.min(Math.max(value, 0), 1) * last;
  const from = Math.min(Math.floor(along), Math.max(last - 1, 0));
  const share = along - from;
  const [a, b] = [places[from], places[Math.min(from + 1, last)]];
  const at = new THREE.Vector3(a[0], a[1], a[2]).lerp(new THREE.Vector3(b[0], b[1], b[2]), share);
  const turn = new THREE.Quaternion(a[4], a[5], a[6], a[3]).slerp(new THREE.Quaternion(b[4], b[5], b[6], b[3]), share);
  return { at, turn };
}

/** The parts' places part of the way from one tick's to the next's. */
export function blend(from: ArrayLike<number>, to: ArrayLike<number>, share: number): Float32Array {
  const out = new Float32Array(from.length);
  const [a, b] = [new THREE.Quaternion(), new THREE.Quaternion()];
  for (let at = 0; at + 7 <= from.length; at += 7) {
    for (let axis = 0; axis < 3; axis += 1) out[at + axis] = from[at + axis] + (to[at + axis] - from[at + axis]) * share;
    a.set(from[at + 4], from[at + 5], from[at + 6], from[at + 3]);
    b.set(to[at + 4], to[at + 5], to[at + 6], to[at + 3]);
    a.slerp(b, share);
    out.set([a.w, a.x, a.y, a.z], at + 3);
  }
  return out;
}

/** Puts a fly where the core says it is. `placed` is where each part of a body
 * with parts is, from `at` on: seven numbers for the root and for each link.
 * Without it the fly is drawn standing, at its place and heading. */
export function poseFly(fly: FlyModel, pose: Pose, placed?: ArrayLike<number> | null, at = 0) {
  const [x, y, z] = pose.position;
  fly.group.position.copy(place(x, y, z));
  fly.ring.visible = !pose.airborne;
  // The ring lies on the floor, also under a body that has sunk on its legs.
  fly.ring.position.y = 0.02 - z;
  if (placed && placed.length >= at + fly.parts.length * 7) {
    fly.parts.forEach((part, index) => {
      const from = at + index * 7;
      part.position.set(placed[from], placed[from + 1], placed[from + 2]);
      part.quaternion.set(placed[from + 4], placed[from + 5], placed[from + 6], placed[from + 3]);
    });
  } else {
    const turn = heading(pose.yaw, pose.pitch, pose.roll);
    const root = fly.parts[0];
    root.position.set(x, y, z + fly.height);
    root.quaternion.copy(turn);
    fly.rest.forEach((rest, index) => {
      const part = fly.parts[index + 1];
      part.position.copy(rest).applyQuaternion(turn).add(root.position);
      part.quaternion.copy(turn);
    });
  }
  for (const part of fly.moved) {
    const value = part.by === "wings" ? (pose.airborne ? 1 : 0) : pose.proboscis;
    const { at: where, turn } = between(part.places, value);
    part.object.position.copy(where);
    part.object.quaternion.copy(turn);
  }
}

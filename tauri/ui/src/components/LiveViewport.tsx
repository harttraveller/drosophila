// The world of the live simulation, drawn from a snapshot of it: the latest, or
// an earlier one that is being looked back at. Nothing here simulates or moves
// anything: a click or a drag is sent as a request, and what is drawn is where
// the simulation then says things are.
//
// The camera follows a fly, or is free and stays where it is put, or looks
// straight down. Scroll zooms; a drag with Cmd or Ctrl held (or with the middle
// button) slides the view over the floor; a drag with Alt held turns it, about
// the fly when following and about the point of the floor under the pointer
// when free; a double click centres it on the fly again.

import { useEffect, useRef } from "react";
import * as THREE from "three";

import type { Snapshot } from "../snapshot";
import type { SessionInfo } from "../types";
import { makeFly, makeKit, place, poseFly, useFigure, type FlyModel } from "./FlyFigure";
import { makeThing, stripes } from "./Viewport";

export type LiveCamera = "follow" | "free" | "top";

/** What the view draws from: the description and the latest snapshot. */
export interface Feed {
  info: SessionInfo | null;
  snap: Snapshot | null;
}

const FLY_COLOURS = ["#c5f04a", "#5ccbe6", "#f4904a", "#b9a2ff"];
/** The most points of a fly's path that are kept to draw. */
const TRAIL = 30000;

function radiusOf(thing: SessionInfo["things"][number]): number {
  if ("patch" in thing.form) return thing.form.patch.radius;
  if ("sphere" in thing.form) return thing.form.sphere.radius;
  return thing.form.cylinder.radius;
}

export function LiveViewport(props: {
  feed: { current: Feed };
  /** Changes when another simulation is opened: the scene is built again. */
  scene: string;
  camera: LiveCamera;
  /** Asked for when a gesture leaves the mode it was made in. */
  onCamera: (camera: LiveCamera) => void;
  /** Which fly the camera follows. */
  followed: number;
  selected: string | null;
  /** A tool is armed: the next click on the floor places something. */
  placing: boolean;
  onFloor: (x: number, y: number) => void;
  onPick: (name: string | null) => void;
  onDrag: (name: string, x: number, y: number) => void;
}) {
  const host = useRef<HTMLDivElement>(null);
  const live = useRef(props);
  live.current = props;
  const figure = useFigure();

  useEffect(() => {
    const element = host.current;
    const first = live.current.feed.current.info;
    if (!element || !first || !figure) return;
    const arena = first.arena;

    const renderer = new THREE.WebGLRenderer({ antialias: true });
    renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
    renderer.setClearColor(0x06080a);
    element.appendChild(renderer.domElement);
    const scene = new THREE.Scene();
    scene.fog = new THREE.Fog(0x06080a, 80, 600);
    scene.add(new THREE.AmbientLight(0xffffff, 0.75));
    const sun = new THREE.DirectionalLight(0xffffff, 1.4);
    sun.position.set(30, 80, 40);
    scene.add(sun);
    const camera = new THREE.PerspectiveCamera(38, 1, 0.1, 3000);

    // The floor: 5 mm lines, and rings where the wall stands.
    const floor = new THREE.Mesh(
      new THREE.CircleGeometry(arena.radius, 96),
      new THREE.MeshBasicMaterial({ color: 0x0b0e11 }),
    );
    floor.rotation.x = -Math.PI / 2;
    floor.position.y = -0.01;
    scene.add(floor);
    const size = Math.ceil((2 * arena.radius) / 5) * 5;
    // A line every millimetre, and a stronger one every five.
    const fine = new THREE.GridHelper(size, size, 0x12161a, 0x12161a);
    fine.position.y = -0.005;
    scene.add(fine);
    scene.add(new THREE.GridHelper(size, size / 5, 0x2e363e, 0x262d34));
    for (const [height, opacity] of [
      [0, 0.7],
      [arena.wall_height, 0.3],
    ]) {
      const points = Array.from({ length: 128 }, (_, index) => {
        const angle = (index / 128) * 2 * Math.PI;
        return new THREE.Vector3(arena.radius * Math.cos(angle), height, arena.radius * Math.sin(angle));
      });
      scene.add(
        new THREE.LineLoop(
          new THREE.BufferGeometry().setFromPoints(points),
          new THREE.LineBasicMaterial({ color: 0x808c96, transparent: true, opacity }),
        ),
      );
    }
    let drum: THREE.Mesh | null = null;
    let turn = 0;
    if ("stripes" in arena.wall) {
      const { pairs, dark, bright, turn_rate } = arena.wall.stripes;
      turn = turn_rate;
      drum = new THREE.Mesh(
        new THREE.CylinderGeometry(arena.radius, arena.radius, arena.wall_height, 96, 1, true),
        new THREE.MeshBasicMaterial({
          map: stripes(pairs, dark, bright),
          side: THREE.BackSide,
          transparent: true,
          opacity: 0.55,
        }),
      );
      drum.position.y = arena.wall_height / 2;
      scene.add(drum);
    }

    const kit = makeKit(figure);
    const flies: FlyModel[] = [];
    // Each point of a path with the tick it was seen at, so that looking back
    // draws the path up to then.
    const trails: { line: THREE.Line; points: Float32Array; ticks: number[] }[] = [];
    for (let index = 0; index < first.flies; index += 1) {
      const colour = FLY_COLOURS[index % FLY_COLOURS.length];
      const fly = makeFly(kit, colour);
      scene.add(fly.whole);
      flies.push(fly);
      const points = new Float32Array(TRAIL * 3);
      const geometry = new THREE.BufferGeometry();
      geometry.setAttribute("position", new THREE.BufferAttribute(points, 3));
      geometry.setDrawRange(0, 0);
      const line = new THREE.Line(
        geometry,
        new THREE.LineBasicMaterial({ color: colour, transparent: true, opacity: 0.55 }),
      );
      line.frustumCulled = false;
      scene.add(line);
      trails.push({ line, points, ticks: [] });
    }

    // The things of the world, made again whenever the description changes.
    let things: { name: string; radius: number; object: THREE.Object3D }[] = [];
    let built = -1;
    const mark = new THREE.Mesh(
      new THREE.RingGeometry(1, 1.06, 64),
      new THREE.MeshBasicMaterial({ color: 0xc5f04a, side: THREE.DoubleSide, transparent: true, opacity: 0.9 }),
    );
    mark.rotation.x = -Math.PI / 2;
    mark.visible = false;
    scene.add(mark);
    const dispose = (object: THREE.Object3D) => {
      object.traverse((one) => {
        const mesh = one as THREE.Mesh;
        mesh.geometry?.dispose();
        const material = mesh.material as THREE.Material | THREE.Material[] | undefined;
        if (Array.isArray(material)) material.forEach((each) => each.dispose());
        else material?.dispose();
      });
    };
    const rebuild = (info: SessionInfo) => {
      for (const thing of things) {
        scene.remove(thing.object);
        dispose(thing.object);
      }
      things = info.things.map((thing) => {
        const object = makeThing(thing);
        object.position.copy(place(...thing.position));
        scene.add(object);
        return { name: thing.name, radius: radiusOf(thing), object };
      });
      built = info.structure;
    };

    const resize = () => {
      const width = element.clientWidth;
      const height = element.clientHeight;
      if (width === 0 || height === 0) return;
      renderer.setSize(width, height, false);
      camera.aspect = width / height;
      camera.updateProjectionMatrix();
    };
    const observer = new ResizeObserver(resize);
    observer.observe(element);
    resize();

    // The camera: a bearing, a height and a distance about what it looks at,
    // and the height it looks down from in the view from above.
    const orbit = { bearing: 0.95, lift: 0.4, reach: 20, top: arena.radius * 2.75 };
    // What the free camera looks at, in the picture's own coordinates.
    const spot = new THREE.Vector3();
    let mode: LiveCamera | null = null;
    const target = new THREE.Vector3();
    let settled = false;
    // How far the view has been slid from its centre, in the simulation's x and y.
    const pan = { x: 0, y: 0 };

    // Where on the floor the pointer is, in the simulation's millimetres.
    const caster = new THREE.Raycaster();
    const ground = new THREE.Plane(new THREE.Vector3(0, 1, 0), 0);
    const onFloor = (event: PointerEvent, through: THREE.Camera = camera): [number, number] | null => {
      const box = renderer.domElement.getBoundingClientRect();
      const pointer = new THREE.Vector2(
        ((event.clientX - box.left) / box.width) * 2 - 1,
        -((event.clientY - box.top) / box.height) * 2 + 1,
      );
      caster.setFromCamera(pointer, through);
      const hit = new THREE.Vector3();
      return caster.ray.intersectPlane(ground, hit) ? [hit.x, -hit.z] : null;
    };
    const under = (x: number, y: number): string | null => {
      let best: string | null = null;
      let nearest = Infinity;
      for (const thing of things) {
        const distance = Math.hypot(thing.object.position.x - x, -thing.object.position.z - y);
        if (distance <= thing.radius + 1 && distance < nearest) {
          nearest = distance;
          best = thing.name;
        }
      }
      return best;
    };
    let press: {
      x: number;
      y: number;
      moved: boolean;
      thing: string | null;
      sent: number;
      /** If the view is being slid: the point of the floor that was grabbed,
       * with the camera, the slide and the free camera's spot as they were then. */
      grabbed: {
        at: [number, number];
        camera: THREE.Camera;
        pan: { x: number; y: number };
        spot: THREE.Vector3;
      } | null;
      /** If the view is being turned: the point it turns about, and the
       * bearing, the height and the spot as they were then. */
      turned: { about: THREE.Vector3; bearing: number; lift: number; spot: THREE.Vector3 } | null;
    } | null = null;
    const down = (event: PointerEvent) => {
      const at = onFloor(event);
      const thing = at ? under(at[0], at[1]) : null;
      const grabbed = thing !== null && thing === live.current.selected && !live.current.placing;
      const sliding = event.metaKey || event.ctrlKey || event.button === 1;
      const turning = event.altKey && !sliding;
      if (turning && live.current.camera === "top") {
        // The view from above does not turn: it becomes the free camera,
        // which does.
        live.current.onCamera("free");
        return;
      }
      press = {
        x: event.clientX,
        y: event.clientY,
        moved: false,
        thing: grabbed && !sliding && !turning ? thing : null,
        sent: 0,
        grabbed: sliding && at ? { at, camera: camera.clone(), pan: { ...pan }, spot: spot.clone() } : null,
        turned: turning
          ? {
              about: at ? new THREE.Vector3(at[0], 0, -at[1]) : spot.clone(),
              bearing: orbit.bearing,
              lift: orbit.lift,
              spot: spot.clone(),
            }
          : null,
      };
      renderer.domElement.setPointerCapture(event.pointerId);
    };
    const move = (event: PointerEvent) => {
      if (!press) return;
      const [dx, dy] = [event.clientX - press.x, event.clientY - press.y];
      if (!press.moved && Math.hypot(dx, dy) < 4) return;
      press.moved = true;
      if (press.grabbed !== null) {
        // The floor is held where it was taken: the view slides until that
        // point is under the pointer again.
        // Worked out through the camera as it was when the floor was taken,
        // so that it does not depend on how often the picture is drawn.
        const at = onFloor(event, press.grabbed.camera);
        if (at) {
          const [x, y] = [at[0] - press.grabbed.at[0], at[1] - press.grabbed.at[1]];
          if (live.current.camera === "free") {
            spot.set(press.grabbed.spot.x - x, 0, press.grabbed.spot.z + y);
          } else {
            pan.x = press.grabbed.pan.x - x;
            pan.y = press.grabbed.pan.y - y;
          }
          settled = false;
        }
        return;
      }
      if (press.turned !== null) {
        // Sideways turns the view, up and down tilts it. Following, it turns
        // about the fly. Free, it turns about the point that was under the
        // pointer, which stays where it is in the world.
        const turn = -(event.clientX - press.x) * 0.008;
        const { about, bearing, lift } = press.turned;
        orbit.bearing = bearing + turn;
        orbit.lift = Math.min(Math.max(lift + (event.clientY - press.y) * 0.006, 0.05), 1.5);
        if (live.current.camera === "free") {
          const [x, z] = [press.turned.spot.x - about.x, press.turned.spot.z - about.z];
          const [sin, cos] = [Math.sin(turn), Math.cos(turn)];
          spot.set(about.x + x * cos + z * sin, 0, about.z - x * sin + z * cos);
          settled = false;
        }
        return;
      }
      if (press.thing !== null) {
        // The thing is asked to go where the pointer is; it is drawn where the
        // simulation then puts it.
        const at = onFloor(event);
        const now = performance.now();
        if (at && now - press.sent > 50) {
          press.sent = now;
          live.current.onDrag(press.thing, at[0], at[1]);
        }
        return;
      }
    };
    const up = (event: PointerEvent) => {
      const was = press;
      press = null;
      if (!was || was.moved) return;
      const at = onFloor(event);
      if (!at) return;
      if (live.current.placing) live.current.onFloor(at[0], at[1]);
      else live.current.onPick(under(at[0], at[1]));
    };
    const wheel = (event: WheelEvent) => {
      event.preventDefault();
      const scale = Math.exp(event.deltaY * 0.0015);
      if (live.current.camera === "top") {
        orbit.top = Math.min(Math.max(orbit.top * scale, 10), arena.radius * 4);
      } else {
        orbit.reach = Math.min(Math.max(orbit.reach * scale, 4), arena.radius * 3);
      }
    };
    const canvas = renderer.domElement;
    canvas.addEventListener("pointerdown", down);
    canvas.addEventListener("pointermove", move);
    canvas.addEventListener("pointerup", up);
    canvas.addEventListener("wheel", wheel, { passive: false });
    const centre = () => {
      pan.x = 0;
      pan.y = 0;
      const fly = (flies[live.current.followed] ?? flies[0]).group.position;
      spot.set(fly.x, 0, fly.z);
      settled = false;
    };
    const menu = (event: Event) => event.preventDefault();
    canvas.addEventListener("dblclick", centre);
    canvas.addEventListener("contextmenu", menu);

    let lastTick = -1;
    let handle = 0;
    let before = performance.now();
    const draw = () => {
      handle = requestAnimationFrame(draw);
      const present = performance.now();
      // The camera closes on the fly over about a tenth of a second, however
      // many frames that is.
      const closing = 1 - Math.exp(-(present - before) / 120);
      before = present;
      const { info, snap } = live.current.feed.current;
      if (!info) return;
      if (info.structure !== built) rebuild(info);
      canvas.style.cursor = live.current.placing ? "crosshair" : "default";

      // A snapshot made under another description has other things in it: the
      // flies are drawn from it and the things are left where they were.
      const current = snap !== null && snap.structure === info.structure;
      if (snap) {
        const values = snap.values.flies;
        const width = info.names.fly_fields.length;
        // Where the parts of each body that has parts are: one fly's after
        // another's.
        const placed = snap.values.parts;
        let partsAt = 0;
        flies.forEach((fly, index) => {
          const at = index * width;
          const from = partsAt;
          const jointed = info.bodies?.[index] ?? 0;
          partsAt += jointed * 7;
          if (!values || at + width > values.length) return;
          poseFly(
            fly,
            {
              position: [values[at], values[at + 1], values[at + 2]],
              yaw: values[at + 3],
              pitch: values[at + 4],
              roll: values[at + 5],
              airborne: values[at + 6] > 0.5,
              proboscis: values[at + 7],
              leg_phase: values[at + 8],
              speed: values[at + 9],
            },
            jointed > 0 ? placed : null,
            from,
          );
          const trail = trails[index];
          const count = trail.ticks.length;
          if (count < TRAIL && (count === 0 || snap.tick > trail.ticks[count - 1])) {
            trail.points.set([values[at], values[at + 2] + 0.03, -values[at + 1]], count * 3);
            trail.ticks.push(snap.tick);
            (trail.line.geometry.getAttribute("position") as THREE.BufferAttribute).needsUpdate = true;
          }
          if (snap.tick !== lastTick) {
            // The path up to the tick that is shown.
            let shown = trail.ticks.length;
            while (shown > 0 && trail.ticks[shown - 1] > snap.tick) shown -= 1;
            trail.line.geometry.setDrawRange(0, shown);
          }
        });
        lastTick = snap.tick;
        if (current && snap.values.things) {
          const placed = snap.values.things;
          const each = info.names.thing_fields.length;
          things.forEach((thing, index) => {
            const at = index * each;
            if (at + each > placed.length) return;
            thing.object.position.copy(place(placed[at], placed[at + 1], placed[at + 2]));
          });
        }
        if (drum) drum.rotation.y = turn * snap.seconds;
      }
      const chosen = things.find((thing) => thing.name === live.current.selected);
      mark.visible = chosen !== undefined;
      if (chosen) {
        mark.position.set(chosen.object.position.x, 0.04, chosen.object.position.z);
        mark.scale.setScalar(chosen.radius + 0.6);
      }

      const fly = (flies[live.current.followed] ?? flies[0]).group.position;
      const wanted = live.current.camera;
      if (wanted !== mode) {
        // Changing how the camera is held does not move the picture, but for
        // the view from above, which is of the arena.
        if (wanted === "free") {
          if (mode === "top") {
            spot.set(pan.x, 0, -pan.y);
            orbit.bearing = 0;
            orbit.lift = 1.2;
            orbit.reach = Math.min(orbit.top, arena.radius * 3);
          } else {
            spot.set(target.x, 0, target.z);
          }
        } else {
          pan.x = 0;
          pan.y = 0;
        }
        settled = false;
        mode = wanted;
      }
      if (mode === "top") {
        target.set(pan.x, 0, -pan.y);
        camera.position.set(target.x, orbit.top, target.z + 0.001);
      } else {
        const aim =
          mode === "free"
            ? spot.clone()
            : new THREE.Vector3(fly.x + pan.x, Math.max(fly.y, 0.4), fly.z - pan.y);
        if (settled) target.lerp(aim, closing);
        else target.copy(aim);
        settled = true;
        const { bearing, lift, reach } = orbit;
        camera.position.set(
          target.x + reach * Math.cos(lift) * Math.sin(bearing),
          target.y + reach * Math.sin(lift),
          target.z + reach * Math.cos(lift) * Math.cos(bearing),
        );
      }
      camera.lookAt(target);
      renderer.render(scene, camera);
    };
    draw();

    return () => {
      cancelAnimationFrame(handle);
      observer.disconnect();
      canvas.removeEventListener("pointerdown", down);
      canvas.removeEventListener("pointermove", move);
      canvas.removeEventListener("pointerup", up);
      canvas.removeEventListener("wheel", wheel);
      canvas.removeEventListener("dblclick", centre);
      canvas.removeEventListener("contextmenu", menu);
      renderer.dispose();
      dispose(scene);
      element.removeChild(canvas);
    };
  }, [props.scene, figure]);

  return <div ref={host} style={{ position: "absolute", inset: 0 }} />;
}

// A view of the world one fly ran in, drawn from its film at the time on the
// shared clock. Nothing here simulates: every position is one the core computed.
//
// The simulation's axes are x east, y north, z up, in millimetres. three.js has
// y up, so a point (x, y, z) is drawn at (x, z, -y).

import { useEffect, useRef } from "react";
import * as THREE from "three";

import type { Film, Pose, Thing } from "../types";

export type CameraMode = "follow" | "top";

export const place = (x: number, y: number, z: number) => new THREE.Vector3(x, z, -y);

/** Where the feet rest, in the body's frame (x forwards, y left), as the core's
 * reduced body has them: front, middle, hind; left then right. */
const FEET: [number, number][] = [
  [1.0, 0.8],
  [0.0, 1.2],
  [-1.0, 0.9],
  [1.0, -0.8],
  [0.0, -1.2],
  [-1.0, -0.9],
];
/** The legs step as two tripods, half a cycle apart. */
const TRIPOD = [0, 0.5, 0, 0.5, 0, 0.5];

export interface FlyModel {
  group: THREE.Group;
  legs: THREE.Line[];
  proboscis: THREE.Mesh;
  wings: THREE.Mesh[];
}

/** A plain drawn fly, about 2.5 mm long. It stands in for a proper model. */
export function makeFly(colour: string): FlyModel {
  const group = new THREE.Group();
  const body = new THREE.MeshLambertMaterial({ color: 0x9aa5ae });
  const part = (radius: number, scale: [number, number, number], at: [number, number, number]) => {
    const mesh = new THREE.Mesh(new THREE.SphereGeometry(radius, 20, 14), body);
    mesh.scale.set(...scale);
    mesh.position.copy(place(...at));
    group.add(mesh);
    return mesh;
  };
  part(0.42, [1.15, 0.95, 0.95], [0.25, 0, 0.55]); // thorax
  part(0.4, [1.7, 0.95, 0.85], [-0.8, 0, 0.48]); // abdomen
  part(0.3, [0.9, 1.1, 1.0], [0.95, 0, 0.6]); // head
  const eye = new THREE.MeshLambertMaterial({ color: 0xc4513b });
  for (const side of [1, -1]) {
    const mesh = new THREE.Mesh(new THREE.SphereGeometry(0.2, 14, 10), eye);
    mesh.position.copy(place(1.0, 0.22 * side, 0.66));
    group.add(mesh);
  }
  const wing = new THREE.MeshBasicMaterial({
    color: 0xcfe3ee,
    transparent: true,
    opacity: 0.22,
    side: THREE.DoubleSide,
    depthWrite: false,
  });
  const wings = [1, -1].map((side) => {
    const mesh = new THREE.Mesh(new THREE.CircleGeometry(1, 24), wing);
    mesh.scale.set(1.25, 0.42, 1);
    mesh.rotation.x = -Math.PI / 2;
    mesh.rotation.z = -side * 0.22;
    mesh.position.copy(place(-0.75, 0.3 * side, 0.92));
    group.add(mesh);
    return mesh;
  });
  const line = new THREE.LineBasicMaterial({ color: 0xc8d2da });
  const legs = FEET.map(() => {
    const geometry = new THREE.BufferGeometry().setFromPoints([
      new THREE.Vector3(),
      new THREE.Vector3(),
      new THREE.Vector3(),
    ]);
    const leg = new THREE.Line(geometry, line);
    group.add(leg);
    return leg;
  });
  const proboscis = new THREE.Mesh(
    new THREE.CylinderGeometry(0.05, 0.05, 1, 8),
    new THREE.MeshLambertMaterial({ color: 0xd9c6a0 }),
  );
  group.add(proboscis);
  // A ring on the floor in the arm's colour, so that the flies can be told apart.
  const ring = new THREE.Mesh(
    new THREE.RingGeometry(1.9, 2.05, 40),
    new THREE.MeshBasicMaterial({ color: colour, transparent: true, opacity: 0.55, side: THREE.DoubleSide }),
  );
  ring.rotation.x = -Math.PI / 2;
  ring.position.y = 0.02;
  ring.name = "ring";
  group.add(ring);
  return { group, legs, proboscis, wings };
}

export function poseFly(fly: FlyModel, pose: Pose) {
  const [x, y, z] = pose.position;
  fly.group.position.copy(place(x, y, z));
  fly.group.rotation.order = "YZX";
  fly.group.rotation.set(-pose.roll, pose.yaw, -pose.pitch);
  const walking = !pose.airborne && pose.speed > 0.5;
  fly.legs.forEach((leg, index) => {
    const [restX, restY] = FEET[index];
    const side = Math.sign(restY);
    // A foot swings forwards and back along the body as its tripod steps.
    const swing = walking ? 0.28 * Math.sin(2 * Math.PI * (pose.leg_phase + TRIPOD[index])) : 0;
    const lift = walking ? Math.max(0, 0.18 * Math.cos(2 * Math.PI * (pose.leg_phase + TRIPOD[index]))) : 0;
    const hip = place(restX * 0.35 + 0.2, 0.22 * side, 0.45);
    const foot = pose.airborne
      ? place(restX * 0.6 + 0.1, restY * 0.75, 0.05)
      : place(restX + swing, restY, lift);
    const knee = place((hip.x + foot.x) / 2, restY * 0.72, 0.78);
    const positions = leg.geometry.getAttribute("position") as THREE.BufferAttribute;
    positions.setXYZ(0, hip.x, hip.y, hip.z);
    positions.setXYZ(1, knee.x, knee.y, knee.z);
    positions.setXYZ(2, foot.x, foot.y, foot.z);
    positions.needsUpdate = true;
  });
  // The proboscis swings down and forwards as it comes out, as in the core.
  const length = 0.12 + 0.5 * pose.proboscis;
  const from = place(1.1, 0, 0.45);
  fly.proboscis.scale.set(1, length, 1);
  fly.proboscis.position.set(from.x + 0.1 * pose.proboscis, from.y - length / 2, from.z);
  fly.proboscis.visible = pose.proboscis > 0.03;
  // In the air the wings are spread.
  fly.wings.forEach((wing, index) => {
    const side = index === 0 ? 1 : -1;
    wing.rotation.z = -side * (pose.airborne ? 1.15 : 0.22);
  });
  const ring = fly.group.getObjectByName("ring");
  if (ring) ring.visible = !pose.airborne;
}

export function makeThing(thing: Thing): THREE.Object3D {
  const shade = new THREE.Color().setScalar(0.12 + 0.5 * thing.luminance);
  const tasty = Object.keys(thing.taste).length > 0;
  if ("patch" in thing.form) {
    const group = new THREE.Group();
    const disc = new THREE.Mesh(
      new THREE.CircleGeometry(thing.form.patch.radius, 64),
      new THREE.MeshBasicMaterial({
        color: tasty ? 0xffe08a : shade,
        transparent: true,
        opacity: tasty ? 0.16 : 0.5,
        depthWrite: false,
      }),
    );
    disc.rotation.x = -Math.PI / 2;
    disc.position.y = 0.01;
    const edge = new THREE.LineLoop(
      new THREE.BufferGeometry().setFromPoints(
        Array.from({ length: 96 }, (_, index) => {
          const angle = (index / 96) * 2 * Math.PI;
          const radius = "patch" in thing.form ? thing.form.patch.radius : 0;
          return new THREE.Vector3(radius * Math.cos(angle), 0.02, radius * Math.sin(angle));
        }),
      ),
      new THREE.LineDashedMaterial({ color: tasty ? 0xffe08a : 0x808c96, dashSize: 0.6, gapSize: 0.4 }),
    );
    edge.computeLineDistances();
    group.add(disc, edge);
    return group;
  }
  if ("sphere" in thing.form) {
    const group = new THREE.Group();
    const radius = thing.form.sphere.radius;
    const solid = new THREE.Mesh(
      new THREE.SphereGeometry(radius, 28, 18),
      new THREE.MeshLambertMaterial({
        color: tasty ? 0xffe08a : shade,
        transparent: tasty,
        opacity: tasty ? 0.45 : 1,
      }),
    );
    const outline = new THREE.LineSegments(
      new THREE.EdgesGeometry(new THREE.SphereGeometry(radius * 1.002, 12, 8)),
      new THREE.LineBasicMaterial({ color: 0xe7ebee, transparent: true, opacity: 0.25 }),
    );
    group.add(solid, outline);
    return group;
  }
  const { radius, height } = thing.form.cylinder;
  const post = new THREE.Mesh(
    new THREE.CylinderGeometry(radius, radius, height, 28),
    new THREE.MeshLambertMaterial({ color: shade }),
  );
  post.geometry.translate(0, height / 2, 0);
  return post;
}

/** The wall's stripes, as a strip of dark and bright bands. */
export function stripes(pairs: number, dark: number, bright: number): THREE.Texture {
  const canvas = document.createElement("canvas");
  canvas.width = pairs * 2 * 8;
  canvas.height = 4;
  const context = canvas.getContext("2d")!;
  for (let band = 0; band < pairs * 2; band += 1) {
    const level = Math.round(255 * (band % 2 === 0 ? dark : bright));
    context.fillStyle = `rgb(${level},${level},${level})`;
    context.fillRect(band * 8, 0, 8, 4);
  }
  const texture = new THREE.CanvasTexture(canvas);
  texture.magFilter = THREE.NearestFilter;
  texture.wrapS = THREE.RepeatWrapping;
  return texture;
}

export function Viewport(props: {
  film: Film;
  colour: string;
  clock: { current: number };
  camera: CameraMode;
}) {
  const host = useRef<HTMLDivElement>(null);
  const mode = useRef<CameraMode>(props.camera);
  mode.current = props.camera;

  useEffect(() => {
    const { film, colour, clock } = props;
    const element = host.current;
    if (!element || !film.scenario) return;
    const arena = film.scenario.world.arena;

    const renderer = new THREE.WebGLRenderer({ antialias: true });
    renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
    renderer.setClearColor(0x06080a);
    element.appendChild(renderer.domElement);
    const scene = new THREE.Scene();
    scene.fog = new THREE.Fog(0x06080a, 60, 420);
    scene.add(new THREE.AmbientLight(0xffffff, 0.75));
    const sun = new THREE.DirectionalLight(0xffffff, 1.4);
    sun.position.set(30, 80, 40);
    scene.add(sun);
    const camera = new THREE.PerspectiveCamera(38, 1, 0.1, 2000);

    // The floor: 5 mm lines, and a ring where the wall stands.
    const floor = new THREE.Mesh(
      new THREE.CircleGeometry(arena.radius, 96),
      new THREE.MeshBasicMaterial({ color: 0x0b0e11 }),
    );
    floor.rotation.x = -Math.PI / 2;
    floor.position.y = -0.01;
    scene.add(floor);
    const size = Math.ceil((2 * arena.radius) / 5) * 5;
    const grid = new THREE.GridHelper(size, size / 5, 0x2e363e, 0x1a1f25);
    scene.add(grid);
    const rim = (height: number, opacity: number) => {
      const points = Array.from({ length: 128 }, (_, index) => {
        const angle = (index / 128) * 2 * Math.PI;
        return new THREE.Vector3(arena.radius * Math.cos(angle), height, arena.radius * Math.sin(angle));
      });
      const loop = new THREE.LineLoop(
        new THREE.BufferGeometry().setFromPoints(points),
        new THREE.LineBasicMaterial({ color: 0x808c96, transparent: true, opacity }),
      );
      scene.add(loop);
    };
    rim(0, 0.7);
    rim(arena.wall_height, 0.3);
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

    const things = film.things.map((thing) => {
      const object = makeThing(thing);
      object.visible = false;
      scene.add(object);
      return object;
    });
    const fly = makeFly(colour);
    scene.add(fly.group);

    // Where the fly has been.
    const path = new Float32Array(film.frames.length * 3);
    film.frames.forEach((frame, index) => {
      const [x, y, z] = frame.flies[0].position;
      path.set([x, z + 0.03, -y], index * 3);
    });
    const trailGeometry = new THREE.BufferGeometry();
    trailGeometry.setAttribute("position", new THREE.BufferAttribute(path, 3));
    const trail = new THREE.Line(
      trailGeometry,
      new THREE.LineBasicMaterial({ color: colour, transparent: true, opacity: 0.55 }),
    );
    scene.add(trail);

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

    const seconds = film.tick_ms / 1000;
    const target = new THREE.Vector3();
    let handle = 0;
    const draw = () => {
      handle = requestAnimationFrame(draw);
      const last = film.frames.length - 1;
      if (last < 0) return;
      const at = Math.min(Math.max(clock.current / seconds - 1, 0), last);
      const index = Math.min(Math.floor(at), last);
      const next = Math.min(index + 1, last);
      const blend = at - index;
      const a = film.frames[index].flies[0];
      const b = film.frames[next].flies[0];
      const mix = (from: number, to: number) => from + (to - from) * blend;
      poseFly(fly, {
        position: [
          mix(a.position[0], b.position[0]),
          mix(a.position[1], b.position[1]),
          mix(a.position[2], b.position[2]),
        ],
        yaw: mix(a.yaw, b.yaw),
        pitch: mix(a.pitch, b.pitch),
        roll: mix(a.roll, b.roll),
        airborne: a.airborne,
        proboscis: mix(a.proboscis, b.proboscis),
        leg_phase: a.leg_phase,
        speed: a.speed,
      });
      things.forEach((object) => {
        object.visible = false;
      });
      const placedNext = new Map(film.frames[next].things);
      for (const [which, position] of film.frames[index].things) {
        const object = things[which];
        const later = placedNext.get(which) ?? position;
        object.visible = true;
        object.position.copy(
          place(mix(position[0], later[0]), mix(position[1], later[1]), mix(position[2], later[2])),
        );
      }
      if (drum) drum.rotation.y = turn * clock.current;
      trail.geometry.setDrawRange(0, index + 1);

      const [x, y, z] = [fly.group.position.x, fly.group.position.y, fly.group.position.z];
      if (mode.current === "top") {
        const reach = arena.radius * 2.75;
        camera.position.set(0, reach, 0.001);
        target.set(0, 0, 0);
      } else {
        // A fixed bearing, so that turning shows as turning.
        target.lerp(new THREE.Vector3(x, Math.max(y, 0.4), z), 0.2);
        camera.position.set(target.x + 7.5, target.y + 5.5, target.z + 10.5);
      }
      camera.lookAt(target);
      renderer.render(scene, camera);
    };
    draw();

    return () => {
      cancelAnimationFrame(handle);
      observer.disconnect();
      renderer.dispose();
      scene.traverse((object) => {
        const mesh = object as THREE.Mesh;
        mesh.geometry?.dispose();
        const material = mesh.material as THREE.Material | THREE.Material[] | undefined;
        if (Array.isArray(material)) material.forEach((one) => one.dispose());
        else material?.dispose();
      });
      element.removeChild(renderer.domElement);
    };
    // The scene is rebuilt only for another film.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [props.film, props.colour]);

  return <div ref={host} style={{ position: "absolute", inset: 0 }} />;
}

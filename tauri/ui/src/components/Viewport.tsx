// A view of the world one fly ran in, drawn from its film at the time on the
// shared clock. Nothing here simulates: every position is one the core computed.
//
// The simulation's axes are x east, y north, z up, in millimetres. three.js has
// y up, so a point (x, y, z) is drawn at (x, z, -y). The fly is the core's
// figure (FlyFigure.ts).

import { useEffect, useRef } from "react";
import * as THREE from "three";

import type { Film, Thing } from "../types";
import { blend, makeFly, makeKit, place, poseFly, useFigure } from "./FlyFigure";

export type CameraMode = "follow" | "top";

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
  const figure = useFigure();

  useEffect(() => {
    const { film, colour, clock } = props;
    const element = host.current;
    if (!element || !film.scenario || !figure) return;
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
    const fly = makeFly(makeKit(figure), colour);
    scene.add(fly.whole);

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
      const share = at - index;
      const a = film.frames[index].flies[0];
      const b = film.frames[next].flies[0];
      const mix = (from: number, to: number) => from + (to - from) * share;
      // Where each part of a body with parts is, between this tick's places
      // and the next's.
      const [parts, partsNext] = [film.frames[index].parts?.[0], film.frames[next].parts?.[0]];
      const placed =
        parts && parts.length > 0 ? blend(parts.flat(), (partsNext ?? parts).flat(), share) : null;
      poseFly(
        fly,
        {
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
        },
        placed,
      );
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
  }, [props.film, props.colour, figure]);

  return <div ref={host} style={{ position: "absolute", inset: 0 }} />;
}

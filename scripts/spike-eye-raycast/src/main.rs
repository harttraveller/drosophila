// spike-eye-raycast: throwaway measurement, not production code.
//
// What it measures (all single-threaded, f32, headless):
//   1. Wall-clock cost of one "eye frame" for one fly: 1,772 rays (892 right + 880 left
//      ommatidia on a hex lattice, ~180 deg x 150 deg per eye) cast against scenes of
//      10 / 100 / 1,000 / 10,000 primitives (balls, cuboids, cylinders, capsules) plus four
//      walls and an analytic ground plane, using
//        - parry3d's BVH with parry3d's own per-shape ray casts,
//        - parry3d's BVH with hand-written per-shape ray casts,
//        - rapier3d's QueryPipeline (BroadPhaseBvh + ColliderSet),
//        - brute force loops with no acceleration structure.
//   2. The cost of the measurements on top: Lambert luminance, a Hassenstein-Reichardt
//      motion detector over hex neighbours, and analytic per-object loom / small-target
//      measures with a one-ray occlusion check (plus optional shadow rays).
//   3. The cost of keeping the BVH current when 10% of the objects move every frame, for
//      several update strategies.
//   4. Determinism: same frame sequence twice, hash of all hit distances and object ids;
//      BVH structure hash; 1/2/4/8 threads; BVH vs brute force.
//   5. Accuracy of each ray-vs-shape test against an f64 signed-distance reference, in
//      metre and in millimetre world units (parry3d's cylinder ray cast is GJK-based and
//      its tolerances are absolute, which matters for millimetre-sized objects).
//
// Exact command (run from this directory, scripts/spike-eye-raycast/):
//
//   CARGO_TARGET_DIR=/tmp/drosophila-spike-eye \
//     cargo run --release
//
// Options: `--frames N` (default 1000 timed frames per configuration, after 100 warm-up
// frames), `--out PATH` (default results.json in this directory), `--quick` (skip the
// slow brute-force and 10,000-object configurations; for smoke testing only),
// `--diagnose` (no timing: per-shape breakdown of where the casters disagree and which
// one is right).
// Cross-check of floating-point backends:
//   ... cargo run --release --features enhanced-determinism -- --out /dev/null
// and compare the printed hashes with the default build.

use std::fmt::Write as _;
use std::hint::black_box;
use std::time::Instant;

use parry3d::bounding_volume::Aabb;
use parry3d::math::{Pose, Rot3 as Quat, Vec3};
use parry3d::partitioning::{Bvh, BvhBuildStrategy, BvhLeafUpdateStatus, BvhWorkspace, TraversalAction};
use parry3d::query::{Ray, RayCast};
use parry3d::shape::{Ball, Capsule, Cuboid, Cylinder};

use rapier3d::prelude::{
    BroadPhaseBvh, ColliderBuilder, ColliderHandle, ColliderSet, IntegrationParameters,
    QueryFilter, QueryPipeline, RigidBodySet,
};

// ----------------------------------------------------------------------------------------
// Constants
// ----------------------------------------------------------------------------------------

const N_RIGHT: usize = 892;
const N_LEFT: usize = 880;
const N_RAYS: usize = N_RIGHT + N_LEFT;
const DT: f32 = 0.01; // 100 Hz eye rate
const FAR: f32 = 4.0; // metres; larger than the arena diagonal
const ARENA_HALF: f32 = 0.5; // 1 m x 1 m arena
const WALL_HEIGHT: f32 = 0.3;
const SKY: u32 = u32::MAX;
const GROUND: u32 = u32::MAX - 1;
const NONE: u32 = u32::MAX;
const LOOM_RANGE: f32 = 0.15; // metres
const LOOM_MIN_THETA: f32 = 1.0 * std::f32::consts::PI / 180.0;
const EMD_TAU: f32 = 0.035; // seconds
const SEED: u64 = 0x00D2_0507_11A5_EED5;

// ----------------------------------------------------------------------------------------
// Tiny deterministic RNG (splitmix64)
// ----------------------------------------------------------------------------------------

struct Rng(u64);
impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// Uniform in [0, 1).
    fn f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }
    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f32()
    }
}

// ----------------------------------------------------------------------------------------
// Scene
// ----------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Ball,
    Cuboid,
    Cylinder,
    Capsule,
}

/// One primitive. `dims`: Ball (r,0,0); Cuboid half extents; Cylinder / Capsule
/// (radius, half_height, 0) with the axis along local Y (parry convention).
#[derive(Clone, Copy)]
struct Obj {
    kind: Kind,
    pos: Vec3,
    rot: Quat,
    inv_rot: Quat,
    dims: Vec3,
    bound_r: f32,
    albedo: Vec3,
}

#[derive(Clone, Copy)]
enum PShape {
    Ball(Ball),
    Cuboid(Cuboid),
    Cylinder(Cylinder),
    Capsule(Capsule),
}

#[derive(Clone, Copy)]
struct Mover {
    idx: usize,
    theta: f32,
    omega: f32,
    speed: f32,
}

#[derive(Clone)]
struct Scene {
    n_objects: usize, // excluding the four walls
    objs: Vec<Obj>,   // objects, then four walls
    pshapes: Vec<PShape>,
    aabbs: Vec<Aabb>,
    movers: Vec<Mover>,
}

fn make_obj(kind: Kind, pos: Vec3, rot: Quat, dims: Vec3, albedo: Vec3) -> Obj {
    let bound_r = match kind {
        Kind::Ball => dims.x,
        Kind::Cuboid => dims.length(),
        Kind::Cylinder => (dims.x * dims.x + dims.y * dims.y).sqrt(),
        Kind::Capsule => dims.x + dims.y,
    };
    Obj { kind, pos, rot, inv_rot: rot.inverse(), dims, bound_r, albedo }
}

fn pshape_of(o: &Obj) -> PShape {
    match o.kind {
        Kind::Ball => PShape::Ball(Ball::new(o.dims.x)),
        Kind::Cuboid => PShape::Cuboid(Cuboid::new(o.dims)),
        Kind::Cylinder => PShape::Cylinder(Cylinder::new(o.dims.y, o.dims.x)),
        Kind::Capsule => PShape::Capsule(Capsule::new_y(o.dims.y, o.dims.x)),
    }
}

fn aabb_of(o: &Obj, s: &PShape) -> Aabb {
    let pose = Pose::from_parts(o.pos, o.rot);
    match s {
        PShape::Ball(b) => b.aabb(&pose),
        PShape::Cuboid(b) => b.aabb(&pose),
        PShape::Cylinder(b) => b.aabb(&pose),
        PShape::Capsule(b) => b.aabb(&pose),
    }
}

fn make_scene(n: usize) -> Scene {
    let mut rng = Rng(SEED ^ (n as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let mut objs = Vec::with_capacity(n + 4);
    let mut movers = Vec::new();
    let half_pi = std::f32::consts::FRAC_PI_2;
    let two_pi = std::f32::consts::TAU;
    for i in 0..n {
        let albedo = Vec3::new(rng.range(0.1, 0.9), rng.range(0.1, 0.9), rng.range(0.1, 0.9));
        let x = rng.range(-0.47, 0.47);
        let y = rng.range(-0.47, 0.47);
        if i % 10 == 9 {
            // Another fly: capsule 2.5 mm long, 1 mm thick. Half of them walk, half fly.
            let walking = rng.f32() < 0.5;
            let z = if walking { 0.0006 } else { rng.range(0.002, 0.1) };
            let theta = rng.range(0.0, two_pi);
            let omega = rng.range(-3.0, 3.0);
            let speed = if walking { 0.02 } else { 0.3 };
            let rot = Quat::from_rotation_z(theta - half_pi);
            objs.push(make_obj(
                Kind::Capsule,
                Vec3::new(x, y, z),
                rot,
                Vec3::new(0.0005, 0.00075, 0.0),
                albedo,
            ));
            movers.push(Mover { idx: i, theta, omega, speed });
            continue;
        }
        // Static clutter: characteristic half-size log-uniform in [0.5 mm, 10 mm].
        let h = 0.0005 * 20.0f32.powf(rng.f32());
        let kind = match rng.next_u64() % 4 {
            0 => Kind::Ball,
            1 => Kind::Cuboid,
            2 => Kind::Cylinder,
            _ => Kind::Capsule,
        };
        let dims = match kind {
            Kind::Ball => Vec3::new(h, 0.0, 0.0),
            Kind::Cuboid => {
                Vec3::new(h * rng.range(0.5, 1.5), h * rng.range(0.5, 1.5), h * rng.range(0.5, 1.5))
            }
            Kind::Cylinder | Kind::Capsule => {
                Vec3::new(h * rng.range(0.3, 1.0), h * rng.range(0.5, 2.0), 0.0)
            }
        };
        let upright = rng.f32() < 0.7;
        let yaw = rng.range(0.0, two_pi);
        let (rot, z) = if upright {
            // Local Y (the cylinder / capsule axis) -> world Z, then a yaw.
            let rot = Quat::from_rotation_z(yaw) * Quat::from_rotation_x(half_pi);
            let z = match kind {
                Kind::Ball => dims.x,
                Kind::Cuboid => dims.y,
                Kind::Cylinder => dims.y,
                Kind::Capsule => dims.y + dims.x,
            };
            (rot, z)
        } else {
            let az = rng.range(0.0, two_pi);
            let cz = rng.range(-1.0, 1.0);
            let sz = (1.0 - cz * cz).max(0.0).sqrt();
            let axis = Vec3::new(sz * az.cos(), sz * az.sin(), cz);
            let rot = Quat::from_axis_angle(axis.normalize(), rng.range(0.0, two_pi));
            let o = make_obj(kind, Vec3::ZERO, rot, dims, albedo);
            (rot, o.bound_r * rng.range(0.4, 1.0))
        };
        objs.push(make_obj(kind, Vec3::new(x, y, z), rot, dims, albedo));
    }
    // Four walls (not counted in n).
    let t = 0.005;
    let a = ARENA_HALF + t;
    let hz = WALL_HEIGHT * 0.5;
    let wall_albedo = Vec3::new(0.8, 0.8, 0.75);
    for (px, py, hx, hy) in [
        (a, 0.0, t, a + t),
        (-a, 0.0, t, a + t),
        (0.0, a, a + t, t),
        (0.0, -a, a + t, t),
    ] {
        objs.push(make_obj(
            Kind::Cuboid,
            Vec3::new(px, py, hz),
            Quat::IDENTITY,
            Vec3::new(hx, hy, hz),
            wall_albedo,
        ));
    }
    let pshapes: Vec<PShape> = objs.iter().map(pshape_of).collect();
    let aabbs: Vec<Aabb> = objs.iter().zip(&pshapes).map(|(o, s)| aabb_of(o, s)).collect();
    Scene { n_objects: n, objs, pshapes, aabbs, movers }
}

/// The same scene expressed in other world units (`s` units per metre; 1000 = millimetres).
fn scale_scene(scene: &Scene, s: f32) -> Scene {
    let objs: Vec<Obj> = scene.objs.iter().map(|o| make_obj(o.kind, o.pos * s, o.rot, o.dims * s, o.albedo)).collect();
    let pshapes: Vec<PShape> = objs.iter().map(pshape_of).collect();
    let aabbs: Vec<Aabb> = objs.iter().zip(&pshapes).map(|(o, p)| aabb_of(o, p)).collect();
    Scene { n_objects: scene.n_objects, objs, pshapes, aabbs, movers: scene.movers.clone() }
}

/// Advance the moving objects by one eye frame. Not part of any timed section: this is
/// physics, which runs regardless of vision.
fn step_movers(scene: &mut Scene) {
    let half_pi = std::f32::consts::FRAC_PI_2;
    let pi = std::f32::consts::PI;
    for m in scene.movers.iter_mut() {
        m.theta += m.omega * DT;
        let o = &mut scene.objs[m.idx];
        o.pos.x += m.speed * m.theta.cos() * DT;
        o.pos.y += m.speed * m.theta.sin() * DT;
        if o.pos.x.abs() > 0.47 {
            o.pos.x = o.pos.x.clamp(-0.47, 0.47);
            m.theta = pi - m.theta;
        }
        if o.pos.y.abs() > 0.47 {
            o.pos.y = o.pos.y.clamp(-0.47, 0.47);
            m.theta = -m.theta;
        }
        o.rot = Quat::from_rotation_z(m.theta - half_pi);
        o.inv_rot = o.rot.inverse();
    }
}

// ----------------------------------------------------------------------------------------
// Hand-written ray tests (ray direction must be unit length; "solid": origin inside -> 0)
// ----------------------------------------------------------------------------------------

#[inline(always)]
fn ray_sphere(oc: Vec3, d: Vec3, r: f32) -> f32 {
    let r2 = r * r;
    if oc.length_squared() <= r2 {
        return 0.0;
    }
    let b = oc.dot(d);
    if b > 0.0 {
        return f32::INFINITY;
    }
    // Distance from the centre to the ray, computed at the closest approach so that a
    // distant origin does not cancel out a small radius.
    let perp = oc - d * b;
    let disc = r2 - perp.length_squared();
    if disc < 0.0 { f32::INFINITY } else { -b - disc.sqrt() }
}

#[inline(always)]
fn ray_box(lo: Vec3, ld: Vec3, he: Vec3) -> f32 {
    let inv = Vec3::ONE / ld;
    let t1 = (-he - lo) * inv;
    let t2 = (he - lo) * inv;
    let tmin = t1.min(t2).max_element();
    let tmax = t1.max(t2).min_element();
    if tmax < 0.0 || tmin > tmax { f32::INFINITY } else { tmin.max(0.0) }
}

/// Capped cylinder, axis local Y, radius r, half height h.
#[inline(always)]
fn ray_cylinder(lo: Vec3, ld: Vec3, r: f32, h: f32) -> f32 {
    let (s0, s1) = if ld.y.abs() > 1.0e-12 {
        let inv = 1.0 / ld.y;
        let a = (-h - lo.y) * inv;
        let b = (h - lo.y) * inv;
        (a.min(b), a.max(b))
    } else if lo.y.abs() > h {
        return f32::INFINITY;
    } else {
        (f32::NEG_INFINITY, f32::INFINITY)
    };
    let a = ld.x * ld.x + ld.z * ld.z;
    let (c0, c1) = if a > 1.0e-12 {
        let b = lo.x * ld.x + lo.z * ld.z;
        let tc = -b / a;
        let px = lo.x + tc * ld.x;
        let pz = lo.z + tc * ld.z;
        let disc = r * r - (px * px + pz * pz);
        if disc < 0.0 {
            return f32::INFINITY;
        }
        let half = (disc / a).sqrt();
        (tc - half, tc + half)
    } else if lo.x * lo.x + lo.z * lo.z > r * r {
        return f32::INFINITY;
    } else {
        (f32::NEG_INFINITY, f32::INFINITY)
    };
    let tmin = s0.max(c0);
    let tmax = s1.min(c1);
    if tmax < 0.0 || tmin > tmax { f32::INFINITY } else { tmin.max(0.0) }
}

/// Capsule, axis local Y: union of a cylinder and two spheres.
#[inline(always)]
fn ray_capsule(lo: Vec3, ld: Vec3, r: f32, h: f32) -> f32 {
    let off = Vec3::new(0.0, h, 0.0);
    ray_cylinder(lo, ld, r, h).min(ray_sphere(lo - off, ld, r)).min(ray_sphere(lo + off, ld, r))
}

#[inline(always)]
fn hand_ray(o: &Obj, ro: Vec3, rd: Vec3, max_t: f32) -> Option<f32> {
    let oc = ro - o.pos;
    let t = match o.kind {
        Kind::Ball => ray_sphere(oc, rd, o.dims.x),
        kind => {
            let lo = o.inv_rot * oc;
            let ld = o.inv_rot * rd;
            match kind {
                Kind::Cuboid => ray_box(lo, ld, o.dims),
                Kind::Cylinder => ray_cylinder(lo, ld, o.dims.x, o.dims.y),
                _ => ray_capsule(lo, ld, o.dims.x, o.dims.y),
            }
        }
    };
    if t <= max_t { Some(t) } else { None }
}

#[inline(always)]
fn parry_ray(o: &Obj, s: &PShape, ro: Vec3, rd: Vec3, max_t: f32) -> Option<f32> {
    let local = Ray::new(o.inv_rot * (ro - o.pos), o.inv_rot * rd);
    match s {
        PShape::Ball(b) => b.cast_local_ray(&local, max_t, true),
        PShape::Cuboid(b) => b.cast_local_ray(&local, max_t, true),
        PShape::Cylinder(b) => b.cast_local_ray(&local, max_t, true),
        PShape::Capsule(b) => b.cast_local_ray(&local, max_t, true),
    }
}

/// Outward surface normal at world point `p` on the surface of `o`.
#[inline(always)]
fn hand_normal(o: &Obj, p: Vec3) -> Vec3 {
    let rel = p - o.pos;
    match o.kind {
        Kind::Ball => rel.normalize_or_zero(),
        kind => {
            let l = o.inv_rot * rel;
            let n = match kind {
                Kind::Cuboid => {
                    let q = l.abs() / o.dims;
                    if q.x >= q.y && q.x >= q.z {
                        Vec3::new(l.x.signum(), 0.0, 0.0)
                    } else if q.y >= q.z {
                        Vec3::new(0.0, l.y.signum(), 0.0)
                    } else {
                        Vec3::new(0.0, 0.0, l.z.signum())
                    }
                }
                Kind::Cylinder => {
                    let rad = (l.x * l.x + l.z * l.z).sqrt();
                    if l.y.abs() * o.dims.x > rad * o.dims.y {
                        Vec3::new(0.0, l.y.signum(), 0.0)
                    } else {
                        Vec3::new(l.x, 0.0, l.z).normalize_or_zero()
                    }
                }
                _ => {
                    let h = o.dims.y;
                    (l - Vec3::new(0.0, l.y.clamp(-h, h), 0.0)).normalize_or_zero()
                }
            };
            o.rot * n
        }
    }
}

// ----------------------------------------------------------------------------------------
// Casters: "first hit along a ray among the scene's primitives" (ground handled outside)
// ----------------------------------------------------------------------------------------

trait Caster {
    fn cast(&self, o: Vec3, d: Vec3, max_t: f32) -> Option<(u32, f32)>;
}

/// parry3d BVH; leaf test is hand-written (HAND = true) or parry's own (HAND = false).
struct BvhCaster<'a, const HAND: bool> {
    bvh: &'a Bvh,
    objs: &'a [Obj],
    pshapes: &'a [PShape],
}
impl<const HAND: bool> Caster for BvhCaster<'_, HAND> {
    #[inline(always)]
    fn cast(&self, o: Vec3, d: Vec3, max_t: f32) -> Option<(u32, f32)> {
        let ray = Ray::new(o, d);
        self.bvh.cast_ray(&ray, max_t, |leaf, best| {
            let i = leaf as usize;
            if HAND {
                hand_ray(&self.objs[i], o, d, best)
            } else {
                parry_ray(&self.objs[i], &self.pshapes[i], o, d, best)
            }
        })
    }
}

/// No acceleration structure at all.
struct BruteCaster<'a, const HAND: bool> {
    objs: &'a [Obj],
    pshapes: &'a [PShape],
}
impl<const HAND: bool> Caster for BruteCaster<'_, HAND> {
    #[inline(always)]
    fn cast(&self, o: Vec3, d: Vec3, max_t: f32) -> Option<(u32, f32)> {
        let mut best = max_t;
        let mut id = NONE;
        for i in 0..self.objs.len() {
            let hit = if HAND {
                hand_ray(&self.objs[i], o, d, best)
            } else {
                parry_ray(&self.objs[i], &self.pshapes[i], o, d, best)
            };
            if let Some(t) = hit {
                if t < best {
                    best = t;
                    id = i as u32;
                }
            }
        }
        if id == NONE { None } else { Some((id, best)) }
    }
}

struct RapierCaster<'a> {
    qp: QueryPipeline<'a>,
}
impl Caster for RapierCaster<'_> {
    #[inline(always)]
    fn cast(&self, o: Vec3, d: Vec3, max_t: f32) -> Option<(u32, f32)> {
        self.qp.cast_ray(&Ray::new(o, d), max_t, true).map(|(h, t)| (h.into_raw_parts().0, t))
    }
}

// ----------------------------------------------------------------------------------------
// Compound eyes
// ----------------------------------------------------------------------------------------

#[derive(Clone)]
struct Eyes {
    /// Maximum ray length, in world units.
    far: f32,
    /// Unit view directions in the head frame (x forward, y left, z up); right eye first.
    dirs: Vec<Vec3>,
    /// Hex neighbours of each ommatidium: +horizontal, up-right, up-left (global index).
    nbr: Vec<[u32; 3]>,
    eye_of: [std::ops::Range<usize>; 2],
    offsets: [Vec3; 2],
    az_center: [f32; 2],
    spacing_deg: [f32; 2],
}

/// Hex lattice in a sinusoidal (equal-area) projection of the patch
/// |azimuth - az_center| <= 90 deg, |elevation| <= 75 deg, with exactly `n` points.
fn build_eye(n: usize, az_center: f32) -> (Vec<Vec3>, Vec<[u32; 3]>, f32) {
    let vmax = 75.0f32.to_radians();
    let umax = 90.0f32.to_radians();
    let gen_points = |d: f32| -> Vec<(i32, i32, f32, f32)> {
        let dv = d * 0.866_025_4;
        let rmax = (vmax / dv).floor() as i32;
        let mut pts = Vec::new();
        for r in -rmax..=rmax {
            let v = r as f32 * dv;
            let lim = umax * v.cos();
            let shift = 0.5 * r.rem_euclid(2) as f32;
            let cmax = (lim / d).ceil() as i32 + 1;
            for c in -cmax..=cmax {
                let u = (c as f32 + shift) * d;
                if u.abs() <= lim {
                    pts.push((r, c, u, v));
                }
            }
        }
        pts
    };
    // Largest spacing that still yields at least n points.
    let (mut lo, mut hi) = (0.02f32, 0.3f32);
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        if gen_points(mid).len() >= n { lo = mid } else { hi = mid }
    }
    let d = lo;
    let mut pts = gen_points(d);
    assert!(pts.len() >= n);
    // Drop the excess points nearest the patch border (deterministic order).
    let mut keyed: Vec<(f32, usize)> = pts
        .iter()
        .enumerate()
        .map(|(i, &(_, _, u, v))| ((v.abs() / vmax).max(u.abs() / (umax * v.cos())), i))
        .collect();
    keyed.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut keep: Vec<usize> = keyed[..n].iter().map(|k| k.1).collect();
    keep.sort_unstable();
    pts = keep.iter().map(|&i| pts[i]).collect();

    let index: std::collections::BTreeMap<(i32, i32), u32> =
        pts.iter().enumerate().map(|(i, &(r, c, _, _))| ((r, c), i as u32)).collect();
    let mut dirs = Vec::with_capacity(n);
    let mut nbr = Vec::with_capacity(n);
    for &(r, c, u, v) in &pts {
        let az = az_center + u / v.cos();
        dirs.push(Vec3::new(v.cos() * az.cos(), v.cos() * az.sin(), v.sin()));
        let p = r.rem_euclid(2);
        let get = |rr: i32, cc: i32| index.get(&(rr, cc)).copied().unwrap_or(NONE);
        nbr.push([get(r, c + 1), get(r + 1, c + p), get(r + 1, c - 1 + p)]);
    }
    (dirs, nbr, d.to_degrees())
}

fn build_eyes() -> Eyes {
    // Eye centres 82 deg to each side: 16 deg binocular overlap in front.
    let az_r = -82.0f32.to_radians();
    let az_l = 82.0f32.to_radians();
    let (mut dirs, mut nbr, sr) = build_eye(N_RIGHT, az_r);
    let (dl, nl, sl) = build_eye(N_LEFT, az_l);
    dirs.extend(dl);
    nbr.extend(nl.into_iter().map(|n| n.map(|j| if j == NONE { NONE } else { j + N_RIGHT as u32 })));
    Eyes {
        far: FAR,
        dirs,
        nbr,
        eye_of: [0..N_RIGHT, N_RIGHT..N_RAYS],
        offsets: [Vec3::new(0.0, -0.00035, 0.0), Vec3::new(0.0, 0.00035, 0.0)],
        az_center: [az_r, az_l],
        spacing_deg: [sr, sl],
    }
}

// ----------------------------------------------------------------------------------------
// Per-frame buffers and the stages
// ----------------------------------------------------------------------------------------

struct Frame {
    origin: [Vec3; 2],
    dirs: Vec<Vec3>,
    t: Vec<f32>,
    id: Vec<u32>,
    normal: Vec<Vec3>,
    lum: Vec<f32>,
}
impl Frame {
    fn new() -> Self {
        Frame {
            origin: [Vec3::ZERO; 2],
            dirs: vec![Vec3::ZERO; N_RAYS],
            t: vec![0.0; N_RAYS],
            id: vec![0; N_RAYS],
            normal: vec![Vec3::ZERO; N_RAYS],
            lum: vec![0.0; N_RAYS],
        }
    }
}

#[inline(always)]
fn cast_one<C: Caster>(c: &C, o: Vec3, d: Vec3, far: f32) -> (f32, u32) {
    let tg = if d.z < -1.0e-9 { -o.z / d.z } else { f32::INFINITY };
    let max_t = tg.min(far);
    match c.cast(o, d, max_t) {
        Some((id, t)) => (t, id),
        None if tg <= far => (tg, GROUND),
        None => (f32::INFINITY, SKY),
    }
}

/// Stage 1: 1,772 rays for both eyes of one fly.
#[inline(never)]
fn cast_eyes<C: Caster>(c: &C, eyes: &Eyes, pos: Vec3, rot: Quat, f: &mut Frame) {
    for e in 0..2 {
        let o = pos + rot * eyes.offsets[e];
        f.origin[e] = o;
        for k in eyes.eye_of[e].clone() {
            let d = rot * eyes.dirs[k];
            let (t, id) = cast_one(c, o, d, eyes.far);
            f.dirs[k] = d;
            f.t[k] = t;
            f.id[k] = id;
        }
    }
}

/// Same rays, spread over `threads` OS threads (determinism check only, not timed).
fn cast_eyes_mt<C: Caster + Sync>(
    c: &C,
    eyes: &Eyes,
    pos: Vec3,
    rot: Quat,
    threads: usize,
    t_out: &mut [f32],
    id_out: &mut [u32],
) {
    let chunk = N_RAYS.div_ceil(threads);
    std::thread::scope(|s| {
        for (ci, (ts, ids)) in t_out.chunks_mut(chunk).zip(id_out.chunks_mut(chunk)).enumerate() {
            s.spawn(move || {
                for (j, (t, id)) in ts.iter_mut().zip(ids.iter_mut()).enumerate() {
                    let k = ci * chunk + j;
                    let e = if k < N_RIGHT { 0 } else { 1 };
                    let o = pos + rot * eyes.offsets[e];
                    let d = rot * eyes.dirs[k];
                    (*t, *id) = cast_one(c, o, d, eyes.far);
                }
            });
        }
    });
}

const LIGHT_DIR: Vec3 = Vec3::new(0.301_511_35, 0.301_511_35, 0.904_534_04); // unit
const SUN: f32 = 1.0;
const AMBIENT: f32 = 0.25;
const LUMA: Vec3 = Vec3::new(0.2126, 0.7152, 0.0722);
const GROUND_ALBEDO: Vec3 = Vec3::new(0.35, 0.30, 0.22);
const SKY_HORIZON: Vec3 = Vec3::new(0.70, 0.80, 0.90);
const SKY_ZENITH: Vec3 = Vec3::new(0.25, 0.45, 0.85);

/// Stage 2a: Lambert luminance per ommatidium (no shadows).
#[inline(never)]
fn shade(objs: &[Obj], eyes: &Eyes, f: &mut Frame) {
    for e in 0..2 {
        let o = f.origin[e];
        for k in eyes.eye_of[e].clone() {
            let id = f.id[k];
            let (rgb, n) = if id == SKY {
                let w = f.dirs[k].z.clamp(0.0, 1.0);
                (SKY_HORIZON + (SKY_ZENITH - SKY_HORIZON) * w, Vec3::ZERO)
            } else {
                let (albedo, n) = if id == GROUND {
                    (GROUND_ALBEDO, Vec3::Z)
                } else {
                    let obj = &objs[id as usize];
                    (obj.albedo, hand_normal(obj, o + f.dirs[k] * f.t[k]))
                };
                (albedo * (AMBIENT + SUN * n.dot(LIGHT_DIR).max(0.0)), n)
            };
            f.normal[k] = n;
            f.lum[k] = rgb.dot(LUMA);
        }
    }
}

struct Emd {
    lp: Vec<f32>,
    alpha: f32,
}
impl Emd {
    fn new() -> Self {
        Emd { lp: vec![0.0; N_RAYS], alpha: DT / (EMD_TAU + DT) }
    }
    /// Stage 2b: Hassenstein-Reichardt correlator along the three hex axes; returns
    /// [(horizontal, vertical); 2] summed per eye.
    #[inline(never)]
    fn step(&mut self, eyes: &Eyes, lum: &[f32]) -> [[f32; 2]; 2] {
        for (lp, &s) in self.lp.iter_mut().zip(lum) {
            *lp += self.alpha * (s - *lp);
        }
        let mut out = [[0.0f32; 2]; 2];
        for e in 0..2 {
            let mut acc = [0.0f32; 3];
            for i in eyes.eye_of[e].clone() {
                let (si, di) = (lum[i], self.lp[i]);
                for a in 0..3 {
                    let j = eyes.nbr[i][a];
                    if j != NONE {
                        let j = j as usize;
                        acc[a] += di * lum[j] - si * self.lp[j];
                    }
                }
            }
            out[e] = [acc[0] + 0.5 * (acc[1] - acc[2]), 0.866_025_4 * (acc[1] + acc[2])];
        }
        out
    }
}

#[derive(Clone, Copy)]
struct LoomEntry {
    id: u32,
    theta: f32,
    dtheta: f32,
    az: [f32; 2],
    el: f32,
    in_fov: [bool; 2],
    visible: bool,
}

struct Loom {
    prev_theta: Vec<f32>,
    out: Vec<LoomEntry>,
    candidates: u64,
    occlusion_rays: u64,
}
impl Loom {
    fn new(n: usize) -> Self {
        Loom { prev_theta: vec![f32::NAN; n], out: Vec::new(), candidates: 0, occlusion_rays: 0 }
    }
    /// Stage 2c: analytic per-object measures for objects within LOOM_RANGE of the head:
    /// angular size, its rate of change, azimuth / elevation per eye, one occlusion ray.
    #[inline(never)]
    fn step<C: Caster>(
        &mut self,
        c: &C,
        bvh: &Bvh,
        objs: &[Obj],
        n_objects: usize,
        eyes: &Eyes,
        pos: Vec3,
        inv_rot: Quat,
    ) {
        self.out.clear();
        let r = Vec3::splat(LOOM_RANGE);
        let query = Aabb::new(pos - r, pos + r);
        let pi = std::f32::consts::PI;
        for leaf in bvh.intersect_aabb(&query) {
            let i = leaf as usize;
            if i >= n_objects {
                continue; // walls
            }
            self.candidates += 1;
            let obj = &objs[i];
            let rel = obj.pos - pos;
            let dist = rel.length();
            if dist > LOOM_RANGE {
                continue;
            }
            let theta = 2.0 * (obj.bound_r / dist).min(1.0).asin();
            let prev = self.prev_theta[i];
            self.prev_theta[i] = theta;
            if theta < LOOM_MIN_THETA {
                continue;
            }
            let dtheta = if prev.is_nan() { 0.0 } else { (theta - prev) / DT };
            let dir = rel / dist.max(1.0e-9);
            let l = inv_rot * dir;
            let az_head = l.y.atan2(l.x);
            let el = l.z.clamp(-1.0, 1.0).asin();
            let mut az = [0.0f32; 2];
            let mut in_fov = [false; 2];
            for e in 0..2 {
                let mut a = az_head - eyes.az_center[e];
                if a > pi {
                    a -= 2.0 * pi;
                } else if a < -pi {
                    a += 2.0 * pi;
                }
                az[e] = a;
                in_fov[e] = a.abs() <= 0.5 * pi && el.abs() <= 75.0f32.to_radians();
            }
            // Line of sight: the first thing hit towards the centre must be the object.
            self.occlusion_rays += 1;
            let visible = match c.cast(pos, dir, dist) {
                Some((id, _)) => id == leaf,
                None => true,
            };
            self.out.push(LoomEntry { id: leaf, theta, dtheta, az, el, in_fov, visible });
        }
    }
}

/// Optional extra: one shadow ray per non-sky ommatidium hit. Returns the shadowed count.
#[inline(never)]
fn shadow_rays<C: Caster>(c: &C, eyes: &Eyes, f: &Frame) -> u32 {
    let mut shadowed = 0;
    for e in 0..2 {
        let o = f.origin[e];
        for k in eyes.eye_of[e].clone() {
            if f.id[k] == SKY {
                continue;
            }
            let p = o + f.dirs[k] * f.t[k] + f.normal[k] * 2.0e-5;
            if c.cast(p, LIGHT_DIR, eyes.far).is_some() {
                shadowed += 1;
            }
        }
    }
    shadowed
}

// ----------------------------------------------------------------------------------------
// Hashing and statistics
// ----------------------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct Hasher(u64);
impl Hasher {
    fn new() -> Self {
        Hasher(0xCBF2_9CE4_8422_2325)
    }
    #[inline(always)]
    fn u32(&mut self, w: u32) {
        self.0 = (self.0 ^ w as u64).wrapping_mul(0x0000_0100_0000_01B3);
    }
    fn hits(&mut self, t: &[f32], id: &[u32]) {
        for (t, id) in t.iter().zip(id) {
            self.u32(t.to_bits());
            self.u32(*id);
        }
    }
}

fn bvh_structure_hash(bvh: &Bvh) -> u64 {
    let mut h = Hasher::new();
    bvh.traverse(|node| {
        let (mn, mx) = (node.mins(), node.maxs());
        for v in [mn.x, mn.y, mn.z, mx.x, mx.y, mx.z] {
            h.u32(v.to_bits());
        }
        h.u32(node.leaf_data().unwrap_or(NONE));
        TraversalAction::Continue
    });
    h.0
}

#[derive(Clone, Copy, Default)]
struct Stat {
    mean_us: f64,
    median_us: f64,
    p99_us: f64,
    min_us: f64,
    n: usize,
}

fn stat(samples_ns: &[u64]) -> Stat {
    if samples_ns.is_empty() {
        return Stat::default();
    }
    let mut v = samples_ns.to_vec();
    v.sort_unstable();
    let n = v.len();
    let mean = v.iter().sum::<u64>() as f64 / n as f64;
    let pct = |p: f64| v[((p * n as f64).ceil() as usize).clamp(1, n) - 1] as f64;
    Stat { mean_us: mean / 1e3, median_us: pct(0.5) / 1e3, p99_us: pct(0.99) / 1e3, min_us: v[0] as f64 / 1e3, n }
}

fn stat_json(s: &Stat) -> String {
    format!(
        "{{\"mean_us\":{:.3},\"median_us\":{:.3},\"p99_us\":{:.3},\"min_us\":{:.3},\"frames\":{}}}",
        s.mean_us, s.median_us, s.p99_us, s.min_us, s.n
    )
}

// ----------------------------------------------------------------------------------------
// Fly path
// ----------------------------------------------------------------------------------------

/// Head pose per frame: a Lissajous path through the arena, heading along the velocity,
/// with some pitch and roll, lifted to stay 4 mm above whatever is underneath.
fn make_path(scene: &Scene, bvh: &Bvh, frames: usize) -> Vec<(Vec3, Quat)> {
    let c = BvhCaster::<true> { bvh, objs: &scene.objs, pshapes: &scene.pshapes };
    let tau = std::f32::consts::TAU;
    (0..frames)
        .map(|f| {
            let t = f as f32 * DT;
            let (wx, wy) = (tau * 0.11, tau * 0.17);
            let x = 0.42 * (wx * t).sin();
            let y = 0.42 * (wy * t + 0.7).sin();
            let vx = 0.42 * wx * (wx * t).cos();
            let vy = 0.42 * wy * (wy * t + 0.7).cos();
            let z0 = 0.02 + 0.015 * (tau * 0.31 * t).sin();
            let top = match c.cast(Vec3::new(x, y, 0.5), -Vec3::Z, 0.5) {
                Some((_, toi)) => 0.5 - toi,
                None => 0.0,
            };
            let z = z0.max(top + 0.004);
            let yaw = vy.atan2(vx);
            let pitch = 0.1 * (tau * 0.23 * t).sin();
            let roll = 0.3 * (tau * 0.5 * t).sin();
            let rot = Quat::from_rotation_z(yaw) * Quat::from_rotation_y(pitch) * Quat::from_rotation_x(roll);
            (Vec3::new(x, y, z), rot)
        })
        .collect()
}

// ----------------------------------------------------------------------------------------
// Runs
// ----------------------------------------------------------------------------------------

#[derive(Clone, Copy, Default)]
struct HitMix {
    object: f64,
    wall: f64,
    ground: f64,
    sky: f64,
    zero_toi: f64,
}

struct CastRun {
    stat: Stat,
    hash: u64,
    mix: HitMix,
}

/// Static scene, ray casting only.
fn run_cast_only<C: Caster>(c: &C, eyes: &Eyes, path: &[(Vec3, Quat)], warm: usize, n_objects: usize) -> CastRun {
    let mut f = Frame::new();
    let mut ns = Vec::with_capacity(path.len());
    let mut h = Hasher::new();
    let mut counts = [0u64; 5];
    for (fi, &(pos, rot)) in path.iter().enumerate() {
        let t0 = Instant::now();
        cast_eyes(black_box(c), eyes, black_box(pos), black_box(rot), &mut f);
        let dt = t0.elapsed().as_nanos() as u64;
        black_box(&f.t);
        if fi >= warm {
            ns.push(dt);
        }
        h.hits(&f.t, &f.id);
        for k in 0..N_RAYS {
            let id = f.id[k];
            let slot = if id == SKY {
                3
            } else if id == GROUND {
                2
            } else if id as usize >= n_objects {
                1
            } else {
                0
            };
            counts[slot] += 1;
            if f.t[k] == 0.0 {
                counts[4] += 1;
            }
        }
    }
    let total = (path.len() * N_RAYS) as f64;
    let mix = HitMix {
        object: counts[0] as f64 / total,
        wall: counts[1] as f64 / total,
        ground: counts[2] as f64 / total,
        sky: counts[3] as f64 / total,
        zero_toi: counts[4] as f64 / total,
    };
    CastRun { stat: stat(&ns), hash: h.0, mix }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Strategy {
    Static,
    RebuildBinned,
    RebuildPloc,
    Refit,
    RefitNoOpt,
    RefitOptimize,
    Reinsert(f32),
    InsertInPlace,
}
impl Strategy {
    fn name(&self) -> String {
        match self {
            Strategy::Static => "static (no update)".into(),
            Strategy::RebuildBinned => "full rebuild (binned)".into(),
            Strategy::RebuildPloc => "full rebuild (PLOC)".into(),
            Strategy::Refit => "leaf update + refit".into(),
            Strategy::RefitNoOpt => "leaf update + refit_without_opt".into(),
            Strategy::RefitOptimize => "leaf update + refit + optimize_incremental".into(),
            Strategy::Reinsert(m) => format!("reinsert (margin {:.1} mm) + refit_partial", m * 1e3),
            Strategy::InsertInPlace => "insert in place (no refit)".into(),
        }
    }
}

struct PipeRun {
    update: Stat,
    cast: Stat,
    shade: Stat,
    emd: Stat,
    loom: Stat,
    shadow: Stat,
    total_no_shadow: Stat,
    /// cast + shade + emd + loom: what each additional fly costs (the BVH update is paid
    /// once per frame for the whole world).
    per_fly: Stat,
    hit_hash: u64,
    measure_hash: u64,
    bvh_hash_start: u64,
    bvh_hash_end: u64,
    loom_candidates_per_frame: f64,
    loom_rays_per_frame: f64,
    loom_entries_visible_per_frame: f64,
    shadowed_per_frame: f64,
}

/// The whole per-fly eye pipeline on a parry3d BVH, with optional per-frame BVH updates.
fn run_pipeline<const HAND: bool>(
    scene0: &Scene,
    eyes: &Eyes,
    path: &[(Vec3, Quat)],
    warm: usize,
    strategy: Strategy,
    stages: bool,
) -> PipeRun {
    let mut scene = scene0.clone();
    let mut bvh = Bvh::from_leaves(BvhBuildStrategy::Binned, &scene.aabbs);
    let bvh_hash_start = bvh_structure_hash(&bvh);
    let mut ws = BvhWorkspace::default();
    let mut f = Frame::new();
    let mut emd = Emd::new();
    let mut loom = Loom::new(scene.n_objects);
    let n = path.len();
    let mut ns_fly = Vec::with_capacity(n);
    let (mut ns_up, mut ns_cast, mut ns_shade, mut ns_emd, mut ns_loom, mut ns_shadow, mut ns_total) = (
        Vec::with_capacity(n),
        Vec::with_capacity(n),
        Vec::with_capacity(n),
        Vec::with_capacity(n),
        Vec::with_capacity(n),
        Vec::with_capacity(n),
        Vec::with_capacity(n),
    );
    let mut hit_hash = Hasher::new();
    let mut measure_hash = Hasher::new();
    let mut prev_changed: Vec<u32> = Vec::new();
    let mut curr_changed: Vec<u32> = Vec::new();
    let mut visible_total = 0u64;
    let mut shadowed_total = 0u64;
    let (mut cand0, mut rays0) = (0u64, 0u64);

    for (fi, &(pos, rot)) in path.iter().enumerate() {
        let timed = fi >= warm;
        if fi == warm {
            cand0 = loom.candidates;
            rays0 = loom.occlusion_rays;
        }
        let mut d_up = 0u64;
        if strategy != Strategy::Static {
            step_movers(&mut scene);
            let t0 = Instant::now();
            for m in &scene.movers {
                scene.aabbs[m.idx] = aabb_of(&scene.objs[m.idx], &scene.pshapes[m.idx]);
            }
            match strategy {
                Strategy::Static => {}
                Strategy::RebuildBinned | Strategy::RebuildPloc => {
                    for m in &scene.movers {
                        bvh.insert_or_update_partially(scene.aabbs[m.idx], m.idx as u32, 0.0);
                    }
                    let s = if strategy == Strategy::RebuildPloc {
                        BvhBuildStrategy::Ploc
                    } else {
                        BvhBuildStrategy::Binned
                    };
                    bvh.rebuild(&mut ws, s);
                }
                Strategy::Refit | Strategy::RefitNoOpt | Strategy::RefitOptimize => {
                    for m in &scene.movers {
                        bvh.insert_or_update_partially(scene.aabbs[m.idx], m.idx as u32, 0.0);
                    }
                    if strategy == Strategy::RefitNoOpt {
                        bvh.refit_without_opt();
                    } else {
                        bvh.refit(&mut ws);
                    }
                    if strategy == Strategy::RefitOptimize {
                        bvh.optimize_incremental(&mut ws);
                    }
                }
                Strategy::Reinsert(margin) => {
                    curr_changed.clear();
                    for m in &scene.movers {
                        let status = bvh.reinsert_or_update_with_change_detection(
                            scene.aabbs[m.idx],
                            m.idx as u32,
                            margin,
                        );
                        if status != BvhLeafUpdateStatus::Unchanged {
                            curr_changed.push(m.idx as u32);
                        }
                    }
                    bvh.refit_partial(&prev_changed, &curr_changed);
                    std::mem::swap(&mut prev_changed, &mut curr_changed);
                }
                Strategy::InsertInPlace => {
                    for m in &scene.movers {
                        bvh.insert(scene.aabbs[m.idx], m.idx as u32);
                    }
                }
            }
            d_up = t0.elapsed().as_nanos() as u64;
        }

        let c = BvhCaster::<HAND> { bvh: &bvh, objs: &scene.objs, pshapes: &scene.pshapes };

        let t0 = Instant::now();
        cast_eyes(black_box(&c), eyes, black_box(pos), black_box(rot), &mut f);
        let d_cast = t0.elapsed().as_nanos() as u64;
        black_box(&f.t);
        hit_hash.hits(&f.t, &f.id);

        let (mut d_shade, mut d_emd, mut d_loom, mut d_shadow) = (0, 0, 0, 0);
        if stages {
            let t0 = Instant::now();
            shade(&scene.objs, eyes, &mut f);
            d_shade = t0.elapsed().as_nanos() as u64;
            black_box(&f.lum);

            let t0 = Instant::now();
            let motion = emd.step(eyes, black_box(&f.lum));
            d_emd = t0.elapsed().as_nanos() as u64;
            black_box(&motion);

            let t0 = Instant::now();
            loom.step(&c, &bvh, &scene.objs, scene.n_objects, eyes, pos, rot.inverse());
            d_loom = t0.elapsed().as_nanos() as u64;
            black_box(&loom.out);

            let t0 = Instant::now();
            let shadowed = shadow_rays(&c, eyes, &f);
            d_shadow = t0.elapsed().as_nanos() as u64;
            black_box(shadowed);

            for l in &f.lum {
                measure_hash.u32(l.to_bits());
            }
            for m in motion.iter().flatten() {
                measure_hash.u32(m.to_bits());
            }
            // BVH range queries return leaves in tree order; sort so the hash does not
            // depend on tree layout.
            loom.out.sort_unstable_by_key(|e| e.id);
            for e in &loom.out {
                measure_hash.u32(e.id);
                measure_hash.u32(e.theta.to_bits());
                measure_hash.u32(e.dtheta.to_bits());
                measure_hash.u32(e.az[0].to_bits());
                measure_hash.u32(e.az[1].to_bits());
                measure_hash.u32(e.el.to_bits());
                measure_hash.u32(e.in_fov[0] as u32 | (e.in_fov[1] as u32) << 1 | (e.visible as u32) << 2);
            }
            if timed {
                visible_total += loom.out.iter().filter(|e| e.visible).count() as u64;
                shadowed_total += shadowed as u64;
            }
        }
        if timed {
            ns_up.push(d_up);
            ns_cast.push(d_cast);
            ns_shade.push(d_shade);
            ns_emd.push(d_emd);
            ns_loom.push(d_loom);
            ns_shadow.push(d_shadow);
            ns_total.push(d_up + d_cast + d_shade + d_emd + d_loom);
            ns_fly.push(d_cast + d_shade + d_emd + d_loom);
        }
    }
    let timed_frames = (n - warm) as f64;
    PipeRun {
        update: stat(&ns_up),
        cast: stat(&ns_cast),
        shade: stat(&ns_shade),
        emd: stat(&ns_emd),
        loom: stat(&ns_loom),
        shadow: stat(&ns_shadow),
        total_no_shadow: stat(&ns_total),
        per_fly: stat(&ns_fly),
        hit_hash: hit_hash.0,
        measure_hash: measure_hash.0,
        bvh_hash_start,
        bvh_hash_end: bvh_structure_hash(&bvh),
        loom_candidates_per_frame: (loom.candidates - cand0) as f64 / timed_frames,
        loom_rays_per_frame: (loom.occlusion_rays - rays0) as f64 / timed_frames,
        loom_entries_visible_per_frame: visible_total as f64 / timed_frames,
        shadowed_per_frame: shadowed_total as f64 / timed_frames,
    }
}

struct RapierRun {
    update: Stat,
    cast: Stat,
    hash: u64,
}

/// rapier3d: ColliderSet + BroadPhaseBvh, queried through QueryPipeline. With `dynamic`,
/// the movers' collider poses are set and the broad phase updated every frame.
fn run_rapier(
    scene0: &Scene,
    eyes: &Eyes,
    path: &[(Vec3, Quat)],
    warm: usize,
    dynamic: bool,
    length_unit: f32,
) -> RapierRun {
    let mut scene = scene0.clone();
    let bodies = RigidBodySet::new();
    let mut colliders = ColliderSet::new();
    let mut handles: Vec<ColliderHandle> = Vec::with_capacity(scene.objs.len());
    for o in &scene.objs {
        let b = match o.kind {
            Kind::Ball => ColliderBuilder::ball(o.dims.x),
            Kind::Cuboid => ColliderBuilder::cuboid(o.dims.x, o.dims.y, o.dims.z),
            Kind::Cylinder => ColliderBuilder::cylinder(o.dims.y, o.dims.x),
            Kind::Capsule => ColliderBuilder::capsule_y(o.dims.y, o.dims.x),
        };
        handles.push(colliders.insert(b.position(Pose::from_parts(o.pos, o.rot)).build()));
    }
    for (i, h) in handles.iter().enumerate() {
        assert_eq!(h.into_raw_parts().0 as usize, i);
    }
    let params = IntegrationParameters { length_unit, ..Default::default() };
    let mut bp = BroadPhaseBvh::new();
    let mut events = Vec::new();
    let modified = colliders.take_modified();
    bp.update(&params, &colliders, &bodies, &modified, &[], &mut events);
    events.clear();
    // The standalone broad phase cannot clear the colliders' change flags (crate-private),
    // so the list of moved colliders is passed explicitly every frame.
    let mover_handles: Vec<ColliderHandle> = scene.movers.iter().map(|m| handles[m.idx]).collect();
    let dispatcher = rapier3d::parry::query::DefaultQueryDispatcher;

    let mut f = Frame::new();
    let (mut ns_up, mut ns_cast) = (Vec::new(), Vec::new());
    let mut h = Hasher::new();
    for (fi, &(pos, rot)) in path.iter().enumerate() {
        let mut d_up = 0;
        if dynamic {
            step_movers(&mut scene);
            let t0 = Instant::now();
            for (m, hd) in scene.movers.iter().zip(&mover_handles) {
                let o = &scene.objs[m.idx];
                colliders.get_mut(*hd).unwrap().set_position(Pose::from_parts(o.pos, o.rot));
            }
            bp.update(&params, &colliders, &bodies, &mover_handles, &[], &mut events);
            events.clear();
            d_up = t0.elapsed().as_nanos() as u64;
        }
        let c = RapierCaster {
            qp: bp.as_query_pipeline(&dispatcher, &bodies, &colliders, QueryFilter::default()),
        };
        let t0 = Instant::now();
        cast_eyes(black_box(&c), eyes, black_box(pos), black_box(rot), &mut f);
        let d_cast = t0.elapsed().as_nanos() as u64;
        black_box(&f.t);
        h.hits(&f.t, &f.id);
        if fi >= warm {
            ns_up.push(d_up);
            ns_cast.push(d_cast);
        }
    }
    RapierRun { update: stat(&ns_up), cast: stat(&ns_cast), hash: h.0 }
}

/// Per-ray agreement between two casters over the frame sequence.
fn compare_casters<A: Caster, B: Caster>(a: &A, b: &B, eyes: &Eyes, path: &[(Vec3, Quat)]) -> (u64, f32, u64) {
    let (mut fa, mut fb) = (Frame::new(), Frame::new());
    let (mut id_mismatch, mut max_dt, mut bit_mismatch) = (0u64, 0.0f32, 0u64);
    for &(pos, rot) in path {
        cast_eyes(a, eyes, pos, rot, &mut fa);
        cast_eyes(b, eyes, pos, rot, &mut fb);
        for k in 0..N_RAYS {
            if fa.id[k] != fb.id[k] {
                id_mismatch += 1;
            } else if fa.t[k].is_finite() {
                max_dt = max_dt.max((fa.t[k] - fb.t[k]).abs());
            }
            if fa.id[k] != fb.id[k] || fa.t[k].to_bits() != fb.t[k].to_bits() {
                bit_mismatch += 1;
            }
        }
    }
    (id_mismatch, max_dt, bit_mismatch)
}

/// ns per single ray-vs-shape test, including the transform into the shape's frame.
fn microbench(scale: f32) -> Vec<(Kind, f64, f64, f64)> {
    let mut out = Vec::new();
    for kind in [Kind::Ball, Kind::Cuboid, Kind::Cylinder, Kind::Capsule] {
        let mut rng = Rng(SEED ^ kind as u64);
        let dims = match kind {
            Kind::Ball => Vec3::new(0.005, 0.0, 0.0),
            Kind::Cuboid => Vec3::new(0.004, 0.005, 0.006),
            _ => Vec3::new(0.003, 0.006, 0.0),
        } * scale;
        let rot = Quat::from_axis_angle(Vec3::new(0.6, 0.0, 0.8), 0.7);
        let obj = make_obj(kind, Vec3::new(0.1, 0.2, 0.05) * scale, rot, dims, Vec3::ONE);
        let ps = pshape_of(&obj);
        let rays: Vec<(Vec3, Vec3)> = (0..4096)
            .map(|_| {
                let o = obj.pos
                    + Vec3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)).normalize()
                        * rng.range(0.03, 0.2)
                        * scale;
                let target = obj.pos
                    + Vec3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0))
                        * obj.bound_r
                        * 1.6;
                (o, (target - o).normalize())
            })
            .collect();
        let passes = 300;
        let mut hits = 0u64;
        let t0 = Instant::now();
        let mut acc = 0.0f32;
        for _ in 0..passes {
            for &(o, d) in &rays {
                if let Some(t) = hand_ray(black_box(&obj), black_box(o), d, f32::MAX) {
                    acc += t;
                    hits += 1;
                }
            }
        }
        let hand_ns = t0.elapsed().as_nanos() as f64 / (passes * rays.len()) as f64;
        black_box(acc);
        let t0 = Instant::now();
        let mut acc = 0.0f32;
        for _ in 0..passes {
            for &(o, d) in &rays {
                if let Some(t) = parry_ray(black_box(&obj), black_box(&ps), black_box(o), d, f32::MAX) {
                    acc += t;
                }
            }
        }
        let parry_ns = t0.elapsed().as_nanos() as f64 / (passes * rays.len()) as f64;
        black_box(acc);
        out.push((kind, hand_ns, parry_ns, hits as f64 / (passes * rays.len()) as f64));
    }
    out
}


/// f64 signed distance from world point `p` to the surface of `o` (independent of the
/// ray code; used only by `--diagnose` to judge which caster is right).
fn sdf64(o: &Obj, p: [f64; 3]) -> f64 {
    let rel = [p[0] - o.pos.x as f64, p[1] - o.pos.y as f64, p[2] - o.pos.z as f64];
    // Rotate by the inverse quaternion in f64.
    let q = o.inv_rot;
    let (qx, qy, qz, qw) = (q.x as f64, q.y as f64, q.z as f64, q.w as f64);
    let qn = (qx * qx + qy * qy + qz * qz + qw * qw).sqrt();
    let (qx, qy, qz, qw) = (qx / qn, qy / qn, qz / qn, qw / qn);
    let cross = |a: [f64; 3], b: [f64; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let u = [qx, qy, qz];
    let t = cross(u, rel);
    let t = [2.0 * t[0], 2.0 * t[1], 2.0 * t[2]];
    let c = cross(u, t);
    let l = [rel[0] + qw * t[0] + c[0], rel[1] + qw * t[1] + c[1], rel[2] + qw * t[2] + c[2]];
    let (dx, dy, dz) = (o.dims.x as f64, o.dims.y as f64, o.dims.z as f64);
    match o.kind {
        Kind::Ball => (l[0] * l[0] + l[1] * l[1] + l[2] * l[2]).sqrt() - dx,
        Kind::Cuboid => {
            let d = [l[0].abs() - dx, l[1].abs() - dy, l[2].abs() - dz];
            let outside = (d[0].max(0.0).powi(2) + d[1].max(0.0).powi(2) + d[2].max(0.0).powi(2)).sqrt();
            outside + d[0].max(d[1]).max(d[2]).min(0.0)
        }
        Kind::Cylinder => {
            let d = [(l[0] * l[0] + l[2] * l[2]).sqrt() - dx, l[1].abs() - dy];
            (d[0].max(0.0).powi(2) + d[1].max(0.0).powi(2)).sqrt() + d[0].max(d[1]).min(0.0)
        }
        Kind::Capsule => {
            let y = l[1] - l[1].clamp(-dy, dy);
            (l[0] * l[0] + y * y + l[2] * l[2]).sqrt() - dx
        }
    }
}


struct Accuracy {
    kind: Kind,
    scale: f32,
    rays: usize,
    hand_hits: u64,
    hand_max_err_rel: f64,
    hand_phantom: u64,
    hand_missed: u64,
    parry_hits: u64,
    parry_max_err_rel: f64,
    parry_over_1pct: u64,
    parry_phantom: u64,
    parry_missed: u64,
}

/// Accuracy of a single ray-vs-shape test against an f64 signed-distance reference, for a
/// millimetre-sized shape seen from 30 to 200 mm. `scale` = 1 is metres, 1000 is the same
/// scene expressed in millimetres. Errors are relative to the shape's bounding radius.
fn accuracy(scale: f32) -> Vec<Accuracy> {
    let mut out = Vec::new();
    for kind in [Kind::Ball, Kind::Cuboid, Kind::Cylinder, Kind::Capsule] {
        let mut rng = Rng(SEED ^ (kind as u64 + 77));
        let dims = match kind {
            Kind::Ball => Vec3::new(0.005, 0.0, 0.0),
            Kind::Cuboid => Vec3::new(0.004, 0.005, 0.006),
            _ => Vec3::new(0.003, 0.006, 0.0),
        } * scale;
        let rot = Quat::from_axis_angle(Vec3::new(0.6, 0.0, 0.8), 0.7);
        let obj = make_obj(kind, Vec3::new(0.1, 0.2, 0.05) * scale, rot, dims, Vec3::ONE);
        let ps = pshape_of(&obj);
        let rays = 5000;
        let mut a = Accuracy {
            kind,
            scale,
            rays,
            hand_hits: 0,
            hand_max_err_rel: 0.0,
            hand_phantom: 0,
            hand_missed: 0,
            parry_hits: 0,
            parry_max_err_rel: 0.0,
            parry_over_1pct: 0,
            parry_phantom: 0,
            parry_missed: 0,
        };
        let br = obj.bound_r as f64;
        for _ in 0..rays {
            let o = obj.pos
                + Vec3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)).normalize()
                    * rng.range(0.03, 0.2)
                    * scale;
            let target =
                obj.pos + Vec3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)) * obj.bound_r * 1.6;
            let d = (target - o).normalize();
            let pt = |t: f64| [o.x as f64 + d.x as f64 * t, o.y as f64 + d.y as f64 * t, o.z as f64 + d.z as f64 * t];
            // Reference: deepest penetration along the ray, by dense f64 sampling.
            let tc = (obj.pos - o).dot(d) as f64;
            let min_sdf = (0..=2000)
                .map(|i| sdf64(&obj, pt(tc - 1.5 * br + 3.0 * br * i as f64 / 2000.0)))
                .fold(f64::INFINITY, f64::min);
            // Only count clear cases (more than 0.1% of the radius inside or outside).
            let (clear_hit, clear_miss) = (min_sdf < -1.0e-3 * br, min_sdf > 1.0e-3 * br);
            match hand_ray(&obj, o, d, f32::MAX) {
                Some(t) => {
                    a.hand_hits += 1;
                    a.hand_max_err_rel = a.hand_max_err_rel.max(sdf64(&obj, pt(t as f64)).abs() / br);
                    a.hand_phantom += clear_miss as u64;
                }
                None => a.hand_missed += clear_hit as u64,
            }
            match parry_ray(&obj, &ps, o, d, f32::MAX) {
                Some(t) => {
                    a.parry_hits += 1;
                    let e = sdf64(&obj, pt(t as f64)).abs() / br;
                    a.parry_max_err_rel = a.parry_max_err_rel.max(e);
                    a.parry_over_1pct += (e > 0.01) as u64;
                    a.parry_phantom += clear_miss as u64;
                }
                None => a.parry_missed += clear_hit as u64,
            }
        }
        out.push(a);
    }
    out
}

/// `--diagnose`: where the casters disagree, and which one is right (evidence for the report).
fn diagnose(n: usize, eyes: &Eyes, frames: usize) {
    let scene = make_scene(n);
    let bvh = Bvh::from_leaves(BvhBuildStrategy::Binned, &scene.aabbs);
    let path = make_path(&scene, &bvh, frames);
    let c_hand = BvhCaster::<true> { bvh: &bvh, objs: &scene.objs, pshapes: &scene.pshapes };
    let c_parry = BvhCaster::<false> { bvh: &bvh, objs: &scene.objs, pshapes: &scene.pshapes };
    let b_parry = BruteCaster::<false> { objs: &scene.objs, pshapes: &scene.pshapes };
    let (mut fh, mut fp, mut fb) = (Frame::new(), Frame::new(), Frame::new());
    // Per kind of the object hit: [hits, |sdf| > 10 um, |sdf| > 100 um] and max |sdf|, for
    // each of hand / parry; plus disagreement counters.
    let mut hits = [[[0u64; 3]; 4]; 2];
    let mut max_sdf = [[0.0f64; 4]; 2];
    let mut id_differs = [0u64; 4]; // by kind of the object only one caster hit
    let mut parry_only_true_miss = [0u64; 4];
    let mut parry_only_true_hit = [0u64; 4];
    let mut hand_only_true_miss = [0u64; 4];
    let mut hand_only_true_hit = [0u64; 4];
    let mut bvh_vs_brute = 0u64;
    let mut bvh_vs_brute_no_cylinder = 0u64;
    let pt = |o: Vec3, d: Vec3, t: f64| [o.x as f64 + d.x as f64 * t, o.y as f64 + d.y as f64 * t, o.z as f64 + d.z as f64 * t];
    // Does the ray really touch the object? Dense f64 sampling of the SDF along the ray.
    let truly_hits = |ob: &Obj, o: Vec3, d: Vec3| -> bool {
        let rel = ob.pos - o;
        let tc = rel.dot(d) as f64;
        let span = 2.0 * ob.bound_r as f64;
        (0..=4000).any(|i| {
            let t = tc - span + 2.0 * span * i as f64 / 4000.0;
            t >= 0.0 && sdf64(ob, pt(o, d, t)) <= 0.0
        })
    };
    for &(pos, rot) in &path {
        cast_eyes(&c_hand, eyes, pos, rot, &mut fh);
        cast_eyes(&c_parry, eyes, pos, rot, &mut fp);
        cast_eyes(&b_parry, eyes, pos, rot, &mut fb);
        for k in 0..N_RAYS {
            let e = if k < N_RIGHT { 0 } else { 1 };
            let (o, d) = (fh.origin[e], fh.dirs[k]);
            for (w, f) in [(0, &fh), (1, &fp)] {
                if f.id[k] < GROUND {
                    let ob = &scene.objs[f.id[k] as usize];
                    let ki = ob.kind as usize;
                    let s = sdf64(ob, pt(o, d, f.t[k] as f64)).abs();
                    hits[w][ki][0] += 1;
                    hits[w][ki][1] += (s > 1.0e-5) as u64;
                    hits[w][ki][2] += (s > 1.0e-4) as u64;
                    max_sdf[w][ki] = max_sdf[w][ki].max(s);
                }
            }
            if fh.id[k] != fp.id[k] {
                // Judge each caster's claimed object independently.
                for (claimed, other_t, only_hit, only_miss) in [
                    (fp.id[k], fh.t[k], &mut parry_only_true_hit, &mut parry_only_true_miss),
                    (fh.id[k], fp.t[k], &mut hand_only_true_hit, &mut hand_only_true_miss),
                ] {
                    let _ = other_t;
                    if claimed < GROUND {
                        let ob = &scene.objs[claimed as usize];
                        id_differs[ob.kind as usize] += 1;
                        if truly_hits(ob, o, d) {
                            only_hit[ob.kind as usize] += 1;
                        } else {
                            only_miss[ob.kind as usize] += 1;
                        }
                    }
                }
            }
            if fp.id[k] != fb.id[k] || fp.t[k].to_bits() != fb.t[k].to_bits() {
                bvh_vs_brute += 1;
                let is_cyl = |id: u32| id < GROUND && scene.objs[id as usize].kind == Kind::Cylinder;
                if !is_cyl(fp.id[k]) && !is_cyl(fb.id[k]) {
                    bvh_vs_brute_no_cylinder += 1;
                }
            }
        }
    }
    println!("\n{n} objects, {} rays; hit-point error = |f64 signed distance from the reported hit point to the shape|", path.len() * N_RAYS);
    println!(
        "{:<9} | {:>9} {:>9} {:>9} {:>11} | {:>9} {:>9} {:>9} {:>11}",
        "kind", "hand hits", ">10um", ">100um", "max err m", "parry hits", ">10um", ">100um", "max err m"
    );
    let names = ["Ball", "Cuboid", "Cylinder", "Capsule"];
    for i in 0..4 {
        println!(
            "{:<9} | {:>9} {:>9} {:>9} {:>11.2e} | {:>9} {:>9} {:>9} {:>11.2e}",
            names[i], hits[0][i][0], hits[0][i][1], hits[0][i][2], max_sdf[0][i], hits[1][i][0], hits[1][i][1], hits[1][i][2], max_sdf[1][i]
        );
    }
    println!("rays where hand and parry shapes pick a different object, judged by dense f64 sampling of the claimed object:");
    println!("{:<9} | {:>26} {:>26} | {:>26} {:>26}", "kind", "parry claims it: real hit", "parry claims it: phantom", "hand claims it: real hit", "hand claims it: phantom");
    for i in 0..4 {
        println!(
            "{:<9} | {:>26} {:>26} | {:>26} {:>26}",
            names[i], parry_only_true_hit[i], parry_only_true_miss[i], hand_only_true_hit[i], hand_only_true_miss[i]
        );
    }
    let _ = id_differs;
    println!(
        "parry BVH + parry shapes vs brute force + parry shapes: {bvh_vs_brute} rays differ (id or distance bits); of those, {bvh_vs_brute_no_cylinder} involve no cylinder on either side"
    );
}

#[cfg(target_os = "macos")]
fn prefer_performance_cores() {
    // QOS_CLASS_USER_INTERACTIVE keeps the thread on the performance cores.
    unsafe extern "C" {
        fn pthread_set_qos_class_self_np(qos_class: u32, relative_priority: i32) -> i32;
    }
    unsafe {
        pthread_set_qos_class_self_np(0x21, 0);
    }
}
#[cfg(not(target_os = "macos"))]
fn prefer_performance_cores() {}

fn crate_version(lock: &str, name: &str) -> String {
    let needle = format!("name = \"{name}\"\nversion = \"");
    let mut versions = Vec::new();
    let mut rest = lock;
    while let Some(i) = rest.find(&needle) {
        let tail = &rest[i + needle.len()..];
        versions.push(tail[..tail.find('"').unwrap()].to_string());
        rest = tail;
    }
    versions.join(", ")
}

fn main() {
    prefer_performance_cores();
    let args: Vec<String> = std::env::args().collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let frames: usize = arg("--frames").map(|s| s.parse().unwrap()).unwrap_or(1000);
    let out_path = arg("--out").unwrap_or_else(|| concat!(env!("CARGO_MANIFEST_DIR"), "/results.json").to_string());
    let quick = args.iter().any(|a| a == "--quick");
    let warm = 100usize;
    let total_frames = warm + frames;
    let sizes: &[usize] = if quick { &[10, 100, 1000] } else { &[10, 100, 1000, 10000] };

    let lock = include_str!("../Cargo.lock");
    let versions: Vec<(&str, String)> = ["parry3d", "rapier3d", "glamx", "glam", "nalgebra", "simba"]
        .iter()
        .map(|n| (*n, crate_version(lock, n)))
        .collect();
    let enhanced = cfg!(feature = "enhanced-determinism");

    let eyes = build_eyes();
    if args.iter().any(|a| a == "--diagnose") {
        for &n in sizes {
            diagnose(n, &eyes, 300);
        }
        return;
    }
    println!("spike-eye-raycast");
    for (n, v) in &versions {
        println!("  {n} {v}");
    }
    println!(
        "  target {} / {}, enhanced-determinism feature: {enhanced}",
        std::env::consts::ARCH,
        std::env::consts::OS
    );
    println!(
        "  ommatidia: right {N_RIGHT} (spacing {:.3} deg), left {N_LEFT} (spacing {:.3} deg), {N_RAYS} rays per fly",
        eyes.spacing_deg[0], eyes.spacing_deg[1]
    );
    println!("  frames: {warm} warm-up + {frames} timed per configuration; dt {DT} s; single thread\n");

    let mut json = String::new();
    write!(json, "{{\n  \"meta\": {{").unwrap();
    for (n, v) in &versions {
        write!(json, "\"{n}\":\"{v}\",").unwrap();
    }
    write!(
        json,
        "\"arch\":\"{}\",\"os\":\"{}\",\"enhanced_determinism\":{enhanced},\"rays_per_fly\":{N_RAYS},\"ommatidia_right\":{N_RIGHT},\"ommatidia_left\":{N_LEFT},\"warmup_frames\":{warm},\"timed_frames\":{frames},\"dt_s\":{DT},\"threads\":1,\"quick\":{quick}}},\n",
        std::env::consts::ARCH,
        std::env::consts::OS
    )
    .unwrap();

    // ---- microbench -------------------------------------------------------------------
    println!("== single ray-vs-shape test (ns, includes world->local transform) ==");
    println!("{:<10} {:<7} {:>10} {:>10} {:>9}", "shape", "units", "hand", "parry3d", "hit rate");
    write!(json, "  \"ray_shape_microbench_ns\": [").unwrap();
    for (si, scale) in [1.0f32, 1000.0].into_iter().enumerate() {
        let units = if scale == 1.0 { "metres" } else { "mm" };
        for (i, (kind, hand, parry, rate)) in microbench(scale).iter().enumerate() {
            println!("{:<10} {:<7} {:>10.1} {:>10.1} {:>9.2}", format!("{kind:?}"), units, hand, parry, rate);
            write!(
                json,
                "{}{{\"shape\":\"{kind:?}\",\"world_units\":\"{units}\",\"hand_ns\":{hand:.2},\"parry_ns\":{parry:.2},\"hit_rate\":{rate:.3}}}",
                if i > 0 || si > 0 { "," } else { "" }
            )
            .unwrap();
        }
    }
    writeln!(json, "],").unwrap();
    println!();

    println!("== single ray-vs-shape accuracy vs f64 reference (mm-sized shape seen from 30-200 mm; error relative to bounding radius) ==");
    println!(
        "{:<9} {:<7} {:>6} | {:>9} {:>12} {:>8} {:>7} | {:>10} {:>12} {:>9} {:>8} {:>7}",
        "shape", "units", "rays", "hand hits", "max err", "phantom", "missed", "parry hits", "max err", "err > 1%", "phantom", "missed"
    );
    write!(json, "  \"ray_shape_accuracy\": [").unwrap();
    let mut first = true;
    for scale in [1.0f32, 1000.0] {
        for a in accuracy(scale) {
            let units = if scale == 1.0 { "metres" } else { "mm" };
            println!(
                "{:<9} {:<7} {:>6} | {:>9} {:>12.2e} {:>8} {:>7} | {:>10} {:>12.2e} {:>9} {:>8} {:>7}",
                format!("{:?}", a.kind),
                units,
                a.rays,
                a.hand_hits,
                a.hand_max_err_rel,
                a.hand_phantom,
                a.hand_missed,
                a.parry_hits,
                a.parry_max_err_rel,
                a.parry_over_1pct,
                a.parry_phantom,
                a.parry_missed
            );
            write!(
                json,
                "{}\n    {{\"shape\":\"{:?}\",\"world_units\":\"{units}\",\"scale\":{},\"rays\":{},\"hand\":{{\"hits\":{},\"max_hit_point_error_rel_to_bound_radius\":{:e},\"phantom_hits\":{},\"missed_hits\":{}}},\"parry\":{{\"hits\":{},\"max_hit_point_error_rel_to_bound_radius\":{:e},\"hits_with_error_over_1pct\":{},\"phantom_hits\":{},\"missed_hits\":{}}}}}",
                if first { "" } else { "," },
                a.kind,
                a.scale,
                a.rays,
                a.hand_hits,
                a.hand_max_err_rel,
                a.hand_phantom,
                a.hand_missed,
                a.parry_hits,
                a.parry_max_err_rel,
                a.parry_over_1pct,
                a.parry_phantom,
                a.parry_missed
            )
            .unwrap();
            first = false;
        }
    }
    writeln!(json, "\n  ],").unwrap();
    println!();

    // ---- per scene size ---------------------------------------------------------------
    let mut static_rows = String::new();
    let mut pipe_rows = String::new();
    let mut dyn_rows = String::new();
    let mut det_rows = String::new();
    let mut dynpipe_rows = String::new();
    let mut summary: Vec<(usize, PipeRun, Option<(String, PipeRun)>)> = Vec::new();

    for &n in sizes {
        let scene = make_scene(n);
        let bvh = Bvh::from_leaves(BvhBuildStrategy::Binned, &scene.aabbs);
        let bvh_ploc = Bvh::from_leaves(BvhBuildStrategy::Ploc, &scene.aabbs);
        let path = make_path(&scene, &bvh, total_frames);
        println!(
            "==================== {n} objects (+4 walls, +ground plane; {} movers) ====================",
            scene.movers.len()
        );

        // Build cost (one-off) and build determinism.
        let t0 = Instant::now();
        let reps = if n >= 10000 { 20 } else { 200 };
        for _ in 0..reps {
            black_box(Bvh::from_leaves(BvhBuildStrategy::Binned, black_box(&scene.aabbs)));
        }
        let build_binned_us = t0.elapsed().as_nanos() as f64 / reps as f64 / 1e3;
        let t0 = Instant::now();
        for _ in 0..reps {
            black_box(Bvh::from_leaves(BvhBuildStrategy::Ploc, black_box(&scene.aabbs)));
        }
        let build_ploc_us = t0.elapsed().as_nanos() as f64 / reps as f64 / 1e3;
        let sh1 = bvh_structure_hash(&bvh);
        let sh2 = bvh_structure_hash(&Bvh::from_leaves(BvhBuildStrategy::Binned, &scene.aabbs));
        let shp1 = bvh_structure_hash(&bvh_ploc);
        let shp2 = bvh_structure_hash(&Bvh::from_leaves(BvhBuildStrategy::Ploc, &scene.aabbs));
        println!(
            "BVH build from scratch: binned {build_binned_us:.1} us, PLOC {build_ploc_us:.1} us; structure hash binned {sh1:016x} (rebuild equal: {}), PLOC {shp1:016x} (rebuild equal: {})",
            sh1 == sh2,
            shp1 == shp2
        );

        // -- static ray casting, by method --
        println!("\n-- static scene, ray cast only: cost per eye frame ({N_RAYS} rays), microseconds --");
        println!(
            "{:<34} {:>9} {:>9} {:>9} {:>9}  {:>8}  {}",
            "method", "mean", "median", "p99", "min", "ns/ray", "hit hash"
        );
        let mut rows: Vec<(String, CastRun)> = Vec::new();
        let c_hand = BvhCaster::<true> { bvh: &bvh, objs: &scene.objs, pshapes: &scene.pshapes };
        let c_parry = BvhCaster::<false> { bvh: &bvh, objs: &scene.objs, pshapes: &scene.pshapes };
        let c_ploc = BvhCaster::<true> { bvh: &bvh_ploc, objs: &scene.objs, pshapes: &scene.pshapes };
        rows.push(("parry BVH (binned) + parry shapes".into(), run_cast_only(&c_parry, &eyes, &path, warm, n)));
        rows.push(("parry BVH (binned) + hand shapes".into(), run_cast_only(&c_hand, &eyes, &path, warm, n)));
        rows.push(("parry BVH (PLOC) + hand shapes".into(), run_cast_only(&c_ploc, &eyes, &path, warm, n)));
        let rap = run_rapier(&scene, &eyes, &path, warm, false, 1.0);
        rows.push((
            "rapier QueryPipeline".into(),
            CastRun { stat: rap.cast, hash: rap.hash, mix: HitMix::default() },
        ));
        if n <= 1000 {
            let b_hand = BruteCaster::<true> { objs: &scene.objs, pshapes: &scene.pshapes };
            rows.push(("brute force + hand shapes".into(), run_cast_only(&b_hand, &eyes, &path, warm, n)));
        }
        if n <= 100 || (n <= 1000 && !quick) {
            let b_parry = BruteCaster::<false> { objs: &scene.objs, pshapes: &scene.pshapes };
            rows.push(("brute force + parry shapes".into(), run_cast_only(&b_parry, &eyes, &path, warm, n)));
        }
        for (name, r) in &rows {
            println!(
                "{:<34} {:>9.1} {:>9.1} {:>9.1} {:>9.1}  {:>8.1}  {:016x}",
                name,
                r.stat.mean_us,
                r.stat.median_us,
                r.stat.p99_us,
                r.stat.min_us,
                r.stat.mean_us * 1e3 / N_RAYS as f64,
                r.hash
            );
            write!(
                static_rows,
                "{}\n    {{\"objects\":{n},\"method\":\"{name}\",\"cast\":{},\"ns_per_ray\":{:.2},\"hit_hash\":\"{:016x}\"}}",
                if static_rows.is_empty() { "" } else { "," },
                stat_json(&r.stat),
                r.stat.mean_us * 1e3 / N_RAYS as f64,
                r.hash
            )
            .unwrap();
        }
        let mix = rows[1].1.mix;
        println!(
            "ray outcome mix: objects {:.1}%, walls {:.1}%, ground {:.1}%, sky {:.1}%; rays starting inside an object {:.3}%",
            mix.object * 100.0,
            mix.wall * 100.0,
            mix.ground * 100.0,
            mix.sky * 100.0,
            mix.zero_toi * 100.0
        );
        let b_parry_cmp = BruteCaster::<false> { objs: &scene.objs, pshapes: &scene.pshapes };
        let (idm, maxdt, _) = compare_casters(&c_hand, &c_parry, &eyes, &path);
        println!(
            "hand shapes vs parry shapes: {idm} of {} rays differ in object id; max |distance difference| on agreeing rays {maxdt:.3e} m",
            path.len() * N_RAYS
        );

        // -- the same scene in millimetre world units (parry's GJK tolerances are absolute) --
        let scene_mm = scale_scene(&scene, 1000.0);
        let bvh_mm = Bvh::from_leaves(BvhBuildStrategy::Binned, &scene_mm.aabbs);
        let mut eyes_mm = eyes.clone();
        eyes_mm.far *= 1000.0;
        eyes_mm.offsets = eyes.offsets.map(|o| o * 1000.0);
        let path_mm: Vec<(Vec3, Quat)> = path.iter().map(|&(p, r)| (p * 1000.0, r)).collect();
        let m_hand = BvhCaster::<true> { bvh: &bvh_mm, objs: &scene_mm.objs, pshapes: &scene_mm.pshapes };
        let m_parry = BvhCaster::<false> { bvh: &bvh_mm, objs: &scene_mm.objs, pshapes: &scene_mm.pshapes };
        let m_brute = BruteCaster::<false> { objs: &scene_mm.objs, pshapes: &scene_mm.pshapes };
        let mm_parry = run_cast_only(&m_parry, &eyes_mm, &path_mm, warm, n);
        let mm_hand = run_cast_only(&m_hand, &eyes_mm, &path_mm, warm, n);
        let mm_rapier = run_rapier(&scene_mm, &eyes_mm, &path_mm, warm, false, 1000.0);
        let (mm_idm, mm_maxdt, _) = compare_casters(&m_hand, &m_parry, &eyes_mm, &path_mm);
        let brute_frames = if n <= 100 { path_mm.len() } else { 60.min(path_mm.len()) };
        let (_, _, mm_bvh_vs_brute) = compare_casters(&m_parry, &m_brute, &eyes_mm, &path_mm[..brute_frames]);
        let (_, _, m_bvh_vs_brute) = compare_casters(&c_parry, &b_parry_cmp, &eyes, &path[..brute_frames]);
        println!("same scene in millimetre world units:");
        for (name, r) in [
            ("parry BVH + parry shapes [mm]", &mm_parry.stat),
            ("parry BVH + hand shapes [mm]", &mm_hand.stat),
            ("rapier QueryPipeline [mm]", &mm_rapier.cast),
        ] {
            println!(
                "{:<34} {:>9.1} {:>9.1} {:>9.1} {:>9.1}  {:>8.1}",
                name, r.mean_us, r.median_us, r.p99_us, r.min_us, r.mean_us * 1e3 / N_RAYS as f64
            );
            write!(
                static_rows,
                ",\n    {{\"objects\":{n},\"method\":\"{name}\",\"cast\":{},\"ns_per_ray\":{:.2}}}",
                stat_json(r),
                r.mean_us * 1e3 / N_RAYS as f64
            )
            .unwrap();
        }
        println!(
            "  mm units: hand vs parry shapes differ in object id on {mm_idm} rays (metres: {idm}); max |distance difference| {:.3e} m (metres: {maxdt:.3e} m)",
            mm_maxdt / 1000.0
        );
        println!(
            "  parry shapes, BVH vs brute force over {brute_frames} frames ({} rays): {mm_bvh_vs_brute} rays differ in mm units, {m_bvh_vs_brute} in metres; rapier == parry BVH + parry shapes in mm: {}",
            brute_frames * N_RAYS,
            mm_rapier.hash == mm_parry.hash
        );

        // -- determinism --
        let rerun_hand = run_cast_only(&c_hand, &eyes, &path, warm, n);
        let rerun_parry = run_cast_only(&c_parry, &eyes, &path, warm, n);
        let rerun_rapier = run_rapier(&scene, &eyes, &path, warm, false, 1.0);
        let fresh_bvh = Bvh::from_leaves(BvhBuildStrategy::Binned, &scene.aabbs);
        let c_fresh = BvhCaster::<true> { bvh: &fresh_bvh, objs: &scene.objs, pshapes: &scene.pshapes };
        let rerun_fresh = run_cast_only(&c_fresh, &eyes, &path, warm, n);
        let same_run_hand = rerun_hand.hash == rows[1].1.hash && rerun_fresh.hash == rows[1].1.hash;
        let same_run_parry = rerun_parry.hash == rows[0].1.hash;
        let same_run_rapier = rerun_rapier.hash == rows[3].1.hash;
        let binned_vs_ploc = rows[1].1.hash == rows[2].1.hash;
        let bvh_vs_brute_hand = rows.iter().find(|r| r.0 == "brute force + hand shapes").map(|r| r.1.hash == rows[1].1.hash);
        let bvh_vs_brute_parry = rows.iter().find(|r| r.0 == "brute force + parry shapes").map(|r| r.1.hash == rows[0].1.hash);
        let parry_vs_rapier = rows[0].1.hash == rows[3].1.hash;
        // Threads: same rays over 1/2/4/8 threads, first 200 frames.
        let mut thread_hashes = Vec::new();
        for threads in [1usize, 2, 4, 8] {
            let mut h = Hasher::new();
            let (mut ts, mut ids) = (vec![0.0f32; N_RAYS], vec![0u32; N_RAYS]);
            for &(pos, rot) in path.iter().take(200) {
                cast_eyes_mt(&c_hand, &eyes, pos, rot, threads, &mut ts, &mut ids);
                h.hits(&ts, &ids);
            }
            thread_hashes.push((threads, h.0));
        }
        let mut h_ref = Hasher::new();
        {
            let mut f = Frame::new();
            for &(pos, rot) in path.iter().take(200) {
                cast_eyes(&c_hand, &eyes, pos, rot, &mut f);
                h_ref.hits(&f.t, &f.id);
            }
        }
        let threads_equal = thread_hashes.iter().all(|t| t.1 == h_ref.0);
        println!("\n-- determinism (static) --");
        println!("same sequence twice, same process: hand {same_run_hand}, parry shapes {same_run_parry}, rapier {same_run_rapier}");
        println!("binned BVH vs PLOC BVH identical hits: {binned_vs_ploc}");
        println!("BVH vs brute force identical hits: hand {bvh_vs_brute_hand:?}, parry shapes {bvh_vs_brute_parry:?}");
        println!("parry BVH + parry shapes vs rapier QueryPipeline identical hits: {parry_vs_rapier}");
        println!(
            "1/2/4/8 threads identical to single-thread (200 frames): {threads_equal} (hash {:016x})",
            h_ref.0
        );

        // -- full pipeline, static --
        let pipe = run_pipeline::<true>(&scene, &eyes, &path, warm, Strategy::Static, true);
        let pipe2 = run_pipeline::<true>(&scene, &eyes, &path, warm, Strategy::Static, true);
        println!("\n-- static scene, full eye pipeline (parry BVH binned + hand shapes), microseconds per frame --");
        println!("{:<44} {:>9} {:>9} {:>9}", "stage", "mean", "median", "p99");
        for (name, s) in [
            ("1. ray cast, 1,772 rays", &pipe.cast),
            ("2a. Lambert luminance", &pipe.shade),
            ("2b. Hassenstein-Reichardt motion detector", &pipe.emd),
            ("2c. loom / small-target per object", &pipe.loom),
            ("total (1 + 2a + 2b + 2c)", &pipe.total_no_shadow),
            ("optional: shadow rays (not in total)", &pipe.shadow),
        ] {
            println!("{:<44} {:>9.1} {:>9.1} {:>9.1}", name, s.mean_us, s.median_us, s.p99_us);
        }
        println!(
            "loom: {:.1} BVH range candidates, {:.1} occlusion rays, {:.1} visible objects per frame (range {} mm, min angular size 1 deg); shadowed ommatidia per frame {:.0}",
            pipe.loom_candidates_per_frame,
            pipe.loom_rays_per_frame,
            pipe.loom_entries_visible_per_frame,
            LOOM_RANGE * 1e3,
            pipe.shadowed_per_frame
        );
        println!(
            "pipeline twice: hit hash equal {}, measurement hash equal {} ({:016x} / {:016x})",
            pipe.hit_hash == pipe2.hit_hash,
            pipe.measure_hash == pipe2.measure_hash,
            pipe.hit_hash,
            pipe.measure_hash
        );
        write!(
            pipe_rows,
            "{}\n    {{\"objects\":{n},\"cast\":{},\"shade\":{},\"emd\":{},\"loom\":{},\"total\":{},\"shadow_rays_optional\":{},\"loom_candidates_per_frame\":{:.2},\"loom_occlusion_rays_per_frame\":{:.2},\"loom_visible_per_frame\":{:.2},\"hit_hash\":\"{:016x}\",\"measure_hash\":\"{:016x}\",\"hit_mix\":{{\"object\":{:.4},\"wall\":{:.4},\"ground\":{:.4},\"sky\":{:.4},\"origin_inside_object\":{:.6}}},\"bvh_build_binned_us\":{build_binned_us:.2},\"bvh_build_ploc_us\":{build_ploc_us:.2}}}",
            if pipe_rows.is_empty() { "" } else { "," },
            stat_json(&pipe.cast),
            stat_json(&pipe.shade),
            stat_json(&pipe.emd),
            stat_json(&pipe.loom),
            stat_json(&pipe.total_no_shadow),
            stat_json(&pipe.shadow),
            pipe.loom_candidates_per_frame,
            pipe.loom_rays_per_frame,
            pipe.loom_entries_visible_per_frame,
            pipe.hit_hash,
            pipe.measure_hash,
            mix.object,
            mix.wall,
            mix.ground,
            mix.sky,
            mix.zero_toi
        )
        .unwrap();

        // -- moving objects --
        println!(
            "\n-- {} of {n} objects move every frame: BVH update + ray cast, microseconds per frame --",
            scene.movers.len()
        );
        println!(
            "{:<46} {:>9} {:>9} {:>9} | {:>9} {:>9} | {:>9}  {}",
            "update strategy", "upd mean", "upd med", "upd p99", "cast mean", "cast p99", "sum mean", "hit hash"
        );
        let strategies = [
            Strategy::RebuildBinned,
            Strategy::RebuildPloc,
            Strategy::Refit,
            Strategy::RefitNoOpt,
            Strategy::RefitOptimize,
            Strategy::Reinsert(0.0),
            Strategy::Reinsert(0.001),
            Strategy::InsertInPlace,
        ];
        let mut dyn_hashes = Vec::new();
        let mut dyn_repeat_ok = true;
        let mut bvh_end_repeat_ok = true;
        let mut best: Option<(String, f64, Strategy)> = None;
        for s in strategies {
            let r = run_pipeline::<true>(&scene, &eyes, &path, warm, s, false);
            let r2 = run_pipeline::<true>(&scene, &eyes, &path, warm, s, false);
            dyn_repeat_ok &= r.hit_hash == r2.hit_hash;
            bvh_end_repeat_ok &= r.bvh_hash_end == r2.bvh_hash_end && r.bvh_hash_start == r2.bvh_hash_start;
            let sum = r.update.mean_us + r.cast.mean_us;
            println!(
                "{:<46} {:>9.1} {:>9.1} {:>9.1} | {:>9.1} {:>9.1} | {:>9.1}  {:016x}",
                s.name(),
                r.update.mean_us,
                r.update.median_us,
                r.update.p99_us,
                r.cast.mean_us,
                r.cast.p99_us,
                sum,
                r.hit_hash
            );
            write!(
                dyn_rows,
                "{}\n    {{\"objects\":{n},\"movers\":{},\"strategy\":\"{}\",\"update\":{},\"cast\":{},\"update_plus_cast_mean_us\":{sum:.3},\"hit_hash\":\"{:016x}\",\"repeat_hit_hash_equal\":{},\"repeat_bvh_structure_equal\":{}}}",
                if dyn_rows.is_empty() { "" } else { "," },
                scene.movers.len(),
                s.name(),
                stat_json(&r.update),
                stat_json(&r.cast),
                r.hit_hash,
                r.hit_hash == r2.hit_hash,
                r.bvh_hash_end == r2.bvh_hash_end
            )
            .unwrap();
            dyn_hashes.push(r.hit_hash);
            if best.as_ref().map(|b| sum < b.1).unwrap_or(true) {
                best = Some((s.name(), sum, s));
            }
        }
        for lu in [1.0f32, 0.001] {
            let r = run_rapier(&scene, &eyes, &path, warm, true, lu);
            let r2 = run_rapier(&scene, &eyes, &path, warm, true, lu);
            dyn_repeat_ok &= r.hash == r2.hash;
            let name = format!("rapier BroadPhaseBvh::update (length_unit {lu})");
            let sum = r.update.mean_us + r.cast.mean_us;
            println!(
                "{:<46} {:>9.1} {:>9.1} {:>9.1} | {:>9.1} {:>9.1} | {:>9.1}  {:016x}",
                name, r.update.mean_us, r.update.median_us, r.update.p99_us, r.cast.mean_us, r.cast.p99_us, sum, r.hash
            );
            write!(
                dyn_rows,
                ",\n    {{\"objects\":{n},\"movers\":{},\"strategy\":\"{name}\",\"update\":{},\"cast\":{},\"update_plus_cast_mean_us\":{sum:.3},\"hit_hash\":\"{:016x}\",\"repeat_hit_hash_equal\":{}}}",
                scene.movers.len(),
                stat_json(&r.update),
                stat_json(&r.cast),
                r.hash,
                r.hash == r2.hash
            )
            .unwrap();
        }
        let strategies_agree = dyn_hashes.iter().all(|h| *h == dyn_hashes[0]);
        println!(
            "dynamic determinism: each strategy run twice gives identical hits: {dyn_repeat_ok}; identical final BVH structure: {bvh_end_repeat_ok}; all parry update strategies give identical hits: {strategies_agree}"
        );
        // Full pipeline with one fixed update strategy, for the summary.
        let _ = best;
        let best_s = Strategy::Reinsert(0.001);
        let best_name = best_s.name();
        let dyn_pipe = run_pipeline::<true>(&scene, &eyes, &path, warm, best_s, true);
        println!(
            "full pipeline with [{best_name}]: once per world frame: update {:.1}; per fly: cast {:.1} + shade {:.1} + emd {:.1} + loom {:.1} = {:.1} us mean (median {:.1}, p99 {:.1})",
            dyn_pipe.update.mean_us,
            dyn_pipe.cast.mean_us,
            dyn_pipe.shade.mean_us,
            dyn_pipe.emd.mean_us,
            dyn_pipe.loom.mean_us,
            dyn_pipe.per_fly.mean_us,
            dyn_pipe.per_fly.median_us,
            dyn_pipe.per_fly.p99_us
        );
        println!();
        write!(
            dynpipe_rows,
            "{}\n    {{\"objects\":{n},\"movers\":{},\"strategy\":\"{best_name}\",\"bvh_update_once_per_world_frame\":{},\"cast\":{},\"shade\":{},\"emd\":{},\"loom\":{},\"per_fly_total\":{},\"shadow_rays_optional\":{},\"loom_occlusion_rays_per_frame\":{:.2}}}",
            if dynpipe_rows.is_empty() { "" } else { "," },
            scene.movers.len(),
            stat_json(&dyn_pipe.update),
            stat_json(&dyn_pipe.cast),
            stat_json(&dyn_pipe.shade),
            stat_json(&dyn_pipe.emd),
            stat_json(&dyn_pipe.loom),
            stat_json(&dyn_pipe.per_fly),
            stat_json(&dyn_pipe.shadow),
            dyn_pipe.loom_rays_per_frame
        )
        .unwrap();

        write!(
            det_rows,
            "{}\n    {{\"objects\":{n},\"static_same_sequence_twice_equal\":{{\"parry_bvh_hand_shapes\":{same_run_hand},\"parry_bvh_parry_shapes\":{same_run_parry},\"rapier\":{same_run_rapier}}},\"bvh_build_twice_structure_equal\":{{\"binned\":{},\"ploc\":{}}},\"binned_vs_ploc_hits_equal\":{binned_vs_ploc},\"bvh_vs_brute_hits_equal_hand\":{},\"bvh_vs_brute_hits_equal_parry\":{},\"parry_vs_rapier_hits_equal\":{parry_vs_rapier},\"threads_1_2_4_8_equal\":{threads_equal},\"hand_vs_parry_shapes_id_mismatch_rays\":{idm},\"hand_vs_parry_shapes_max_abs_dist_diff_m\":{maxdt:e},\"mm_units_hand_vs_parry_shapes_id_mismatch_rays\":{mm_idm},\"mm_units_hand_vs_parry_shapes_max_abs_dist_diff_m\":{:e},\"parry_shapes_bvh_vs_brute_rays_checked\":{},\"parry_shapes_bvh_vs_brute_differing_rays_metres\":{m_bvh_vs_brute},\"parry_shapes_bvh_vs_brute_differing_rays_mm\":{mm_bvh_vs_brute},\"mm_units_rapier_equals_parry_bvh_parry_shapes\":{},\"dynamic_same_sequence_twice_equal\":{dyn_repeat_ok},\"dynamic_final_bvh_structure_twice_equal\":{bvh_end_repeat_ok},\"dynamic_strategies_hits_equal\":{strategies_agree},\"static_hit_hash_hand\":\"{:016x}\",\"static_hit_hash_parry\":\"{:016x}\",\"bvh_structure_hash_binned\":\"{sh1:016x}\",\"measure_hash\":\"{:016x}\",\"dynamic_hit_hash\":\"{:016x}\"}}",
            if det_rows.is_empty() { "" } else { "," },
            sh1 == sh2,
            shp1 == shp2,
            bvh_vs_brute_hand.map(|b| b.to_string()).unwrap_or("null".into()),
            bvh_vs_brute_parry.map(|b| b.to_string()).unwrap_or("null".into()),
            mm_maxdt / 1000.0,
            brute_frames * N_RAYS,
            mm_rapier.hash == mm_parry.hash,
            rows[1].1.hash,
            rows[0].1.hash,
            pipe.measure_hash,
            dyn_hashes[0]
        )
        .unwrap();
        summary.push((n, pipe, Some((best_name, dyn_pipe))));
    }

    // ---- derived summary --------------------------------------------------------------
    println!("== derived: whole eye pipeline (cast + luminance + motion + loom) per fly, single core ==");
    println!("   (the BVH update for moving objects is paid once per frame for the world, not per fly)");
    println!(
        "{:>7} {:<9} {:>10} {:>10} | {:>10} {:>10} | {:>10} {:>10} | {:>13} {:>13}",
        "objects", "scene", "us/fly", "upd us", "%RT @100Hz", "flies/core", "%RT @50Hz", "flies/core", "% of 1x brain", "% of 5x brain"
    );
    let mut derived = String::new();
    for (n, st, dy) in &summary {
        let mut line = |label: &str, us: f64, upd: f64| {
            // One fly: (per-fly + world update) per frame against the frame period.
            let frac100 = (us + upd) / 10_000.0;
            let frac50 = (us + upd) / 20_000.0;
            let flies100 = ((10_000.0 - upd) / us).floor().max(0.0);
            let flies50 = ((20_000.0 - upd) / us).floor().max(0.0);
            // Brain budget: one simulated second costs 1 to 5 wall seconds. One fly's eyes
            // add (100 frames * us) wall seconds per simulated second at 100 Hz.
            let eye_wall_per_sim_s = (us + upd) * 100.0 / 1e6;
            println!(
                "{:>7} {:<9} {:>10.1} {:>10.1} | {:>9.2}% {:>10.0} | {:>9.2}% {:>10.0} | {:>12.2}% {:>12.2}%",
                n,
                label,
                us,
                upd,
                frac100 * 100.0,
                flies100,
                frac50 * 100.0,
                flies50,
                eye_wall_per_sim_s * 100.0,
                eye_wall_per_sim_s / 5.0 * 100.0
            );
            write!(
                derived,
                "{}\n    {{\"objects\":{n},\"scene\":\"{label}\",\"per_fly_mean_us\":{us:.3},\"bvh_update_per_world_frame_mean_us\":{upd:.3},\"one_fly_fraction_of_real_time_100hz\":{frac100:.6},\"flies_per_core_100hz\":{flies100},\"one_fly_fraction_of_real_time_50hz\":{frac50:.6},\"flies_per_core_50hz\":{flies50},\"one_fly_percent_added_to_brain_at_1_wall_s_per_sim_s_100hz\":{:.4},\"one_fly_percent_added_to_brain_at_5_wall_s_per_sim_s_100hz\":{:.4}}}",
                if derived.is_empty() { "" } else { "," },
                eye_wall_per_sim_s * 100.0,
                eye_wall_per_sim_s / 5.0 * 100.0
            )
            .unwrap();
        };
        line("static", st.per_fly.mean_us, 0.0);
        if let Some((_, d)) = dy {
            line("10% move", d.per_fly.mean_us, d.update.mean_us);
        }
    }

    write!(
        json,
        "  \"static_cast_by_method\": [{static_rows}\n  ],\n  \"static_pipeline_parry_bvh_hand_shapes\": [{pipe_rows}\n  ],\n  \"moving_objects\": [{dyn_rows}\n  ],\n  \"moving_objects_full_pipeline\": [{dynpipe_rows}\n  ],\n  \"determinism\": [{det_rows}\n  ],\n  \"derived_whole_eye_pipeline\": [{derived}\n  ]\n}}\n"
    )
    .unwrap();
    if out_path != "/dev/null" {
        std::fs::write(&out_path, &json).expect("write results.json");
        println!("\nwrote {out_path}");
    }
}

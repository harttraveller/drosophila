//! The test fly of ../PROTOCOL.md on a solver of our own, in plain Rust.
//!
//! - Dynamics: Featherstone's articulated-body algorithm for a free body with
//!   six chains of three hinges, in spatial (6D) vectors, each body's own
//!   coordinates.
//! - Integration: semi-implicit Euler (velocities, then positions).
//! - Servo: a stable PD: the torque is taken at the end of the step, by adding
//!   `kd*dt + kp*dt^2` to the joint's own inertia. When it is at its limit it
//!   is a plain torque.
//! - Contact: a spring and damper along the ground's normal and a spring to an
//!   anchor along the ground (so that a foot that grips does not creep),
//!   limited by Coulomb friction. The stiffness is set from the step length.

use std::f64::consts::PI;
use std::time::Instant;

type V3 = [f64; 3];
type M3 = [[f64; 3]; 3];
type V6 = [f64; 6];
type M6 = [[f64; 6]; 6];

fn add(a: V3, b: V3) -> V3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: V3, b: V3) -> V3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn scale(a: V3, s: f64) -> V3 { [a[0] * s, a[1] * s, a[2] * s] }
fn dot(a: V3, b: V3) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn mv(m: &M3, v: V3) -> V3 { [dot(m[0], v), dot(m[1], v), dot(m[2], v)] }
fn mtv(m: &M3, v: V3) -> V3 {
    [m[0][0] * v[0] + m[1][0] * v[1] + m[2][0] * v[2], m[0][1] * v[0] + m[1][1] * v[1] + m[2][1] * v[2], m[0][2] * v[0] + m[1][2] * v[1] + m[2][2] * v[2]]
}
fn mm(a: &M3, b: &M3) -> M3 {
    let mut out = [[0.0; 3]; 3];
    for i in 0..3 { for j in 0..3 { for k in 0..3 { out[i][j] += a[i][k] * b[k][j]; } } }
    out
}
fn transpose(a: &M3) -> M3 {
    let mut out = [[0.0; 3]; 3];
    for i in 0..3 { for j in 0..3 { out[i][j] = a[j][i]; } }
    out
}
const ID3: M3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
fn skew(a: V3) -> M3 { [[0.0, -a[2], a[1]], [a[2], 0.0, -a[0]], [-a[1], a[0], 0.0]] }
/// The rotation by `angle` about the unit vector `axis`.
fn rotation(axis: V3, angle: f64) -> M3 {
    let (s, c) = angle.sin_cos();
    let k = skew(axis);
    let kk = mm(&k, &k);
    let mut out = ID3;
    for i in 0..3 { for j in 0..3 { out[i][j] += s * k[i][j] + (1.0 - c) * kk[i][j]; } }
    out
}

fn head(v: &V6) -> V3 { [v[0], v[1], v[2]] }
fn tail(v: &V6) -> V3 { [v[3], v[4], v[5]] }
fn join(a: V3, b: V3) -> V6 { [a[0], a[1], a[2], b[0], b[1], b[2]] }
fn add6(a: V6, b: V6) -> V6 { let mut o = a; for i in 0..6 { o[i] += b[i]; } o }
fn dot6(a: &V6, b: &V6) -> f64 { (0..6).map(|i| a[i] * b[i]).sum() }
fn m6v(m: &M6, v: &V6) -> V6 { let mut o = [0.0; 6]; for i in 0..6 { o[i] = dot6(&m[i], v); } o }
/// The motion cross product, `v x u`.
fn crm(v: &V6, u: &V6) -> V6 {
    join(cross(head(v), head(u)), add(cross(head(v), tail(u)), cross(tail(v), head(u))))
}
/// The force cross product, `v x* f`.
fn crf(v: &V6, f: &V6) -> V6 {
    join(add(cross(head(v), head(f)), cross(tail(v), tail(f))), cross(head(v), tail(f)))
}

/// A change of coordinates from a parent's frame to a child's: the child's
/// axes as rows of `e`, the child's origin at `r` in the parent's frame.
#[derive(Clone, Copy)]
struct Xf { e: M3, r: V3 }
impl Xf {
    fn motion(&self, v: &V6) -> V6 {
        join(mv(&self.e, head(v)), mv(&self.e, sub(tail(v), cross(self.r, head(v)))))
    }
    /// A force in the child's frame, in the parent's.
    fn force_back(&self, f: &V6) -> V6 {
        let lin = mtv(&self.e, tail(f));
        join(add(mtv(&self.e, head(f)), cross(self.r, lin)), lin)
    }
    fn matrix(&self) -> M6 {
        let er = mm(&self.e, &skew(self.r));
        let mut x = [[0.0; 6]; 6];
        for i in 0..3 { for j in 0..3 {
            x[i][j] = self.e[i][j];
            x[i + 3][j + 3] = self.e[i][j];
            x[i + 3][j] = -er[i][j];
        } }
        x
    }
}
/// `x^T i x`: an inertia in the child's frame, in the parent's.
fn inertia_back(x: &M6, i: &M6) -> M6 {
    let mut ix = [[0.0; 6]; 6];
    for a in 0..6 { for b in 0..6 { for k in 0..6 { ix[a][b] += i[a][k] * x[k][b]; } } }
    let mut out = [[0.0; 6]; 6];
    for a in 0..6 { for b in 0..6 { for k in 0..6 { out[a][b] += x[k][a] * ix[k][b]; } } }
    out
}
/// The spatial inertia of a body of mass `m` with its centre at `c` and
/// rotational inertia `ic` about it.
fn spatial_inertia(m: f64, c: V3, ic: &M3) -> M6 {
    let cx = skew(c);
    let cxcxt = mm(&cx, &transpose(&cx));
    let mut i = [[0.0; 6]; 6];
    for a in 0..3 { for b in 0..3 {
        i[a][b] = ic[a][b] + m * cxcxt[a][b];
        i[a][b + 3] = m * cx[a][b];
        i[a + 3][b] = -m * cx[a][b];
    } i[a + 3][a + 3] = m; }
    i
}
/// Solves `a x = b` for a symmetric positive definite 6 by 6 `a`.
fn solve6(a: &M6, b: &V6) -> V6 {
    let mut m = *a;
    let mut x = *b;
    for i in 0..6 {
        let mut p = i;
        for r in i + 1..6 { if m[r][i].abs() > m[p][i].abs() { p = r; } }
        m.swap(i, p);
        x.swap(i, p);
        for r in i + 1..6 {
            let f = m[r][i] / m[i][i];
            for c in i..6 { m[r][c] -= f * m[i][c]; }
            x[r] -= f * x[i];
        }
    }
    for i in (0..6).rev() {
        for c in i + 1..6 { x[i] -= m[i][c] * x[c]; }
        x[i] /= m[i][i];
    }
    x
}

struct Spec {
    gravity: f64,
    body_mass: f64,
    body_inertia: V3,
    belly: Vec<(V3, f64)>,
    legs: Vec<(V3, f64, f64, f64)>, // hip, azimuth, side, gait offset
    lengths: [f64; 3],
    masses: [f64; 3],
    rod_radius: f64,
    foot_radius: f64,
    friction: f64,
    stand: [f64; 3],
    limits: [[f64; 2]; 3],
    kp: f64,
    kd: f64,
    torque_limit: f64,
    drop: f64,
    frequency: f64,
    stance: f64,
    protract_amplitude: f64,
    lift_amplitude: f64,
    starts_at: f64,
    ramp: f64,
    steps: Vec<f64>,
    /// The lengths of the tarsal segments after the tibia, if the leg has
    /// them (`TARSI=1`): a harder fly, with segments as light as a real one's.
    tarsal: Vec<f64>,
    /// Inertia added to every joint (`ARMATURE`), as the published bodies do.
    armature: f64,
    stand_seconds: f64,
    step_seconds: f64,
}

/// The mass of a tarsal segment, mg: the lightest of the flybody model's.
const TARSAL_MASS: f64 = 5.0e-5;
/// The spring and the damper of a tarsal joint, from the flybody model
/// (0.1 and 0.002 in its centimetres, grams and seconds).
const TARSAL_SPRING: f64 = 1.0e4;
const TARSAL_DAMPER: f64 = 200.0;

/// The test fly with a real leg's far end: a tibia of the flybody model's
/// length and mass with the first tarsal segment fixed to it, and four more
/// tarsal segments on sprung hinges, each of 0.00005 mg. The body is then
/// 18,000 times its lightest part.
fn with_tarsi(mut s: Spec) -> Spec {
    s.lengths[2] = 0.75;
    s.masses[2] = 0.0021;
    s.tarsal = vec![0.136, 0.091, 0.091, 0.091];
    s
}

fn spec() -> Spec {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../spec.json")).expect("spec.json");
    let v: serde_json::Value = serde_json::from_str(&text).expect("valid JSON");
    let f = |x: &serde_json::Value| x.as_f64().expect("a number");
    let v3 = |x: &serde_json::Value| [f(&x[0]), f(&x[1]), f(&x[2])];
    let seg = ["coxa", "femur", "tibia"];
    let joint = ["protract", "lift", "flex"];
    Spec {
        gravity: f(&v["gravity"][2]),
        body_mass: f(&v["body"]["mass"]),
        body_inertia: v3(&v["body"]["inertia_diagonal"]),
        belly: v["body"]["belly_spheres"].as_array().unwrap().iter().map(|s| (v3(&s["at"]), f(&s["radius"]))).collect(),
        legs: v["legs"].as_array().unwrap().iter().map(|l| {
            let name = l["name"].as_str().unwrap();
            (v3(&l["hip"]), f(&l["azimuth"]), f(&l["side"]), f(&v["gait"]["offsets"][name]))
        }).collect(),
        lengths: seg.map(|s| f(&v["segments"][s]["length"])),
        masses: seg.map(|s| f(&v["segments"][s]["mass"])),
        rod_radius: f(&v["segments"]["radius"]),
        foot_radius: f(&v["foot"]["radius"]),
        friction: f(&v["foot"]["friction"]),
        stand: joint.map(|j| f(&v["joints"][j]["stand"])),
        limits: joint.map(|j| [f(&v["joints"][j]["low"]), f(&v["joints"][j]["high"])]),
        kp: f(&v["servo"]["kp"]),
        kd: f(&v["servo"]["kd"]),
        torque_limit: f(&v["servo"]["torque_limit"]),
        drop: f(&v["start"]["drop"]),
        frequency: f(&v["gait"]["frequency"]),
        stance: f(&v["gait"]["stance_fraction"]),
        protract_amplitude: f(&v["gait"]["protract_amplitude"]),
        lift_amplitude: f(&v["gait"]["lift_amplitude"]),
        starts_at: f(&v["gait"]["starts_at"]),
        ramp: f(&v["gait"]["ramp"]),
        steps: v["steps"].as_array().unwrap().iter().map(f).collect(),
        tarsal: Vec::new(),
        armature: std::env::var("ARMATURE").ok().and_then(|text| text.parse().ok()).unwrap_or(0.0),
        stand_seconds: f(&v["tests"]["stand_seconds"]),
        step_seconds: f(&v["tests"]["step_seconds"]),
    }
}

/// One hinge and the body it carries.
struct Link {
    parent: usize,
    /// The joint's place in the parent's frame, and its axis.
    offset: V3,
    axis: V3,
    inertia: M6,
    mass: f64,
    centre: V3,
    /// 0, 1, 2: the servoed joints (protract, lift, flex). 3: a sprung tarsal joint.
    role: usize,
}

/// A point that can touch the ground: on which body, where, how large.
struct Pad { body: usize, at: V3, radius: f64 }

struct Model {
    base_inertia: M6,
    base_mass: f64,
    links: Vec<Link>,
    pads: Vec<Pad>,
}

fn model(s: &Spec) -> Model {
    let ic = [[s.body_inertia[0], 0.0, 0.0], [0.0, s.body_inertia[1], 0.0], [0.0, 0.0, s.body_inertia[2]]];
    let mut links = Vec::new();
    let mut pads = Vec::new();
    for (leg, &(hip, azimuth, side, _)) in s.legs.iter().enumerate() {
        let o = [azimuth.cos(), azimuth.sin(), 0.0];
        let z = [0.0, 0.0, 1.0];
        // Positive protraction swings the leg forwards on both sides; positive
        // lift raises the femur; positive flexion bends the tibia down.
        let axes = [scale(z, -side), cross(o, z), cross(z, o)];
        let offsets = [hip, scale(o, s.lengths[0]), scale(o, s.lengths[1])];
        let per = 3 + s.tarsal.len();
        let mut before = 0.0;
        for k in 0..per {
            let (m, l) = if k < 3 { (s.masses[k], s.lengths[k]) } else { (TARSAL_MASS, s.tarsal[k - 3]) };
            let across = m * l * l / 12.0;
            let along = m * s.rod_radius * s.rod_radius / 2.0;
            let mut rod = [[0.0; 3]; 3];
            for a in 0..3 { for b in 0..3 {
                rod[a][b] = (along - across) * o[a] * o[b] + if a == b { across } else { 0.0 };
            } }
            let centre = scale(o, l / 2.0);
            links.push(Link {
                parent: if k == 0 { 0 } else { leg * per + k },
                // A tarsal joint is at the end of the segment before it and
                // bends as the knee does.
                offset: if k < 3 { offsets[k] } else { scale(o, before) },
                axis: axes[k.min(2)],
                inertia: spatial_inertia(m, centre, &rod),
                mass: m,
                centre,
                role: k.min(3),
            });
            before = l;
        }
        pads.push(Pad { body: leg * per + per, at: scale(o, before), radius: s.foot_radius });
    }
    for &(at, radius) in &s.belly { pads.push(Pad { body: 0, at, radius }); }
    Model { base_inertia: spatial_inertia(s.body_mass, [0.0; 3], &ic), base_mass: s.body_mass, links, pads }
}

#[derive(Clone)]
struct State {
    /// The body's axes as columns (body to world), its centre, and its
    /// velocity in its own frame: turning, then moving.
    rot: M3,
    pos: V3,
    vel: V6,
    q: Vec<f64>,
    qd: Vec<f64>,
    /// For each pad that grips: where on the ground it took hold.
    anchors: Vec<Option<[f64; 2]>>,
    time: f64,
}

/// The stiffness of the ground for a step length: as stiff as a tibia's mass
/// lets the integration stay stable, and no stiffer than is of use.
fn ground(dt: f64) -> (f64, f64) {
    const LIGHTEST: f64 = 0.004;
    // `GROUND` (the spring's frequency times the step) and `GROUND_DAMPING`
    // (its damping ratio) can be set from outside, to find where it stops
    // being stable.
    let number = |name: &str, usual: f64| std::env::var(name).ok().and_then(|text| text.parse().ok()).unwrap_or(usual);
    let k = match std::env::var("GROUND_K").ok().and_then(|text| text.parse::<f64>().ok()) {
        // One stiffness whatever the step: the ground is then a physical thing.
        Some(fixed) => fixed,
        None => ((number("GROUND", 1.0) / dt).powi(2) * LIGHTEST).min(2.0e6),
    };
    (k, 2.0 * number("GROUND_DAMPING", 0.6) * (k * LIGHTEST).sqrt())
}

struct Fly<'a> { s: &'a Spec, m: &'a Model, st: State, world: Vec<(M3, V3)>, slip: SlipMeter }

#[derive(Default, Clone)]
struct SlipMeter { down: Vec<Option<[f64; 2]>>, moved: Vec<f64>, total: f64, stances: u64 }

impl<'a> Fly<'a> {
    fn new(s: &'a Spec, m: &'a Model) -> Self {
        let q: Vec<f64> = m.links.iter().map(|link| if link.role < 3 { s.stand[link.role] } else { 0.0 }).collect();
        // Standing, the tarsal segments carry the tibia's line on.
        let far = s.lengths[2] + s.tarsal.iter().sum::<f64>();
        let down = -(s.lengths[1] * s.stand[1].sin() + far * (s.stand[1] - s.stand[2]).sin());
        let height = down - s.legs[0].0[2] + s.foot_radius + s.drop;
        let st = State { rot: ID3, pos: [0.0, 0.0, height], vel: [0.0; 6], qd: vec![0.0; q.len()], q, anchors: vec![None; m.pads.len()], time: 0.0 };
        let slip = SlipMeter { down: vec![None; s.legs.len()], moved: vec![0.0; s.legs.len()], ..SlipMeter::default() };
        let mut fly = Self { s, m, st, world: Vec::new(), slip };
        fly.place();
        fly
    }

    /// Where every body is in the world: its axes (body to world) and origin.
    fn place(&mut self) {
        self.world.clear();
        self.world.push((self.st.rot, self.st.pos));
        for (i, link) in self.m.links.iter().enumerate() {
            let (pr, pp) = self.world[link.parent];
            let rot = mm(&pr, &rotation(link.axis, self.st.q[i]));
            self.world.push((rot, add(pp, mv(&pr, link.offset))));
        }
    }

    fn targets(&self, walking: bool) -> Vec<f64> {
        let s = self.s;
        let mut out = Vec::with_capacity(self.st.q.len());
        let since = self.st.time - s.starts_at;
        for &(_, _, _, offset) in &s.legs {
            let mut q = s.stand;
            if walking && since >= 0.0 {
                let ramp = (since / s.ramp).min(1.0);
                let (a, h) = (s.protract_amplitude * ramp, s.lift_amplitude * ramp);
                let p = (s.frequency * since + offset).fract();
                if p < s.stance {
                    q[0] = a * (1.0 - 2.0 * p / s.stance);
                } else {
                    let u = (p - s.stance) / (1.0 - s.stance);
                    q[0] = a * (2.0 * u - 1.0);
                    q[1] = s.stand[1] + h * (PI * u).sin();
                }
            }
            out.extend(q);
            out.extend(s.tarsal.iter().map(|_| 0.0));
        }
        out
    }

    fn step(&mut self, dt: f64, walking: bool) {
        let (s, m) = (self.s, self.m);
        let n = m.links.len();
        let targets = self.targets(walking);
        let (k, c) = ground(dt);

        // Velocities of every body, outwards.
        let mut xup = Vec::with_capacity(n);
        let mut v = vec![[0.0; 6]; n + 1];
        let mut bias = vec![[0.0; 6]; n + 1];
        v[0] = self.st.vel;
        for (i, link) in m.links.iter().enumerate() {
            let x = Xf { e: transpose(&rotation(link.axis, self.st.q[i])), r: link.offset };
            let joint = join(scale(link.axis, self.st.qd[i]), [0.0; 3]);
            v[i + 1] = add6(x.motion(&v[link.parent]), joint);
            bias[i + 1] = crm(&v[i + 1], &joint);
            xup.push(x);
        }

        // Forces from outside: weight, and the ground at every pad.
        let implicit = std::env::var("IMPLICIT_GROUND").is_ok();
        let mut added = vec![[[0.0; 6]; 6]; n + 1];
        let mut force = vec![[0.0; 6]; n + 1];
        let weigh = |rot: &M3, mass: f64, centre: V3| {
            let f = mtv(rot, [0.0, 0.0, mass * s.gravity]);
            join(cross(centre, f), f)
        };
        force[0] = weigh(&self.world[0].0, m.base_mass, [0.0; 3]);
        for (i, link) in m.links.iter().enumerate() {
            force[i + 1] = weigh(&self.world[i + 1].0, link.mass, link.centre);
        }
        for (index, pad) in m.pads.iter().enumerate() {
            let (rot, origin) = self.world[pad.body];
            let at = add(origin, mv(&rot, pad.at));
            let depth = pad.radius - at[2];
            if depth <= 0.0 {
                self.st.anchors[index] = None;
                continue;
            }
            let speed = mv(&rot, add(tail(&v[pad.body]), cross(head(&v[pad.body]), pad.at)));
            // With `IMPLICIT_GROUND`, the ground's springs and dampers are
            // taken at the end of the step, as the servos are: the force is
            // what it will be once the point has moved for one step at its
            // present speed, and the rest (its change with the acceleration)
            // is an inertia added to the body at the point. `ahead` is the
            // step looked ahead by; 0 leaves the force as it is now.
            let ahead = if implicit { dt } else { 0.0 };
            let normal = (k * (depth - ahead * speed[2]) - c * speed[2]).max(0.0);
            let anchor = *self.st.anchors[index].get_or_insert([at[0], at[1]]);
            let mut along = [
                -k * (at[0] + ahead * speed[0] - anchor[0]) - c * speed[0],
                -k * (at[1] + ahead * speed[1] - anchor[1]) - c * speed[1],
            ];
            let size = along[0].hypot(along[1]);
            let most = s.friction * normal;
            let grips = size <= most;
            if !grips {
                // It slides: the grip moves to where the spring is at its limit.
                let keep = if size > 0.0 { most / size } else { 0.0 };
                along = [along[0] * keep, along[1] * keep];
                self.st.anchors[index] = Some([at[0] + (along[0] + c * speed[0]) / k, at[1] + (along[1] + c * speed[1]) / k]);
            }
            let f = mtv(&rot, [along[0], along[1], normal]);
            force[pad.body] = add6(force[pad.body], join(cross(pad.at, f), f));
            if implicit && normal > 0.0 {
                // The added inertia: (dt*c + dt^2*k) along each direction in
                // which the spring holds. A foot that slides is held along
                // the normal only.
                let w = dt * c + dt * dt * k;
                let held = [if grips { w } else { 0.0 }, if grips { w } else { 0.0 }, w];
                // The point's velocity in the world is rot * (v + omega x at):
                // each row of `to_point` gives one world direction of it from
                // the body's spatial velocity.
                let px = skew(pad.at);
                let mut to_point = [[0.0; 6]; 3];
                for a in 0..3 { for b in 0..3 { for e in 0..3 {
                    to_point[a][b] -= rot[a][e] * px[e][b];
                } to_point[a][b + 3] = rot[a][b]; } }
                for a in 0..6 { for b in 0..6 { for e in 0..3 {
                    added[pad.body][a][b] += to_point[e][a] * held[e] * to_point[e][b];
                } } }
            }
        }

        // Articulated inertias and bias forces, inwards.
        let mut ia: Vec<M6> = std::iter::once(m.base_inertia).chain(m.links.iter().map(|l| l.inertia)).collect();
        if implicit {
            for i in 0..=n { for a in 0..6 { for b in 0..6 { ia[i][a][b] += added[i][a][b]; } } }
        }
        let mut pa = vec![[0.0; 6]; n + 1];
        for i in 0..=n {
            let own = if i == 0 { &m.base_inertia } else { &m.links[i - 1].inertia };
            let momentum = m6v(own, &v[i]);
            let gyro = crf(&v[i], &momentum);
            for a in 0..6 { pa[i][a] = gyro[a] - force[i][a]; }
        }
        let mut u_all = vec![[0.0; 6]; n];
        let mut d_all = vec![0.0; n];
        let mut tau_all = vec![0.0; n];
        for i in (0..n).rev() {
            let link = &m.links[i];
            let axis = join(link.axis, [0.0; 3]);
            let u = m6v(&ia[i + 1], &axis);
            // The servo, taken at the end of the step; a plain torque when it
            // is at its limit.
            // A tarsal joint is a spring and a damper about straight, taken
            // at the end of the step like a servo, with no limit.
            let (kp, kd, most, target) = if link.role < 3 {
                (s.kp, s.kd, s.torque_limit, targets[i].clamp(s.limits[link.role][0], s.limits[link.role][1]))
            } else {
                (TARSAL_SPRING, TARSAL_DAMPER, f64::INFINITY, 0.0)
            };
            let wanted = kp * (target - self.st.q[i] - dt * self.st.qd[i]) - kd * self.st.qd[i];
            let (torque, stiff) = if wanted.abs() <= most {
                (wanted, kd * dt + kp * dt * dt)
            } else {
                (wanted.signum() * most, 0.0)
            };
            let d = dot6(&axis, &u) + stiff + s.armature;
            let t = torque - dot6(&axis, &pa[i + 1]);
            let mut inner = ia[i + 1];
            for a in 0..6 { for b in 0..6 { inner[a][b] -= u[a] * u[b] / d; } }
            let mut p = add6(pa[i + 1], m6v(&inner, &bias[i + 1]));
            for a in 0..6 { p[a] += u[a] * t / d; }
            let back = inertia_back(&xup[i].matrix(), &inner);
            let pb = xup[i].force_back(&p);
            for a in 0..6 { for b in 0..6 { ia[link.parent][a][b] += back[a][b]; } pa[link.parent][a] += pb[a]; }
            u_all[i] = u;
            d_all[i] = d;
            tau_all[i] = t;
        }

        // Accelerations, outwards.
        let mut acc = vec![[0.0; 6]; n + 1];
        let minus: V6 = std::array::from_fn(|a| -pa[0][a]);
        acc[0] = solve6(&ia[0], &minus);
        let mut qdd = vec![0.0; n];
        for (i, link) in m.links.iter().enumerate() {
            let carried = add6(xup[i].motion(&acc[link.parent]), bias[i + 1]);
            qdd[i] = (tau_all[i] - dot6(&u_all[i], &carried)) / d_all[i];
            acc[i + 1] = add6(carried, join(scale(link.axis, qdd[i]), [0.0; 3]));
        }

        // Velocities first, then positions with the new velocities.
        for a in 0..6 { self.st.vel[a] += dt * acc[0][a]; }
        for i in 0..n {
            self.st.qd[i] += dt * qdd[i];
            self.st.q[i] += dt * self.st.qd[i];
        }
        let turn = head(&self.st.vel);
        let rate = dot(turn, turn).sqrt();
        if rate > 0.0 {
            self.st.rot = mm(&self.st.rot, &rotation(scale(turn, 1.0 / rate), rate * dt));
        }
        self.st.pos = add(self.st.pos, scale(mv(&self.st.rot, tail(&self.st.vel)), dt));
        self.st.time += dt;
        self.place();
        self.measure_slip();
    }

    fn feet(&self) -> Vec<V3> {
        self.m.pads.iter().take(self.s.legs.len()).map(|pad| {
            let (rot, origin) = self.world[pad.body];
            add(origin, mv(&rot, pad.at))
        }).collect()
    }

    fn measure_slip(&mut self) {
        let feet = self.feet();
        for (leg, at) in feet.iter().enumerate() {
            if at[2] < self.s.foot_radius + 0.01 {
                if let Some(last) = self.slip.down[leg] {
                    self.slip.moved[leg] += (at[0] - last[0]).hypot(at[1] - last[1]);
                }
                self.slip.down[leg] = Some([at[0], at[1]]);
            } else if self.slip.down[leg].take().is_some() {
                self.slip.total += self.slip.moved[leg];
                self.slip.stances += 1;
                self.slip.moved[leg] = 0.0;
            }
        }
    }

    fn kinetic(&self) -> f64 {
        // Each body's own energy, from its velocity in its own frame.
        let n = self.m.links.len();
        let mut v = vec![[0.0; 6]; n + 1];
        v[0] = self.st.vel;
        let mut energy = 0.5 * dot6(&v[0], &m6v(&self.m.base_inertia, &v[0]));
        for (i, link) in self.m.links.iter().enumerate() {
            let x = Xf { e: transpose(&rotation(link.axis, self.st.q[i])), r: link.offset };
            v[i + 1] = add6(x.motion(&v[link.parent]), join(scale(link.axis, self.st.qd[i]), [0.0; 3]));
            energy += 0.5 * dot6(&v[i + 1], &m6v(&link.inertia, &v[i + 1]));
        }
        energy
    }

    fn broken(&self) -> Option<String> {
        let all = self.st.q.iter().chain(&self.st.qd).chain(&self.st.pos).chain(&self.st.vel);
        if all.clone().any(|x| !x.is_finite()) { return Some(format!("a number stopped being finite at {:.4} s", self.st.time)); }
        if self.st.pos[2] < 0.45 { return Some(format!("on its belly at {:.4} s (height {:.3} mm)", self.st.time, self.st.pos[2])); }
        if self.st.pos[2] > 5.0 { return Some(format!("thrown up at {:.4} s", self.st.time)); }
        None
    }

    fn tilt(&self) -> f64 { self.st.rot[2][2].clamp(-1.0, 1.0).acos() }

    fn hash(&self) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let mut eat = |x: f64| { for b in x.to_bits().to_le_bytes() { h ^= u64::from(b); h = h.wrapping_mul(0x0000_0100_0000_01b3); } };
        for row in &self.st.rot { for &x in row { eat(x); } }
        for &x in self.st.pos.iter().chain(&self.st.vel).chain(&self.st.q).chain(&self.st.qd) { eat(x); }
        h
    }
}

fn stand(s: &Spec, m: &Model, dt: f64) -> serde_json::Value {
    let mut fly = Fly::new(s, m);
    let steps = (s.stand_seconds / dt).round() as u64;
    let from = ((s.stand_seconds - 1.0) / dt).round() as u64;
    let (mut sum, mut squares, mut count, mut tilt, mut error) = (0.0, 0.0, 0.0, 0.0_f64, 0.0_f64);
    for step in 0..steps {
        fly.step(dt, false);
        if let Some(why) = fly.broken() { return serde_json::json!({"failed": true, "why": why}); }
        if step >= from {
            sum += fly.st.pos[2];
            squares += fly.st.pos[2] * fly.st.pos[2];
            count += 1.0;
            tilt = tilt.max(fly.tilt());
            for (q, link) in fly.st.q.iter().zip(&m.links) {
                if link.role < 3 { error = error.max((q - s.stand[link.role]).abs()); }
            }
        }
    }
    let mean = sum / count;
    serde_json::json!({
        "failed": false,
        "height_mean": mean,
        "height_sd": (squares / count - mean * mean).max(0.0).sqrt(),
        "tilt_max": tilt,
        "joint_error_max": error,
        "drift": fly.st.pos[0].hypot(fly.st.pos[1]),
        "kinetic_end": fly.kinetic(),
    })
}

fn walk(s: &Spec, m: &Model, dt: f64) -> (serde_json::Value, u64) {
    let mut fly = Fly::new(s, m);
    let steps = (s.step_seconds / dt).round() as u64;
    let from = s.starts_at + s.ramp;
    let (mut sum, mut squares, mut count, mut tilt) = (0.0, 0.0, 0.0, 0.0_f64);
    let mut at_from = [0.0; 3];
    let mut marked = false;
    for _ in 0..steps {
        fly.step(dt, true);
        if let Some(why) = fly.broken() { return (serde_json::json!({"failed": true, "why": why}), 0); }
        if fly.st.time >= from {
            if !marked { at_from = fly.st.pos; marked = true; }
            sum += fly.st.pos[2];
            squares += fly.st.pos[2] * fly.st.pos[2];
            count += 1.0;
            tilt = tilt.max(fly.tilt());
        }
    }
    let mean = sum / count;
    let heading = fly.st.rot[1][0].atan2(fly.st.rot[0][0]);
    let gone = (fly.st.pos[0] - at_from[0]).hypot(fly.st.pos[1] - at_from[1]);
    let slip = if fly.slip.stances > 0 { fly.slip.total / fly.slip.stances as f64 } else { f64::NAN };
    (serde_json::json!({
        "failed": false,
        "forward": fly.st.pos[0],
        "sideways": fly.st.pos[1],
        "speed": gone / (s.step_seconds - from),
        "height_sd": (squares / count - mean * mean).max(0.0).sqrt(),
        "tilt_max": tilt,
        "slip_per_stance": slip,
        "heading_change": heading,
    }), fly.hash())
}

/// Microseconds for one step of one fly, with `flies` of them stepped in turn.
fn speed(s: &Spec, m: &Model, dt: f64, flies: usize) -> f64 {
    let steps = ((0.5 / dt) as usize).clamp(500, 5000);
    let mut best = f64::INFINITY;
    for _ in 0..3 {
        let mut all: Vec<Fly> = (0..flies).map(|_| Fly::new(s, m)).collect();
        // Walking, from the moment the gait is at full size.
        for fly in &mut all { fly.st.time = s.starts_at + s.ramp; }
        let start = Instant::now();
        for _ in 0..steps { for fly in &mut all { fly.step(dt, true); } }
        best = best.min(start.elapsed().as_secs_f64() * 1e6 / (steps * flies) as f64);
    }
    best
}

impl Fly<'_> {
    /// Kinetic and potential energy, and the momentum of the whole fly in the
    /// world (mass times the velocity of each body's centre).
    fn totals(&self) -> (f64, f64, V3) {
        let n = self.m.links.len();
        let mut v = vec![[0.0; 6]; n + 1];
        v[0] = self.st.vel;
        for (i, link) in self.m.links.iter().enumerate() {
            let x = Xf { e: transpose(&rotation(link.axis, self.st.q[i])), r: link.offset };
            v[i + 1] = add6(x.motion(&v[link.parent]), join(scale(link.axis, self.st.qd[i]), [0.0; 3]));
        }
        let (mut potential, mut momentum) = (0.0, [0.0; 3]);
        for i in 0..=n {
            let (mass, centre) = if i == 0 { (self.m.base_mass, [0.0; 3]) } else { (self.m.links[i - 1].mass, self.m.links[i - 1].centre) };
            let (rot, origin) = self.world[i];
            let at = add(origin, mv(&rot, centre));
            potential -= mass * self.s.gravity * at[2];
            let speed = mv(&rot, add(tail(&v[i]), cross(head(&v[i]), centre)));
            momentum = add(momentum, scale(speed, mass));
        }
        (self.kinetic(), potential, momentum)
    }
}

/// A fly thrown into the air, tumbling, with its joints swinging freely: no
/// servo, no ground. Its energy must stay what it was, and its momentum must
/// change only by its weight.
fn free(s: &mut Spec, m: &Model, dt: f64) -> serde_json::Value {
    let (kp, kd) = (s.kp, s.kd);
    s.kp = 0.0;
    s.kd = 0.0;
    let mut fly = Fly::new(s, m);
    fly.st.pos = [0.0, 0.0, 1000.0];
    fly.st.vel = [3.0, -7.0, 5.0, 20.0, -10.0, 30.0];
    for (i, qd) in fly.st.qd.iter_mut().enumerate() { *qd = 40.0 * ((i * 7 % 5) as f64 - 2.0); }
    fly.place();
    let (k0, p0, m0) = fly.totals();
    let (mut worst, mut q_most) = (0.0_f64, 0.0_f64);
    let seconds = 0.2;
    for _ in 0..(seconds / dt).round() as u64 {
        fly.step(dt, false);
        let (k, p, _) = fly.totals();
        worst = worst.max(((k + p) - (k0 + p0)).abs());
        for q in &fly.st.q { q_most = q_most.max(q.abs()); }
    }
    let (k1, p1, m1) = fly.totals();
    let mass: f64 = m.base_mass + m.links.iter().map(|l| l.mass).sum::<f64>();
    let expected = add(m0, [0.0, 0.0, mass * s.gravity * fly.st.time]);
    let off = sub(m1, expected);
    s.kp = kp;
    s.kd = kd;
    serde_json::json!({
        "dt": dt,
        "kinetic_start": k0,
        "energy_error_largest": worst,
        "energy_error_end": (k1 + p1) - (k0 + p0),
        "energy_error_largest_over_kinetic": worst / k0,
        "momentum_error": dot(off, off).sqrt(),
        "momentum_size": dot(expected, expected).sqrt(),
        "largest_joint_angle": q_most,
    })
}

fn main() {
    let mut s = spec();
    let args: Vec<String> = std::env::args().collect();
    if args.len() >= 2 && args[1] == "physics" {
        // The dynamics alone, at shrinking steps: the error must shrink with them.
        let m = model(&s);
        for dt in [0.0004, 0.0002, 0.0001, 0.00005, 0.000025] {
            println!("{}", free(&mut s, &m, dt));
        }
        return;
    }
    if args.len() >= 2 && args[1] == "size" {
        // The cost of a step against the number of joints: the same legs over again.
        let legs = s.legs.clone();
        for times in [1, 2, 4, 6, 12] {
            s.legs = (0..times).flat_map(|_| legs.clone()).collect();
            let m = model(&s);
            println!("{} joints: {:.2} microseconds a step", m.links.len(), speed(&s, &m, 0.0002, 1));
        }
        return;
    }
    let s = if std::env::var("TARSI").is_ok() { with_tarsi(s) } else { s };
    let m = model(&s);
    if args.len() == 3 && args[1] == "walk" {
        // One walk at one step length, for looking at how the result settles.
        let dt: f64 = args[2].parse().expect("a step length");
        let (k, _) = ground(dt);
        println!("dt {dt} ground {k:.0}: stand {} | step {}", stand(&s, &m, dt), walk(&s, &m, dt).0);
        return;
    }
    if args.len() == 3 && args[1] == "hash" {
        let dt: f64 = args[2].parse().expect("a step length");
        println!("{:016x}", walk(&s, &m, dt).1);
        return;
    }
    // The fly as the protocol describes it, before anything is run.
    let fly = Fly::new(&s, &m);
    let foot = fly.feet()[0];
    let hip = add(fly.st.pos, s.legs[0].0);
    let total: f64 = s.body_mass + m.links.iter().map(|l| l.mass).sum::<f64>();
    eprintln!("foot out {:.4} mm, down {:.4} mm, body at {:.4} mm with the feet {:.4} mm up; mass {:.4} mg",
        (foot[0] - hip[0]).hypot(foot[1] - hip[1]), hip[2] - foot[2], fly.st.pos[2], foot[2] - s.foot_radius, total);
    let mut runs = Vec::new();
    for &dt in &s.steps {
        let (k, c) = ground(dt);
        let stood = stand(&s, &m, dt);
        let (walked, first) = walk(&s, &m, dt);
        let failed = walked["failed"] == true;
        let again = if failed { 0 } else { walk(&s, &m, dt).1 };
        let other = if failed { String::new() } else {
            let out = std::process::Command::new(std::env::current_exe().unwrap()).args(["hash", &dt.to_string()]).output().unwrap();
            String::from_utf8_lossy(&out.stdout).trim().to_owned()
        };
        let speeds = if failed { serde_json::Value::Null } else { serde_json::json!({
            "us_per_step_1": speed(&s, &m, dt, 1),
            "us_per_step_per_fly_10": speed(&s, &m, dt, 10),
            "us_per_step_per_fly_100": speed(&s, &m, dt, 100),
        }) };
        eprintln!("dt {dt}: stand {stood}\n  step {walked}\n  speed {speeds}");
        runs.push(serde_json::json!({
            "dt": dt,
            "ground": {"stiffness": k, "damping": c},
            "stand": stood,
            "step": walked,
            "speed": speeds,
            "repeat": if failed { serde_json::Value::Null } else { serde_json::json!({"same_process": first == again, "other_process": format!("{first:016x}") == other}) },
        }));
    }
    let out = serde_json::json!({
        "engine": "our own, plain Rust, no dependency",
        "how": "Featherstone's articulated-body algorithm in spatial vectors; semi-implicit Euler; the servo as a stable PD taken at the end of the step (kd*dt + kp*dt^2 added to the joint's inertia), a plain torque when at its limit; the ground as a spring and damper along its normal and a spring to an anchor along it, limited by Coulomb friction, with the stiffness set from the step length (see each run's `ground`). Many flies are separate flies stepped in turn on one thread.",
        "runs": runs,
        "notes": [
            "The ground's stiffness is (GROUND / dt)^2 times the mass of the lightest segment (0.004 mg), with GROUND = 1.0 and a damping ratio of 0.6: the stiffest that left the standing fly with no kinetic energy at every step length it stood at. Scanned: at 0.6 it is softer and as stable; at 1.5 a 1 ms step stands but the walk's slip could not be measured; at 2.5 and above the standing fly keeps moving (kinetic energy 20 to 400) or is thrown.",
            "A longer step means a softer ground, so the fly stands lower: that, and not the joints, is what fails at 1 ms.",
            "The joints' limits are applied to the servo's target only; no test reaches them.",
            "No constraint is solved: the cost of a step does not depend on how many feet are down."
        ],
    });
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../results/own.json");
    std::fs::write(path, serde_json::to_string_pretty(&out).unwrap() + "\n").unwrap();
}

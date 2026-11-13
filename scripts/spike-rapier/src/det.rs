//! Q1 (determinism) and Q2 (live edits): a pile of mixed dynamic bodies in a walled arena.
use crate::common::*;
use rapier3d::prelude::*;
use serde_json::{json, Value};

#[derive(Clone, Copy)]
enum Kind {
    Cuboid(f32, f32, f32),
    Ball(f32),
    Capsule(f32, f32),
}

#[derive(Clone, Copy)]
struct Desc {
    id: u64,
    kind: Kind,
    pos: [f32; 3],
    rot: [f32; 3],
    vel: [f32; 3],
}

fn describe(id: u64, rng: &mut Rng, pos: [f32; 3]) -> Desc {
    let kind = match rng.below(3) {
        0 => Kind::Cuboid(rng.range(0.2, 0.5), rng.range(0.2, 0.5), rng.range(0.2, 0.5)),
        1 => Kind::Ball(rng.range(0.2, 0.5)),
        _ => Kind::Capsule(rng.range(0.2, 0.4), rng.range(0.15, 0.3)),
    };
    Desc {
        id,
        kind,
        pos,
        rot: [rng.range(-3.0, 3.0), rng.range(-3.0, 3.0), rng.range(-3.0, 3.0)],
        vel: [rng.range(-1.0, 1.0), rng.range(-1.0, 0.0), rng.range(-1.0, 1.0)],
    }
}

fn insert_desc(world: &mut PhysicsWorld, d: &Desc) -> RigidBodyHandle {
    let rb = RigidBodyBuilder::dynamic()
        .translation(Vector::new(d.pos[0], d.pos[1], d.pos[2]))
        .rotation(Vector::new(d.rot[0], d.rot[1], d.rot[2]))
        .linvel(Vector::new(d.vel[0], d.vel[1], d.vel[2]))
        .user_data(d.id as u128);
    let co = match d.kind {
        Kind::Cuboid(x, y, z) => ColliderBuilder::cuboid(x, y, z),
        Kind::Ball(r) => ColliderBuilder::ball(r),
        Kind::Capsule(hh, r) => ColliderBuilder::capsule_y(hh, r),
    };
    world.insert(rb, co).0
}

/// Ground plus four walls (fixed), then `n` dynamic bodies. `order` only changes the
/// insertion order of the dynamic bodies (and therefore their handles), never what is
/// inserted. Returns handles indexed by logical id.
fn build(world: &mut PhysicsWorld, n: usize, seed: u64, order: &str) -> Vec<Option<RigidBodyHandle>> {
    let fixed = [
        ([0.0, -0.5, 0.0], [6.0, 0.5, 6.0]),
        ([4.5, 10.0, 0.0], [0.5, 10.0, 5.0]),
        ([-4.5, 10.0, 0.0], [0.5, 10.0, 5.0]),
        ([0.0, 10.0, 4.5], [5.0, 10.0, 0.5]),
        ([0.0, 10.0, -4.5], [5.0, 10.0, 0.5]),
    ];
    for (i, (p, h)) in fixed.iter().enumerate() {
        world.insert(
            RigidBodyBuilder::fixed()
                .translation(Vector::new(p[0], p[1], p[2]))
                .user_data(1_000_000 + i as u128),
            ColliderBuilder::cuboid(h[0], h[1], h[2]),
        );
    }
    let mut rng = Rng(seed);
    let mut descs = Vec::with_capacity(n);
    for i in 0..n {
        let (gx, gz, gy) = (i % 6, (i / 6) % 6, i / 36);
        let pos = [
            gx as f32 * 1.2 - 3.0 + rng.range(-0.1, 0.1),
            1.0 + gy as f32 * 1.2,
            gz as f32 * 1.2 - 3.0 + rng.range(-0.1, 0.1),
        ];
        descs.push(describe(i as u64, &mut rng, pos));
    }
    let mut idx: Vec<usize> = (0..n).collect();
    match order {
        "natural" => {}
        "reversed" => idx.reverse(),
        "shuffled" => {
            let mut r = Rng(seed ^ 0xABCD_EF01);
            for i in (1..n).rev() {
                idx.swap(i, r.below(i + 1));
            }
        }
        other => panic!("unknown order {other}"),
    }
    let mut handles = vec![None; n];
    for i in idx {
        handles[i] = Some(insert_desc(world, &descs[i]));
    }
    handles
}

/// Deterministic external input: every 7th body gets a velocity kick (an impulse scaled by
/// its mass) so the pile keeps being stirred instead of going to sleep for good.
fn kick(world: &mut PhysicsWorld, handles: &[Option<RigidBodyHandle>], seed: u64, step: usize, speed: f32) {
    let mut rng = Rng(seed ^ (step as u64).wrapping_mul(0x1234_5678_9ABC));
    for (i, h) in handles.iter().enumerate() {
        let dv = Vector::new(rng.range(-3.0, 3.0), rng.range(2.0, 8.0), rng.range(-3.0, 3.0)) * speed;
        if i % 7 == 0 {
            if let Some(h) = h {
                if let Some(rb) = world.bodies.get_mut(*h) {
                    let impulse = dv * rb.mass();
                    rb.apply_impulse(impulse, true);
                }
            }
        }
    }
}

fn restore(world: &PhysicsWorld, threads: usize) -> PhysicsWorld {
    let bytes = snapshot_bytes(world);
    let mut restored: PhysicsWorld = bincode::deserialize(&bytes).expect("restore");
    // The pipeline (and its thread pool) is workspace, not part of the snapshot.
    set_threads(&mut restored, threads);
    restored
}

/// World parameters. Default: Rapier defaults (metres, 1/60 s). With `--mm` the very same
/// numbers are read as millimetres / milligrams / seconds (bodies 0.3 to 1 mm across, density
/// 1 mg/mm^3 = water), gravity 9810 mm/s^2, dt 1 ms: the scale the drosophila world runs at.
#[derive(Clone, Copy)]
pub struct WorldCfg {
    mm: bool,
    contact_hz: f32,
    static_contact_hz: f32,
    max_linvel: f32,
}

impl WorldCfg {
    /// Kicks of 2 to 8 m/s at metre scale; 100 to 400 mm/s at millimetre scale (a few mm of
    /// jump height under 9810 mm/s^2).
    fn kick_speed(&self) -> f32 {
        if self.mm { 50.0 } else { 1.0 }
    }
}

fn new_world(cfg: &WorldCfg, threads: usize) -> PhysicsWorld {
    let mut world = PhysicsWorld::new();
    set_threads(&mut world, threads);
    if cfg.mm {
        world.gravity = Vector::new(0.0, -9810.0, 0.0);
        let ip = &mut world.integration_parameters;
        ip.dt = 1.0e-3;
        ip.length_unit = 1.0;
        ip.contact_softness.natural_frequency = cfg.contact_hz;
        ip.static_contact_softness.natural_frequency = cfg.static_contact_hz;
        ip.normalized_max_linear_velocity = cfg.max_linvel;
    }
    world
}

struct Trace {
    hashes: Vec<u64>,
    final_snapshot: u64,
    snapshot_len: usize,
    finite: bool,
    sleeping_at_end: usize,
    bodies_at_end: usize,
    wall_s: f64,
    probes: Value,
    rest: Value,
}

/// How well the pile came to rest: used to judge the mm-scale parameter choices.
fn rest_metrics(world: &PhysicsWorld) -> Value {
    let mut max_speed = 0.0f32;
    let mut min_y = f32::MAX;
    let mut below = 0;
    for (_, rb) in world.bodies.iter() {
        if rb.is_dynamic() {
            max_speed = max_speed.max(rb.linvel().length());
            min_y = min_y.min(rb.translation().y);
            // The smallest half-extent / radius in the scene is 0.15: a centre below 0.1 means
            // the body is sunk into the ground by at least a third of its smallest radius.
            if rb.translation().y < 0.1 {
                below += 1;
            }
        }
    }
    json!({"max_linear_speed": max_speed, "lowest_body_centre_y": min_y, "bodies_sunk_into_ground": below})
}

// ---------------------------------------------------------------------------------------
// Q1
// ---------------------------------------------------------------------------------------

fn run_det(cfg: &WorldCfg, n: usize, seed: u64, steps: usize, threads: usize, order: &str, snapshot_at: Option<usize>) -> Trace {
    let mut world = new_world(cfg, threads);
    let handles = build(&mut world, n, seed, order);
    // Always hash in logical-id (`user_data`) order so runs with different insertion orders
    // (different handles for the same logical body) are comparable.
    let by_user = true;
    let mut hashes = Vec::with_capacity(steps);
    let t0 = std::time::Instant::now();
    for step in 0..steps {
        if Some(step) == snapshot_at {
            world = restore(&world, threads);
        }
        if step > 0 && step % 1000 == 0 {
            kick(&mut world, &handles, seed, step, cfg.kick_speed());
        }
        world.step();
        hashes.push(state_hash(&world.bodies, by_user));
    }
    let wall_s = t0.elapsed().as_secs_f64();
    let bytes = snapshot_bytes(&world);
    Trace {
        hashes,
        final_snapshot: fnv_bytes(&bytes),
        snapshot_len: bytes.len(),
        finite: all_finite(&world.bodies),
        sleeping_at_end: world.bodies.iter().filter(|(_, b)| b.is_sleeping()).count(),
        bodies_at_end: world.bodies.len(),
        wall_s,
        probes: Value::Null,
        rest: rest_metrics(&world),
    }
}

// ---------------------------------------------------------------------------------------
// Q2
// ---------------------------------------------------------------------------------------

fn raw(h: RigidBodyHandle) -> Value {
    let (i, g) = h.into_raw_parts();
    json!([i, g])
}

fn run_edits(cfg: &WorldCfg, n: usize, seed: u64, steps: usize, threads: usize, snapshot_at: Option<usize>) -> Trace {
    let mut world = new_world(cfg, threads);
    let mut handles = build(&mut world, n, seed, "natural");
    let mut rng = Rng(seed ^ 0x5EED_ED17);
    let mut probes = serde_json::Map::new();

    // A fixed shelf that catches part of the pile; it is teleported away at step 600.
    let (shelf, _) = world.insert(
        RigidBodyBuilder::fixed().translation(Vector::new(0.0, 4.0, 0.0)).user_data(2_000_000),
        ColliderBuilder::cuboid(1.5, 0.1, 1.5),
    );
    let mut pillar_co = None;
    let mut post = None;
    let mut paddle = None;
    let mut on_shelf: Vec<(RigidBodyHandle, f32, bool)> = Vec::new();
    let mut removed_raw: Vec<Value> = Vec::new();
    let mut removed_handles: Vec<RigidBodyHandle> = Vec::new();
    let mut next_id = n as u64;

    let mut hashes = Vec::with_capacity(steps);
    let t0 = std::time::Instant::now();
    for step in 0..steps {
        if Some(step) == snapshot_at {
            world = restore(&world, threads);
        }
        match step {
            150 => {
                // A static collider with no rigid body, and a fixed body with a collider.
                pillar_co = Some(world.insert_collider(
                    ColliderBuilder::cuboid(0.4, 1.5, 0.4).translation(Vector::new(2.5, 1.5, 2.5)),
                    None,
                ));
                post = Some(
                    world
                        .insert(
                            RigidBodyBuilder::fixed()
                                .translation(Vector::new(-2.5, 1.5, -2.5))
                                .user_data(2_000_001),
                            ColliderBuilder::cuboid(0.4, 1.5, 0.4),
                        )
                        .0,
                );
            }
            250 => {
                for k in 0..30 {
                    let pos = [(k % 6) as f32 * 1.2 - 3.0, 14.0 + (k / 6) as f32 * 1.2, rng.range(-3.0, 3.0)];
                    let d = describe(next_id, &mut rng, pos);
                    handles.push(Some(insert_desc(&mut world, &d)));
                    next_id += 1;
                }
            }
            400 => {
                paddle = Some(
                    world
                        .insert(
                            RigidBodyBuilder::kinematic_position_based()
                                .translation(Vector::new(-3.5, 0.6, 0.0))
                                .user_data(2_000_002),
                            ColliderBuilder::cuboid(0.2, 0.6, 3.0),
                        )
                        .0,
                );
            }
            600 => {
                // Which dynamic bodies rest on the shelf right now, and are they asleep?
                let top = 4.1;
                for (h, rb) in world.bodies.iter() {
                    let p = rb.translation();
                    if rb.is_dynamic() && p.y > top && p.y < top + 1.2 && p.x.abs() < 1.4 && p.z.abs() < 1.4 {
                        on_shelf.push((h, p.y, rb.is_sleeping()));
                    }
                }
                probes.insert(
                    "sleeping_before_shelf_teleport".into(),
                    json!(world.bodies.iter().filter(|(_, b)| b.is_sleeping()).count()),
                );
                // "The user dragged it": teleport the fixed body far away.
                world.bodies[shelf].set_translation(Vector::new(0.0, 40.0, 0.0), true);
            }
            700 => {
                // Teleport the body-less static collider.
                let co = world.colliders.get_mut(pillar_co.unwrap()).unwrap();
                co.set_translation(Vector::new(-2.5, 1.5, 2.5));
            }
            720 => {
                let fell = on_shelf
                    .iter()
                    .filter(|(h, y0, _)| world.bodies[*h].translation().y < *y0 - 0.5)
                    .count();
                probes.insert(
                    "shelf_teleport".into(),
                    json!({
                        "bodies_resting_on_shelf": on_shelf.len(),
                        "of_which_asleep_before": on_shelf.iter().filter(|e| e.2).count(),
                        "fell_within_120_steps": fell,
                    }),
                );
            }
            800 => {
                // Remove 15 dynamic bodies and the fixed post.
                let mut removed = 0;
                let mut i = 3;
                while removed < 15 {
                    if let Some(h) = handles[i].take() {
                        removed_raw.push(raw(h));
                        removed_handles.push(h);
                        world.remove_body(h).expect("body existed");
                        removed += 1;
                    }
                    i += 11;
                }
                world.remove_body(post.take().unwrap());
                probes.insert("removed_handles_idx_gen".into(), json!(removed_raw));
            }
            801 => {
                let mut inserted = Vec::new();
                for k in 0..15 {
                    let pos = [(k % 5) as f32 * 1.4 - 2.8, 16.0 + (k / 5) as f32 * 1.2, rng.range(-3.0, 3.0)];
                    let d = describe(next_id, &mut rng, pos);
                    let h = insert_desc(&mut world, &d);
                    inserted.push(raw(h));
                    handles.push(Some(h));
                    next_id += 1;
                }
                probes.insert("handles_inserted_after_removal_idx_gen".into(), json!(inserted));
                // The slots were reused; do the old handles still resolve to anything?
                let stale_resolving = removed_handles.iter().filter(|h| world.bodies.get(**h).is_some()).count();
                probes.insert("stale_handles_that_still_resolve".into(), json!(stale_resolving));
            }
            1100 => {
                // Remove the static collider and the paddle.
                world.remove_collider(pillar_co.take().unwrap());
                world.remove_body(paddle.take().unwrap());
            }
            _ => {}
        }
        if (400..520).contains(&step) {
            // The kinematic paddle sweeps through the pile, pushing dynamic bodies.
            let x = -3.5 + (step - 400) as f32 * 0.05;
            world.bodies[paddle.unwrap()].set_next_kinematic_translation(Vector::new(x, 0.6, 0.0));
        }
        if step > 0 && step % 500 == 0 {
            kick(&mut world, &handles, seed, step, cfg.kick_speed());
        }
        world.step();
        hashes.push(state_hash(&world.bodies, true));
    }
    let wall_s = t0.elapsed().as_secs_f64();
    let bytes = snapshot_bytes(&world);
    Trace {
        hashes,
        final_snapshot: fnv_bytes(&bytes),
        snapshot_len: bytes.len(),
        finite: all_finite(&world.bodies),
        sleeping_at_end: world.bodies.iter().filter(|(_, b)| b.is_sleeping()).count(),
        bodies_at_end: world.bodies.len(),
        wall_s,
        probes: Value::Object(probes),
        rest: rest_metrics(&world),
    }
}

/// Isolated wake-up probes: a ball rests (asleep) on a platform, then the platform is edited.
/// Does the ball notice? `support` is how the platform exists, `edit` what is done to it.
fn wake_probe(support: &str, edit: &str) -> Value {
    let mut world = PhysicsWorld::new();
    world.insert_collider(ColliderBuilder::cuboid(20.0, 0.5, 20.0).translation(Vector::new(0.0, -0.5, 0.0)), None);
    let at = Vector::new(0.0, 3.0, 0.0);
    let shape = ColliderBuilder::cuboid(1.0, 0.1, 1.0);
    let mut body = None;
    let mut collider = None;
    match support {
        "collider-without-body" => collider = Some(world.insert_collider(shape.translation(at), None)),
        "fixed-body" => body = Some(world.insert(RigidBodyBuilder::fixed().translation(at), shape).0),
        "kinematic-body" => body = Some(world.insert(RigidBodyBuilder::kinematic_position_based().translation(at), shape).0),
        _ => unreachable!(),
    }
    let (ball, _) = world.insert(RigidBodyBuilder::dynamic().translation(Vector::new(0.0, 3.7, 0.0)), ColliderBuilder::ball(0.5));
    let mut steps_to_sleep = None;
    for i in 0..1200 {
        world.step();
        if world.bodies[ball].is_sleeping() {
            steps_to_sleep = Some(i + 1);
            break;
        }
    }
    let y_before = world.bodies[ball].translation().y;
    let away = Vector::new(10.0, 3.0, 0.0);
    match (support, edit) {
        ("collider-without-body", "teleport") => world.colliders.get_mut(collider.unwrap()).unwrap().set_translation(away),
        ("collider-without-body", "remove") => {
            world.remove_collider(collider.unwrap());
        }
        ("fixed-body", "teleport") => world.bodies[body.unwrap()].set_translation(away, true),
        ("fixed-body", "teleport-without-wake-flag") => world.bodies[body.unwrap()].set_translation(away, false),
        ("kinematic-body", "teleport") => world.bodies[body.unwrap()].set_translation(away, true),
        ("kinematic-body", "set-next-kinematic") => world.bodies[body.unwrap()].set_next_kinematic_translation(away),
        (_, "remove") => {
            world.remove_body(body.unwrap());
        }
        // A new static collider appears overlapping the sleeping ball.
        (_, "insert-overlapping-static") => {
            world.insert_collider(ColliderBuilder::cuboid(0.4, 0.4, 0.4).translation(Vector::new(0.3, y_before, 0.0)), None);
        }
        _ => unreachable!(),
    }
    for _ in 0..120 {
        world.step();
    }
    let after = world.bodies[ball].translation();
    json!({
        "support": support, "edit": edit,
        "ball_was_asleep": steps_to_sleep.is_some(), "steps_until_asleep": steps_to_sleep,
        "ball_y_before": y_before, "ball_y_120_steps_after": after.y, "ball_x_120_steps_after": after.x,
        "ball_reacted": (after.y - y_before).abs() > 0.2 || after.x.abs() > 0.05,
    })
}

fn wake_probes() -> Value {
    json!([
        wake_probe("collider-without-body", "teleport"),
        wake_probe("collider-without-body", "remove"),
        wake_probe("fixed-body", "teleport"),
        wake_probe("fixed-body", "teleport-without-wake-flag"),
        wake_probe("fixed-body", "remove"),
        wake_probe("kinematic-body", "teleport"),
        wake_probe("kinematic-body", "set-next-kinematic"),
        wake_probe("kinematic-body", "remove"),
        wake_probe("fixed-body", "insert-overlapping-static"),
    ])
}

// ---------------------------------------------------------------------------------------

pub fn main(cmd: &str, args: &Args) {
    let edits = cmd == "edits";
    let n = args.usize("bodies", if edits { 150 } else { 300 });
    let seed = args.usize("seed", 20261113) as u64;
    let steps = args.usize("steps", if edits { 1500 } else { 3000 });
    let threads = args.usize("threads", 1);
    let order = args.str("order", "natural");
    let snapshot_at = args.opt_usize("snapshot-at");
    let repeat = args.usize("repeat", 1);

    let cfg = WorldCfg {
        mm: args.flag("mm"),
        contact_hz: args.f64("contact-hz", 30.0) as f32,
        static_contact_hz: args.f64("static-contact-hz", 60.0) as f32,
        max_linvel: args.f64("max-linvel", 400.0) as f32,
    };
    let run = || {
        if edits {
            run_edits(&cfg, n, seed, steps, threads, snapshot_at)
        } else {
            run_det(&cfg, n, seed, steps, threads, &order, snapshot_at)
        }
    };
    let first = run();
    let mut repeats_identical = true;
    let mut repeat_first_divergence = None;
    for _ in 1..repeat {
        let again = run();
        if let Some(step) = first_divergence(&first.hashes, &again.hashes) {
            repeats_identical = false;
            repeat_first_divergence.get_or_insert(step);
        }
    }
    if let Some(path) = args.0.get("trace") {
        write_trace(path, &first.hashes);
    }
    let every = (steps / 12).max(1);
    let checkpoints: Vec<Value> = (0..steps)
        .filter(|s| (s + 1) % every == 0 || s + 1 == steps)
        .map(|s| json!([s + 1, hex(first.hashes[s])]))
        .collect();
    let mut all = Fnv::new();
    for h in &first.hashes {
        all.u(*h);
    }
    let out = json!({
        "cmd": cmd,
        "arch": std::env::consts::ARCH,
        "features": features(),
        "rapier": rapier3d::VERSION,
        "bodies": n, "seed": seed, "steps": steps, "threads": threads,
        "order": order, "snapshot_at": snapshot_at,
        "repeat": repeat,
        "in_process_repeats_identical": repeats_identical,
        "in_process_repeat_first_divergence": repeat_first_divergence,
        "checkpoints": checkpoints,
        "final_hash": hex(*first.hashes.last().unwrap()),
        "trace_digest": hex(all.0),
        "final_snapshot_fnv": hex(first.final_snapshot),
        "final_snapshot_bytes": first.snapshot_len,
        "finite": first.finite,
        "bodies_at_end": first.bodies_at_end,
        "sleeping_at_end": first.sleeping_at_end,
        "wall_s": first.wall_s,
        "probes": first.probes,
        "world": if cfg.mm {
            json!({"units": "mm-mg-s", "dt": 1.0e-3, "gravity": -9810.0, "length_unit": 1.0, "contact_hz": cfg.contact_hz,
                   "static_contact_hz": cfg.static_contact_hz, "normalized_max_linear_velocity": cfg.max_linvel})
        } else {
            json!({"units": "rapier defaults (metres, dt 1/60 s)"})
        },
        "rest_at_end": first.rest,
        "wake_probes": if edits { wake_probes() } else { Value::Null },
    });
    println!("{out}");
}

//! Q4: scene queries against a collider set that is never stepped (the kinematic fly).
use crate::common::*;
use rapier3d::parry;
use rapier3d::parry::query::ShapeCastOptions;
use rapier3d::prelude::*;
use serde_json::{json, Value};

fn down_ray(x: f32) -> Ray {
    Ray::new(Vector::new(x, 10.0, 0.0), Vector::new(0.0, -1.0, 0.0))
}

fn ray_hit(world: &PhysicsWorld, x: f32) -> Value {
    match world.cast_ray(&down_ray(x), 100.0, true, QueryFilter::default()) {
        Some((h, toi)) => json!({"collider": h.into_raw_parts().0, "toi": toi}),
        None => Value::Null,
    }
}

pub fn main(args: &Args) {
    let mut out = serde_json::Map::new();
    let mut world = PhysicsWorld::new();

    // Body-less static colliders, a fixed body, and one dynamic body that must NOT move.
    let floor = world.insert_collider(ColliderBuilder::cuboid(50.0, 0.5, 50.0).translation(Vector::new(0.0, -0.5, 0.0)), None);
    let block = world.insert_collider(ColliderBuilder::cuboid(0.5, 0.5, 0.5).translation(Vector::new(3.0, 0.5, 0.0)), None);
    let (fixed_body, fixed_co) = world.insert(
        RigidBodyBuilder::fixed().translation(Vector::new(-3.0, 1.0, 0.0)),
        ColliderBuilder::ball(1.0),
    );
    let (dynamic_body, _) = world.insert(
        RigidBodyBuilder::dynamic().translation(Vector::new(8.0, 5.0, 0.0)),
        ColliderBuilder::ball(0.5),
    );
    let _ = floor;

    // 1. Query before anything was called: the BVH behind the query pipeline is empty.
    out.insert("ray_at_block_before_any_update".into(), ray_hit(&world, 3.0));

    // 2. Collision-detection-only update (no integration, no solver).
    world.detect_collisions(&(), &());
    out.insert("ray_at_block_after_detect_collisions".into(), ray_hit(&world, 3.0));
    out.insert("ray_at_fixed_body_after_detect_collisions".into(), ray_hit(&world, -3.0));

    // 3. Move a body-less collider and a fixed body; query before and after the update.
    world.colliders.get_mut(block).unwrap().set_translation(Vector::new(5.0, 0.5, 0.0));
    world.bodies[fixed_body].set_translation(Vector::new(-6.0, 1.0, 0.0), true);
    out.insert(
        "after_move_before_update".into(),
        json!({
            "ray_at_old_block_pos": ray_hit(&world, 3.0),
            "ray_at_new_block_pos": ray_hit(&world, 5.0),
            "ray_at_old_fixed_pos": ray_hit(&world, -3.0),
            "ray_at_new_fixed_pos": ray_hit(&world, -6.0),
            "fixed_body_collider_pose_x": world.colliders[fixed_co].translation().x,
        }),
    );
    world.detect_collisions(&(), &());
    out.insert(
        "after_move_after_detect_collisions".into(),
        json!({
            "ray_at_old_block_pos": ray_hit(&world, 3.0),
            "ray_at_new_block_pos": ray_hit(&world, 5.0),
            "ray_at_old_fixed_pos": ray_hit(&world, -3.0),
            "ray_at_new_fixed_pos": ray_hit(&world, -6.0),
            "fixed_body_collider_pose_x": world.colliders[fixed_co].translation().x,
        }),
    );

    // 4. Remove a collider; query before and after the update.
    world.remove_collider(block);
    out.insert("after_remove_before_update_ray_at_block".into(), ray_hit(&world, 5.0));
    world.detect_collisions(&(), &());
    out.insert("after_remove_after_update_ray_at_block".into(), ray_hit(&world, 5.0));

    // 5. Insert a new collider; query before and after.
    let late = world.insert_collider(ColliderBuilder::capsule_y(0.5, 0.25).translation(Vector::new(12.0, 0.75, 0.0)), None);
    out.insert("after_insert_before_update_ray".into(), ray_hit(&world, 12.0));
    world.detect_collisions(&(), &());
    out.insert("after_insert_after_update_ray".into(), ray_hit(&world, 12.0));

    // 6. The other query kinds, all without ever stepping the dynamics.
    let fly = parry::shape::Capsule::new_x(1.25, 0.4);
    let cast = world.cast_shape(
        &Pose::translation(12.0, 5.0, 0.0),
        Vector::new(0.0, -1.0, 0.0),
        &fly,
        ShapeCastOptions::with_max_time_of_impact(100.0),
        QueryFilter::default(),
    );
    out.insert(
        "shape_cast_capsule_down".into(),
        match cast {
            Some((h, hit)) => json!({"collider": h.into_raw_parts().0, "is_late_collider": h == late, "toi": hit.time_of_impact, "normal1": hit.normal1.to_array()}),
            None => Value::Null,
        },
    );
    let overlaps: Vec<u32> = world
        .intersect_shape(Pose::translation(12.0, 0.9, 0.0), &fly, QueryFilter::default())
        .map(|(h, _)| h.into_raw_parts().0)
        .collect();
    out.insert("intersect_shape_overlapping_colliders".into(), json!(overlaps));
    let proj = world.project_point(Vector::new(-6.0, 5.0, 0.0), 100.0, true, QueryFilter::default());
    out.insert(
        "project_point".into(),
        match proj {
            Some((h, p)) => json!({"collider": h.into_raw_parts().0, "point": p.point.to_array(), "inside": p.is_inside}),
            None => Value::Null,
        },
    );
    // Penetration depth / contact normal straight from parry (what a kinematic fly needs to
    // depenetrate), no pipeline involved at all.
    let late_co = &world.colliders[late];
    let contact = parry::query::contact(
        &Pose::translation(12.0, 1.5, 0.0),
        &fly,
        late_co.position(),
        late_co.shape(),
        0.0,
    )
    .unwrap();
    out.insert(
        "parry_contact_direct".into(),
        match contact {
            Some(c) => json!({"dist": c.dist, "normal1": c.normal1.to_array()}),
            None => Value::Null,
        },
    );
    // Pure parry with no BVH and no update call: a moved collider is seen immediately.
    world.colliders.get_mut(late).unwrap().set_translation(Vector::new(20.0, 0.75, 0.0));
    let co = &world.colliders[late];
    let direct = co.shape().cast_ray(co.position(), &down_ray(20.0), 100.0, true);
    out.insert(
        "moved_collider_no_update".into(),
        json!({
            "query_pipeline_ray_at_new_pos": ray_hit(&world, 20.0),
            "direct_parry_ray_on_that_collider_toi": direct,
        }),
    );
    world.detect_collisions(&(), &());

    // The dynamic body was never integrated by detect_collisions.
    out.insert("dynamic_body_y_after_detect_collisions_only".into(), json!(world.bodies[dynamic_body].translation().y));

    // 7. Alternative: a zero-dt physics step also refreshes queries without moving anything.
    world.integration_parameters.dt = 0.0;
    world.colliders.get_mut(late).unwrap().set_translation(Vector::new(25.0, 0.75, 0.0));
    world.step();
    out.insert(
        "zero_dt_step".into(),
        json!({
            "ray_at_new_pos": ray_hit(&world, 25.0),
            "dynamic_body_y": world.bodies[dynamic_body].translation().y,
        }),
    );

    // 7b. Is the zero-dt result an artefact of mixing detect_collisions() and step() on one
    //     world? Probe each combination on a fresh world (ray straight down onto a floor).
    let probe = |first: &str, second: &str, mv: bool| -> Value {
        let mut w = PhysicsWorld::new();
        w.insert_collider(ColliderBuilder::cuboid(50.0, 0.5, 50.0).translation(Vector::new(0.0, -0.5, 0.0)), None);
        let c = w.insert_collider(ColliderBuilder::ball(1.0).translation(Vector::new(3.0, 1.0, 0.0)), None);
        let call = |w: &mut PhysicsWorld, what: &str| match what {
            "detect" => w.detect_collisions(&(), &()),
            "step" => {
                w.integration_parameters.dt = 1.0 / 60.0;
                w.step()
            }
            "step0" => {
                w.integration_parameters.dt = 0.0;
                w.step()
            }
            _ => {}
        };
        call(&mut w, first);
        let after_first = json!({"floor": ray_hit(&w, 20.0), "ball": ray_hit(&w, 3.0)});
        if mv {
            w.colliders.get_mut(c).unwrap().set_translation(Vector::new(6.0, 1.0, 0.0));
        }
        call(&mut w, second);
        let after_second = json!({"floor": ray_hit(&w, 20.0), "ball_old": ray_hit(&w, 3.0), "ball_new": ray_hit(&w, 6.0)});
        // Does a further collision-only update repair whatever the second call left behind?
        w.detect_collisions(&(), &());
        json!({
            "collider_moved_between_calls": mv,
            "after_first": after_first,
            "after_second": after_second,
            "after_extra_detect": {"floor": ray_hit(&w, 20.0), "ball_old": ray_hit(&w, 3.0), "ball_new": ray_hit(&w, 6.0)},
        })
    };
    let mut mixing = serde_json::Map::new();
    for (a, b) in [("detect", "detect"), ("step", "step"), ("step0", "step0"), ("detect", "step"), ("detect", "step0"), ("step", "step0"), ("step", "detect"), ("step0", "detect")] {
        mixing.insert(format!("{a}_then_{b}"), probe(a, b, true));
    }
    mixing.insert("step0_then_step0_nothing_moved".into(), probe("step0", "step0", false));
    mixing.insert("step_then_step0_nothing_moved".into(), probe("step", "step0", false));
    out.insert("update_call_mixing".into(), Value::Object(mixing));

    // 8. Cost: N static colliders, M kinematic flies each doing one shape cast and one
    //    overlap test per tick; a handful of colliders move each tick.
    let n = args.usize("colliders", 2000);
    let flies = args.usize("flies", 100);
    let ticks = args.usize("ticks", 1000);
    let mut world = PhysicsWorld::new();
    let mut rng = Rng(7);
    let mut cos = Vec::new();
    world.insert_collider(ColliderBuilder::cuboid(200.0, 0.5, 200.0).translation(Vector::new(0.0, -0.5, 0.0)), None);
    for i in 0..n {
        let p = Vector::new(rng.range(-100.0, 100.0), rng.range(0.5, 3.0), rng.range(-100.0, 100.0));
        let b = match i % 3 {
            0 => ColliderBuilder::cuboid(1.0, 1.0, 1.0),
            1 => ColliderBuilder::ball(1.0),
            _ => ColliderBuilder::capsule_y(1.0, 0.5),
        };
        cos.push(world.insert_collider(b.translation(p), None));
    }
    let t0 = std::time::Instant::now();
    world.detect_collisions(&(), &());
    let build_s = t0.elapsed().as_secs_f64();
    let mut update_s = 0.0;
    let mut query_s = 0.0;
    let mut hits = 0usize;
    let mut h = Fnv::new();
    for tick in 0..ticks {
        for k in 0..5 {
            let co = world.colliders.get_mut(cos[(tick * 5 + k) % n]).unwrap();
            let p = co.translation() + Vector::new(0.3, 0.0, -0.2);
            co.set_translation(p);
        }
        let t = std::time::Instant::now();
        world.detect_collisions(&(), &());
        update_s += t.elapsed().as_secs_f64();
        let t = std::time::Instant::now();
        for _ in 0..flies {
            let pos = Pose::translation(rng.range(-100.0, 100.0), 6.0, rng.range(-100.0, 100.0));
            let dir = Vector::new(rng.range(-1.0, 1.0), -1.0, rng.range(-1.0, 1.0));
            if let Some((c, hit)) = world.cast_shape(&pos, dir, &fly, ShapeCastOptions::with_max_time_of_impact(10.0), QueryFilter::default()) {
                hits += 1;
                h.u(c.into_raw_parts().0 as u64);
                h.f(hit.time_of_impact);
            }
            hits += world.intersect_shape(pos, &fly, QueryFilter::default()).count();
        }
        query_s += t.elapsed().as_secs_f64();
    }
    out.insert(
        "cost".into(),
        json!({
            "static_colliders": n, "flies": flies, "ticks": ticks,
            "initial_detect_collisions_ms": build_s * 1e3,
            "detect_collisions_per_tick_us_with_5_moved": update_s / ticks as f64 * 1e6,
            "queries_per_tick_us_for_all_flies": query_s / ticks as f64 * 1e6,
            "per_fly_cast_plus_overlap_us": query_s / (ticks * flies) as f64 * 1e6,
            "hits": hits,
            "query_result_hash": hex(h.0),
        }),
    );

    let out = json!({
        "cmd": "query",
        "arch": std::env::consts::ARCH,
        "features": features(),
        "rapier": rapier3d::VERSION,
        "results": Value::Object(out),
    });
    println!("{out}");
}

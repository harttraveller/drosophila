//! The reduced-order body under scripted actuator values: no brain.
//!
//! The physical checks of plan phase 5: it hovers, it walks and flies at speeds
//! in the real range, its legs step at the rate the cycle law gives, and a run
//! split into ticks of another length ends in the same place.

use drosophila_core::harness::Layout;
use drosophila_core::sim::body::{Body, Flat, GRAVITY, Mode, Parts, ReducedBody};

const GROUND: Flat = Flat(0.0);

struct Script {
    layout: Layout,
    actuators: Vec<f64>,
}

impl Script {
    fn new() -> Self {
        let layout = Layout::new();
        let actuators = vec![0.0; layout.actuator_count()];
        Self { layout, actuators }
    }

    fn set(&mut self, channel: &str, element: &str, value: f64) -> &mut Self {
        let slot = self.layout.slot(channel, element).unwrap();
        self.actuators[slot] = value;
        self
    }

    fn body(&self) -> ReducedBody {
        ReducedBody::new(&self.layout, [0.0, 0.0, 0.0], 0.0)
    }

    /// Runs the body for `seconds` in ticks of 20 ms. Events fire on the first
    /// tick only, as an event channel does.
    fn run(&mut self, body: &mut ReducedBody, seconds: f64) {
        let ticks = (seconds / 0.02).round() as usize;
        for _ in 0..ticks {
            body.act(&self.actuators, 20.0, &GROUND);
            for event in ["jump", "takeoff", "land", "lunge", "leg_kick"] {
                let slot = self.layout.slot(event, "").unwrap();
                self.actuators[slot] = 0.0;
            }
        }
    }

    fn sensed(&self, body: &ReducedBody, channel: &str, element: &str) -> f64 {
        let mut sensors = vec![f64::NAN; self.layout.sensor_count()];
        body.sense(&mut sensors);
        sensors[self.layout.slot(channel, element).unwrap()]
    }
}

fn close(a: f64, b: f64, tolerance: f64) -> bool {
    (a - b).abs() <= tolerance
}

#[test]
fn it_walks_at_the_commanded_speed_and_turns_at_the_commanded_rate() {
    let mut script = Script::new();
    let mut body = script.body();
    script.run(&mut body, 1.0);
    assert_eq!(
        body.state().position,
        [0.0; 3],
        "nothing asked, nothing done"
    );

    script.set("walk_forward", "", 1.0);
    script.run(&mut body, 2.0);
    let state = body.state();
    assert!(close(state.speed, 30.0, 0.01), "top speed: {}", state.speed);
    // 2 s at 30 mm/s, less the 80 ms it takes to get going.
    assert!(close(state.position[0], 57.6, 0.5), "{}", state.position[0]);
    assert!(close(state.position[1], 0.0, 1e-9));

    // A turn command of 1 is 400 degrees a second, to the left.
    script
        .set("walk_forward", "", 0.0)
        .set("walk_turn", "", 1.0);
    script.run(&mut body, 1.0);
    script.run(&mut body, 1.0);
    let before = body.state().yaw;
    script.run(&mut body, 0.9);
    assert!(close(
        body.state().yaw - before,
        360.0_f64.to_radians(),
        1e-3
    ));

    // Backwards is slower, sideways slower still, and the brake stops everything.
    let mut body = script.body();
    script
        .set("walk_turn", "", 0.0)
        .set("walk_forward", "", -1.0);
    script.run(&mut body, 2.0);
    assert!(close(body.state().speed, -10.5, 0.01));
    script
        .set("walk_forward", "", 0.0)
        .set("walk_sideways", "", 1.0);
    script.run(&mut body, 2.0);
    assert!(close(body.state().side_speed, 9.0, 0.01));
    assert!(body.state().velocity[1] > 8.9, "sideways is to the left");
    script
        .set("walk_sideways", "", 0.0)
        .set("walk_forward", "", 1.0)
        .set("walk_halt", "", 1.0);
    script.run(&mut body, 2.0);
    assert!(body.state().speed.abs() < 1e-6);
}

#[test]
fn the_legs_step_at_the_rate_of_the_cycle_law() {
    let mut script = Script::new();
    let mut body = script.body();
    // The plan's figure: about 12.6 steps a second at 17.5 mm/s.
    assert!(close(body.step_frequency(17.5), 12.6, 0.1));
    assert_eq!(
        body.step_frequency(0.2),
        0.0,
        "below 0.5 mm/s the body stands"
    );
    // Faster walking is faster stepping with the same swing.
    assert!(body.step_frequency(30.0) > 16.0);

    // Standing: every leg down, the weight shared by six.
    script.run(&mut body, 0.1);
    for leg in ["LF", "LM", "LH", "RF", "RM", "RH"] {
        assert_eq!(script.sensed(&body, "leg_contact", leg), 1.0);
        assert!(close(
            script.sensed(&body, "leg_load", leg),
            1.0 / 6.0,
            1e-12
        ));
        assert_eq!(script.sensed(&body, "leg_phase", leg), 0.0);
    }

    // Walking at 17.5 mm/s: count the steps of one leg over 5 s.
    script.set("walk_forward", "", 17.5 / 30.0);
    script.run(&mut body, 1.0);
    let mut steps = 0;
    let mut last = script.sensed(&body, "leg_phase", "LF");
    let mut contact = 0.0;
    let ticks = 250;
    for _ in 0..ticks {
        body.act(&script.actuators, 20.0, &GROUND);
        let phase = script.sensed(&body, "leg_phase", "LF");
        if phase < last {
            steps += 1;
        }
        last = phase;
        contact += script.sensed(&body, "leg_contact", "LF");
        // The two tripods are half a cycle apart.
        let other = script.sensed(&body, "leg_phase", "RF");
        assert!(close((other - phase).rem_euclid(1.0), 0.5, 1e-9));
        // The legs that are down carry the whole weight between them.
        let load: f64 = ["LF", "LM", "LH", "RF", "RM", "RH"]
            .iter()
            .map(|leg| script.sensed(&body, "leg_load", leg))
            .sum();
        assert!(close(load, 1.0, 1e-9), "{load}");
    }
    assert!((62..=64).contains(&steps), "{steps} steps in 5 s");
    // A leg is down for the stance share of each cycle: 49.6 ms of 79.6.
    assert!(
        close(contact / f64::from(ticks), 0.623, 0.01),
        "{}",
        contact / f64::from(ticks)
    );

    // With the gait part off the legs stay down.
    let mut plain = script.body().with_parts(Parts::none());
    script.run(&mut plain, 1.0);
    assert!(plain.state().speed > 17.0);
    assert_eq!(script.sensed(&plain, "leg_contact", "LF"), 1.0);
}

#[test]
fn it_hovers_and_cruises_at_a_real_speed() {
    let mut script = Script::new();
    let mut body = script.body();
    // Put it in the air, still, 50 mm up.
    body.state_mut().mode = Mode::Airborne;
    body.state_mut().position[2] = 50.0;

    // With nothing commanded and the hover part switched on, that part carries
    // it: the height holds.
    body.parts.hover = true;
    script.run(&mut body, 3.0);
    assert!(
        close(body.state().position[2], 50.0, 1e-6),
        "{}",
        body.state().position[2]
    );
    assert_eq!(script.sensed(&body, "wing_state", ""), 1.0);

    // The same by command, with the hover part off.
    body.parts.hover = false;
    script
        .set("wing_amplitude", "left", 1.0)
        .set("wing_amplitude", "right", 1.0);
    script.run(&mut body, 1.0);
    assert!(close(body.state().position[2], 50.0, 1e-6));
    // More amplitude climbs.
    script
        .set("wing_amplitude", "left", 1.1)
        .set("wing_amplitude", "right", 1.1);
    script.run(&mut body, 0.5);
    assert!(body.state().position[2] > 55.0);

    // Pitched forward by half the range the body cruises at about 0.38 m/s, and
    // at full pitch about 0.84 m/s: inside the 0.3 to 1.0 m/s of free flight.
    let mut body = script.body();
    body.state_mut().mode = Mode::Airborne;
    body.state_mut().position[2] = 500.0;
    body.parts.hover = true;
    script
        .set("wing_amplitude", "left", 0.0)
        .set("wing_amplitude", "right", 0.0);
    script.set("flight_pitch", "", 0.5);
    script.run(&mut body, 3.0);
    let cruise = body.state().speed;
    assert!(
        close(cruise, GRAVITY * 0.3_f64.tan() / 8.0, 2.0),
        "{cruise}"
    );
    assert!(
        close(body.state().position[2], 500.0, 1.0),
        "it holds its height while it cruises"
    );
    assert!(close(
        script.sensed(&body, "airspeed", ""),
        cruise / 1000.0,
        1e-3
    ));
    script.set("flight_pitch", "", 1.0);
    script.run(&mut body, 3.0);
    assert!(
        (300.0..1000.0).contains(&body.state().speed),
        "{}",
        body.state().speed
    );

    // A turn command of 1 in flight is 500 degrees a second.
    script
        .set("flight_pitch", "", 0.0)
        .set("flight_yaw", "", 1.0);
    script.run(&mut body, 1.0);
    assert!(close(body.state().yaw_rate, 500.0_f64.to_radians(), 1e-3));
    // And a harder beat on the right wing turns the body to the left.
    let mut body = script.body();
    body.state_mut().mode = Mode::Airborne;
    body.state_mut().position[2] = 500.0;
    script.set("flight_yaw", "", 0.0);
    script
        .set("wing_amplitude", "left", 0.9)
        .set("wing_amplitude", "right", 1.1);
    script.run(&mut body, 0.5);
    assert!(body.state().yaw_rate > 1.0);
}

#[test]
fn a_jump_is_a_hop_unless_the_wings_are_commanded() {
    // By default the body supplies no behaviour: nothing keeps the wings
    // beating, so a jump goes up, straight ahead, and comes down.
    let mut script = Script::new();
    let mut body = script.body();
    assert!(body.parts.supplied().is_empty());
    script.set("jump", "", 1.0);
    body.act(&script.actuators, 20.0, &GROUND);
    script.set("jump", "", 0.0);
    script.run(&mut body, 0.08);
    let state = body.state();
    assert!(state.airborne() && state.position[2] > 5.0 && state.jumps == 1);
    script.run(&mut body, 0.5);
    let state = body.state();
    assert!(state.mode == Mode::Ground && state.landings == 1);
    assert!(
        state.position[0] > 10.0 && state.position[1].abs() < 1e-9,
        "{:?}",
        state.position
    );
    // Turning does not steer a jump unless that part is switched on.
    let mut body = script.body();
    script.set("jump", "", 1.0).set("walk_turn", "", -1.0);
    body.act(&script.actuators, 20.0, &GROUND);
    script.set("jump", "", 0.0).set("walk_turn", "", 0.0);
    script.run(&mut body, 0.6);
    assert!(
        body.state().position[1].abs() < 1.0,
        "{:?}",
        body.state().position
    );
    // Wings commanded by the brain keep it up for as long as they are.
    let mut body = script.body();
    script.set("jump", "", 1.0);
    script
        .set("wing_amplitude", "left", 1.0)
        .set("wing_amplitude", "right", 1.0);
    script.run(&mut body, 2.0);
    assert!(body.state().airborne());
    script
        .set("wing_amplitude", "left", 0.0)
        .set("wing_amplitude", "right", 0.0);
    script.set("jump", "", 0.0);
    script.run(&mut body, 1.0);
    assert_eq!(body.state().mode, Mode::Ground);
}

/// The supplied behaviours, each switched on by hand: hover, the flight limit
/// and the steering of a jump. None is on by default.
#[test]
fn the_supplied_behaviours_do_what_they_say_when_switched_on() {
    let mut script = Script::new();
    let mut body = script.body();
    body.parts.hover = true;
    body.parts.flight_seconds = Some(2.0);
    body.parts.jump_steering = true;
    assert_eq!(body.parts.supplied().len(), 3);
    script.set("jump", "", 1.0);
    body.act(&script.actuators, 20.0, &GROUND);
    assert!(
        matches!(body.state().mode, Mode::Launching { .. }),
        "pushing off"
    );
    assert_eq!(body.state().position[2], 0.0);
    script.set("jump", "", 0.0);
    script.run(&mut body, 0.1);
    let state = body.state();
    assert!(state.airborne() && state.position[2] > 5.0 && state.jumps == 1);
    assert!(
        state.position[0] > 5.0,
        "straight ahead when the fly is not turning"
    );

    // The hover part holds it up; the flight limit brings it down after 2 s.
    script.run(&mut body, 1.0);
    assert!(body.state().airborne());
    let top = body.state().position[2];
    assert!((30.0..80.0).contains(&top), "{top}");
    script.run(&mut body, 2.0);
    let state = body.state();
    assert!(state.mode == Mode::Ground && state.landings == 1 && state.position[2] == 0.0);
    assert_eq!(script.sensed(&body, "wing_state", ""), 0.0);

    // A fly that is turning right when it jumps goes off to its right.
    let mut body = script.body();
    body.parts.hover = true;
    body.parts.jump_steering = true;
    script.set("jump", "", 1.0).set("walk_turn", "", -1.0);
    script.run(&mut body, 0.3);
    assert!(
        body.state().position[1] < -10.0,
        "{:?}",
        body.state().position
    );

    // The brain can land sooner, and without the limit only it can.
    let mut body = script.body();
    body.parts.hover = true;
    script.set("walk_turn", "", 0.0).set("jump", "", 1.0);
    script.run(&mut body, 5.0);
    assert!(body.state().airborne(), "nothing ends this flight");
    script.set("land", "", 1.0);
    script.run(&mut body, 1.5);
    assert_eq!(body.state().mode, Mode::Ground);

    // A take-off is gentler than a jump, and without the hover part a fly falls.
    let mut gentle = script.body();
    gentle.parts.hover = true;
    script.set("land", "", 0.0).set("jump", "", 0.0);
    script.set("takeoff", "", 1.0);
    script.run(&mut gentle, 0.3);
    assert!(gentle.state().airborne() && gentle.state().takeoffs == 1);
    let mut falling = script.body().with_parts(Parts::none());
    script.set("jump", "", 1.0);
    script.run(&mut falling, 1.0);
    assert!(falling.state().mode == Mode::Ground && falling.state().landings == 1);
}

#[test]
fn postures_follow_their_commands_and_the_body_reports_itself() {
    let mut script = Script::new();
    let mut body = script.body();
    script
        .set("proboscis_extend", "", 1.0)
        .set("groom", "head", 1.0)
        .set("song", "pulse", 0.5)
        .set("wing_extend", "left", 1.0)
        .set("abdomen_bend", "", -1.0)
        .set("leg_kick", "", 1.0)
        .set("lunge", "", 1.0);
    script.run(&mut body, 0.5);
    let state = body.state();
    assert!(close(state.proboscis, 1.0, 1e-3) && close(state.groom[1], 1.0, 1e-3));
    assert!(close(state.song[0], 0.5, 1e-3) && close(state.wing_extend[0], 1.0, 1e-3));
    assert!(close(state.abdomen_bend, -1.0, 1e-3) && state.wing_extend[1] == 0.0);
    assert_eq!((state.kicks, state.lunges), (1, 1));
    assert!(state.position[0] > 2.0, "the lunge carried it forward");

    // Level and at rest it feels its weight and nothing else.
    assert_eq!(script.sensed(&body, "gravity_direction", "z"), -1.0);
    assert!(close(
        script.sensed(&body, "linear_acceleration", "z"),
        9.81,
        1e-9
    ));
    assert_eq!(script.sensed(&body, "angular_velocity", "z"), 0.0);
    // The body reports no urge to walk unless that part is switched on.
    assert!(script.sensed(&body, "walk_drive", "").is_nan());
    let mut urged = script.body();
    urged.parts.walk_urge = Some(0.5);
    assert_eq!(script.sensed(&urged, "walk_drive", ""), 0.5);
    // Energy falls at rest, and faster when the body walks.
    let mut still = Script::new();
    let mut rester = still.body();
    still.run(&mut rester, 2.0);
    let resting = 1.0 - still.sensed(&rester, "energy", "");
    assert!(resting > 0.0);
    let mut walker = still.body();
    still.set("walk_forward", "", 1.0);
    still.run(&mut walker, 2.0);
    assert!(1.0 - still.sensed(&walker, "energy", "") > 2.5 * resting);

    // With every part off the body reports no urge and spends nothing, and what
    // it does not measure is left for the world.
    let bare = script.body().with_parts(Parts::none());
    assert!(script.sensed(&bare, "walk_drive", "").is_nan());
    assert!(script.sensed(&bare, "taste_labellum", "sugar").is_nan());
    assert!(bare.engineered().is_empty());
    // By default: the three stand-ins, and no supplied behaviour.
    let declared = script.body().engineered();
    assert_eq!(declared.len(), 3);
    assert!(declared.iter().all(|part| part.starts_with("stand-in")));
}

#[test]
fn a_run_does_not_depend_on_how_it_is_split_into_ticks() {
    let mut script = Script::new();
    script
        .set("walk_forward", "", 0.7)
        .set("walk_turn", "", 0.3);
    let mut coarse = script.body();
    let mut fine = script.body();
    for _ in 0..100 {
        coarse.act(&script.actuators, 20.0, &GROUND);
    }
    for _ in 0..400 {
        fine.act(&script.actuators, 5.0, &GROUND);
    }
    let (a, b) = (coarse.state(), fine.state());
    assert_eq!(a.position, b.position);
    assert_eq!(
        (a.yaw, a.speed, a.leg_phase, a.energy),
        (b.yaw, b.speed, b.leg_phase, b.energy)
    );
    assert!(close(a.time, b.time, 1e-9));

    // The hash follows the state, and a reset goes back to the start.
    let mut again = script.body();
    for _ in 0..100 {
        again.act(&script.actuators, 20.0, &GROUND);
    }
    assert_eq!(again.hash(), coarse.hash());
    assert_ne!(again.hash(), script.body().hash());
    again.reset();
    assert_eq!(again.hash(), script.body().hash());
    assert_eq!(again.state().position, [0.0; 3]);
}

#[test]
fn imu_gravity_direction_and_roll_rate_match_body_frame() {
    let script = Script::new();
    let mut body = script.body();
    body.state_mut().pitch = 0.4;
    body.state_mut().roll = 0.5;
    body.state_mut().roll_rate = 1.25;
    let gx = script.sensed(&body, "gravity_direction", "x");
    let gy = script.sensed(&body, "gravity_direction", "y");
    let gz = script.sensed(&body, "gravity_direction", "z");
    // Must be unit length and equal to to_head(rotation(yaw, pitch, roll), [0, 0, -1]).
    assert!(close(gx * gx + gy * gy + gz * gz, 1.0, 1e-12));
    assert!(close(gx, 0.4_f64.sin(), 1e-12));
    assert!(close(gy, 0.4_f64.cos() * 0.5_f64.sin(), 1e-12));
    assert!(close(gz, -0.4_f64.cos() * 0.5_f64.cos(), 1e-12));
    // Positive roll is left side down, which is negative angular velocity about +x.
    assert!(close(
        script.sensed(&body, "angular_velocity", "x"),
        -1.25,
        1e-12
    ));
}

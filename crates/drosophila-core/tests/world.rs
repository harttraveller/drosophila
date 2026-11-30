//! A world with flies in it: the scenario files run, score, record and replay.
//!
//! The brain here is the nine-neuron test graph, under a harness made for these
//! tests: sugar at the proboscis drives the motor neuron that extends it and
//! pumps, and image motion on one eye drives that side's turning neuron.

mod common;

use std::collections::BTreeMap;

use common::{WORLD_HARNESS as HARNESS, harness_graph_file};
use drosophila_core::data::GraphFile;
use drosophila_core::harness::Harness;
use drosophila_core::sim::body::{Body, ReducedBody};
use drosophila_core::sim::{
    Act, Beat, Clock, Creature, Edit, Fly, Gauges, Live, Mind, Options, Scenario, SimError,
    Simulation, World, WorldRecording,
};

const FEED: &str = include_str!("../scenarios/feed.json");
const DRINK: &str = include_str!("../scenarios/drink.json");
const ESCAPE: &str = include_str!("../scenarios/escape.json");
const TURN: &str = include_str!("../scenarios/turn.json");
const FOLLOW: &str = include_str!("../scenarios/follow.json");
const FLOOR_SUGAR: &str = include_str!("../scenarios/floor-sugar.json");
const FLOOR_PLAIN: &str = include_str!("../scenarios/floor-plain.json");

struct Lab {
    file: GraphFile,
    harness: Harness,
    _directory: tempfile::TempDir,
}

fn lab() -> Lab {
    let directory = tempfile::tempdir().unwrap();
    Lab {
        file: harness_graph_file(directory.path()),
        harness: Harness::from_json(HARNESS).unwrap(),
        _directory: directory,
    }
}

impl Lab {
    fn fly(&self, seed: u64) -> Fly<f32> {
        let options = Options {
            seed,
            ..Options::default()
        };
        Fly::new(&self.file, &self.harness, options).unwrap()
    }
}

fn scenario(json: &str) -> Scenario {
    Scenario::from_json(json).unwrap()
}

fn schedule(json: &str) -> BTreeMap<String, Beat> {
    serde_json::from_str(json).unwrap()
}

#[test]
fn the_scenario_files_are_read_and_written_back_the_same() {
    for json in [FEED, DRINK, ESCAPE, TURN, FOLLOW, FLOOR_SUGAR, FLOOR_PLAIN] {
        let read = scenario(json);
        assert_eq!(scenario(&read.to_json()), read);
        assert!(!read.about.is_empty() && !read.primary.is_empty());
        // Each has a clock to be compared with, and the clock reads.
        read.clock(20.0).unwrap();
        // The mirror image of the mirror image is the scenario.
        assert_eq!(read.mirrored().mirrored(), read);
    }
    assert!(
        Scenario::from_json(r#"{"name": "x", "seconds": 1.0, "flies": [], "primary": "path"}"#)
            .is_err()
    );
    assert!(
        Scenario::from_json(r#"{"name": "x", "seconds": 1.0, "primary": "path", "fleas": 1}"#)
            .is_err()
    );
}

#[test]
fn a_tethered_fly_drinks_the_drop_held_to_it() {
    let lab = lab();
    let drink = scenario(DRINK);
    let (simulation, outcome) = drink.play(vec![lab.fly(0)], 0, 10).unwrap();
    let tally = simulation.tally(0);
    // Nothing before the drop comes at 1 s, then all of it.
    assert!(tally.first_intake.is_some_and(|at| at >= 1.0), "{tally:?}");
    assert!(
        (outcome.terms["ingested"] - 0.2).abs() < 1e-9,
        "{:?}",
        outcome.terms
    );
    assert!(outcome.terms["time_to_feed"] < 1.5 && outcome.terms["proboscis_out"] > 1.0);
    assert!((outcome.terms["crop"] - 0.2).abs() < 1e-9);
    // Its proboscis was out while there was sugar to taste, and not otherwise.
    assert!(outcome.terms["responds"] > 0.7, "{:?}", outcome.terms);
    assert!(
        simulation.world.thing("drop").is_none(),
        "taken away at 6 s"
    );
    // Held in place, though its legs turned it.
    let state = simulation.creatures()[0].body().state();
    assert_eq!(state.position, tally.start);
    assert!(outcome.terms["displacement"] == 0.0 && outcome.terms["turned"].abs() > 0.1);
    assert!(
        outcome
            .engineered
            .iter()
            .any(|line| line.contains("tethered")),
        "{:?}",
        outcome.engineered
    );
    // Once the drop is gone it tastes nothing and the proboscis goes back.
    assert!(state.proboscis < 0.05, "{}", state.proboscis);

    // A clock that stands still drinks nothing. The scenario's own clock puts
    // its proboscis out every two seconds, and drinks when the drop is there.
    let (_, still) = drink.play(vec![Clock::still(20.0)], 0, 0).unwrap();
    assert_eq!(still.terms["ingested"], 0.0);
    let (_, clock) = drink.play(vec![drink.clock(20.0).unwrap()], 0, 0).unwrap();
    assert!(clock.terms["ingested"] > 0.0 && clock.terms["time_to_feed"] >= 2.0);
}

#[test]
fn a_tethered_fly_turns_with_the_drum_whichever_way_it_goes() {
    let lab = lab();
    let turn = scenario(TURN);
    let mut turned = Vec::new();
    for seed in 0..2 {
        let (simulation, outcome) = turn.play(vec![lab.fly(seed)], seed, 0).unwrap();
        assert!(outcome.terms["turn_gain"] > 0.2, "{:?}", outcome.terms);
        assert_eq!(outcome.terms["displacement"], 0.0);
        // The input the scenario sets is listed, though this harness has no use
        // for it.
        assert!(
            outcome
                .engineered
                .iter()
                .any(|line| line.contains("walk_drive = 0.5"))
        );
        // What its eyes saw: the light on every ommatidium, and the motion.
        let view = simulation.view(0);
        assert_eq!(view.light[0].len(), simulation.eyes().count(0));
        assert!(view.light[0].iter().any(|&light| light < 0.2));
        assert!(view.light[0].iter().any(|&light| light > 0.8));
        assert!(view.flow[0].yaw.abs() > 0.2);
        assert!((view.flow[0].yaw + view.flow[1].yaw).abs() < 0.01);
        turned.push(outcome.terms["turned"]);
        // The recording is of the scenario that was played.
        assert!(!outcome.recording.scenario.flip);
    }
    // Seed 0 has the drum turning left and seed 1 its mirror image.
    assert!(turned[0] > 1.0 && turned[1] < -1.0, "{turned:?}");
    // The clock walks and does not turn.
    let (_, clock) = turn.play(vec![turn.clock(20.0).unwrap()], 0, 0).unwrap();
    assert_eq!(clock.terms["turn_gain"], 0.0);
    assert!(clock.terms["path"] > 100.0, "the legs walked, on the spot");
}

#[test]
fn a_walking_clock_crosses_the_food_and_is_stopped_by_the_wall() {
    let feed = scenario(FEED);
    let (simulation, outcome) = feed.play(vec![feed.clock(20.0).unwrap()], 3, 0).unwrap();
    // 13.5 mm/s across a patch 12 mm wide.
    assert!(
        (0.5..1.2).contains(&outcome.terms["time_on_food"]),
        "{:?}",
        outcome.terms
    );
    // It ends against the wall, feeling it on its head.
    let state = simulation.creatures()[0].body().state();
    let out = state.position[0].hypot(state.position[1]);
    assert!((out - 38.75).abs() < 1e-6, "{out}");
    let layout = simulation.creatures()[0].mind().layout().clone();
    let felt = simulation.sensed(0)[layout.slot("body_touch", "left.head").unwrap()];
    assert_eq!(felt, 1.0);
    assert!(outcome.terms["path"] < 80.0 && outcome.terms["leaps"] == 0.0);
    // Another seed starts it somewhere else.
    let (other, _) = feed.play(vec![feed.clock(20.0).unwrap()], 4, 0).unwrap();
    assert_ne!(other.tally(0).start, simulation.tally(0).start);
}

#[test]
fn the_ball_strikes_what_stays_and_misses_what_leaps_in_time() {
    let escape = scenario(ESCAPE);
    for seed in 0..2 {
        // Standing still: struck, and no answer.
        let (simulation, stays) = escape.play(vec![Clock::still(20.0)], seed, 0).unwrap();
        assert_eq!((stays.terms["struck"], stays.terms["answered"]), (1.0, 0.0));
        let struck = simulation.tally(0).struck[0];
        assert!((3.5..3.6).contains(&struck), "{struck}");
        assert!((stays.terms["latency"] - 0.6).abs() < 1e-9);
        // The ball came from the left on the even seed and the right on the odd.
        let ball = simulation.world.thing("ball").unwrap();
        let state = simulation.creatures()[0].body().state();
        let left = [-state.yaw.sin(), state.yaw.cos()];
        let side = ball.velocity[0] * left[0] + ball.velocity[1] * left[1];
        assert_eq!(side < 0.0, seed == 0, "{side}");

        // A leap 0.2 s after the ball appears: an answer, and not struck.
        let leap = schedule(r#"{"jump": {"value": 1.0, "delay": 3.2}}"#);
        let (_, leaps) = escape
            .play(vec![Clock::new(20.0, &leap).unwrap()], seed, 0)
            .unwrap();
        assert_eq!((leaps.terms["struck"], leaps.terms["answered"]), (0.0, 1.0));
        assert!((leaps.terms["latency"] - 0.2).abs() < 1e-9);
        assert!(leaps.terms["displacement"] > 10.0);
    }
    // The scenario's clock leaps every 2.5 s, which is not when the ball comes.
    let (_, clock) = escape
        .play(vec![escape.clock(20.0).unwrap()], 0, 0)
        .unwrap();
    assert_eq!(clock.terms["answered"], 0.0);
    assert!(clock.terms["leaps_outside"] >= 2.0);
}

#[test]
fn a_run_can_be_made_again_from_its_recording() {
    let lab = lab();
    let drink = scenario(DRINK);
    let (simulation, outcome) = drink.play(vec![lab.fly(5)], 5, 25).unwrap();
    let recording = WorldRecording::from_json(&outcome.recording.to_json()).unwrap();
    assert_eq!(recording, outcome.recording);
    assert_eq!((recording.ticks, recording.hashes.len()), (500, 20));
    assert_eq!(recording.edits.len(), 2, "the drop comes and is taken away");
    assert_eq!((recording.edits[0].0, recording.edits[1].0), (50, 300));

    let again = recording.replay(vec![lab.fly(5)]).unwrap();
    assert_eq!(again.state_hash(), simulation.state_hash());
    assert_eq!(again.tally(0), simulation.tally(0));

    // A brain with another seed is not the fly that was recorded.
    assert!(matches!(
        recording.replay(vec![lab.fly(6)]),
        Err(SimError::Diverged { .. })
    ));
    // Nor is a run in which the drop came a tick later.
    let mut late = recording.clone();
    late.edits[0].0 += 1;
    let Err(SimError::Diverged { tick, .. }) = late.replay(vec![lab.fly(5)]) else {
        panic!("a different run replayed");
    };
    assert_eq!(tick, 75, "the first hash after the drop");
    assert!(recording.replay(Vec::<Fly<f32>>::new()).is_err());
}

#[test]
fn flies_in_one_world_see_hear_and_touch_each_other() {
    let layout = Clock::still(20.0).layout().clone();
    let world: World = serde_json::from_str("{}").unwrap();
    // One stands at the middle facing east. The other, 12 mm ahead of it, walks
    // towards it singing.
    let walker = schedule(r#"{"walk_forward": {"value": 0.5}, "song.pulse": {"value": 1.0}}"#);
    let creatures = vec![
        Creature::new(
            Clock::still(20.0),
            ReducedBody::new(&layout, [0.0, 0.0, 0.0], 0.0),
        ),
        Creature::new(
            Clock::new(20.0, &walker).unwrap(),
            ReducedBody::new(&layout, [12.0, 0.0, 0.0], std::f64::consts::PI),
        ),
    ];
    let mut simulation = Simulation::new(world, creatures).unwrap();
    let sensed = |simulation: &Simulation<Clock, ReducedBody>, channel: &str, element: &str| {
        simulation.sensed(0)[layout.slot(channel, element).unwrap()]
    };
    for _ in 0..15 {
        simulation.tick().unwrap();
    }
    // It looms on both eyes, straight ahead, and is heard.
    let view = simulation.view(0);
    let (left, right) = (view.loom[0].unwrap(), view.loom[1].unwrap());
    assert!(left.expansion > 0.0 && left.azimuth.abs() < 0.1 && right.azimuth.abs() < 0.1);
    assert!(sensed(&simulation, "loom_size", "left") > 0.2);
    assert!(sensed(&simulation, "sound", "left.pulse") > 0.5);
    assert_eq!(sensed(&simulation, "sound", "left.sine"), 0.0);
    assert_eq!(sensed(&simulation, "body_touch", "left.head"), 0.0);
    // When it arrives they touch, head to head.
    for _ in 0..35 {
        simulation.tick().unwrap();
    }
    assert_eq!(sensed(&simulation, "body_touch", "left.head"), 1.0);
    assert_eq!(sensed(&simulation, "body_touch", "right.head"), 1.0);
    assert_eq!(simulation.ticks(), 50);
    assert!((simulation.time() - 1.0).abs() < 1e-12);
}

#[test]
fn several_brains_in_one_world_give_the_same_run_every_time() {
    let lab = lab();
    let mut turn = scenario(TURN);
    turn.seconds = 2.0;
    turn.flies = vec![turn.flies[0]; 3];
    for (index, start) in turn.flies.iter_mut().enumerate() {
        start.position = [8.0 * index as f64 - 8.0, 0.0, 0.0];
    }
    let run = || {
        let minds = (0..3).map(|seed| lab.fly(seed)).collect();
        let (simulation, outcome) = turn.play(minds, 2, 10).unwrap();
        (simulation.state_hash(), outcome.recording.hashes)
    };
    let (first, hashes) = run();
    assert_eq!(run(), (first, hashes.clone()));
    assert_eq!(hashes.len(), 10);
    // Two minds for three flies is refused.
    assert!(turn.play(vec![lab.fly(0), lab.fly(1)], 0, 0).is_err());
}

#[test]
fn a_live_run_keeps_what_is_done_by_hand_and_is_made_again_exactly() {
    let lab = lab();
    let feed = scenario(FEED);

    // Taken a tick at a time and left alone, it is the run `play` makes.
    let (played, outcome) = feed.play(vec![lab.fly(3)], 3, 50).unwrap();
    let mut alone = Live::open(&feed, vec![lab.fly(3)], 3, 50).unwrap();
    assert_eq!(alone.length(), 1000);
    while !alone.ended() {
        alone.step().unwrap();
    }
    assert_eq!(alone.simulation().state_hash(), played.state_hash());
    assert_eq!(alone.outcome().recording, outcome.recording);
    assert!(!outcome.recording.to_json().contains("acts"));

    // Things done by hand, each before the tick it is done at.
    let mut live = Live::open(&feed, vec![lab.fly(3)], 3, 50).unwrap();
    let act = |json: &str| serde_json::from_str::<Act>(json).unwrap();
    for _ in 0..40 {
        live.step().unwrap();
    }
    let drop = r#"{"edit": {"add": {"name": "drop", "form": {"sphere": {"radius": 0.5}},
        "position": [0.0, 3.0, 0.5], "taste": {"sugar": 1.0}}}}"#;
    assert_eq!(live.act(act(drop)).unwrap(), 40);
    live.act(act(
        r#"{"input": {"name": "taste_labellum.sugar", "value": 1.0}}"#,
    ))
    .unwrap();
    for _ in 0..60 {
        live.step().unwrap();
    }
    live.act(act(r#"{"input": {"name": "taste_labellum.sugar"}}"#))
        .unwrap();
    live.act(act(r#"{"part": {"name": "gait", "on": false}}"#))
        .unwrap();
    live.act(act(
        r#"{"part": {"name": "walk_urge", "on": true, "value": 0.4}}"#,
    ))
    .unwrap();
    // The scenario's own input is still held; the one let go of is not.
    let held: Vec<&str> = live.simulation().inputs().map(|(name, _)| name).collect();
    assert_eq!(held, ["walk_drive"]);
    let body = live.simulation().creatures()[0].body();
    assert_eq!(body.parts().get("gait"), Some((true, false, None)));
    assert_eq!(
        body.parts().get("walk_urge"),
        Some((false, true, Some(0.4)))
    );
    // What cannot be done is refused and changes nothing.
    for wrong in [
        r#"{"part": {"name": "wings", "on": true}}"#,
        r#"{"part": {"name": "flight_seconds", "on": true}}"#,
        r#"{"input": {"name": "no_such_sense", "value": 1.0}}"#,
        drop,
    ] {
        assert!(live.act(act(wrong)).is_err(), "{wrong}");
    }
    for _ in 0..100 {
        live.step().unwrap();
    }
    // A live run goes on past nothing here: 200 of the scenario's 1000 ticks.
    assert!(!live.ended());
    let recording = live.recording();
    assert_eq!((recording.ticks, recording.hashes.len()), (200, 4));
    assert_eq!(recording.acts.len(), 4);
    assert_eq!(
        recording
            .acts
            .iter()
            .map(|(tick, _)| *tick)
            .collect::<Vec<_>>(),
        [40, 100, 100, 100]
    );
    assert!(matches!(&recording.edits[..], [(40, Edit::Add(thing))] if thing.name == "drop"));
    assert!(
        live.outcome()
            .engineered
            .iter()
            .any(|line| line.contains("walking urge")),
        "{:?}",
        live.outcome().engineered
    );
    assert_ne!(live.simulation().state_hash(), {
        let mut other = Live::open(&feed, vec![lab.fly(3)], 3, 0).unwrap();
        for _ in 0..200 {
            other.step().unwrap();
        }
        other.simulation().state_hash()
    });

    let kept = WorldRecording::from_json(&recording.to_json()).unwrap();
    assert_eq!(kept, recording);
    let again = kept.replay(vec![lab.fly(3)]).unwrap();
    assert_eq!(again.state_hash(), live.simulation().state_hash());
    assert_eq!(again.tally(0), live.simulation().tally(0));
    // Without what was done by hand it is another run.
    let mut bare = recording.clone();
    bare.acts.clear();
    assert!(matches!(
        bare.replay(vec![lab.fly(3)]),
        Err(SimError::Diverged { .. })
    ));
}

#[test]
fn gauges_give_the_rates_a_command_is_read_from() {
    let lab = lab();
    let drink = scenario(DRINK);
    let mut fly = lab.fly(0);
    let mut gauges = Gauges::for_actions(&mut fly, &lab.file, 0.5).unwrap();
    let selector = serde_json::from_str(r#"{"type": ["MN9"]}"#).unwrap();
    gauges.add(&mut fly, &lab.file, "motor", &selector).unwrap();
    assert!(gauges.add(&mut fly, &lab.file, "motor", &selector).is_err());
    let nothing = serde_json::from_str(r#"{"type": ["no such type"]}"#).unwrap();
    assert!(gauges.add(&mut fly, &lab.file, "none", &nothing).is_err());
    assert_eq!(gauges.window(), 0.5);

    let names: Vec<&str> = gauges
        .gauges()
        .iter()
        .map(|gauge| gauge.name.as_str())
        .collect();
    let extend = names
        .iter()
        .position(|name| *name == "proboscis_extend")
        .unwrap();
    let motor = names.iter().position(|name| *name == "motor").unwrap();
    assert!(gauges.gauges()[extend].slot.is_some() && gauges.gauges()[motor].slot.is_none());
    assert_eq!(gauges.gauges()[motor].neurons().iter().sum::<usize>(), 1);

    // The gauges change nothing: the run is the one made without them.
    let (plain, _) = drink.play(vec![lab.fly(0)], 0, 0).unwrap();
    let mut live = Live::open(&drink, vec![fly], 0, 0).unwrap();
    let mut before = [0.0; 3];
    let mut during = [0.0; 3];
    let mut spikes = 0.0;
    while !live.ended() {
        live.step().unwrap();
        gauges.read(live.simulation().creatures()[0].fly());
        spikes += gauges.fired();
        match live.simulation().ticks() {
            45 => before = gauges.rates(motor),
            150 => during = gauges.rates(motor),
            _ => {}
        }
    }
    assert_eq!(live.simulation().state_hash(), plain.state_hash());
    // Silent until the drop comes at 1 s; then the motor neuron fires, and the
    // action read from it shows the same rate.
    assert_eq!(before, [0.0; 3]);
    assert!(during.iter().sum::<f64>() > 5.0, "{during:?}");
    assert!(spikes > 0.0 && gauges.spikes() >= 0.0);
}

#[test]
fn elevated_cylinder_does_not_collide_and_mirrored_flips_inputs_and_clock() {
    let mut world = World::default();
    let floating: drosophila_core::sim::Thing = serde_json::from_str(
        r#"{"name":"floating","form":{"cylinder":{"radius":2.0,"height":5.0}},"position":[0.0,0.0,10.0],"solid":true}"#,
    )
    .unwrap();
    world.things.push(floating);
    let mut body = ReducedBody::new(
        &drosophila_core::harness::Layout::default(),
        [0.0, 0.0, 0.0],
        0.0,
    );
    body.state_mut().position = [0.0, 0.0, 0.0];
    let struck = world.hold(&mut body, &[]);
    assert!(struck.is_empty());
    assert_eq!(body.state().position, [0.0, 0.0, 0.0]);

    let mut scenario = Scenario::from_json(
        r#"{
            "name": "mirror check",
            "seconds": 0.2,
            "flies": [{"position": [0.0, 1.0, 0.0], "yaw": 0.3}],
            "inputs": {
                "flow_yaw.left": 2.0,
                "loom_azimuth.left": 0.5,
                "walk_drive": 0.8
            },
            "clock": {
                "walk_turn": {"value": 0.4},
                "foreleg_reach.left": {"value": 1.0}
            },
            "primary": "path"
        }"#,
    )
    .unwrap();
    let mirrored = scenario.mirrored();
    assert_eq!(mirrored.inputs["flow_yaw.right"], 2.0);
    assert_eq!(mirrored.inputs["loom_azimuth.right"], -0.5);
    assert_eq!(mirrored.inputs["walk_drive"], 0.8);
    assert_eq!(mirrored.clock["walk_turn"].value, -0.4);
    assert_eq!(mirrored.clock["foreleg_reach.right"].value, 1.0);
    scenario.inputs.clear();
}

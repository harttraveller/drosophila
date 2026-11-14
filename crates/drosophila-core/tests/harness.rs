//! A harness resolved against a small graph file and run tick by tick.
//!
//! The graph is the hand-made MaleCNS-shaped one of `common`, with stronger
//! weights: the two taste neurons (LB3c, rows 2 and 3) drive the left descending
//! neuron (DNa02, row 0) hard, and that drives the motor neuron (MN9, row 6) hard.

mod common;

use std::path::Path;
use std::sync::Arc;

use drosophila_core::data::{GraphFile, GraphPolicy, SignPolicy, build_malecns};
use drosophila_core::harness::{Condition, Harness, HarnessError, Layout, Rig};
use drosophila_core::kernel::{Fly, Kernel, Model, Network};

fn graph_file(directory: &Path) -> GraphFile {
    let mut weights = common::weights();
    for row in &mut weights {
        if (row.0 == 40 || row.0 == 50) && row.1 == 10 {
            row.2 = 400;
        }
    }
    let sources = common::write_malecns(
        directory,
        &common::bodies(),
        &common::transmitters(),
        &weights,
    );
    let output = directory.join("out.graph");
    let policy = GraphPolicy::malecns(SignPolicy::shiu());
    build_malecns("test-v1", &sources, &policy, &output).unwrap();
    GraphFile::open(&output).unwrap()
}

const HARNESS: &str = r#"{
  "format": 1,
  "name": "test",
  "dataset": "test-v1",
  "channels": 1,
  "senses": [
    {"channel": "taste_labellum", "element": "sugar",
     "target": {"where": {"type": ["LB3c"]}, "count": 2},
     "input": "rate", "gain": 400.0, "provenance": "literature", "source": "a test"},
    {"channel": "flow_yaw", "element": "left",
     "target": {"unit": "DNa02@L"}, "input": "current", "gain": 2.0, "offset": 7.0,
     "provenance": "hand_set"},
    {"channel": "flow_yaw", "element": "right",
     "target": {"unit": "DNa02@R"}, "input": "current", "gain": 2.0, "offset": 7.0,
     "provenance": "hand_set"}
  ],
  "actions": [
    {"channel": "proboscis_extend",
     "decoder": {"level": {"terms": [{"target": {"where": {"type": ["MN9"]}, "count": 1}, "full_scale": 100.0}], "tau": 60.0}},
     "provenance": "literature"},
    {"channel": "walk_turn",
     "decoder": {"difference": {"terms": [{"left": {"unit": "DNa02@L"}, "right": {"unit": "DNa02@R"}}], "full_scale": 50.0, "tau": 60.0}},
     "provenance": "literature"},
    {"channel": "jump",
     "decoder": {"event": {"target": {"unit": "MN9@R"}, "spikes": 4, "window": 50.0, "refractory": 300.0}},
     "provenance": "hand_set"},
    {"channel": "groom", "element": "antenna",
     "decoder": {"rate": {"target": {"where": {"type": ["DNa02"]}}, "tau": 60.0}},
     "provenance": "hand_set"}
  ]
}"#;

struct Bench {
    rig: Rig,
    fly: Fly<f32>,
    layout: Layout,
}

impl Bench {
    fn new(file: &GraphFile, condition: Condition) -> Self {
        let harness = Harness::from_json(HARNESS).unwrap();
        let mut rig = Rig::new(&harness, file).unwrap();
        rig.set_condition(condition);
        let graph = match condition.graph(file.graph(), 1) {
            Some(control) => Arc::new(control),
            None => Arc::clone(file.graph()),
        };
        let mut fly = Fly::new(Network::new(graph, Model::shiu()).unwrap(), Kernel::Lazy, 3);
        rig.attach(&mut fly).unwrap();
        Self {
            rig,
            fly,
            layout: Layout::new(),
        }
    }

    fn sensors(&self, values: &[(&str, &str, f64)]) -> Vec<f64> {
        let mut sensors = vec![0.0; self.layout.sensor_count()];
        for &(channel, element, value) in values {
            sensors[self.layout.slot(channel, element).unwrap()] = value;
        }
        sensors
    }

    /// Runs ticks of 20 ms with the same sensor values and returns the last
    /// tick's value of some actuators.
    fn run(
        &mut self,
        values: &[(&str, &str, f64)],
        ticks: usize,
        read: &[(&str, &str)],
    ) -> Vec<f64> {
        let sensors = self.sensors(values);
        let mut last = Vec::new();
        for _ in 0..ticks {
            last = self.rig.tick(&mut self.fly, &sensors, 200).unwrap();
        }
        read.iter()
            .map(|&(channel, element)| last[self.layout.slot(channel, element).unwrap()])
            .collect()
    }
}

const FEED: (&str, &str) = ("proboscis_extend", "");
const TURN: (&str, &str) = ("walk_turn", "");
const RATE: (&str, &str) = ("groom", "antenna");

#[test]
fn a_tick_takes_sensor_values_in_and_gives_actuator_values_back() {
    let directory = tempfile::tempdir().unwrap();
    let file = graph_file(directory.path());
    let mut bench = Bench::new(&file, Condition::Intact);
    assert_eq!(bench.rig.driven_neurons(), [0, 1, 2, 3]);

    // Nothing sensed: nothing happens, and every actuator value is zero.
    let nothing = bench.sensors(&[]);
    let quiet = bench.rig.tick(&mut bench.fly, &nothing, 200).unwrap();
    assert_eq!(quiet.len(), bench.layout.actuator_count());
    assert!(quiet.iter().all(|&value| value == 0.0));
    assert_eq!(bench.fly.step(), 200);

    // Sugar: the taste neurons fire, the descending neuron follows, the motor
    // neuron follows that, and the level rises towards 1.
    let sugar = [("taste_labellum", "sugar", 1.0)];
    let fed = bench.run(&sugar, 25, &[FEED, TURN, RATE]);
    assert!(fed[0] > 0.9, "feeding level {}", fed[0]);
    assert!(
        fed[1] > 0.5,
        "only the left descending neuron is driven: {}",
        fed[1]
    );
    assert!(fed[2] > 50.0, "the pair's mean rate in Hz: {}", fed[2]);
    assert_eq!((bench.fly.rate(2), bench.fly.is_exempt(2)), (400.0, true));

    // Sugar gone: the input stops, the neurons have their refractory period back,
    // and the level falls to zero.
    let after = bench.run(&[], 40, &[FEED, RATE]);
    assert!(after[0] < 0.01 && after[1] < 1.0, "{after:?}");
    assert_eq!((bench.fly.rate(2), bench.fly.is_exempt(2)), (0.0, false));
}

#[test]
fn inputs_from_several_senses_add_and_a_current_starts_above_its_offset() {
    let directory = tempfile::tempdir().unwrap();
    let file = graph_file(directory.path());
    let mut bench = Bench::new(&file, Condition::Intact);
    // A flow of 4 on the left is 2 * 4 + 7 = 15 mV on the left neuron: 68 Hz.
    let turned = bench.run(&[("flow_yaw", "left", 4.0)], 40, &[TURN, RATE]);
    assert_eq!(bench.fly.current(0), 15.0);
    assert_eq!(bench.fly.current(1), 0.0);
    assert!(turned[0] > 0.9, "a turn to the left: {}", turned[0]);
    assert!(
        (turned[1] - 34.0).abs() < 3.0,
        "68 Hz on one of two neurons: {}",
        turned[1]
    );
    // The same flow on both sides: no turn.
    let level = bench.run(
        &[("flow_yaw", "left", 4.0), ("flow_yaw", "right", 4.0)],
        60,
        &[TURN],
    );
    assert!(level[0].abs() < 0.15, "{}", level[0]);
    // A negative value is nothing sensed by an entry with a positive gain.
    bench.run(&[("flow_yaw", "left", -3.0)], 1, &[]);
    assert_eq!(bench.fly.current(0), 0.0);

    // An entry with a negative gain answers to the negative half of its channel,
    // and a limit caps what an entry gives.
    let text = HARNESS.replacen(
        r#""gain": 2.0, "offset": 7.0"#,
        r#""gain": -2.0, "offset": 7.0, "limit": 12.0"#,
        1,
    );
    let mut rig = Rig::new(&Harness::from_json(&text).unwrap(), &file).unwrap();
    rig.attach(&mut bench.fly).unwrap();
    let mut given = |value: f64| {
        let sensors = bench.sensors(&[("flow_yaw", "left", value)]);
        rig.apply(&mut bench.fly, &sensors).unwrap();
        bench.fly.current(0)
    };
    assert_eq!((given(4.0), given(-1.5), given(-4.0)), (0.0, 10.0, 12.0));
}

#[test]
fn an_event_actuator_fires_on_a_burst_and_can_be_vetoed() {
    let directory = tempfile::tempdir().unwrap();
    let file = graph_file(directory.path());
    let layout = Layout::new();
    let jump = layout.slot("jump", "").unwrap();
    let count = |veto: bool| -> usize {
        let mut bench = Bench::new(&file, Condition::Intact);
        if veto {
            bench.rig.veto("jump", "", 10_000.0).unwrap();
        }
        let sensors = bench.sensors(&[("taste_labellum", "sugar", 1.0)]);
        (0..50)
            .filter(|_| bench.rig.tick(&mut bench.fly, &sensors, 200).unwrap()[jump] == 1.0)
            .count()
    };
    // One second of bursting with 300 ms between events: three or four of them.
    assert!((3..=4).contains(&count(false)), "{}", count(false));
    assert_eq!(count(true), 0);
    let mut bench = Bench::new(&file, Condition::Intact);
    assert!(matches!(
        bench.rig.veto("walk_turn", "", 1.0),
        Err(HarnessError::Channel(_))
    ));
}

#[test]
fn input_conditions_change_what_the_brain_is_given() {
    let directory = tempfile::tempdir().unwrap();
    let file = graph_file(directory.path());
    let left = [("flow_yaw", "left", 4.0), ("taste_labellum", "sugar", 1.0)];
    let run = |condition: Condition, ticks: usize| {
        let mut bench = Bench::new(&file, condition);
        let out = bench.run(&left, ticks, &[FEED, TURN]);
        (out, bench)
    };

    let (intact, _) = run(Condition::Intact, 40);
    assert!(intact[0] > 0.9 && intact[1] > 0.5);

    for silent in [Condition::BlankInput, Condition::NoInput] {
        let (out, bench) = run(silent, 40);
        assert_eq!(out, [0.0, 0.0], "{silent:?}");
        assert_eq!(bench.fly.readout().total(), 0, "{silent:?}");
    }

    // Crossed: what the left eye sees drives the right neuron, so the turn it
    // commands is reversed. Sugar has no side and feeds as before.
    let flow = [("flow_yaw", "left", 4.0)];
    let mut straight = Bench::new(&file, Condition::Intact);
    let mut crossed = Bench::new(&file, Condition::SidesCrossed);
    let (to_left, to_right) = (
        straight.run(&flow, 40, &[TURN])[0],
        crossed.run(&flow, 40, &[TURN])[0],
    );
    assert_eq!(
        (crossed.fly.current(0), crossed.fly.current(1)),
        (0.0, 15.0)
    );
    assert!(to_left > 0.9 && to_right < -0.9, "{to_left} and {to_right}");
    let (fed_crossed, _) = run(Condition::SidesCrossed, 40);
    assert!(
        fed_crossed[0] > 0.9,
        "sugar still feeds: {}",
        fed_crossed[0]
    );

    // Frozen: the first sample is repeated, whatever is sensed later.
    let mut frozen = Bench::new(&file, Condition::FrozenInput);
    frozen.run(&left, 1, &[]);
    let later = frozen.run(&[], 40, &[FEED]);
    assert!(
        later[0] > 0.9,
        "still fed from the first sample: {}",
        later[0]
    );
}

#[test]
fn network_conditions_run_the_same_input_on_another_graph() {
    let directory = tempfile::tempdir().unwrap();
    let file = graph_file(directory.path());
    let sugar = [("taste_labellum", "sugar", 1.0)];
    let run = |condition: Condition| {
        let mut bench = Bench::new(&file, condition);
        let out = bench.run(&sugar, 40, &[FEED]);
        let counts = bench.fly.readout().group_counts().to_vec();
        (out[0], counts, bench.fly.readout().total())
    };
    let (fed, _, intact_spikes) = run(Condition::Intact);
    assert!(fed > 0.9);

    // With no connections, or with spikes never delivered, only the driven
    // neurons fire. The two are the same thing reached two ways.
    let (removed, removed_counts, removed_spikes) = run(Condition::EdgesRemoved);
    let (off, off_counts, off_spikes) = run(Condition::RecurrenceOff);
    assert_eq!((removed, off), (0.0, 0.0));
    assert_eq!(removed_counts, off_counts);
    assert_eq!(removed_spikes, off_spikes);
    assert!(removed_spikes > 0 && removed_spikes < intact_spikes);

    assert_eq!(Condition::ALL.len(), 10);
    for condition in Condition::ALL {
        assert_eq!(Condition::parse(condition.name()), Some(condition));
        // Every condition runs.
        run(condition);
    }
    assert_eq!(Condition::parse("unheard_of"), None);
    assert!(Condition::Intact.graph(file.graph(), 1).is_none());
    let rewired = Condition::Rewired.graph(file.graph(), 1).unwrap();
    assert_eq!(rewired.edge_count(), file.graph().edge_count());
}

#[test]
fn calibration_and_reset() {
    let directory = tempfile::tempdir().unwrap();
    let file = graph_file(directory.path());
    let mut bench = Bench::new(&file, Condition::Intact);
    let sugar = [("taste_labellum", "sugar", 1.0)];
    let fed = bench.run(&sugar, 40, &[FEED])[0];
    assert!(fed > 0.9);
    // Calibrated while fed: the present rate is rest, and the level reads zero.
    bench.rig.calibrate();
    // (The rate wanders by a few spikes per second, so not exactly zero.)
    assert!(bench.run(&sugar, 20, &[FEED])[0] < 0.3);

    bench.rig.reset(&mut bench.fly).unwrap();
    bench.fly.reset();
    assert_eq!(
        (bench.fly.rate(2), bench.fly.is_exempt(2), bench.fly.step()),
        (0.0, false, 0)
    );
    let quiet = bench.run(&[], 5, &[FEED])[0];
    assert_eq!(quiet, 0.0);
    assert_eq!(bench.fly.readout().total(), 0);
    // And from the same start the same run again.
    let again = bench.run(&sugar, 40, &[FEED])[0];
    assert_eq!(again, fed);
}

#[test]
fn a_harness_round_trips_and_is_identified_by_its_content() {
    let harness = Harness::from_json(HARNESS).unwrap();
    let text = harness.to_json();
    let again = Harness::from_json(&text).unwrap();
    assert_eq!(again, harness);
    assert_eq!(again.id(), harness.id());
    assert_eq!(harness.id().len(), 64);
    let mut other = harness.clone();
    other.senses[0].gain = 399.0;
    assert_ne!(other.id(), harness.id());
    assert_eq!((harness.senses.len(), harness.actions.len()), (3, 4));
}

#[test]
fn refuses_a_harness_that_does_not_fit() {
    let directory = tempfile::tempdir().unwrap();
    let file = graph_file(directory.path());
    let refuse = |from: &str, to: &str| -> String {
        assert!(HARNESS.contains(from), "the test's own text: {from}");
        let text = HARNESS.replacen(from, to, 1);
        match Harness::from_json(&text).and_then(|harness| Rig::new(&harness, &file)) {
            Ok(_) => panic!("accepted: {to}"),
            Err(error) => error.to_string(),
        }
    };
    assert!(refuse(r#""format": 1"#, r#""format": 2"#).contains("format 2"));
    assert!(refuse(r#""channels": 1"#, r#""channels": 9"#).contains("channel list 9"));
    assert!(
        refuse(r#""name": "test","#, r#""name": "test", "extra": 1,"#).contains("unknown field")
    );
    assert!(
        refuse(r#""channel": "taste_labellum""#, r#""channel": "taste""#)
            .contains("no channel 'taste'")
    );
    assert!(
        refuse(r#""element": "sugar""#, r#""element": "umami""#).contains("no element 'umami'")
    );
    assert!(
        refuse(
            r#""channel": "flow_yaw", "element": "left""#,
            r#""channel": "walk_turn""#
        )
        .contains("not a sensor channel")
    );
    assert!(
        refuse(r#"{"channel": "jump""#, r#"{"channel": "airspeed""#)
            .contains("not an actuator channel")
    );
    assert!(refuse(r#""count": 2"#, r#""count": 3"#).contains("expected 3 neurons, found 2"));
    assert!(
        refuse(
            r#"{"unit": "DNa02@L"}, "input""#,
            r#"{"unit": "DNa02@X"}, "input""#
        )
        .contains("no unit 'DNa02@X'")
    );
    assert!(refuse(r#"{"type": ["LB3c"]}"#, r#"{"type": ["LB9z"]}"#).contains("found 0"));
    assert!(
        refuse(
            r#"{"where": {"type": ["DNa02"]}}"#,
            r#"{"where": {"type": ["DNa99"]}}"#
        )
        .contains("matches no neurons")
    );
    assert!(
        refuse(r#"{"where": {"type": ["DNa02"]}}"#, r#"{}"#)
            .contains("either a unit or a selector")
    );
    assert!(refuse(r#""input": "rate""#, r#""input": "voltage""#).contains("unknown variant"));

    let harness = Harness::from_json(HARNESS).unwrap();
    let mut rig = Rig::new(&harness, &file).unwrap();
    let net = Network::new(Arc::clone(file.graph()), Model::shiu()).unwrap();
    let mut fly: Fly<f32> = Fly::new(net, Kernel::Lazy, 0);
    rig.attach(&mut fly).unwrap();
    assert!(matches!(
        rig.tick(&mut fly, &[0.0; 3], 200),
        Err(HarnessError::Sensors {
            expected: 256,
            found: 3
        })
    ));
    let small = Arc::new(file.graph().without_edges());
    let other =
        Arc::new(drosophila_core::kernel::Graph::from_parts(vec![0; 3], vec![], vec![]).unwrap());
    let mut wrong: Fly<f32> =
        Fly::new(Network::new(other, Model::shiu()).unwrap(), Kernel::Lazy, 0);
    assert!(rig.attach(&mut wrong).is_err());
    let mut right: Fly<f32> =
        Fly::new(Network::new(small, Model::shiu()).unwrap(), Kernel::Lazy, 0);
    rig.attach(&mut right).unwrap();
}

//! The kernel against Brian2.
//!
//! `tests/golden/` holds small networks of the published model run in Brian2 by
//! `tools/golden`, with every spike and the voltages it produced. Each test here
//! replays a file's network and input through the kernel.
//!
//! What is required of each kernel:
//!
//! - **Dense, 64-bit**: the same spikes at the same steps, and voltages within
//!   a billionth of a millivolt, at every step where the file has them.
//! - **Lazy, 64-bit**: the same spikes at the same steps.
//! - **32-bit, both**: the same number of spikes for every neuron. A single spike
//!   may land one step away, because a voltage within one rounding of the
//!   threshold can cross a step earlier or later.
//!
//! Five of the files have neurons that do not spike (`src/kernel/graded.rs`). For
//! those Brian2 integrates the equations, and the release of the graded neurons is
//! worked out beside it by `tools/golden` in NumPy: the rule written a second
//! time, not Brian2's own account of it.

mod common;

use common::network::{Golden, golden_directory, logged};
use drosophila_core::kernel::{Fly, Kernel};

/// Every golden file. A new file must be added here to be tested.
const FILES: [&str; 24] = [
    "delay-and-refractory",
    "four-neurons-with-self-connection",
    "graded-adapt-chain",
    "graded-adapt-events",
    "graded-chain-passes-a-rise",
    "graded-conductance-shunting",
    "graded-holds-its-targets",
    "graded-per-neuron-adapt",
    "graded-rectified-adapt",
    "graded-release-has-a-floor-and-a-ceiling",
    "graded-tau-membrane",
    "graded-v-leak",
    "held-current",
    "input-erased-by-reset",
    "input-every-step",
    "mixed-sign-convergence",
    "random-20-seed-1",
    "random-20-seed-2",
    "random-20-seed-3",
    "random-graded-20-seed-1",
    "real-piece-sugar",
    "rest",
    "silencing",
    "spikes-into-a-graded-neuron",
];

/// A billionth of a millivolt.
const TOLERANCE: f64 = 1e-9;

fn worst(found: impl Iterator<Item = f64>, expected: &[f64]) -> f64 {
    found
        .zip(expected)
        .map(|(found, expected)| (found - expected).abs())
        .fold(0.0, f64::max)
}

#[test]
fn every_file_in_the_directory_is_tested() {
    let mut found: Vec<String> = std::fs::read_dir(golden_directory())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter_map(|name| name.strip_suffix(".json").map(str::to_owned))
        .collect();
    found.sort();
    assert_eq!(found, FILES);
}

#[test]
fn dense_64_bit_matches_brian2_spike_for_spike_and_in_voltage() {
    for name in FILES {
        let golden = Golden::load(name);
        let mut fly: Fly<f64> = golden.fly(Kernel::Dense);
        let neurons = 0..golden.neurons as u32;
        if let (Some(v_trace), Some(g_trace)) = (&golden.v_trace, &golden.g_trace) {
            assert_eq!(v_trace.len() as u64, golden.steps, "{name}");
            for (step, (v, g)) in v_trace.iter().zip(g_trace).enumerate() {
                fly.advance(1).unwrap();
                let v_error = worst(neurons.clone().map(|n| fly.voltage(n)), v);
                let g_error = worst(neurons.clone().map(|n| fly.synaptic(n)), g);
                assert!(
                    v_error < TOLERANCE && g_error < TOLERANCE,
                    "{name}, step {step}: off by {v_error} mV in v and {g_error} mV in g"
                );
            }
        } else {
            fly.advance(golden.steps).unwrap();
        }
        assert_eq!(logged(&fly), golden.spikes(), "{name}");
        let v_error = worst(neurons.clone().map(|n| fly.voltage(n)), &golden.v);
        let g_error = worst(neurons.clone().map(|n| fly.synaptic(n)), &golden.g);
        assert!(
            v_error < TOLERANCE && g_error < TOLERANCE,
            "{name}: final state"
        );
    }
}

#[test]
fn lazy_64_bit_matches_brian2_spike_for_spike() {
    for name in FILES {
        let golden = Golden::load(name);
        let mut fly: Fly<f64> = golden.fly(Kernel::Lazy);
        fly.advance(golden.steps).unwrap();
        assert_eq!(logged(&fly), golden.spikes(), "{name}");
        // The lazy kernel's voltages are worked out on reading, and agree too.
        let neurons = 0..golden.neurons as u32;
        let v_error = worst(neurons.clone().map(|n| fly.voltage(n)), &golden.v);
        let g_error = worst(neurons.map(|n| fly.synaptic(n)), &golden.g);
        assert!(
            v_error < TOLERANCE && g_error < TOLERANCE,
            "{name}: final state"
        );
    }
}

#[test]
fn both_32_bit_kernels_match_brian2_in_spikes_per_neuron() {
    for name in FILES {
        let golden = Golden::load(name);
        for kernel in [Kernel::Dense, Kernel::Lazy] {
            let mut fly: Fly<f32> = golden.fly(kernel);
            fly.advance(golden.steps).unwrap();
            assert_eq!(
                fly.readout().neuron_counts().unwrap(),
                golden.spike_counts(),
                "{name}, {kernel:?}"
            );
            // Known difference, recorded so that a change shows up: on the piece of
            // the real graph one spike of 3,368 lands on a neighbouring step. On
            // every other file the spikes are identical.
            let moved = logged(&fly)
                .iter()
                .zip(golden.spikes())
                .filter(|&(&found, expected)| found != expected)
                .count();
            let expected = if name == "real-piece-sugar" { 1 } else { 0 };
            assert_eq!(
                moved, expected,
                "{name}, {kernel:?}: spikes at another step"
            );
        }
    }
}

#[test]
fn a_run_split_into_calls_of_any_length_matches_brian2() {
    let golden = Golden::load("four-neurons-with-self-connection");
    for kernel in [Kernel::Dense, Kernel::Lazy] {
        let mut hashes = Vec::new();
        for call in [1, 7, 100, golden.steps] {
            let mut fly: Fly<f64> = golden.fly(kernel);
            let mut left = golden.steps;
            while left > 0 {
                let steps = call.min(left);
                fly.advance(steps).unwrap();
                left -= steps;
            }
            assert_eq!(logged(&fly), golden.spikes(), "{kernel:?}, calls of {call}");
            hashes.push(fly.state_hash());
        }
        assert!(
            hashes.windows(2).all(|pair| pair[0] == pair[1]),
            "{kernel:?}"
        );
    }
}

/// The rules Brian2's results settle, read off the files themselves, so that the
/// evidence for each is in this repository.
#[test]
fn the_files_show_the_rules_the_kernel_follows() {
    let spikes_of = |golden: &Golden, neuron: u32| -> Vec<u32> {
        golden
            .spikes()
            .into_iter()
            .filter(|&(_, n)| n == neuron)
            .map(|(step, _)| step)
            .collect()
    };

    // A neuron fires in the step after an input event.
    // Input to a frozen neuron is dropped, not held: the events at steps 10 and 22
    // do nothing, the one at 23 does, and the one at 24 is erased by the reset.
    let golden = Golden::load("delay-and-refractory");
    assert_eq!(spikes_of(&golden, 0), [1, 24, 61, 301, 346]);
    // A spike reaches its target's synaptic variable 18 steps later; with 1,000
    // contacts the target crosses threshold 6 steps after that. Neuron 0's spike at
    // step 24 arrives at step 42, while neuron 1 is frozen, and is lost for good.
    assert_eq!(spikes_of(&golden, 1), [25, 85, 325, 370]);

    // With an input event at every step, a neuron without a refractory period
    // fires every 2nd step and one with it every 23rd: frozen for 21 steps, one
    // step to take the input, one to fire.
    let golden = Golden::load("input-every-step");
    let gaps = |neuron| -> Vec<u32> {
        spikes_of(&golden, neuron)
            .windows(2)
            .map(|pair| pair[1] - pair[0])
            .collect()
    };
    assert!(gaps(0).iter().all(|&gap| gap == 2) && gaps(0).len() > 700);
    assert!(gaps(1).iter().all(|&gap| gap == 23) && gaps(1).len() > 60);

    // Input in the step a neuron fires is erased: one spike each, never a second.
    let golden = Golden::load("input-erased-by-reset");
    assert_eq!(golden.spikes(), [(1, 0), (1, 1), (19, 2)]);

    // A held current of 15 mV carries a neuron from reset to threshold in 126 steps;
    // with the 21 frozen steps it fires every 147th. A current of exactly the
    // threshold's 7 mV never fires a neuron by itself.
    let golden = Golden::load("held-current");
    let fired = spikes_of(&golden, 0);
    assert!(fired.len() == 20 && fired.windows(2).all(|pair| pair[1] - pair[0] == 147));
    assert_eq!(golden.current_mv, [15.0, 7.0, -20.0]);

    // A silenced neuron fires and its target hears nothing.
    let golden = Golden::load("silencing");
    assert_eq!(spikes_of(&golden, 1).len(), 3);
    assert!(spikes_of(&golden, 2).is_empty());

    // Excitation and inhibition arriving in the same step are summed first.
    let golden = Golden::load("mixed-sign-convergence");
    assert!(!spikes_of(&golden, 2).is_empty());

    // A graded neuron's release at rest, sent at the first step, reaches its
    // targets' pulls at step 18 and moves their synaptic variable at step 19. With
    // 30 contacts it holds a spiking neuron 8.25 mV up, which then fires every 456
    // steps; with 20, less the 3 inhibitory contacts of a neuron releasing at its
    // ceiling, 3.85 mV up and silent. A graded neuron carried 114 mV above the
    // model's rest by a current and two input events never fires.
    let golden = Golden::load("graded-holds-its-targets");
    let g_trace = golden.g_trace.as_ref().unwrap();
    assert!(g_trace[18][2] == 0.0 && g_trace[19][2] > 0.0);
    let fired = spikes_of(&golden, 1);
    assert!(fired.len() == 6 && fired.windows(2).all(|pair| pair[1] - pair[0] == 456));
    assert!((golden.v[2] - (-52.0 + 3.85)).abs() < 1e-5);
    let highest = golden.v_trace.as_ref().unwrap().iter().map(|row| row[3]);
    assert!(highest.fold(f64::MIN, f64::max) > 100.0);
    assert!([0, 2, 3].iter().all(|&n| spikes_of(&golden, n).is_empty()));

    // A rise passes two inhibitory graded neurons as a rise. Before the input,
    // neuron 1 is held 11 mV down and still releases, and neuron 3 sits under its
    // threshold; each input event to neuron 0 is followed by one spike of neuron 3.
    let golden = Golden::load("graded-chain-passes-a-rise");
    let before = &golden.v_trace.as_ref().unwrap()[1999];
    assert!((before[1] + 52.0 + 11.0).abs() < 1e-3 && before[3] + 52.0 < 7.0);
    assert_eq!(spikes_of(&golden, 3).len(), 3);
    assert_eq!(golden.event_steps, [2000, 2400, 2800]);
    assert!(spikes_of(&golden, 3).iter().all(|&step| step > 2000));

    // Spikes carry a graded neuron 32 mV above rest and it does not fire; the
    // spiking neuron it holds just under threshold does, while its release is up.
    let golden = Golden::load("spikes-into-a-graded-neuron");
    let highest = golden.v_trace.as_ref().unwrap().iter().map(|row| row[1]);
    assert!(highest.fold(f64::MIN, f64::max) > -52.0 + 30.0);
    assert!(spikes_of(&golden, 1).is_empty());
    assert_eq!(spikes_of(&golden, 2).len(), 5);
    assert!(spikes_of(&golden, 2).iter().all(|&step| step > 1500));

    // Release has a floor and a ceiling, and a silenced graded neuron releases
    // nothing: of 400 inhibitory contacts from a neuron below the floor, 13 from
    // one at the ceiling and 100 from a silenced one, only the 13 act.
    let golden = Golden::load("graded-release-has-a-floor-and-a-ceiling");
    let fired = spikes_of(&golden, 3);
    assert!(fired.len() == 4 && fired.windows(2).all(|pair| pair[1] - pair[0] == 852));
    assert_eq!(golden.graded, [0, 1, 2]);

    // The random network has spiking and graded neurons, and only the first fire.
    let golden = Golden::load("random-graded-20-seed-1");
    assert_eq!(golden.graded.len(), 13);
    assert!(golden.spike_neurons.iter().all(|neuron| neuron % 3 == 0));
    assert!(golden.spike_neurons.len() > 150);

    // Mixed tonic and rectified adaptive graded neurons: spiking neuron 4 stays
    // silent during dark settling and fires once light disinhibits rectified neuron 2.
    let golden = Golden::load("graded-rectified-adapt");
    assert_eq!(golden.rectified, [2, 3]);
    let fired = spikes_of(&golden, 4);
    assert!(!fired.is_empty() && fired.iter().all(|&step| step > 3000));

    // The piece of the real graph is busy enough to be a test, beyond its inputs.
    let golden = Golden::load("real-piece-sugar");
    let driven: std::collections::BTreeSet<u32> = golden.exempt.iter().copied().collect();
    let others = golden
        .spikes()
        .iter()
        .filter(|(_, neuron)| !driven.contains(neuron))
        .count();
    assert!(golden.neurons >= 800 && others > 500, "{others} spikes");
    assert!(golden.counts.iter().any(|&count| count < 0));
}

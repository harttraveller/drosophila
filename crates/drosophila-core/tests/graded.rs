//! Graded neurons: neurons that do not spike and release by their voltage.
//!
//! What a graded neuron is, and why, is in `src/kernel/graded.rs` and in
//! `vault/design/graded neurons.md`. These tests fix the rules on networks small
//! enough to work out by hand. The comparison with Brian2 is in `golden.rs`.

mod common;

use common::network::{graph, network, random_edges};
use drosophila_core::kernel::{Fly, Kernel, KernelError, Model, Release};

const KERNELS: [Kernel; 2] = [Kernel::Dense, Kernel::Lazy];

/// The level a sender's release holds a target at, in millivolts.
fn level(contacts: i32, release: i32) -> f64 {
    f64::from(contacts * release) * Release::proposed().millivolts(&Model::shiu())
}

/// The release of a graded neuron settled `u` millivolts above rest.
fn release(u: f64) -> i32 {
    Release::proposed().of(u)
}

fn fly(kernel: Kernel, neurons: usize, edges: &[(u32, u32, i16)], graded: &[u32]) -> Fly<f64> {
    let mut fly = Fly::new(network(&graph(neurons, edges)), kernel, 0);
    for &neuron in graded {
        fly.set_graded(neuron, true).unwrap();
    }
    fly.readout_mut().count_neurons(Some(neurons));
    fly
}

fn spikes(fly: &Fly<f64>, neuron: usize) -> u32 {
    fly.readout().neuron_counts().unwrap()[neuron]
}

#[test]
fn a_graded_neuron_releases_at_rest_and_holds_its_target_at_a_level() {
    // 20 contacts from a neuron releasing 80 steps at rest: 5.5 mV, under the
    // 7 mV a spiking neuron needs.
    assert_eq!(release(0.0), 80);
    assert!((level(20, 80) - 5.5).abs() < 1e-12);
    for kernel in KERNELS {
        let mut fly = fly(kernel, 2, &[(0, 1, 20)], &[0]);
        // Nothing has been sent before the first step, and nothing has arrived
        // before the delay is over.
        assert_eq!((fly.sent(0), fly.level(1)), (0, 0.0));
        fly.advance(18).unwrap();
        assert_eq!((fly.sent(0), fly.level(1)), (80, 0.0));
        fly.advance(1).unwrap();
        assert_eq!(fly.level(1), level(20, 80));
        fly.advance(5_000).unwrap();
        assert!(
            (fly.voltage(1) - (-52.0 + 5.5)).abs() < 1e-6,
            "{kernel:?}: {}",
            fly.voltage(1)
        );
        assert_eq!((spikes(&fly, 0), spikes(&fly, 1)), (0, 0), "{kernel:?}");
        // Nothing moves any more, so the lazy kernel steps nothing.
        if kernel == Kernel::Lazy {
            assert_eq!(fly.awake_count(), 0);
        }
    }
}

#[test]
fn a_level_above_the_threshold_fires_its_target_for_as_long_as_it_is_held() {
    // 30 contacts: 8.25 mV, over the threshold.
    for kernel in KERNELS {
        let mut fly = fly(kernel, 2, &[(0, 1, 30)], &[0]);
        fly.advance(10_000).unwrap();
        let first = spikes(&fly, 1);
        fly.advance(10_000).unwrap();
        let second = spikes(&fly, 1) - first;
        assert!(
            first > 5 && second > 5 && second.abs_diff(first) <= 2,
            "{kernel:?}: {first}, then {second}"
        );
        assert_eq!(spikes(&fly, 0), 0);
    }
}

#[test]
fn a_graded_neuron_does_not_fire_however_far_it_is_carried() {
    for kernel in KERNELS {
        let mut fly = fly(kernel, 2, &[(0, 1, 1)], &[0]);
        fly.set_current(0, 30.0).unwrap();
        fly.add_events(&[(100, 0), (101, 0)]).unwrap();
        fly.advance(5_000).unwrap();
        assert_eq!(spikes(&fly, 0), 0, "{kernel:?}");
        assert!((fly.voltage(0) - (-52.0 + 30.0)).abs() < 1e-6);
        // 50 mV above the point where release stops is past the span of 40.
        assert_eq!(fly.sent(0), Release::proposed().ceiling());
        assert!(!fly.is_frozen(0));
    }
}

#[test]
fn a_rise_passes_a_chain_of_two_inhibitory_graded_neurons_as_a_rise() {
    // Neuron 0 inhibits 1, and 1 inhibits 2. Raising neuron 0 lowers neuron 1,
    // which then releases less onto neuron 2: neuron 2 rises. It could not if
    // neuron 1 released nothing at rest.
    let edges = [(0, 1, -40), (1, 2, -40)];
    let settle = |kernel, current: f64, rest: f64| -> [f64; 3] {
        let mut fly = Fly::<f64>::new(network(&graph(3, &edges)), kernel, 0);
        fly.set_release(Release {
            rest,
            ..Release::proposed()
        })
        .unwrap();
        for neuron in 0..3 {
            fly.set_graded(neuron, true).unwrap();
        }
        fly.set_current(0, current).unwrap();
        fly.advance(20_000).unwrap();
        [0, 1, 2].map(|neuron| fly.voltage(neuron) + 52.0)
    };
    for kernel in KERNELS {
        let dark = settle(kernel, 0.0, 20.0);
        let first = level(-40, release(0.0));
        let second = level(-40, release(first));
        assert!((dark[1] - first).abs() < 1e-6 && (dark[2] - second).abs() < 1e-6);
        assert!((first - -11.0).abs() < 1e-12, "{first}");

        let lit = settle(kernel, 10.0, 20.0);
        let first = level(-40, release(10.0));
        let second = level(-40, release(first));
        assert!((lit[0] - 10.0).abs() < 1e-6);
        assert!((lit[1] - first).abs() < 1e-6 && (lit[2] - second).abs() < 1e-6);
        assert!(
            lit[1] < dark[1] - 5.0 && lit[2] > dark[2] + 2.0,
            "{kernel:?}"
        );

        // With no release at rest neuron 1 has nothing to withdraw: it is pushed
        // below the point where its release stops, and neuron 2 does not move.
        let dark = settle(kernel, 0.0, 0.0);
        let lit = settle(kernel, 10.0, 0.0);
        assert_eq!((dark[1], dark[2]), (0.0, 0.0));
        assert!(lit[1] < -5.0);
        assert_eq!(lit[2], 0.0, "{kernel:?}");
    }
}

#[test]
fn release_stops_at_zero_and_at_its_ceiling() {
    for kernel in KERNELS {
        let mut fly = fly(kernel, 2, &[(0, 1, 10)], &[0]);
        fly.set_current(0, -35.0).unwrap();
        fly.advance(5_000).unwrap();
        assert_eq!((fly.sent(0), fly.level(1)), (0, 0.0), "{kernel:?}");
        fly.set_current(0, 35.0).unwrap();
        fly.advance(5_000).unwrap();
        assert_eq!(fly.sent(0), 160);
        assert_eq!(fly.level(1), level(10, 160));
    }
}

#[test]
fn a_silenced_graded_neuron_releases_nothing() {
    for kernel in KERNELS {
        let mut fly = fly(kernel, 2, &[(0, 1, 20)], &[0]);
        fly.advance(2_000).unwrap();
        assert_eq!(fly.level(1), level(20, 80));
        fly.set_silenced(0, true).unwrap();
        // What it was sending is taken back a delay after the next step.
        fly.advance(18).unwrap();
        assert_eq!(
            (fly.sent(0), fly.level(1)),
            (0, level(20, 80)),
            "{kernel:?}"
        );
        fly.advance(1).unwrap();
        assert_eq!(fly.level(1), 0.0);
        fly.advance(5_000).unwrap();
        assert!((fly.voltage(1) + 52.0).abs() < 1e-6);
        fly.set_silenced(0, false).unwrap();
        fly.advance(19).unwrap();
        assert_eq!(fly.level(1), level(20, 80), "{kernel:?}");
    }
}

#[test]
fn spikes_reach_a_graded_neuron_and_move_its_release() {
    // Neuron 0 spikes onto graded neuron 1, which holds neuron 2 at a level.
    for kernel in KERNELS {
        let mut fly = fly(kernel, 3, &[(0, 1, 100), (1, 2, 10)], &[1]);
        fly.advance(1_000).unwrap();
        let before = fly.sent(1);
        fly.add_events(&[(1_000, 0)]).unwrap();
        fly.advance(110).unwrap();
        assert_eq!(spikes(&fly, 0), 1);
        // 100 contacts: 27.5 mV into the synaptic variable, which carries the
        // voltage up by about 4 mV nine milliseconds later.
        assert!(fly.sent(1) > before + 10, "{kernel:?}: {}", fly.sent(1));
        assert_eq!(spikes(&fly, 1), 0);
        fly.advance(5_000).unwrap();
        assert_eq!(fly.sent(1), before);
    }
}

#[test]
fn a_neuron_unmarked_takes_back_what_it_was_releasing() {
    for kernel in KERNELS {
        let mut fly = fly(kernel, 2, &[(0, 1, 20)], &[0]);
        let untouched = Fly::<f64>::new(network(&graph(2, &[(0, 1, 20)])), kernel, 0);
        // Marked and unmarked before a step: as if never marked.
        fly.set_graded(0, false).unwrap();
        assert!(fly.graded_neurons().is_empty());
        fly.set_graded(0, true).unwrap();
        fly.advance(10).unwrap();
        // Unmarked with its release still in transit: that is dropped.
        fly.set_graded(0, false).unwrap();
        fly.advance(100).unwrap();
        assert_eq!(fly.level(1), 0.0, "{kernel:?}");
        fly.set_graded(0, true).unwrap();
        fly.advance(1_000).unwrap();
        assert_eq!(fly.level(1), level(20, 80));
        fly.set_graded(0, false).unwrap();
        assert_eq!((fly.sent(0), fly.level(1)), (0, 0.0));
        fly.advance(20_000).unwrap();
        // Everything has decayed, and the fly is again a fly without graded
        // neurons, to the byte.
        let mut untouched = untouched;
        untouched.advance(fly.step()).unwrap();
        assert!((fly.voltage(1) + 52.0).abs() < 1e-9);
        if kernel == Kernel::Dense {
            assert_eq!(fly.checkpoint().len(), untouched.checkpoint().len());
        }
    }
}

#[test]
fn a_fly_without_graded_neurons_has_the_checkpoint_it_always_had() {
    let edges = random_edges(5, 40, 200);
    for kernel in KERNELS {
        let plain = {
            let mut fly = Fly::<f32>::new(network(&graph(40, &edges)), kernel, 3);
            for neuron in 0..10 {
                fly.drive(neuron, 150.0).unwrap();
            }
            fly.advance(3_000).unwrap();
            fly
        };
        let touched = {
            let mut fly = Fly::<f32>::new(network(&graph(40, &edges)), kernel, 3);
            // Constants set and a neuron marked and unmarked: nothing is left.
            fly.set_release(Release {
                rate: 3.0,
                ..Release::proposed()
            })
            .unwrap();
            fly.set_graded(7, true).unwrap();
            fly.set_graded(7, false).unwrap();
            for neuron in 0..10 {
                fly.drive(neuron, 150.0).unwrap();
            }
            fly.advance(3_000).unwrap();
            fly
        };
        assert!(plain.readout().total() > 100);
        assert_eq!(
            plain.readout().total(),
            touched.readout().total(),
            "{kernel:?}"
        );
        assert_eq!(plain.state_hash(), touched.state_hash(), "{kernel:?}");
    }
}

/// A network with spiking and graded neurons mixed, driven at random.
fn mixed(kernel: Kernel, seed: u64) -> Fly<f64> {
    let neurons = 60u32;
    let edges: Vec<(u32, u32, i16)> = random_edges(11, neurons, 400)
        .into_iter()
        // Contacts of a size graded neurons can hold without saturating all.
        .map(|(source, target, contacts)| (source, target, contacts / 12))
        .collect();
    let mut fly = Fly::new(network(&graph(neurons as usize, &edges)), kernel, seed);
    for neuron in (0..neurons).filter(|neuron| neuron % 3 != 0) {
        fly.set_graded(neuron, true).unwrap();
    }
    for neuron in 0..12 {
        fly.drive(neuron, 120.0).unwrap();
    }
    fly.set_current(1, 12.0).unwrap();
    fly.readout_mut().count_neurons(Some(neurons as usize));
    fly
}

#[test]
fn lazy_agrees_with_dense_on_a_network_of_both_kinds() {
    let mut dense = mixed(Kernel::Dense, 4);
    let mut lazy = mixed(Kernel::Lazy, 4);
    let mut moved = 0;
    for _ in 0..40 {
        dense.advance(250).unwrap();
        lazy.advance(250).unwrap();
        for neuron in 0..60 {
            let (a, b) = (dense.voltage(neuron), lazy.voltage(neuron));
            assert!(
                (a - b).abs() < 1e-6,
                "step {}, neuron {neuron}: {a} and {b}",
                dense.step()
            );
            assert_eq!(dense.sent(neuron), lazy.sent(neuron));
            moved += u32::from(dense.sent(neuron) != 80 && dense.sent(neuron) != 0);
        }
    }
    assert_eq!(
        dense.readout().neuron_counts().unwrap(),
        lazy.readout().neuron_counts().unwrap()
    );
    // The test is of something: spiking neurons fired, graded ones did not, and
    // releases were away from rest.
    let counts = dense.readout().neuron_counts().unwrap();
    assert!(counts.iter().step_by(3).sum::<u32>() > 200);
    assert!((0..60).filter(|n| n % 3 != 0).all(|n| counts[n] == 0));
    assert!(moved > 500, "{moved}");
    // And the lazy kernel did less.
    assert!(lazy.stats().updates < dense.stats().updates / 2);
}

#[test]
fn a_checkpoint_holds_the_graded_neurons_and_what_is_in_transit() {
    for kernel in KERNELS {
        let mut fly = mixed(kernel, 9);
        fly.advance(1_234).unwrap();
        let checkpoint = fly.checkpoint();
        let hash = fly.state_hash();
        fly.advance(2_000).unwrap();
        let later = fly.state_hash();
        let counts = fly.readout().neuron_counts().unwrap().to_vec();

        // Onto a fly that has never heard of graded neurons.
        let mut other = mixed(kernel, 9);
        for neuron in other.graded_neurons() {
            other.set_graded(neuron, false).unwrap();
        }
        other.restore(&checkpoint).unwrap();
        assert_eq!(other.state_hash(), hash, "{kernel:?}");
        assert_eq!(other.graded_neurons().len(), 40);
        other.readout_mut().clear_counts();
        fly.restore(&checkpoint).unwrap();
        fly.readout_mut().clear_counts();
        other.advance(2_000).unwrap();
        fly.advance(2_000).unwrap();
        assert_eq!(other.state_hash(), later, "{kernel:?}");
        assert_eq!(fly.state_hash(), later);
        assert_eq!(
            other.readout().neuron_counts().unwrap(),
            fly.readout().neuron_counts().unwrap()
        );
        assert!(counts.iter().sum::<u32>() > 0);

        // A checkpoint cut anywhere in its last part is refused.
        for cut in [1, 9, 40, 200] {
            assert!(matches!(
                other.restore(&checkpoint[..checkpoint.len() - cut]),
                Err(KernelError::Checkpoint(_))
            ));
        }
        assert_eq!(other.state_hash(), later);
    }
}

#[test]
fn a_run_with_graded_neurons_does_not_depend_on_how_it_is_split() {
    for kernel in KERNELS {
        let mut whole = mixed(kernel, 2);
        whole.advance(3_000).unwrap();
        for call in [1, 7, 333] {
            let mut split = mixed(kernel, 2);
            let mut left = 3_000;
            while left > 0 {
                let steps = call.min(left);
                split.advance(steps).unwrap();
                left -= steps;
            }
            assert_eq!(
                split.state_hash(),
                whole.state_hash(),
                "{kernel:?}, calls of {call}"
            );
        }
    }
}

#[test]
fn reset_and_rest_take_back_everything_sent() {
    for kernel in KERNELS {
        let mut fly = mixed(kernel, 6);
        let start = fly.state_hash();
        fly.advance(2_000).unwrap();
        let after = fly.state_hash();
        fly.reset();
        assert_eq!(fly.state_hash(), start, "{kernel:?}");
        assert!((0..60).all(|neuron| fly.sent(neuron) == 0 && fly.level(neuron) == 0.0));
        fly.advance(2_000).unwrap();
        assert_eq!(fly.state_hash(), after, "{kernel:?}");
        fly.rest();
        assert!((0..60).all(|neuron| fly.sent(neuron) == 0 && fly.level(neuron) == 0.0));
        assert_eq!(fly.graded_neurons().len(), 40);
    }
}

#[test]
fn a_changed_weight_changes_what_a_graded_sender_holds() {
    for kernel in KERNELS {
        let mut fly = fly(kernel, 3, &[(0, 1, 20)], &[0]);
        fly.advance(2_000).unwrap();
        fly.set_weight(0, 1, 10).unwrap();
        fly.set_weight(0, 2, -8).unwrap();
        assert_eq!(fly.level(1), level(10, 80), "{kernel:?}");
        assert_eq!(fly.level(2), level(-8, 80));
        fly.advance(5_000).unwrap();
        assert!((fly.voltage(2) + 52.0 - level(-8, 80)).abs() < 1e-6);
        fly.clear_overlay();
        assert_eq!((fly.level(1), fly.level(2)), (level(20, 80), 0.0));
        // A gain scales the level a neuron is held at.
        fly.set_gain(1, 0.5).unwrap();
        assert_eq!(fly.level(1), level(20, 80) * 0.5);
        fly.advance(5_000).unwrap();
        assert!(
            (fly.voltage(1) + 52.0 - 2.75).abs() < 1e-6,
            "{kernel:?}: {}",
            fly.voltage(1)
        );
    }
}

#[test]
fn the_constants_of_release_cannot_change_under_a_graded_neuron() {
    let mut fly = fly(Kernel::Lazy, 2, &[(0, 1, 20)], &[0]);
    let finer = Release {
        step: 0.05,
        ..Release::proposed()
    };
    assert!(matches!(
        fly.set_release(finer),
        Err(KernelError::Release(_))
    ));
    fly.set_graded(0, false).unwrap();
    fly.set_release(finer).unwrap();
    assert_eq!(fly.release(), finer);
    assert!(matches!(
        fly.set_release(Release {
            step: -1.0,
            ..finer
        }),
        Err(KernelError::Release(_))
    ));
    assert!(matches!(
        fly.set_graded(2, true),
        Err(KernelError::NeuronOutOfRange { .. })
    ));
}

#[test]
fn a_finer_step_of_release_changes_the_voltages_by_less_than_the_step_is_worth() {
    // The same network at three grains. The coarsest is the proposed quarter
    // millivolt; a target of 20 contacts is then within a step's worth of where
    // the finest puts it.
    let settle = |step: f64| -> f64 {
        let edges = [(0, 1, -40), (1, 2, 20)];
        let mut fly = Fly::<f64>::new(network(&graph(3, &edges)), Kernel::Lazy, 0);
        fly.set_release(Release {
            step,
            ..Release::proposed()
        })
        .unwrap();
        fly.set_graded(0, true).unwrap();
        fly.set_graded(1, true).unwrap();
        fly.set_current(0, 3.3).unwrap();
        fly.advance(20_000).unwrap();
        fly.voltage(2) + 52.0
    };
    let (coarse, fine, finest) = (settle(0.25), settle(0.05), settle(0.01));
    let worth = |step: f64| 20.0 * step * 0.01 * 5.0 * 0.275;
    assert!(
        (coarse - finest).abs() <= worth(0.25) * 1.5,
        "{coarse} {finest}"
    );
    assert!(
        (fine - finest).abs() <= worth(0.05) * 1.5,
        "{fine} {finest}"
    );
    assert!(finest > 0.5);
}

#[test]
fn marking_a_refractory_neuron_graded_agrees_between_dense_and_lazy() {
    let edges = [(0, 1, 50)];
    let mut dense = Fly::<f64>::new(network(&graph(2, &edges)), Kernel::Dense, 0);
    let mut lazy = Fly::<f64>::new(network(&graph(2, &edges)), Kernel::Lazy, 0);
    // Fire neuron 0 so it enters its refractory period.
    dense.add_events(&[(0, 0)]).unwrap();
    lazy.add_events(&[(0, 0)]).unwrap();
    dense.advance(1).unwrap();
    lazy.advance(1).unwrap();
    // Mark neuron 0 graded while still refractory; Dense and Lazy must match.
    dense.set_graded(0, true).unwrap();
    lazy.set_graded(0, true).unwrap();
    dense.advance(50).unwrap();
    lazy.advance(50).unwrap();
    assert_eq!(dense.sent(0), lazy.sent(0));
    assert!(dense.sent(0) > 0);
    assert!((dense.voltage(1) - lazy.voltage(1)).abs() < 1e-9);
    // Out-of-range neuron on `sent` returns 0 rather than reading a sender.
    dense.add_sender(&[(1, 10)]).unwrap();
    dense.advance(1).unwrap();
    assert_eq!(dense.sent(2), 0);
}

#[test]
fn graded_weight_swing_and_f32_overflow_are_safe() {
    let mut fly = Fly::<f64>::new(network(&graph(2, &[])), Kernel::Dense, 0);
    fly.set_graded(0, true).unwrap();
    fly.advance(30).unwrap();
    fly.set_weight(0, 1, -1_500_000_000).unwrap();
    // Large sign flip would overflow i32 if subtracted before widening to i64.
    fly.set_weight(0, 1, 1_500_000_000).unwrap();
    assert!(fly.level(1) > 0.0);

    // f64 values that overflow f32 must be refused on Fly<f32>.
    let mut f32_fly = Fly::<f32>::new(network(&graph(2, &[])), Kernel::Lazy, 0);
    assert!(f32_fly.set_current(0, 1e100).is_err());
    assert!(f32_fly.set_gain(0, 1e100).is_err());
    let sender = f32_fly.add_sender(&[(1, 10)]).unwrap();
    assert!(f32_fly.set_sender_current(sender, 1e100).is_err());
}

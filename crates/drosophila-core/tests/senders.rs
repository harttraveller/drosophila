//! Senders: graded cells that are not neurons of the graph.
//!
//! A sender is how a fly is given cells its dataset lacks
//! (`vault/design/outer photoreceptors.md`). The rule these tests fix is one:
//! a fly with senders does, on its neurons, what a fly does whose graph has
//! each sender as a graded neuron with the same contacts and the same current.
//! The graded neuron itself is compared with Brian2 in `golden.rs`.

mod common;

use common::network::{graph, network, random_edges};
use drosophila_core::kernel::{Fly, Kernel, KernelError, Model, Release};

const KERNELS: [Kernel; 2] = [Kernel::Dense, Kernel::Lazy];
const NEURONS: u32 = 60;

/// What three senders reach, and the current each holds at first.
const SENDERS: [(&[(u32, i32)], f64); 3] = [
    (&[(0, 4), (5, -3), (17, 2), (31, -1)], 0.0),
    (&[(5, 6), (6, -2), (59, 1)], 9.0),
    (&[(2, -5), (30, 3), (31, 3), (44, -2), (45, 1)], -4.0),
];

fn edges() -> Vec<(u32, u32, i16)> {
    random_edges(11, NEURONS, 400)
        .into_iter()
        .map(|(source, target, contacts)| (source, target, contacts / 12))
        .collect()
}

/// Spiking and graded neurons mixed, driven by currents and by events at set
/// steps, so that nothing depends on how many neurons the fly has.
fn drive(fly: &mut Fly<f64>) {
    for neuron in (0..NEURONS).filter(|neuron| neuron % 3 != 0) {
        fly.set_graded(neuron, true).unwrap();
    }
    for (neuron, millivolts) in [(0, 12.0), (3, 9.5), (9, 15.0), (1, 12.0), (7, -6.0)] {
        fly.set_current(neuron, millivolts).unwrap();
    }
    let events: Vec<(u64, u32)> = (0..400u64)
        .map(|index| (index * 23, (index * 7 % 12) as u32 * 3))
        .collect();
    fly.add_events(&events).unwrap();
    let neurons = fly.neuron_count();
    fly.readout_mut().count_neurons(Some(neurons));
}

/// The fly with senders.
fn with_senders(kernel: Kernel) -> Fly<f64> {
    let mut fly = Fly::new(network(&graph(NEURONS as usize, &edges())), kernel, 3);
    drive(&mut fly);
    for (number, (targets, current)) in (0u32..).zip(SENDERS) {
        assert_eq!(fly.add_sender(targets).unwrap(), number);
        fly.set_sender_current(number, current).unwrap();
    }
    fly
}

/// The fly whose graph has each sender as one more neuron, graded.
fn with_neurons(kernel: Kernel) -> Fly<f64> {
    let mut all = edges();
    for (extra, (targets, _)) in (NEURONS..).zip(SENDERS) {
        all.extend(
            targets
                .iter()
                .map(|&(target, contacts)| (extra, target, contacts as i16)),
        );
    }
    let mut fly = Fly::new(network(&graph(NEURONS as usize + 3, &all)), kernel, 3);
    drive(&mut fly);
    for (extra, (_, current)) in (NEURONS..).zip(SENDERS) {
        fly.set_graded(extra, true).unwrap();
        fly.set_current(extra, current).unwrap();
    }
    fly
}

#[test]
fn a_sender_does_what_a_graded_neuron_with_its_contacts_would() {
    for kernel in KERNELS {
        let mut senders = with_senders(kernel);
        let mut neurons = with_neurons(kernel);
        let mut moved = 0;
        for round in 0..80 {
            if round == 30 {
                // The light changes.
                senders.set_sender_current(0, 18.0).unwrap();
                neurons.set_current(NEURONS, 18.0).unwrap();
                senders.set_sender_current(1, 0.0).unwrap();
                neurons.set_current(NEURONS + 1, 0.0).unwrap();
            }
            senders.advance(100).unwrap();
            neurons.advance(100).unwrap();
            for neuron in 0..NEURONS {
                let (a, b) = (senders.voltage(neuron), neurons.voltage(neuron));
                if kernel == Kernel::Dense {
                    // The same arithmetic in the same order: the same bits.
                    assert_eq!(
                        a.to_bits(),
                        b.to_bits(),
                        "step {}, neuron {neuron}",
                        senders.step()
                    );
                } else {
                    assert!(
                        (a - b).abs() < 1e-9,
                        "step {}, neuron {neuron}: {a}, {b}",
                        senders.step()
                    );
                }
                assert_eq!(senders.sent(neuron), neurons.sent(neuron));
                assert_eq!(senders.level(neuron), neurons.level(neuron));
            }
            for sender in 0..3 {
                let (a, b) = (
                    senders.sender_voltage(sender).unwrap(),
                    neurons.voltage(NEURONS + sender) - Model::shiu().v_rest,
                );
                assert!((a - b).abs() < 1e-9, "sender {sender}: {a}, {b}");
                assert_eq!(
                    senders.sender_sent(sender).unwrap(),
                    neurons.sent(NEURONS + sender)
                );
                moved += u32::from(senders.sender_sent(sender).unwrap() != 80);
            }
        }
        let counts = senders.readout().neuron_counts().unwrap();
        assert_eq!(
            counts,
            &neurons.readout().neuron_counts().unwrap()[..NEURONS as usize]
        );
        // The test is of something: neurons fired, and the senders' release moved.
        assert!(counts.iter().sum::<u32>() > 100, "{kernel:?}");
        assert!(moved > 100, "{kernel:?}: {moved}");
    }
}

#[test]
fn lazy_agrees_with_dense_with_senders() {
    let mut dense = with_senders(Kernel::Dense);
    let mut lazy = with_senders(Kernel::Lazy);
    for _ in 0..40 {
        dense.advance(250).unwrap();
        lazy.advance(250).unwrap();
        for neuron in 0..NEURONS {
            let (a, b) = (dense.voltage(neuron), lazy.voltage(neuron));
            assert!((a - b).abs() < 1e-6, "neuron {neuron}: {a} and {b}");
            assert_eq!(dense.sent(neuron), lazy.sent(neuron));
        }
    }
    assert_eq!(
        dense.readout().neuron_counts().unwrap(),
        lazy.readout().neuron_counts().unwrap()
    );
    assert!(lazy.stats().updates < dense.stats().updates);
}

#[test]
fn a_sender_at_rest_holds_its_target_as_a_graded_neuron_at_rest_does() {
    // One sender onto one neuron through 20 contacts: 80 steps of release at
    // rest, 5.5 mV, as in the first test of graded neurons.
    let release = Release::proposed();
    let level = 20.0 * 80.0 * release.millivolts(&Model::shiu());
    for kernel in KERNELS {
        let mut fly = Fly::<f64>::new(network(&graph(2, &[])), kernel, 0);
        assert_eq!(fly.senders(), 0);
        fly.add_sender(&[(1, 20)]).unwrap();
        assert_eq!((fly.senders(), fly.sender_sent(0).unwrap()), (1, 0));
        fly.advance(19).unwrap();
        assert_eq!(fly.sender_sent(0).unwrap(), 80);
        assert_eq!(fly.level(1), level);
        fly.advance(5_000).unwrap();
        assert!((fly.voltage(1) - (-52.0 + 5.5)).abs() < 1e-6);
        // Lit to the ceiling of its release and beyond: twice the release.
        fly.set_sender_current(0, 25.0).unwrap();
        fly.advance(5_000).unwrap();
        assert_eq!(fly.sender_sent(0).unwrap(), 160);
        assert!((fly.sender_voltage(0).unwrap() - 25.0).abs() < 1e-6);
        assert_eq!(fly.level(1), 2.0 * level);
        assert_eq!(fly.sender_targets(0).unwrap(), &[(1, 20)]);
        assert_eq!(fly.sender_current(0).unwrap(), 25.0);
    }
}

#[test]
fn a_checkpoint_holds_the_senders() {
    for kernel in KERNELS {
        let mut fly = with_senders(kernel);
        fly.advance(1_234).unwrap();
        let checkpoint = fly.checkpoint();
        let hash = fly.state_hash();
        fly.advance(2_000).unwrap();
        let later = fly.state_hash();

        // Onto a fly that has no sender.
        let mut other = Fly::<f64>::new(network(&graph(NEURONS as usize, &edges())), kernel, 3);
        drive(&mut other);
        assert_eq!(other.senders(), 0);
        other.restore(&checkpoint).unwrap();
        assert_eq!(
            (other.senders(), other.state_hash()),
            (3, hash),
            "{kernel:?}"
        );
        assert_eq!(other.sender_current(1).unwrap(), 9.0);
        other.advance(2_000).unwrap();
        assert_eq!(other.state_hash(), later, "{kernel:?}");
        for cut in [1, 9, 40, 90] {
            assert!(matches!(
                other.restore(&checkpoint[..checkpoint.len() - cut]),
                Err(KernelError::Checkpoint(_))
            ));
        }

        // A fly whose senders were removed is the fly that never had them, once
        // what they had sent is taken back and has worn off.
        let mut without = Fly::<f64>::new(network(&graph(NEURONS as usize, &edges())), kernel, 3);
        drive(&mut without);
        let mut removed = with_senders(kernel);
        removed.clear_senders();
        assert_eq!(removed.senders(), 0);
        removed.advance(500).unwrap();
        without.advance(500).unwrap();
        assert_eq!(removed.state_hash(), without.state_hash(), "{kernel:?}");
    }
}

#[test]
fn senders_and_their_currents_are_kept_over_a_reset() {
    for kernel in KERNELS {
        let mut fly = with_senders(kernel);
        fly.advance(700).unwrap();
        fly.reset();
        assert_eq!(fly.senders(), 3);
        assert_eq!(
            (fly.sender_sent(1).unwrap(), fly.sender_voltage(1).unwrap()),
            (0, 0.0)
        );
        assert_eq!(fly.sender_current(1).unwrap(), 9.0);
        assert_eq!(fly.level(5), 0.0);
        fly.clear_currents();
        assert_eq!(fly.sender_current(1).unwrap(), 0.0);
    }
}

#[test]
fn what_cannot_be_a_sender_is_refused() {
    let mut fly = Fly::<f64>::new(network(&graph(4, &[(0, 1, 2)])), Kernel::Dense, 0);
    assert!(fly.add_sender(&[(4, 1)]).is_err());
    assert!(fly.add_sender(&[(1, 1), (1, 2)]).is_err());
    assert!(fly.set_sender_current(0, 1.0).is_err());
    assert!(fly.sender_voltage(0).is_err());
    assert_eq!(fly.senders(), 0);
    // A target with no contacts is left out.
    fly.add_sender(&[(1, 0), (2, 3)]).unwrap();
    assert_eq!(fly.sender_targets(0).unwrap(), &[(2, 3)]);
    assert!(fly.set_sender_current(0, f64::NAN).is_err());
    // The constants of release cannot change under a sender.
    assert!(matches!(
        fly.set_release(Release {
            rate: 5.0,
            ..Release::proposed()
        }),
        Err(KernelError::Release(_))
    ));
    fly.clear_senders();
    fly.set_release(Release {
        rate: 5.0,
        ..Release::proposed()
    })
    .unwrap();
}

#[test]
fn an_adapting_sender_matches_an_adapting_graded_neuron_to_the_last_bit() {
    let release = Release {
        adapt: 50.0,
        ..Release::proposed()
    };
    let mut with_sender = Fly::<f64>::new(network(&graph(2, &[(0, 1, -40)])), Kernel::Dense, 0);
    with_sender.set_release(release).unwrap();
    with_sender.set_graded(0, true).unwrap();
    with_sender.set_graded(1, true).unwrap();
    let sender = with_sender.add_sender(&[(0, -80)]).unwrap();
    with_sender.set_sender_current(sender, 18.0).unwrap();

    let mut as_neuron = Fly::<f64>::new(
        network(&graph(3, &[(0, 1, -40), (2, 0, -80)])),
        Kernel::Dense,
        0,
    );
    as_neuron.set_release(release).unwrap();
    for n in 0..3 {
        as_neuron.set_graded(n, true).unwrap();
    }
    as_neuron.set_current(2, 18.0).unwrap();

    with_sender.advance(4_000).unwrap();
    as_neuron.advance(4_000).unwrap();
    assert_eq!(
        with_sender.voltage(0).to_bits(),
        as_neuron.voltage(0).to_bits()
    );
    assert_eq!(
        with_sender.voltage(1).to_bits(),
        as_neuron.voltage(1).to_bits()
    );
    assert_eq!(
        with_sender.sender_adapt(sender).unwrap().to_bits(),
        as_neuron.adapt(2).to_bits()
    );
}

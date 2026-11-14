//! Properties of the kernel that hold whatever the network: a fly's result depends
//! on its seed and input alone, and each per-fly feature does what it says and
//! nothing else.

mod common;

use std::sync::Arc;

use common::network::{Dice, graph, logged, network, random_edges};
use drosophila_core::kernel::{
    Brain, Fly, Graph, Groups, Kernel, KernelError, Model, Network, Population, Real,
};

const KERNELS: [Kernel; 2] = [Kernel::Dense, Kernel::Lazy];

/// 300 neurons and 6,000 random edges: busy enough that spikes cascade, inhibit
/// and collide with refractory periods within a few hundred steps.
fn busy_graph() -> Arc<Graph> {
    graph(300, &random_edges(11, 300, 6000))
}

/// Random input to the first 30 neurons, at rates from 100 to 3,000 per second.
fn drive<R: Real>(fly: &mut Fly<R>) {
    for neuron in 0..30 {
        fly.drive(neuron, 100.0 + 100.0 * f64::from(neuron))
            .unwrap();
    }
}

fn busy_fly<R: Real>(kernel: Kernel, seed: u64) -> Fly<R> {
    let mut fly = Fly::new(network(&busy_graph()), kernel, seed);
    drive(&mut fly);
    fly
}

fn advanced<R: Real>(mut fly: Fly<R>, steps: u64) -> Fly<R> {
    fly.advance(steps).unwrap();
    fly
}

#[test]
fn the_busy_network_is_busy() {
    for kernel in KERNELS {
        let fly: Fly<f32> = advanced(busy_fly(kernel, 1), 3000);
        let stats = fly.stats();
        assert!(
            fly.readout().total() > 5_000,
            "{kernel:?}: {} spikes",
            fly.readout().total()
        );
        assert!(stats.delivered > 100_000, "{kernel:?}");
        assert!(stats.inhibited > 1_000, "{kernel:?}");
        assert!(stats.dropped > 1_000, "{kernel:?}");
        assert_eq!(stats.woken > 1_000, kernel == Kernel::Lazy, "{kernel:?}");
    }
    // The lazy kernel does far fewer neuron updates for the same run.
    let dense: Fly<f32> = advanced(busy_fly(Kernel::Dense, 1), 3000);
    let lazy: Fly<f32> = advanced(busy_fly(Kernel::Lazy, 1), 3000);
    assert_eq!(dense.stats().updates, 300 * 3000);
    assert!(lazy.stats().updates < dense.stats().updates / 2);
    assert!(lazy.awake_count() < 300);
}

#[test]
fn a_flys_result_does_not_depend_on_threads_or_on_its_companions() {
    let seeds: Vec<u64> = (100..112).collect();
    for kernel in KERNELS {
        let net = network::<f32>(&busy_graph());
        let run = |seeds: &[u64], threads: usize| -> Vec<u64> {
            let mut flies = Population::new(Arc::clone(&net), kernel, seeds);
            flies.flies_mut().iter_mut().for_each(drive);
            let results = flies.advance(1500, threads);
            assert!(results.iter().all(Result::is_ok));
            flies.flies().iter().map(Fly::state_hash).collect()
        };
        let alone = run(&seeds, 1);
        assert_eq!(run(&seeds, 2), alone, "{kernel:?}, 2 threads");
        assert_eq!(run(&seeds, 12), alone, "{kernel:?}, 12 threads");
        assert_eq!(run(&seeds, 0), alone, "{kernel:?}, one thread per core");
        // Different seeds give different flies.
        let mut distinct = alone.clone();
        distinct.sort_unstable();
        distinct.dedup();
        assert_eq!(distinct.len(), seeds.len());

        // Any subset, in any order, on any number of threads: each fly is the same.
        let some = [seeds[7], seeds[2], seeds[11]];
        assert_eq!(run(&some, 3), [alone[7], alone[2], alone[11]], "{kernel:?}");
        assert_eq!(run(&seeds[5..6], 1), [alone[5]], "{kernel:?}");
    }
}

#[test]
fn splitting_a_run_into_calls_changes_nothing() {
    for kernel in KERNELS {
        let whole: Fly<f32> = advanced(busy_fly(kernel, 5), 2000);
        let mut stepped: Fly<f32> = busy_fly(kernel, 5);
        for _ in 0..2000 {
            stepped.advance(1).unwrap();
        }
        let mut uneven: Fly<f32> = busy_fly(kernel, 5);
        let mut dice = Dice::new(3);
        let mut left = 2000u64;
        while left > 0 {
            let steps = u64::from(dice.below(97)).min(left);
            uneven.advance(steps).unwrap();
            // Reading in between must not change anything either.
            let _ = (uneven.states(), uneven.voltage(3), uneven.checkpoint());
            left -= steps;
        }
        assert_eq!(stepped.state_hash(), whole.state_hash(), "{kernel:?}");
        assert_eq!(uneven.state_hash(), whole.state_hash(), "{kernel:?}");
        assert_eq!(stepped.checkpoint(), whole.checkpoint(), "{kernel:?}");
    }
}

#[test]
fn checkpoint_perturb_restore_replay_gives_the_same_run() {
    for kernel in KERNELS {
        let mut fly: Fly<f32> = advanced(busy_fly(kernel, 9), 700);
        fly.add_events(&[(900, 40), (901, 41)]).unwrap();
        fly.set_silenced(12, true).unwrap();
        fly.set_gain(50, 1.5).unwrap();
        fly.set_current(70, 12.5).unwrap();
        fly.set_weight(3, 60, -250).unwrap();
        let saved = fly.checkpoint();
        let hash_at_save = fly.state_hash();
        let reference = advanced(fly.clone(), 800).state_hash();

        // Perturb everything a checkpoint covers, run on, then come back.
        fly.advance(333).unwrap();
        fly.set_seed(77);
        fly.clear_rates();
        fly.set_gain(51, 0.0).unwrap();
        fly.clear_currents();
        fly.set_current(71, 30.0).unwrap();
        fly.set_silenced(12, false).unwrap();
        fly.clear_overlay();
        fly.advance(100).unwrap();
        assert_ne!(fly.state_hash(), hash_at_save);
        fly.restore(&saved).unwrap();
        assert_eq!(fly.state_hash(), hash_at_save, "{kernel:?}");
        assert_eq!(fly.step(), 700);
        assert_eq!(
            (fly.seed(), fly.gain(50), fly.is_silenced(12)),
            (9, 1.5, true)
        );
        assert_eq!((fly.current(70), fly.current(71)), (12.5, 0.0));
        assert_eq!(fly.weight(3, 60).unwrap(), -250);
        assert_eq!(fly.pending_events(), 2);
        assert_eq!(advanced(fly, 800).state_hash(), reference, "{kernel:?}");

        // A checkpoint restores into a fresh fly of the same kind, and only there.
        let mut fresh: Fly<f32> = Fly::new(network(&busy_graph()), kernel, 0);
        fresh.restore(&saved).unwrap();
        assert_eq!(fresh.state_hash(), hash_at_save);
        let other_kernel = if kernel == Kernel::Dense {
            Kernel::Lazy
        } else {
            Kernel::Dense
        };
        let mut wrong: Fly<f32> = Fly::new(network(&busy_graph()), other_kernel, 0);
        assert!(matches!(
            wrong.restore(&saved),
            Err(KernelError::Checkpoint(_))
        ));
        let mut wide: Fly<f64> = Fly::new(network(&busy_graph()), kernel, 0);
        assert!(matches!(
            wide.restore(&saved),
            Err(KernelError::Checkpoint(_))
        ));
        let smaller = graph(300, &random_edges(11, 300, 5999));
        let mut elsewhere: Fly<f32> = Fly::new(network(&smaller), kernel, 0);
        assert!(matches!(
            elsewhere.restore(&saved),
            Err(KernelError::Checkpoint(_))
        ));
        let slower = Model {
            dt: 0.5,
            ..Model::shiu()
        };
        let net = Network::new(busy_graph(), slower).unwrap();
        let mut other_model: Fly<f32> = Fly::new(net, kernel, 0);
        assert!(matches!(
            other_model.restore(&saved),
            Err(KernelError::Checkpoint(_))
        ));

        // A damaged checkpoint is refused and leaves the fly as it was.
        let before = fresh.state_hash();
        for length in [0, 7, 8, 100, saved.len() / 2, saved.len() - 1] {
            assert!(fresh.restore(&saved[..length]).is_err(), "cut to {length}");
        }
        let mut longer = saved.clone();
        longer.push(0);
        assert!(fresh.restore(&longer).is_err());
        assert_eq!(fresh.state_hash(), before);
    }
}

#[test]
fn reading_out_does_not_change_the_run() {
    for kernel in KERNELS {
        let quiet: Fly<f32> = advanced(busy_fly(kernel, 21), 1500);
        let mut watched: Fly<f32> = busy_fly(kernel, 21);
        let groups = Groups::new(300, &[(0..100).collect(), (50..300).collect(), vec![7]]).unwrap();
        watched.readout_mut().set_groups(Some(Arc::new(groups)));
        watched.readout_mut().count_neurons(Some(300));
        watched.readout_mut().log_events(Some(usize::MAX));
        watched.advance(1500).unwrap();
        assert_eq!(watched.state_hash(), quiet.state_hash(), "{kernel:?}");
        assert_eq!(watched.readout().total(), quiet.readout().total());

        // The three readouts agree with each other.
        let spikes = logged(&watched);
        let counts = watched.readout().neuron_counts().unwrap();
        assert_eq!(spikes.len() as u64, watched.readout().total());
        assert!(
            spikes.windows(2).all(|pair| pair[0] < pair[1]),
            "sorted, no repeats"
        );
        let mut from_log = vec![0u32; 300];
        for &(_, neuron) in &spikes {
            from_log[neuron as usize] += 1;
        }
        assert_eq!(from_log, counts);
        let sum = |range: std::ops::Range<usize>| -> u64 {
            counts[range].iter().map(|&count| u64::from(count)).sum()
        };
        assert_eq!(
            watched.readout().group_counts(),
            [sum(0..100), sum(50..300), u64::from(counts[7])]
        );
    }
}

#[test]
fn a_full_spike_log_stops_the_fly_and_loses_nothing() {
    for kernel in KERNELS {
        let mut unlimited: Fly<f32> = busy_fly(kernel, 4);
        unlimited.readout_mut().log_events(Some(usize::MAX));
        unlimited.advance(1200).unwrap();
        let expected = logged(&unlimited);

        let mut fly: Fly<f32> = busy_fly(kernel, 4);
        fly.readout_mut().log_events(Some(500));
        let mut collected = Vec::new();
        let mut stops = 0;
        while fly.step() < 1200 {
            match fly.advance(1200 - fly.step()) {
                Ok(()) => {}
                Err(KernelError::EventLogFull { step, limit: 500 }) => {
                    assert_eq!(step, fly.step());
                    stops += 1;
                }
                Err(other) => panic!("{other}"),
            }
            let events = fly.readout_mut().take_events();
            collected.extend(events.steps.into_iter().zip(events.neurons));
        }
        assert!(stops > 3, "{kernel:?}: the log filled {stops} times");
        assert_eq!(collected, expected, "{kernel:?}");
        assert_eq!(fly.state_hash(), unlimited.state_hash(), "{kernel:?}");
    }
}

#[test]
fn a_silenced_neuron_fires_but_delivers_nothing() {
    for kernel in KERNELS {
        // 0 drives 1 hard, and 1 drives 2 hard.
        let chain = graph(3, &[(0, 1, 1000), (1, 2, 1000)]);
        let run = |silenced: bool| -> Vec<u32> {
            let mut fly: Fly<f32> = Fly::new(network(&chain), kernel, 0);
            fly.add_events(&[(0, 0), (200, 0), (400, 0)]).unwrap();
            fly.set_silenced(1, silenced).unwrap();
            fly.readout_mut().count_neurons(Some(3));
            fly.advance(700).unwrap();
            fly.readout().neuron_counts().unwrap().to_vec()
        };
        assert_eq!(run(false), [3, 3, 3], "{kernel:?}");
        assert_eq!(run(true), [3, 3, 0], "{kernel:?}");
    }
    // A fly that silences and unsilences before anything fires is unchanged.
    let mut fly: Fly<f32> = busy_fly(Kernel::Lazy, 2);
    fly.set_silenced(5, true).unwrap();
    fly.set_silenced(5, false).unwrap();
    assert_eq!(
        fly.state_hash(),
        busy_fly::<f32>(Kernel::Lazy, 2).state_hash()
    );
}

#[test]
fn lazy_agrees_with_dense_while_the_input_keeps_changing() {
    // In 64 bits the two kernels round differently only far below the size of
    // anything that decides a spike, so on small networks they agree exactly.
    for seed in 0..6u64 {
        let neurons = 40 + 20 * seed as u32;
        let edges = random_edges(seed, neurons, 12 * neurons as usize);
        let shared = graph(neurons as usize, &edges);
        let run = |kernel: Kernel| -> Fly<f64> {
            let mut fly: Fly<f64> = Fly::new(network(&shared), kernel, seed);
            fly.readout_mut().log_events(Some(usize::MAX));
            let mut dice = Dice::new(seed + 50);
            for block in 0..40u64 {
                // Every 50 steps: new rates for a few neurons, some silence, a
                // gain, and a listed event.
                for _ in 0..4 {
                    let neuron = dice.below(neurons);
                    let hz = if dice.chance(0.3) {
                        0.0
                    } else {
                        f64::from(dice.below(4000))
                    };
                    fly.set_rate(neuron, hz).unwrap();
                    fly.set_exempt(neuron, dice.chance(0.5)).unwrap();
                }
                fly.set_gain(dice.below(neurons), f64::from(dice.below(300)) / 100.0)
                    .unwrap();
                // A held current between -10 and 25 mV, or none.
                let millivolts = match dice.chance(0.3) {
                    true => 0.0,
                    false => f64::from(dice.below(350)) / 10.0 - 10.0,
                };
                fly.set_current(dice.below(neurons), millivolts).unwrap();
                fly.add_events(&[(block * 50 + 10, dice.below(neurons))])
                    .unwrap();
                fly.advance(50).unwrap();
            }
            fly
        };
        let (dense, lazy) = (run(Kernel::Dense), run(Kernel::Lazy));
        assert!(
            dense.readout().total() > 200,
            "seed {seed}: too quiet to be a test"
        );
        assert_eq!(logged(&lazy), logged(&dense), "seed {seed}");
        let (dense_u, dense_g) = dense.states();
        let (lazy_u, lazy_g) = lazy.states();
        for (found, expected) in lazy_u
            .iter()
            .zip(&dense_u)
            .chain(lazy_g.iter().zip(&dense_g))
        {
            assert!(
                (found - expected).abs() < 1e-9,
                "seed {seed}: {found} vs {expected}"
            );
        }
    }
    // In 32 bits they agree in how much every neuron fires on a short busy run.
    let dense: Fly<f32> = {
        let mut fly = busy_fly(Kernel::Dense, 31);
        fly.readout_mut().count_neurons(Some(300));
        advanced(fly, 400)
    };
    let lazy: Fly<f32> = {
        let mut fly = busy_fly(Kernel::Lazy, 31);
        fly.readout_mut().count_neurons(Some(300));
        advanced(fly, 400)
    };
    assert_eq!(
        lazy.readout().neuron_counts(),
        dense.readout().neuron_counts()
    );
}

#[test]
fn a_weight_overlay_is_the_same_as_a_changed_graph() {
    let edges = random_edges(8, 60, 600);
    // Changes: an existing edge reweighted, one flipped in sign, one removed, and
    // two new connections.
    let (first, second, third) = (edges[0], edges[100], edges[200]);
    let absent =
        |source: u32, target: u32| !edges.iter().any(|&(s, t, _)| (s, t) == (source, target));
    let new: Vec<(u32, u32)> = (0..60u32)
        .flat_map(|source| (0..60u32).map(move |target| (source, target)))
        .filter(|&(source, target)| absent(source, target))
        .take(2)
        .collect();
    let changes = [
        (first.0, first.1, 450i32),
        (second.0, second.1, -i32::from(second.2)),
        (third.0, third.1, 0),
        (new[0].0, new[0].1, 380),
        (new[1].0, new[1].1, -200),
    ];
    let mut changed = edges.clone();
    changed[0].2 = 450;
    changed[100].2 = -second.2;
    changed.remove(200);
    changed.push((new[0].0, new[0].1, 380));
    changed.push((new[1].0, new[1].1, -200));

    for kernel in KERNELS {
        let setup = |graph_edges: &[(u32, u32, i16)]| -> Fly<f32> {
            let mut fly = Fly::new(network(&graph(60, graph_edges)), kernel, 3);
            for neuron in 0..12 {
                fly.drive(neuron, 800.0).unwrap();
            }
            fly.readout_mut().log_events(Some(usize::MAX));
            fly
        };
        let rebuilt = advanced(setup(&changed), 3000);
        let mut overlaid = setup(&edges);
        for (source, target, contacts) in changes {
            overlaid.set_weight(source, target, contacts).unwrap();
        }
        assert_eq!(overlaid.overlay().len(), 5);
        let overlaid = advanced(overlaid, 3000);
        assert!(rebuilt.readout().total() > 2_000);
        assert_eq!(logged(&overlaid), logged(&rebuilt), "{kernel:?}");
        assert_eq!(overlaid.states(), rebuilt.states(), "{kernel:?}");
        // And it is not the same as the unchanged graph.
        let plain = advanced(setup(&edges), 3000);
        assert_ne!(logged(&plain), logged(&rebuilt), "{kernel:?}");

        // Changes made and undone leave no trace: same state hash as never made.
        let mut undone = setup(&edges);
        for (source, target, contacts) in changes {
            undone.set_weight(source, target, contacts).unwrap();
        }
        for (source, target, _) in changes {
            let original = undone.network().graph().count(source, target);
            undone
                .set_weight(source, target, i32::from(original))
                .unwrap();
        }
        assert!(undone.overlay().is_empty());
        assert_eq!(
            advanced(undone, 3000).state_hash(),
            plain.state_hash(),
            "{kernel:?}"
        );
    }
}

#[test]
fn a_gain_scales_what_a_neuron_receives_and_one_is_neutral() {
    let edges = random_edges(15, 60, 600);
    for kernel in KERNELS {
        let setup = |graph_edges: &[(u32, u32, i16)]| -> Fly<f32> {
            let mut fly = Fly::new(network(&graph(60, graph_edges)), kernel, 6);
            for neuron in 0..12 {
                fly.drive(neuron, 800.0).unwrap();
            }
            fly.readout_mut().log_events(Some(usize::MAX));
            fly
        };
        let plain = advanced(setup(&edges), 3000);

        // All gains at 1, set explicitly: the same state hash as never set.
        let mut neutral = setup(&edges);
        for neuron in 0..60 {
            neutral.set_gain(neuron, 1.0).unwrap();
        }
        assert_eq!(
            advanced(neutral, 3000).state_hash(),
            plain.state_hash(),
            "{kernel:?}"
        );
        // Set to something else and back: also the same.
        let mut restored = setup(&edges);
        restored.set_gain(20, 3.0).unwrap();
        restored.set_gain(20, 1.0).unwrap();
        assert_eq!(
            advanced(restored, 3000).state_hash(),
            plain.state_hash(),
            "{kernel:?}"
        );

        // A gain of 2 on some neurons is exactly a graph in which every edge into
        // them has twice the contacts, since doubling is exact in floating point.
        let boosted: Vec<u32> = (20..40).collect();
        let doubled: Vec<(u32, u32, i16)> = edges
            .iter()
            .map(|&(source, target, count)| {
                let factor = if boosted.contains(&target) { 2 } else { 1 };
                (source, target, count * factor)
            })
            .collect();
        let mut gained = setup(&edges);
        for &neuron in &boosted {
            gained.set_gain(neuron, 2.0).unwrap();
        }
        let gained = advanced(gained, 3000);
        let rebuilt = advanced(setup(&doubled), 3000);
        assert_eq!(logged(&gained), logged(&rebuilt), "{kernel:?}");
        assert_eq!(gained.states(), rebuilt.states(), "{kernel:?}");
        assert_ne!(logged(&gained), logged(&plain), "{kernel:?}");

        // A gain of 0 makes a neuron deaf to the network; input events still reach it.
        let mut deaf = setup(&edges);
        deaf.readout_mut().count_neurons(Some(60));
        for neuron in 12..60 {
            deaf.set_gain(neuron, 0.0).unwrap();
        }
        let deaf = advanced(deaf, 3000);
        let counts = deaf.readout().neuron_counts().unwrap();
        assert!(counts[12..].iter().all(|&count| count == 0), "{kernel:?}");
        assert!(counts[..12].iter().all(|&count| count > 100), "{kernel:?}");
    }
    let mut fly: Fly<f32> = busy_fly(Kernel::Lazy, 1);
    for bad in [-0.5, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            fly.set_gain(0, bad),
            Err(KernelError::Gain { neuron: 0, .. })
        ));
    }
    assert!(matches!(
        fly.set_gain(300, 1.0),
        Err(KernelError::NeuronOutOfRange {
            neuron: 300,
            neurons: 300
        })
    ));
}

#[test]
fn a_held_current_fires_a_neuron_at_the_rate_the_equations_give() {
    // One neuron, no connections. From reset the voltage climbs as i (1 - a^n), so
    // it first exceeds the 7 mV to threshold at the smallest n with a^n < 1 - 7 / i,
    // and with the 21 frozen steps the neuron fires every 21 + n steps.
    let alone = Arc::new(Graph::from_parts(vec![0, 0], vec![], vec![]).unwrap());
    let period = |millivolts: f64| -> u32 {
        let climb = ((1.0 - 7.0 / millivolts).ln() / -0.005).floor() as u32 + 1;
        21 + climb
    };
    // 15 mV is 68 spikes per second and 30 mV is 133, as the prototype says.
    assert_eq!((period(15.0), period(30.0)), (147, 75));
    for kernel in KERNELS {
        for millivolts in [8.0, 15.0, 30.0] {
            let mut fly: Fly<f64> = Fly::new(network(&alone), kernel, 0);
            fly.set_current(0, millivolts).unwrap();
            fly.readout_mut().log_events(Some(usize::MAX));
            fly.advance(20_000).unwrap();
            let steps: Vec<u32> = logged(&fly).into_iter().map(|(step, _)| step).collect();
            assert!(steps.len() > 20, "{kernel:?}, {millivolts} mV");
            assert!(
                steps
                    .windows(2)
                    .all(|pair| pair[1] - pair[0] == period(millivolts)),
                "{kernel:?}, {millivolts} mV: expected a spike every {} steps",
                period(millivolts)
            );
        }
        // At or below the distance to threshold, or negative: never.
        for millivolts in [7.0, 3.0, -40.0] {
            let mut fly: Fly<f64> = Fly::new(network(&alone), kernel, 0);
            fly.set_current(0, millivolts).unwrap();
            fly.advance(20_000).unwrap();
            assert_eq!(fly.readout().total(), 0, "{kernel:?}, {millivolts} mV");
            // It settles at the current, which is what the current is defined as.
            assert!((fly.voltage(0) - (-52.0 + millivolts)).abs() < 1e-9);
        }
    }
}

#[test]
fn a_current_of_zero_is_no_current_and_a_held_one_survives_rest() {
    for kernel in KERNELS {
        let plain: Fly<f32> = advanced(busy_fly(kernel, 17), 1500);
        // Set to zero, and set and removed before anything ran: the same fly.
        let mut zeroed: Fly<f32> = busy_fly(kernel, 17);
        for neuron in 0..300 {
            zeroed.set_current(neuron, 0.0).unwrap();
        }
        zeroed.set_current(5, 20.0).unwrap();
        zeroed.set_current(5, 0.0).unwrap();
        assert_eq!(
            advanced(zeroed, 1500).state_hash(),
            plain.state_hash(),
            "{kernel:?}"
        );

        // A current drives its neuron, and through it the network, with no other
        // input; it is kept when the fly is put to rest or reset.
        let mut fly: Fly<f32> = Fly::new(network(&busy_graph()), kernel, 1);
        for neuron in 100..110 {
            fly.set_current(neuron, 25.0).unwrap();
        }
        fly.readout_mut().count_neurons(Some(300));
        fly.advance(3000).unwrap();
        let counts = fly.readout().neuron_counts().unwrap().to_vec();
        // The network inhibits some of the ten, so the test is on all of them together.
        let driven = |counts: &[u32]| counts[100..110].iter().sum::<u32>();
        assert!(driven(&counts) > 100, "{kernel:?}: {}", driven(&counts));
        assert!(
            counts.iter().filter(|&&count| count > 0).count() > 50,
            "{kernel:?}"
        );
        for put_to_rest in [Fly::rest, Fly::reset] {
            put_to_rest(&mut fly);
            fly.readout_mut().clear_counts();
            fly.advance(3000).unwrap();
            let again = fly.readout().neuron_counts().unwrap();
            assert!(driven(again) > 100, "{kernel:?}: {}", driven(again));
        }
        fly.clear_currents();
        fly.rest();
        fly.readout_mut().clear_counts();
        fly.advance(3000).unwrap();
        assert_eq!(
            fly.readout().total(),
            0,
            "{kernel:?}: nothing drives it now"
        );
    }
    let mut fly: Fly<f32> = busy_fly(Kernel::Lazy, 1);
    assert!(matches!(
        fly.set_current(0, f64::NAN),
        Err(KernelError::Current { neuron: 0, .. })
    ));
    assert!(fly.set_current(300, 1.0).is_err());
}

#[test]
fn one_warmed_up_fly_can_be_copied_into_many() {
    for kernel in KERNELS {
        let net = network::<f32>(&busy_graph());
        let mut flies = Population::new(net, kernel, &[1, 2, 3, 1]);
        drive(&mut flies.flies_mut()[0]);
        flies.fly_mut(0).unwrap().advance(1000).unwrap();
        let warm = flies.flies()[0].state_hash();
        flies.copy_state(0, &[1, 2, 3]);

        // A copy has the source's state, input and step, and its own seed.
        assert_eq!(
            flies.flies()[3].state_hash(),
            warm,
            "same seed, same everything"
        );
        assert_ne!(
            flies.flies()[1].state_hash(),
            warm,
            "the seed is part of the state"
        );
        assert_eq!(flies.flies()[1].step(), 1000);
        assert_eq!(flies.flies()[1].states(), flies.flies()[0].states());
        assert_eq!(flies.flies()[2].rate(7), 800.0);

        assert!(flies.advance(1000, 4).iter().all(Result::is_ok));
        let hashes: Vec<u64> = flies.flies().iter().map(Fly::state_hash).collect();
        assert_eq!(
            hashes[3], hashes[0],
            "{kernel:?}: equal seeds stay together"
        );
        assert_ne!(hashes[1], hashes[0], "{kernel:?}: other seeds part ways");
        assert_ne!(hashes[2], hashes[1], "{kernel:?}");

        // Adding a fly later changes none of the others.
        let index = flies.add(99);
        assert_eq!((index, flies.len()), (4, 5));
        assert_eq!(flies.flies()[0].state_hash(), hashes[0]);
    }
}

#[test]
fn reset_returns_a_fly_to_where_it_started() {
    for kernel in KERNELS {
        let fresh: Fly<f32> = busy_fly(kernel, 13);
        let mut fly = advanced(fresh.clone(), 900);
        fly.add_events(&[(1000, 3)]).unwrap();
        assert_ne!(fly.state_hash(), fresh.state_hash());
        fly.reset();
        assert_eq!(fly.state_hash(), fresh.state_hash(), "{kernel:?}");
        assert_eq!((fly.step(), fly.time(), fly.pending_events()), (0, 0.0, 0));
        assert_eq!(fly.rate(4), 500.0, "rates are kept");
        // And it runs the same again.
        assert_eq!(
            advanced(fly, 900).state_hash(),
            advanced(fresh, 900).state_hash(),
            "{kernel:?}"
        );
    }
}

#[test]
fn a_fly_put_to_rest_behaves_as_a_new_fly_from_that_step() {
    // The same listed input events, 1,234 steps later, to a fly that has been busy
    // and was then put to rest: the same spikes, 1,234 steps later.
    const SHIFT: u64 = 1234;
    let events: Vec<(u64, u32)> = (0..40u32)
        .flat_map(|round| (0..6u32).map(move |n| (u64::from(round) * 23 + u64::from(n), n * 7)))
        .collect();
    for kernel in KERNELS {
        let mut fresh: Fly<f32> = Fly::new(network(&busy_graph()), kernel, 8);
        fresh.readout_mut().log_events(Some(usize::MAX));
        fresh.add_events(&events).unwrap();
        fresh.advance(1500).unwrap();
        assert!(
            fresh.readout().total() > 2_000,
            "{kernel:?}: too quiet to be a test"
        );

        let mut rested: Fly<f32> = advanced(busy_fly(kernel, 8), SHIFT);
        rested.clear_rates();
        for neuron in 0..30 {
            rested.set_exempt(neuron, false).unwrap();
        }
        let later: Vec<(u64, u32)> = events.iter().map(|&(step, n)| (step + SHIFT, n)).collect();
        rested.add_events(&later).unwrap();
        rested.rest();
        assert_eq!(rested.step(), SHIFT, "the clock is not turned back");
        assert_eq!(
            rested.pending_events(),
            events.len(),
            "scheduled input is kept"
        );
        assert_eq!(
            rested.awake_count() * usize::from(kernel == Kernel::Lazy),
            0
        );
        let (u, g) = rested.states();
        assert!(u.iter().chain(&g).all(|&value| value == 0.0));

        rested.readout_mut().log_events(Some(usize::MAX));
        rested.advance(1500).unwrap();
        let shifted: Vec<(u32, u32)> = logged(&fresh)
            .into_iter()
            .map(|(step, neuron)| (step + SHIFT as u32, neuron))
            .collect();
        assert_eq!(logged(&rested), shifted, "{kernel:?}");
        assert_eq!(rested.states(), fresh.states(), "{kernel:?}");
    }
    // Without input a rested fly stays silent, whatever it was doing before.
    let mut fly: Fly<f32> = advanced(busy_fly(Kernel::Lazy, 3), 800);
    fly.clear_rates();
    fly.rest();
    fly.readout_mut().clear_counts();
    fly.advance(2000).unwrap();
    assert_eq!(fly.readout().total(), 0);
}

#[test]
fn a_new_seed_changes_random_input_from_that_step_on() {
    let reference: Fly<f32> = advanced(busy_fly(Kernel::Lazy, 1), 500);
    let mut reseeded = reference.clone();
    reseeded.set_seed(2);
    assert_eq!(reseeded.states(), reference.states());
    let (mut one, mut two) = (reference.clone(), reseeded);
    one.readout_mut().log_events(Some(usize::MAX));
    two.readout_mut().log_events(Some(usize::MAX));
    one.advance(500).unwrap();
    two.advance(500).unwrap();
    assert_ne!(logged(&one), logged(&two));
    // Setting the old seed again gives the old run.
    let mut back = reference.clone();
    back.set_seed(2);
    back.set_seed(1);
    assert_eq!(
        advanced(back, 500).state_hash(),
        advanced(reference, 500).state_hash()
    );
}

/// One fixed run with its state hash written down. If this changes, every seeded
/// result changes with it, so it must only ever change on purpose.
///
/// The run is checked to exercise what the hash is meant to protect: firing,
/// inhibition, input dropped at frozen neurons, and (lazy) waking.
#[test]
fn golden_state_hash() {
    const EXPECTED: [(Kernel, u64, u64); 2] = [
        (Kernel::Dense, 60_431, 9_619_750_668_736_491_899),
        (Kernel::Lazy, 60_431, 12_737_899_108_481_958_288),
    ];
    for (kernel, spikes, hash) in EXPECTED {
        let mut fly: Fly<f32> = busy_fly(kernel, 2024);
        fly.set_silenced(40, true).unwrap();
        fly.set_gain(41, 1.5).unwrap();
        fly.set_current(47, 14.0).unwrap();
        fly.set_weight(42, 43, 300).unwrap();
        fly.add_events(&[(100, 44), (100, 45), (2500, 46)]).unwrap();
        fly.advance(5000).unwrap();
        let stats = fly.stats();
        assert!(fly.readout().total() > 10_000);
        assert!(stats.inhibited > 5_000 && stats.dropped > 5_000);
        assert!(kernel == Kernel::Dense || stats.woken > 5_000);
        assert_eq!(
            (fly.readout().total(), fly.state_hash()),
            (spikes, hash),
            "{kernel:?}"
        );
    }
}

#[test]
fn the_brain_interface_runs_a_fly_without_naming_the_model() {
    fn exercise(brain: &mut dyn Brain) -> u64 {
        for neuron in 0..10 {
            brain.set_rate(neuron, 1000.0).unwrap();
        }
        brain.set_gain(20, 0.5).unwrap();
        let start = brain.checkpoint();
        brain.advance(1000).unwrap();
        let first = brain.readout().total();
        brain.readout_mut().clear_counts();
        brain.restore(&start).unwrap();
        brain.advance(1000).unwrap();
        assert_eq!(brain.readout().total(), first);
        assert_eq!(
            (brain.step(), brain.dt(), brain.neuron_count()),
            (1000, 0.1, 300)
        );
        brain.reset();
        assert_eq!(brain.step(), 0);
        first
    }
    let mut lazy: Fly<f32> = Fly::new(network(&busy_graph()), Kernel::Lazy, 3);
    let mut dense: Fly<f64> = Fly::new(network(&busy_graph()), Kernel::Dense, 3);
    assert!(exercise(&mut lazy) > 1000);
    assert!(exercise(&mut dense) > 1000);
}

#[test]
fn refuses_what_it_cannot_do() {
    let mut fly: Fly<f32> = busy_fly(Kernel::Lazy, 1);
    let out_of_range = |result: Result<(), KernelError>| {
        matches!(
            result,
            Err(KernelError::NeuronOutOfRange {
                neuron: 300,
                neurons: 300
            })
        )
    };
    assert!(out_of_range(fly.set_rate(300, 10.0)));
    assert!(out_of_range(fly.set_exempt(300, true)));
    assert!(out_of_range(fly.set_silenced(300, true)));
    assert!(out_of_range(fly.set_weight(300, 0, 1)));
    assert!(out_of_range(fly.set_weight(0, 300, 1)));
    assert!(fly.weight(0, 300).is_err());
    assert!(matches!(
        fly.set_rate(0, 10_001.0),
        Err(KernelError::Rate { .. })
    ));
    fly.advance(10).unwrap();
    assert!(matches!(
        fly.add_events(&[(9, 0)]),
        Err(KernelError::Event(_))
    ));
    fly.add_events(&[(10, 0)]).unwrap();
    assert!(Groups::new(300, &[vec![300]]).is_err());
    let no_delay = Model {
        delay: 0.0,
        ..Model::shiu()
    };
    assert!(matches!(
        Network::<f32>::new(busy_graph(), no_delay),
        Err(KernelError::Model(_))
    ));
}

#[test]
fn a_fly_holds_a_few_megabytes_at_the_size_of_the_real_brain() {
    // An empty graph of the real size: memory per fly does not depend on the edges.
    let neurons = 166_700;
    let empty = Arc::new(Graph::from_parts(vec![0; neurons + 1], vec![], vec![]).unwrap());
    let lazy: Fly<f32> = Fly::new(network(&empty), Kernel::Lazy, 0);
    let dense: Fly<f32> = Fly::new(network(&empty), Kernel::Dense, 0);
    // One 24-byte record per neuron (voltage, synaptic variable, frozen-until, the
    // step its state was stored at, the arriving contacts, flags), and a 4-byte
    // slot in the list of neurons reached at a step. Both kernels hold the same.
    let expected = neurons * 24 + (neurons + 1) * 4;
    assert_eq!(dense.memory(), expected);
    assert_eq!(lazy.memory(), expected);
    assert!(expected < 5 * 1024 * 1024);
}

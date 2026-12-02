//! Tests for per-neuron membrane time constants (`tau_membrane`) and
//! conductance-based shunting synapses (`conductance`).

mod common;

use common::network::{graph, network};
use drosophila_core::kernel::{Fly, GradedKind, Kernel, Model, Release};

#[test]
fn confluent_tau_membrane_equals_tau_synapse_dense_matches_lazy() {
    let g = graph(3, &[(0, 1, 120), (1, 2, -60)]);
    let net = network::<f64>(&g);
    let mut dense = Fly::new(net.clone(), Kernel::Dense, 0);
    let mut lazy = Fly::new(net, Kernel::Lazy, 0);
    for fly in [&mut dense, &mut lazy] {
        let mut release = Release::proposed();
        release.adapt = 40.0;
        fly.set_release(release).unwrap();
        fly.set_graded_kind(0, GradedKind::Tonic).unwrap();
        fly.set_graded_kind(1, GradedKind::Rectified).unwrap();
        // tau_membrane == tau_synapse == 5.0 ms (confluent eigenvalue)
        fly.set_tau_membrane(0, 5.0).unwrap();
        fly.set_tau_membrane(1, 5.0).unwrap();
        fly.set_tau_membrane(2, 100.0).unwrap();
        fly.set_current(0, 12.0).unwrap();
        fly.add_events(&[(100, 2), (500, 2)]).unwrap();
    }
    dense.advance(3000).unwrap();
    lazy.advance(3000).unwrap();
    for n in 0..3u32 {
        assert!((dense.voltage(n) - lazy.voltage(n)).abs() < 1e-10);
        assert!((dense.synaptic(n) - lazy.synaptic(n)).abs() < 1e-10);
        assert!((dense.adapt(n) - lazy.adapt(n)).abs() < 1e-10);
    }
}

#[test]
fn conductance_bounds_voltage_within_reversal_potentials_and_shunts_divisively() {
    // Neuron 0: strong excitatory graded driver.
    // Neuron 1: strong inhibitory graded driver.
    // Neuron 2: conductance-based graded neuron (e_exc = +44 mV, e_inh = -6 mV).
    // Neuron 3: additive graded neuron with identical inputs.
    let g = graph(4, &[(0, 2, 500), (1, 2, -500), (0, 3, 500), (1, 3, -500)]);
    let net = network::<f64>(&g);

    // 1. Extreme excitation alone stays strictly below e_exc = +44 mV.
    let mut fly = Fly::new(net.clone(), Kernel::Lazy, 0);
    for n in 0..4u32 {
        fly.set_graded_kind(n, GradedKind::Rectified).unwrap();
    }
    fly.set_conductance(2, 44.0, -6.0).unwrap();
    fly.set_current(0, 40.0).unwrap();
    fly.advance(3000).unwrap();
    let u_exc_only = fly.voltage(2) - Model::shiu().v_rest;
    assert!(
        u_exc_only > 30.0 && u_exc_only < 44.0,
        "conductance voltage must stay below e_exc (+44 mV), got {u_exc_only}"
    );
    let u_add_exc = fly.voltage(3) - Model::shiu().v_rest;
    assert!(u_add_exc > 100.0, "additive voltage is unbounded");

    // 2. Extreme inhibition alone stays strictly above e_inh = -6 mV.
    fly.reset();
    fly.set_current(0, 0.0).unwrap();
    fly.set_current(1, 40.0).unwrap();
    fly.advance(3000).unwrap();
    let u_inh_only = fly.voltage(2) - Model::shiu().v_rest;
    assert!(
        u_inh_only < -4.0 && u_inh_only > -6.0,
        "conductance voltage must stay above e_inh (-6 mV), got {u_inh_only}"
    );

    // 3. Equal opposing excitation + inhibition: additive cancels to 0 mV,
    //    whereas conductance-based shunting with |e_inh| < e_exc is pulled
    //    strongly toward e_inh (Groschner 2022 / Gruntman 2018 divisive shunt).
    fly.reset();
    fly.set_current(0, 20.0).unwrap();
    fly.set_current(1, 20.0).unwrap();
    fly.advance(3000).unwrap();
    let u_both_cond = fly.voltage(2) - Model::shiu().v_rest;
    let u_both_add = fly.voltage(3) - Model::shiu().v_rest;
    assert!(u_both_add.abs() < 1e-6);
    // Steady-state u_inf = (g_e - g_i) / G = 0 when g_e == g_i, but now test
    // asymmetric excitation > inhibition (2x excitation vs 1x inhibition):
    // additive sees +g, conductance is heavily shunted by g_i / 6!
    fly.reset();
    fly.set_current(0, 20.0).unwrap();
    fly.set_current(1, 10.0).unwrap();
    fly.advance(3000).unwrap();
    let u_shunted = fly.voltage(2) - Model::shiu().v_rest;
    let u_unshunted = {
        let mut f2 = Fly::new(net, Kernel::Lazy, 0);
        for n in 0..4u32 {
            f2.set_graded_kind(n, GradedKind::Rectified).unwrap();
        }
        f2.set_conductance(2, 44.0, -6.0).unwrap();
        f2.set_current(0, 20.0).unwrap();
        f2.advance(3000).unwrap();
        f2.voltage(2) - Model::shiu().v_rest
    };
    assert!(
        u_shunted < u_unshunted * 0.35 && u_both_cond.abs() < 1e-6,
        "inhibitory shunt should divisively suppress excitation: unshunted={u_unshunted}, shunted={u_shunted}"
    );
}

#[test]
fn equal_opposite_spikes_still_deliver_shunting_conductance() {
    // Neuron 0 (+100) and neuron 1 (-100) spike simultaneously onto neuron 2.
    let g = graph(3, &[(0, 2, 100), (1, 2, -100)]);
    let net = network::<f64>(&g);
    let mut dense = Fly::new(net.clone(), Kernel::Dense, 0);
    let mut lazy = Fly::new(net, Kernel::Lazy, 0);
    for fly in [&mut dense, &mut lazy] {
        fly.set_conductance(2, 44.0, -6.0).unwrap();
        fly.add_events(&[(10, 0), (10, 1)]).unwrap();
    }
    dense.advance(40).unwrap();
    lazy.advance(40).unwrap();
    let (ge_d, gi_d) = dense.conductances(2);
    let (ge_l, gi_l) = lazy.conductances(2);
    assert!(ge_d > 10.0 && (ge_d - gi_d).abs() < 1e-12);
    assert!((ge_d - ge_l).abs() < 1e-12 && (gi_d - gi_l).abs() < 1e-12);
    assert!(dense.synaptic(2).abs() < 1e-12);
}

#[test]
fn kinetics_and_conductance_checkpoints_round_trip_and_neutral_is_bit_identical() {
    let g = graph(4, &[(0, 1, -40), (1, 2, 80), (2, 3, 60)]);
    let net = network::<f64>(&g);

    // Neutrality: setting and clearing leaves checkpoint bit-identical to untouched fly.
    let plain = Fly::new(net.clone(), Kernel::Lazy, 7);
    let mut toggled = Fly::new(net.clone(), Kernel::Lazy, 7);
    toggled.set_tau_membrane(1, 100.0).unwrap();
    toggled
        .set_tau_membrane(1, Model::shiu().tau_membrane)
        .unwrap();
    toggled.set_conductance(2, 44.0, -6.0).unwrap();
    toggled.clear_conductance(2).unwrap();
    // Wait: touch() woke neuron 1 and 2 on `toggled`; after reset both are identical.
    toggled.reset();
    assert_eq!(plain.checkpoint(), toggled.checkpoint());

    // Round-trip mid-run with graded + adapt + custom tau_m + conductance.
    for kernel in [Kernel::Dense, Kernel::Lazy] {
        let mut fly = Fly::new(net.clone(), kernel, 42);
        let mut release = Release::proposed();
        release.adapt = 50.0;
        fly.set_release(release).unwrap();
        fly.set_graded_kind(0, GradedKind::Tonic).unwrap();
        fly.set_graded_kind(1, GradedKind::Rectified).unwrap();
        fly.set_graded_kind(2, GradedKind::Rectified).unwrap();
        fly.set_tau_membrane(1, 100.0).unwrap();
        fly.set_conductance(2, 44.0, -6.0).unwrap();
        fly.set_conductance(3, 44.0, -20.0).unwrap();
        fly.set_current(0, -15.0).unwrap();
        fly.advance(1500).unwrap();
        let saved = fly.checkpoint();

        let mut copy = Fly::new(net.clone(), kernel, 99);
        copy.restore(&saved).unwrap();
        assert_eq!(fly.state_hash(), copy.state_hash());

        fly.advance(1500).unwrap();
        copy.advance(1500).unwrap();
        assert_eq!(fly.state_hash(), copy.state_hash());
        for n in 0..4u32 {
            assert_eq!(fly.voltage(n).to_bits(), copy.voltage(n).to_bits());
            assert_eq!(fly.conductances(n), copy.conductances(n));
        }
    }
}

#[test]
fn per_neuron_release_adapt_sustained_vs_transient_and_checkpoints() {
    // Neuron 0 drives neuron 1 (sustained, adapt=0), neuron 2 (transient, adapt=50),
    // and neuron 3 (conductance-based, adapt=40).
    let g = graph(4, &[(0, 1, 60), (0, 2, 60), (0, 3, 60)]);
    let net = network::<f64>(&g);

    // 1. Global adapt = 0.0, selectively enabling adaptation on neurons 2 and 3.
    let mut dense = Fly::new(net.clone(), Kernel::Dense, 0);
    let mut lazy = Fly::new(net.clone(), Kernel::Lazy, 0);
    for fly in [&mut dense, &mut lazy] {
        for n in 0..4u32 {
            fly.set_graded_kind(n, GradedKind::Rectified).unwrap();
        }
        fly.set_tau_membrane(1, 100.0).unwrap();
        fly.set_release_adapt(2, 50.0).unwrap();
        fly.set_release_adapt(3, 40.0).unwrap();
        // Set tau_membrane AFTER set_release_adapt on neuron 2 to verify refresh.
        fly.set_tau_membrane(2, 35.0).unwrap();
        fly.set_conductance(3, 44.0, -6.0).unwrap();
        fly.set_current(0, 20.0).unwrap();
    }
    dense.advance(2500).unwrap();
    lazy.advance(2500).unwrap();
    for n in 0..4u32 {
        assert!((dense.voltage(n) - lazy.voltage(n)).abs() < 1e-10);
        assert!((dense.adapt(n) - lazy.adapt(n)).abs() < 1e-10);
    }
    // Sustained neuron 1 has adapt == 0, while adapting neurons 2 and 3 tracked their voltage.
    assert_eq!(dense.adapt(1), 0.0);
    assert!(dense.adapt(2) > 5.0);
    assert!(dense.adapt(3) > 5.0);

    // Checkpoint round-trip when global release_adapt == 0.0 and per-neuron > 0.0.
    let saved = lazy.checkpoint();
    let mut restored = Fly::new(net.clone(), Kernel::Lazy, 99);
    restored.restore(&saved).unwrap();
    assert_eq!(lazy.state_hash(), restored.state_hash());
    lazy.advance(1000).unwrap();
    restored.advance(1000).unwrap();
    assert_eq!(lazy.state_hash(), restored.state_hash());

    // 2. Neutrality: setting and restoring per-neuron release_adapt leaves checkpoint identical.
    let plain = Fly::new(net.clone(), Kernel::Lazy, 3);
    let mut toggled = Fly::new(net, Kernel::Lazy, 3);
    toggled.set_release_adapt(2, 50.0).unwrap();
    toggled.set_release_adapt(2, 0.0).unwrap();
    toggled.reset();
    assert_eq!(plain.checkpoint(), toggled.checkpoint());
}

#[test]
fn v_leak_additive_conductance_reset_and_checkpoints() {
    // 0 (tonic inhibitory sender) -> 1 (conductance, v_leak = 0) and 2 (conductance, v_leak = +30 mV)
    // 3 (additive graded, v_leak = +30 mV)
    let g = graph(4, &[(0, 1, -40), (0, 2, -40)]);
    let net = network::<f64>(&g);

    let mut dense = Fly::new(net.clone(), Kernel::Dense, 0);
    let mut lazy = Fly::new(net.clone(), Kernel::Lazy, 0);
    for fly in [&mut dense, &mut lazy] {
        for n in 0..4u32 {
            fly.set_graded_kind(n, GradedKind::Rectified).unwrap();
        }
        fly.set_graded_kind(0, GradedKind::Tonic).unwrap();
        fly.set_conductance(1, 44.0, -20.0).unwrap();
        fly.set_conductance(2, 44.0, -20.0).unwrap();
        fly.set_v_leak(2, 30.0).unwrap();
        fly.set_v_leak(3, 30.0).unwrap();
        // Temporarily cancel v_leak on neuron 3 with an opposite held current,
        // to confirm lazy never loses track of v_leak when current is cleared.
        fly.set_current(3, -30.0).unwrap();
    }
    dense.advance(1500).unwrap();
    lazy.advance(1500).unwrap();
    for n in 0..4u32 {
        assert!(
            (dense.voltage(n) - lazy.voltage(n)).abs() < 1e-10,
            "neuron {n} mismatch before clearing current"
        );
    }
    // Clear current on neuron 3: it must now drift to v_rest + 30 mV in BOTH Dense and Lazy.
    dense.clear_currents();
    lazy.clear_currents();
    dense.advance(3000).unwrap();
    lazy.advance(3000).unwrap();
    for n in 0..4u32 {
        assert!(
            (dense.voltage(n) - lazy.voltage(n)).abs() < 1e-10,
            "neuron {n} mismatch after clearing current"
        );
    }
    let v_rest = Model::shiu().v_rest;
    // Additive neuron 3 settles at v_rest + 30 mV.
    assert!((dense.voltage(3) - (v_rest + 30.0)).abs() < 1e-4);

    // Conductance equilibrium on neurons 1 (v_leak=0) and 2 (v_leak=+30):
    // u_inf = (v_leak - g_i) / (1 + g_i / 20.0)
    // Note: deflection from v_leak is (u_inf - v_leak) = -(v_leak + 20) * (g_i/20) / (1 + g_i/20),
    // which is exactly 50/20 = 2.5x larger for neuron 2 than neuron 1!
    let (_, gi1) = dense.conductances(1);
    let (_, gi2) = dense.conductances(2);
    assert!((gi1 - gi2).abs() < 1e-10 && gi1 > 0.5);
    let u1_expected = -gi1 / (1.0 + gi1 / 20.0);
    let u2_expected = (30.0 - gi2) / (1.0 + gi2 / 20.0);
    assert!((dense.voltage(1) - (v_rest + u1_expected)).abs() < 1e-4);
    assert!((dense.voltage(2) - (v_rest + u2_expected)).abs() < 1e-4);
    let defl1 = (dense.voltage(1) - v_rest).abs();
    let defl2 = (dense.voltage(2) - (v_rest + 30.0)).abs();
    assert!(
        ((defl2 / defl1) - 2.5).abs() < 1e-4,
        "expected 2.5x inhibitory deflection, got {}",
        defl2 / defl1
    );

    // reset() preserves v_leak and re-wakes driven neurons in Lazy.
    dense.reset();
    lazy.reset();
    assert_eq!(dense.v_leak(2), 30.0);
    assert_eq!(lazy.v_leak(2), 30.0);
    dense.advance(1000).unwrap();
    lazy.advance(1000).unwrap();
    for n in 0..4u32 {
        assert!((dense.voltage(n) - lazy.voltage(n)).abs() < 1e-10);
    }

    // Checkpoint round-trip mid-run.
    let saved = lazy.checkpoint();
    let mut restored = Fly::new(net.clone(), Kernel::Lazy, 99);
    restored.restore(&saved).unwrap();
    assert_eq!(lazy.state_hash(), restored.state_hash());
    assert_eq!(restored.v_leak(2), 30.0);
    lazy.advance(1000).unwrap();
    restored.advance(1000).unwrap();
    assert_eq!(lazy.state_hash(), restored.state_hash());

    // Neutrality: setting and restoring v_leak to 0.0 leaves checkpoint bit-identical.
    let plain = Fly::new(net.clone(), Kernel::Lazy, 5);
    let mut toggled = Fly::new(net, Kernel::Lazy, 5);
    toggled.set_v_leak(2, 30.0).unwrap();
    toggled.set_v_leak(2, 0.0).unwrap();
    toggled.reset();
    assert_eq!(plain.checkpoint(), toggled.checkpoint());
}

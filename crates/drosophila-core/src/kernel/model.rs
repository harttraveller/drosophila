//! The neuron model's constants, and the numbers the step derives from them.
//!
//! The model is the leaky integrate-and-fire network of Shiu et al. (2024). Each
//! neuron has a voltage `v` and a synaptic variable `g`, both in millivolts:
//!
//! ```text
//! dv/dt = (v_rest - v + g) / tau_membrane
//! dg/dt = -g / tau_synapse
//! ```
//!
//! A neuron fires when `v` is strictly above the threshold. It then returns to the
//! reset voltage with `g` at zero and is frozen for the refractory period, during
//! which neither variable changes and arriving input is dropped. A spike adds
//! `weight` millivolts per synaptic contact to the `g` of each target, `delay`
//! later.
//!
//! The kernel holds `u = v - v_rest` instead of `v`. The equations are linear, so
//! over one step of length `dt` the exact solution is
//!
//! ```text
//! u' = u a + g c        a = exp(-dt / tau_membrane)
//! g' = g b              b = exp(-dt / tau_synapse)
//!                       c = (a - b) tau_synapse / (tau_membrane - tau_synapse)
//! ```
//!
//! and over `n` steps without input it has the same form with `a` and `b` raised to
//! the power `n`.
//!
//! A neuron may also be given a held current `i`, in the millivolts it would settle
//! at: `dv/dt = (v_rest - v + g + i) / tau_membrane`. It is constant over a step,
//! so the exact step only gains a term: `u' = u a + g c + i (1 - a)`.

use super::KernelError;
use super::exact::exp;
use super::real::Real;

/// The constants of the neuron model. Times are in milliseconds and voltages in
/// millivolts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Model {
    /// The length of one step.
    pub dt: f64,
    /// The voltage a neuron settles at without input.
    pub v_rest: f64,
    /// The voltage a neuron is set to when it fires.
    pub v_reset: f64,
    /// A neuron fires when its voltage is strictly above this.
    pub v_threshold: f64,
    /// The time constant of the voltage.
    pub tau_membrane: f64,
    /// The time constant of the synaptic variable.
    pub tau_synapse: f64,
    /// How long a neuron is frozen after it fires.
    pub refractory: f64,
    /// How long a spike takes to reach its targets.
    pub delay: f64,
    /// What one synaptic contact adds to the target's synaptic variable.
    pub weight: f64,
    /// What one external input event adds to a neuron's voltage.
    pub input_weight: f64,
}

impl Model {
    /// The published constants of Shiu et al. at their step of 0.1 ms.
    pub fn shiu() -> Self {
        Self {
            dt: 0.1,
            v_rest: -52.0,
            v_reset: -52.0,
            v_threshold: -45.0,
            tau_membrane: 20.0,
            tau_synapse: 5.0,
            refractory: 2.2,
            delay: 1.8,
            weight: 0.275,
            input_weight: 0.275 * 250.0,
        }
    }

    /// The names of the constants, as [`Model::set`] takes them.
    pub const NAMES: [&'static str; 10] = [
        "dt",
        "v_rest",
        "v_reset",
        "v_threshold",
        "tau_membrane",
        "tau_synapse",
        "refractory",
        "delay",
        "weight",
        "input_weight",
    ];

    /// The unit of each constant, in the order of [`Model::NAMES`].
    pub const UNITS: [&'static str; 10] =
        ["ms", "mV", "mV", "mV", "ms", "ms", "ms", "ms", "mV", "mV"];

    /// What each constant is, in the order of [`Model::NAMES`].
    pub const ABOUT: [&'static str; 10] = [
        "the length of one step",
        "the voltage a neuron settles at without input",
        "the voltage a neuron is set to when it fires",
        "a neuron fires when its voltage is above this",
        "the time constant of the voltage",
        "the time constant of the synaptic variable",
        "how long a neuron is frozen after it fires",
        "how long a spike takes to reach its targets",
        "what one synaptic contact adds to the target's synaptic variable",
        "what one external input event adds to a neuron's voltage",
    ];

    /// One constant by its name. `None` if there is no constant of that name.
    pub fn get(&self, name: &str) -> Option<f64> {
        Some(match name {
            "dt" => self.dt,
            "v_rest" => self.v_rest,
            "v_reset" => self.v_reset,
            "v_threshold" => self.v_threshold,
            "tau_membrane" => self.tau_membrane,
            "tau_synapse" => self.tau_synapse,
            "refractory" => self.refractory,
            "delay" => self.delay,
            "weight" => self.weight,
            "input_weight" => self.input_weight,
            _ => return None,
        })
    }

    /// Sets one constant by its name. `None` if there is no constant of that
    /// name. Setting `weight` leaves `input_weight` as it is.
    pub fn set(&mut self, name: &str, value: f64) -> Option<()> {
        let field = match name {
            "dt" => &mut self.dt,
            "v_rest" => &mut self.v_rest,
            "v_reset" => &mut self.v_reset,
            "v_threshold" => &mut self.v_threshold,
            "tau_membrane" => &mut self.tau_membrane,
            "tau_synapse" => &mut self.tau_synapse,
            "refractory" => &mut self.refractory,
            "delay" => &mut self.delay,
            "weight" => &mut self.weight,
            "input_weight" => &mut self.input_weight,
            _ => return None,
        };
        *field = value;
        Some(())
    }

    /// The delay in whole steps, rounded to the nearest as Brian2 does.
    pub fn delay_steps(&self) -> u32 {
        (self.delay / self.dt).round() as u32
    }

    /// The number of steps from a spike to the neuron's next update. The neuron is
    /// frozen for one step fewer. Rounded down, with Brian2's allowance of a
    /// thousandth of a step for a period that is a whole number of steps.
    pub fn refractory_steps(&self) -> u32 {
        (self.refractory / self.dt + 1e-3).floor() as u32
    }

    /// The highest input rate a neuron can be given, in events per second: one
    /// event every step.
    pub fn max_rate(&self) -> f64 {
        1000.0 / self.dt
    }

    pub(crate) fn validate(&self) -> Result<(), KernelError> {
        let fail = |message: String| Err(KernelError::Model(message));
        let named = [
            ("dt", self.dt),
            ("v_rest", self.v_rest),
            ("v_reset", self.v_reset),
            ("v_threshold", self.v_threshold),
            ("tau_membrane", self.tau_membrane),
            ("tau_synapse", self.tau_synapse),
            ("refractory", self.refractory),
            ("delay", self.delay),
            ("weight", self.weight),
            ("input_weight", self.input_weight),
        ];
        if let Some((name, value)) = named.iter().find(|(_, value)| !value.is_finite()) {
            return fail(format!("{name} is {value}"));
        }
        for (name, value) in [
            ("dt", self.dt),
            ("tau_membrane", self.tau_membrane),
            ("tau_synapse", self.tau_synapse),
        ] {
            if value <= 0.0 {
                return fail(format!("{name} is {value}; it must be positive"));
            }
        }
        if self.tau_membrane == self.tau_synapse {
            return fail(
                "tau_membrane equals tau_synapse; the exact update needs them to differ".to_owned(),
            );
        }
        if self.refractory < 0.0 {
            return fail(format!("refractory is {}", self.refractory));
        }
        if self.v_reset > self.v_threshold {
            return fail("v_reset is above v_threshold, so a neuron would fire forever".to_owned());
        }
        if self.v_rest > self.v_threshold {
            return fail(
                "v_rest is above v_threshold, so every neuron would fire unprompted".to_owned(),
            );
        }
        let delay = self.delay / self.dt;
        if !(0.5..=4096.0).contains(&delay) {
            return fail(format!(
                "a delay of {} ms is {delay} steps; it must round to between 1 and 4096",
                self.delay
            ));
        }
        if self.refractory / self.dt > 1e6 {
            return fail(format!(
                "a refractory period of {} ms is too long",
                self.refractory
            ));
        }
        Ok(())
    }
}

/// The factors that carry a neuron's state over a number of steps without input:
/// `u' = u a + g c` and `g' = g b`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Decay<R> {
    pub(crate) a: R,
    pub(crate) b: R,
    pub(crate) c: R,
}

impl<R: Real> Decay<R> {
    pub(crate) fn over_tau(dt: f64, tau_membrane: f64, tau_synapse: f64, steps: u64) -> Self {
        // Always from the model's own constants in 64 bits, so the 32-bit kernel
        // rounds each factor once and the same way everywhere.
        let t = (steps as f64) * dt;
        let a = exp(-(steps as f64) * (dt / tau_membrane));
        let b = exp(-(steps as f64) * (dt / tau_synapse));
        let c = if steps == 0 {
            0.0
        } else {
            let z = t * (1.0 / tau_membrane - 1.0 / tau_synapse);
            if z.abs() < 1e-2 && (tau_membrane - tau_synapse).abs() < 1e-3 * tau_synapse {
                let series = 1.0
                    + z * (1.0 / 2.0
                        + z * (1.0 / 6.0
                            + z * (1.0 / 24.0
                                + z * (1.0 / 120.0
                                    + z * (1.0 / 720.0 + z * (1.0 / 5040.0 + z / 40320.0))))));
                (t / tau_membrane) * a * series
            } else {
                (a - b) * (tau_synapse / (tau_membrane - tau_synapse))
            }
        };
        Self {
            a: R::from_f64(a),
            b: R::from_f64(b),
            c: R::from_f64(c),
        }
    }

    fn over(model: &Model, steps: u64) -> Self {
        Self::over_tau(model.dt, model.tau_membrane, model.tau_synapse, steps)
    }

    /// The state `(u, g)` after these steps.
    #[inline]
    pub(crate) fn apply(&self, u: R, g: R) -> (R, R) {
        (u * self.a + g * self.c, g * self.b)
    }
}

/// How many gaps have their own entry in the table of decay factors.
pub(crate) const SHORT: usize = 1024;

/// Everything the step needs, derived once from a [`Model`] in the kernel's
/// floating-point type.
#[derive(Debug, Clone)]
pub(crate) struct Coefficients<R> {
    /// One step.
    pub(crate) step: Decay<R>,
    /// `v_threshold - v_rest`.
    pub(crate) threshold: R,
    /// `v_reset - v_rest`.
    pub(crate) reset: R,
    pub(crate) weight: R,
    pub(crate) input_weight: R,
    /// What one step adds to the voltage per millivolt of held current: `1 - a`.
    pub(crate) charge: R,
    pub(crate) delay: u32,
    pub(crate) refractory: u32,
    /// `short[n]` carries a state over `n` steps, for `n` below [`SHORT`].
    short: Vec<Decay<R>>,
    /// `long[k]` carries a state over `SHORT << k` steps.
    long: Vec<Decay<R>>,
}

impl<R: Real> Coefficients<R> {
    pub(crate) fn new(model: &Model) -> Result<Self, KernelError> {
        model.validate()?;
        Ok(Self {
            step: Decay::over(model, 1),
            threshold: R::from_f64(model.v_threshold - model.v_rest),
            reset: R::from_f64(model.v_reset - model.v_rest),
            weight: R::from_f64(model.weight),
            charge: R::from_f64(1.0 - exp(-(model.dt / model.tau_membrane))),
            input_weight: R::from_f64(model.input_weight),
            delay: model.delay_steps(),
            refractory: model.refractory_steps(),
            short: (0..SHORT as u64).map(|n| Decay::over(model, n)).collect(),
            long: (0..22)
                .map(|k| Decay::over(model, (SHORT as u64) << k))
                .collect(),
        })
    }

    /// The state `(u, g)` after `steps` steps without input, in closed form. No
    /// `exp` is evaluated: the factors come from tables built with the model.
    #[inline]
    pub(crate) fn decay(&self, u: R, g: R, steps: u32) -> (R, R) {
        match self.short.get(steps as usize) {
            Some(short) => short.apply(u, g),
            None => self.decay_long(u, g, steps),
        }
    }

    fn decay_long(&self, mut u: R, mut g: R, steps: u32) -> (R, R) {
        let mut blocks = steps as usize / SHORT;
        let mut k = 0;
        while blocks > 0 {
            if blocks & 1 == 1 {
                (u, g) = self.long[k].apply(u, g);
            }
            blocks >>= 1;
            k += 1;
        }
        self.short[steps as usize % SHORT].apply(u, g)
    }

    #[inline]
    pub(crate) fn decay_short(&self, steps: usize) -> &Decay<R> {
        &self.short[steps]
    }

    #[inline]
    pub(crate) fn decay_long_block(&self, bit: usize) -> &Decay<R> {
        &self.long[bit]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shiu_constants_give_the_published_step_counts() {
        let model = Model::shiu();
        assert_eq!(model.delay_steps(), 18);
        assert_eq!(model.refractory_steps(), 22);
        assert_eq!(model.input_weight, 68.75);
        assert_eq!(model.max_rate(), 10_000.0);
        let k = Coefficients::<f64>::new(&model).unwrap();
        assert_eq!((k.threshold, k.reset), (7.0, 0.0));
        // exp(-0.005) and exp(-0.02), correctly rounded.
        assert_eq!(k.step.a.to_bits(), 0x3FEF_D724_6927_D28B);
        assert_eq!(k.step.b.to_bits(), 0x3FEF_5DC9_9BAD_EC5B);
        assert!((k.step.c - (k.step.a - k.step.b) / 3.0).abs() < 1e-17);
    }

    #[test]
    fn a_half_millisecond_step_rounds_as_brian2_does() {
        let model = Model {
            dt: 0.5,
            ..Model::shiu()
        };
        assert_eq!(model.delay_steps(), 4); // 3.6 rounds up
        assert_eq!(model.refractory_steps(), 4); // 4.4 rounds down
    }

    #[test]
    fn refuses_models_the_update_cannot_run() {
        let broken = |change: fn(&mut Model)| {
            let mut model = Model::shiu();
            change(&mut model);
            matches!(Coefficients::<f32>::new(&model), Err(KernelError::Model(_)))
        };
        assert!(broken(|m| m.dt = 0.0));
        assert!(broken(|m| m.tau_synapse = 20.0));
        assert!(broken(|m| m.delay = 0.01));
        assert!(broken(|m| m.refractory = -1.0));
        assert!(broken(|m| m.v_reset = -40.0));
        assert!(broken(|m| m.v_rest = -44.0));
        assert!(broken(|m| m.weight = f64::NAN));
    }

    #[test]
    fn closed_form_decay_agrees_with_stepping() {
        let k = Coefficients::<f64>::new(&Model::shiu()).unwrap();
        for steps in [0u32, 1, 2, 17, 1023, 1024, 1025, 5000, 70_000] {
            let (mut u, mut g) = (3.0, -40.0);
            for _ in 0..steps {
                (u, g) = k.step.apply(u, g);
            }
            let (closed_u, closed_g) = k.decay(3.0, -40.0, steps);
            assert!(
                (closed_u - u).abs() < 1e-11,
                "{steps} steps: {closed_u} vs {u}"
            );
            assert!(
                (closed_g - g).abs() < 1e-11,
                "{steps} steps: {closed_g} vs {g}"
            );
        }
        assert_eq!(k.decay(3.0, -40.0, 0), (3.0, -40.0));
        assert_eq!(k.decay(0.0, 0.0, 123_456), (0.0, 0.0));
    }

    #[test]
    fn a_state_that_cannot_reach_threshold_never_does() {
        // The rule the lazy kernel sleeps by: with u and g both at or below the
        // threshold, u stays at or below it for every later step.
        let k = Coefficients::<f64>::new(&Model::shiu()).unwrap();
        for (u, g) in [
            (7.0, 7.0),
            (7.0, 0.0),
            (-30.0, 7.0),
            (0.0, 6.99),
            (7.0, -90.0),
        ] {
            let (mut u, mut g) = (u, g);
            for _ in 0..5_000 {
                (u, g) = k.step.apply(u, g);
                assert!(u <= k.threshold, "u rose to {u}");
            }
        }
    }
}

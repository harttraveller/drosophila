//! Random numbers as a pure function of (seed, stream, neuron, step).
//!
//! Nothing is drawn in sequence, so a value does not depend on what was drawn
//! before it, on how many threads run, or on which other flies exist. The generator
//! is written here and not taken from a crate, because a crate may change its
//! algorithm between versions and that would break every recorded run.
//!
//! One consequence to know about: the step is part of the key, so the same stimulus
//! started at another step is another realisation of it.

/// What a draw is for. Each purpose has its own stream, so two uses of the same
/// (neuron, step) never see the same number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Stream {
    /// Whether a neuron with an input rate receives an input event at a step.
    Input = 1,
    /// Shuffles that make a control graph out of a real one.
    Control = 2,
}

const GOLDEN: u64 = 0x9E37_79B9_7F4A_7C15;

/// The output function of SplitMix64: a bijection on 64 bits in which every input
/// bit affects every output bit.
pub(crate) fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// The part of a draw that does not change from step to step. Keep it for a neuron
/// that is drawn for at every step.
pub fn key(seed: u64, stream: Stream, neuron: u32) -> u64 {
    let stream = mix(seed ^ GOLDEN.wrapping_mul(u64::from(stream as u32)));
    mix(stream ^ u64::from(neuron).wrapping_mul(0xD6E8_FEB8_6659_FD93))
}

/// The draw for a key at a step: 64 uniformly distributed bits.
///
/// For one key this is the SplitMix64 sequence started at that key.
pub fn draw_keyed(key: u64, step: u64) -> u64 {
    mix(key.wrapping_add(GOLDEN.wrapping_mul(step.wrapping_add(1))))
}

/// 64 uniformly distributed bits for (seed, stream, neuron, step).
pub fn draw(seed: u64, stream: Stream, neuron: u32, step: u64) -> u64 {
    draw_keyed(key(seed, stream, neuron), step)
}

/// The largest value [`chance`] returns: a probability of exactly 1.
pub const CERTAIN: u64 = 1 << 32;

/// A probability as the number of 32-bit values below it, for [`happens`].
pub fn chance(probability: f64) -> u64 {
    (probability.clamp(0.0, 1.0) * CERTAIN as f64).round() as u64
}

/// Whether an event with the given [`chance`] happens for this draw.
pub fn happens(draw: u64, chance: u64) -> bool {
    (draw >> 32) < chance
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_draw_depends_on_every_part_of_its_key() {
        let base = draw(7, Stream::Input, 100, 5_000);
        assert_eq!(base, draw(7, Stream::Input, 100, 5_000));
        assert_ne!(base, draw(8, Stream::Input, 100, 5_000));
        assert_ne!(base, draw(7, Stream::Input, 101, 5_000));
        assert_ne!(base, draw(7, Stream::Input, 100, 5_001));
        assert_eq!(base, draw_keyed(key(7, Stream::Input, 100), 5_000));
    }

    /// Fixed values, so a change to the generator cannot pass unnoticed: it would
    /// change every seeded result.
    #[test]
    fn values_are_pinned() {
        assert_eq!(mix(0), 0);
        assert_eq!(mix(1), 0x5692_161D_100B_05E5);
        assert_eq!(draw(0, Stream::Input, 0, 0), 0x568A_9B0B_1A2C_05EC);
        assert_eq!(
            draw(42, Stream::Input, 166_699, 1_000_000),
            0x0485_70BA_6471_B1F1
        );
    }

    #[test]
    fn bits_are_balanced_along_every_axis() {
        // For each of the three axes, 20,000 consecutive draws: every bit is set
        // close to half the time and flips against its neighbour half the time.
        let axes: [fn(u64) -> u64; 3] = [
            |i| draw(i, Stream::Input, 3, 9),
            |i| draw(11, Stream::Input, i as u32, 9),
            |i| draw(11, Stream::Input, 3, i),
        ];
        const DRAWS: u64 = 20_000;
        for axis in axes {
            let mut ones = [0u32; 64];
            let mut flips = [0u32; 64];
            let mut previous = axis(0);
            for i in 1..=DRAWS {
                let value = axis(i);
                for bit in 0..64 {
                    ones[bit] += ((value >> bit) & 1) as u32;
                    flips[bit] += (((value ^ previous) >> bit) & 1) as u32;
                }
                previous = value;
            }
            // Five standard deviations of a fair coin over 20,000 trials is 354.
            for bit in 0..64 {
                assert!(ones[bit].abs_diff(10_000) < 354, "bit {bit} is biased");
                assert!(flips[bit].abs_diff(10_000) < 354, "bit {bit} is sticky");
            }
        }
    }

    #[test]
    fn neighbouring_neurons_and_steps_are_uncorrelated() {
        // The product of two centred uniform values averages to zero.
        const DRAWS: u64 = 200_000;
        let unit = |value: u64| (value >> 11) as f64 / (1u64 << 53) as f64 - 0.5;
        let mut by_neuron = 0.0;
        let mut by_step = 0.0;
        for i in 0..DRAWS {
            let here = unit(draw(5, Stream::Input, i as u32, i));
            by_neuron += here * unit(draw(5, Stream::Input, i as u32 + 1, i));
            by_step += here * unit(draw(5, Stream::Input, i as u32, i + 1));
        }
        // One standard deviation of the mean product is (1 / 12) / sqrt(DRAWS).
        let limit = 5.0 / 12.0 / (DRAWS as f64).sqrt();
        assert!((by_neuron / DRAWS as f64).abs() < limit);
        assert!((by_step / DRAWS as f64).abs() < limit);
    }

    #[test]
    fn events_happen_at_the_requested_rate() {
        assert_eq!(chance(0.0), 0);
        assert_eq!(chance(1.0), CERTAIN);
        assert_eq!(chance(2.0), CERTAIN);
        assert_eq!(chance(0.5), 1 << 31);
        assert!(happens(u64::MAX, CERTAIN), "a certain event always happens");
        assert!(!happens(0, 0), "an impossible event never happens");

        let odds = chance(0.015); // 150 Hz at a 0.1 ms step
        let hits = (0..1_000_000u64)
            .filter(|&step| happens(draw(1, Stream::Input, 17, step), odds))
            .count();
        // Expected 15,000 with a standard deviation of 122.
        assert!(hits.abs_diff(15_000) < 600, "{hits} events");
    }
}

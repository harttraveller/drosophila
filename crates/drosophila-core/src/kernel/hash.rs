//! A 64-bit hash of a fly's state, for telling whether two runs ended in the same
//! place. It is written here, not taken from the standard library, because the
//! library does not promise the same values from one release to the next.
//!
//! This is a fingerprint for tests and recordings, not a cryptographic hash.

use super::rng::mix;

/// Folds 64-bit words into a running hash. The order of the words matters.
pub(crate) struct StateHasher(u64);

impl StateHasher {
    pub(crate) fn new() -> Self {
        Self(0x6472_6F73_6F70_6869) // "drosophi"
    }

    pub(crate) fn word(&mut self, word: u64) {
        self.0 = mix(self.0 ^ word).wrapping_add(0x9E37_79B9_7F4A_7C15);
    }

    pub(crate) fn finish(&self) -> u64 {
        mix(self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hash(words: &[u64]) -> u64 {
        let mut hasher = StateHasher::new();
        for &word in words {
            hasher.word(word);
        }
        hasher.finish()
    }

    #[test]
    fn order_and_length_count() {
        assert_eq!(hash(&[1, 2, 3]), hash(&[1, 2, 3]));
        assert_ne!(hash(&[1, 2, 3]), hash(&[1, 3, 2]));
        assert_ne!(hash(&[1, 2, 3]), hash(&[1, 2, 3, 0]));
        assert_ne!(hash(&[]), hash(&[0]));
    }
}

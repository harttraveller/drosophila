//! Shared helpers: tiny RNG, FNV-1a state hash, argument parsing.
use rapier3d::prelude::*;
use std::collections::HashMap;

/// splitmix64: tiny, fixed, hand-written generator (no `rand`).
pub struct Rng(pub u64);

impl Rng {
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// Uniform in [0, 1), built from 24 random bits so it is exact in f32.
    pub fn unit(&mut self) -> f32 {
        ((self.next_u64() >> 40) as f32) / 16_777_216.0
    }
    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.unit()
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % (n as u64)) as usize
    }
}

pub struct Fnv(pub u64);

impl Fnv {
    pub fn new() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }
    pub fn bytes(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.0 ^= *b as u64;
            self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    pub fn f(&mut self, v: f32) {
        self.bytes(&v.to_bits().to_le_bytes());
    }
    pub fn u(&mut self, v: u64) {
        self.bytes(&v.to_le_bytes());
    }
}

/// FNV-1a over the raw bits of every body's translation, rotation, linear and angular
/// velocity (plus its sleep flag). Bodies are visited in handle-index order, or in
/// `user_data` order when `by_user_data` (needed to compare runs whose insertion order,
/// and therefore handles, differ).
pub fn state_hash(bodies: &RigidBodySet, by_user_data: bool) -> u64 {
    let mut keyed: Vec<(u64, RigidBodyHandle)> = bodies
        .iter()
        .map(|(h, rb)| {
            let key = if by_user_data {
                rb.user_data as u64
            } else {
                let (i, g) = h.into_raw_parts();
                ((i as u64) << 32) | g as u64
            };
            (key, h)
        })
        .collect();
    keyed.sort_by_key(|e| e.0);
    let mut h = Fnv::new();
    for (key, handle) in keyed {
        let rb = &bodies[handle];
        h.u(key);
        for c in rb.translation().to_array() {
            h.f(c);
        }
        for c in rb.rotation().to_array() {
            h.f(c);
        }
        for c in rb.linvel().to_array() {
            h.f(c);
        }
        for c in rb.angvel().to_array() {
            h.f(c);
        }
        h.u(rb.is_sleeping() as u64);
    }
    h.0
}

pub fn all_finite(bodies: &RigidBodySet) -> bool {
    bodies.iter().all(|(_, rb)| {
        rb.translation().is_finite()
            && rb.rotation().is_finite()
            && rb.linvel().is_finite()
            && rb.angvel().is_finite()
    })
}

pub fn snapshot_bytes(world: &PhysicsWorld) -> Vec<u8> {
    bincode::serialize(world).expect("snapshot serialization")
}

pub fn fnv_bytes(bytes: &[u8]) -> u64 {
    let mut h = Fnv::new();
    h.bytes(bytes);
    h.0
}

pub fn hex(v: u64) -> String {
    format!("{v:016x}")
}

/// `--key value` pairs (a bare `--flag` maps to "true").
pub struct Args(pub HashMap<String, String>);

impl Args {
    pub fn parse(args: &[String]) -> Self {
        let mut map = HashMap::new();
        let mut i = 0;
        while i < args.len() {
            let key = args[i].trim_start_matches("--").to_string();
            if i + 1 < args.len() && !args[i + 1].starts_with("--") {
                map.insert(key, args[i + 1].clone());
                i += 2;
            } else {
                map.insert(key, "true".to_string());
                i += 1;
            }
        }
        Self(map)
    }
    pub fn str(&self, key: &str, default: &str) -> String {
        self.0.get(key).cloned().unwrap_or_else(|| default.to_string())
    }
    pub fn usize(&self, key: &str, default: usize) -> usize {
        self.0.get(key).map(|v| v.parse().expect(key)).unwrap_or(default)
    }
    pub fn f64(&self, key: &str, default: f64) -> f64 {
        self.0.get(key).map(|v| v.parse().expect(key)).unwrap_or(default)
    }
    pub fn flag(&self, key: &str) -> bool {
        self.0.get(key).map(|v| v != "false" && v != "0").unwrap_or(false)
    }
    pub fn opt_usize(&self, key: &str) -> Option<usize> {
        self.0.get(key).map(|v| v.parse().expect(key))
    }
}

pub fn features() -> Vec<&'static str> {
    let mut f = Vec::new();
    if cfg!(feature = "enhanced-determinism") {
        f.push("enhanced-determinism");
    }
    if cfg!(feature = "parallel") {
        f.push("parallel");
    }
    if cfg!(feature = "simd8") {
        f.push("simd8");
    }
    f
}

/// Sets the number of worker threads when built with `parallel`; a no-op otherwise.
pub fn set_threads(world: &mut PhysicsWorld, threads: usize) {
    #[cfg(feature = "parallel")]
    {
        world
            .configure_thread_pool(threads)
            .expect("thread pool");
    }
    #[cfg(not(feature = "parallel"))]
    {
        let _ = (world, threads);
    }
}

/// Writes one hex hash per line (line number = step, 0-based: state after step N+1).
pub fn write_trace(path: &str, hashes: &[u64]) {
    let mut s = String::with_capacity(hashes.len() * 17);
    for h in hashes {
        s.push_str(&hex(*h));
        s.push('\n');
    }
    std::fs::write(path, s).expect("write trace");
}

pub fn first_divergence(a: &[u64], b: &[u64]) -> Option<usize> {
    a.iter().zip(b.iter()).position(|(x, y)| x != y).or_else(|| {
        if a.len() != b.len() {
            Some(a.len().min(b.len()))
        } else {
            None
        }
    })
}

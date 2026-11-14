//! Many flies over one shared network, advanced together.
//!
//! Each fly's state is private and the network is read-only, so flies never
//! interact here and a fly's result cannot depend on the others or on how many
//! threads are used. Parallelism is one thread per fly: no project that tried
//! found a gain from splitting one brain across threads.

use std::sync::Arc;
use std::thread;

use super::KernelError;
use super::brain::Brain;
use super::fly::{Fly, Kernel, Network};
use super::real::Real;

/// Advances every brain by `steps`, on up to `threads` threads (0 means one per
/// available core). Returns one result per brain, in order.
///
/// Brains are split into contiguous runs, one per thread. A brain that stops with
/// an error does not stop the others.
pub fn advance_all<B: Brain>(
    brains: &mut [B],
    steps: u64,
    threads: usize,
) -> Vec<Result<(), KernelError>> {
    let available = thread::available_parallelism().map_or(1, usize::from);
    let threads = if threads == 0 { available } else { threads }.min(brains.len());
    if threads <= 1 {
        return brains
            .iter_mut()
            .map(|brain| brain.advance(steps))
            .collect();
    }
    let run = brains.len().div_ceil(threads);
    thread::scope(|scope| {
        let workers: Vec<_> = brains
            .chunks_mut(run)
            .map(|chunk| {
                scope.spawn(move || {
                    chunk
                        .iter_mut()
                        .map(|brain| brain.advance(steps))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|worker| worker.join().expect("a fly's thread panicked"))
            .collect()
    })
}

/// A set of flies on one network.
#[derive(Debug, Clone)]
pub struct Population<R: Real> {
    net: Arc<Network<R>>,
    kernel: Kernel,
    flies: Vec<Fly<R>>,
}

impl<R: Real> Population<R> {
    /// One fly per seed, each at rest at step 0. A fly's seed is its own: it is
    /// never derived from the fly's position in the population.
    pub fn new(net: Arc<Network<R>>, kernel: Kernel, seeds: &[u64]) -> Self {
        let flies = seeds
            .iter()
            .map(|&seed| Fly::new(Arc::clone(&net), kernel, seed))
            .collect();
        Self { net, kernel, flies }
    }

    pub fn network(&self) -> &Arc<Network<R>> {
        &self.net
    }

    pub fn kernel(&self) -> Kernel {
        self.kernel
    }

    pub fn len(&self) -> usize {
        self.flies.len()
    }

    pub fn is_empty(&self) -> bool {
        self.flies.is_empty()
    }

    pub fn flies(&self) -> &[Fly<R>] {
        &self.flies
    }

    pub fn flies_mut(&mut self) -> &mut [Fly<R>] {
        &mut self.flies
    }

    pub fn fly(&self, index: usize) -> Option<&Fly<R>> {
        self.flies.get(index)
    }

    pub fn fly_mut(&mut self, index: usize) -> Option<&mut Fly<R>> {
        self.flies.get_mut(index)
    }

    /// Adds a fly at rest and returns its index.
    pub fn add(&mut self, seed: u64) -> usize {
        self.flies
            .push(Fly::new(Arc::clone(&self.net), self.kernel, seed));
        self.flies.len() - 1
    }

    /// Copies one fly's whole state into others: voltages, spikes in transit, step,
    /// input and per-fly changes. Each target keeps its own seed, so the copies
    /// part ways as soon as random input arrives. This is how one warmed-up brain
    /// becomes many.
    ///
    /// # Panics
    ///
    /// Panics if an index is out of range.
    pub fn copy_state(&mut self, from: usize, to: &[usize]) {
        let checkpoint = self.flies[from].checkpoint();
        for &index in to {
            let seed = self.flies[index].seed();
            self.flies[index]
                .restore(&checkpoint)
                .expect("a checkpoint fits another fly of the same population");
            self.flies[index].set_seed(seed);
        }
    }

    /// Advances every fly by `steps`, on up to `threads` threads (0 means one per
    /// available core). Returns one result per fly.
    pub fn advance(&mut self, steps: u64, threads: usize) -> Vec<Result<(), KernelError>> {
        advance_all(&mut self.flies, steps, threads)
    }
}

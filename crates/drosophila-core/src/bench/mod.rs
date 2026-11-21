//! The experiment bench: experiments on the fly as data.
//!
//! The aim is that testing a hypothesis about the fly is a small file and a
//! few seconds, and that nothing about any one hypothesis is built into the
//! tools. Three things make that up.
//!
//! - A [`Variant`] says how one arm of an experiment differs from the graph
//!   file and the published model: constants, signs, connections, a control
//!   condition, neurons silenced or held active. A preset is a variant.
//! - An [`Experiment`] says what is done to the fly, what is read, which
//!   variants are compared and what is expected of each. [`Bench::run`] gives
//!   a [`Report`].
//! - A [`Screen`] takes one experiment and many candidates, silences or drives
//!   each candidate in turn, and ranks them by what changes.
//!
//! A report can keep the first run of each arm tick by tick, and in a world as
//! a recording, so that the arms can be played back side by side.

mod experiment;
mod film;
mod screen;
mod variant;

use std::sync::Mutex;

pub use experiment::{
    Arm, Bench, Expectation, Experiment, Keep, Outcome, Protocol, Relation, Report, Step, Summary,
    Trace, Watch,
};
pub use film::{Film, Frame, Mark, Pose};
pub use screen::{Candidates, Screen, ScreenReport, ScreenRow, between};
pub use variant::{EdgeRule, EdgeTable, Gain, HarnessEdit, Hold, SignRule, Variant};

/// Does a job for each item, on as many threads as the machine has, and returns
/// the results in the order of the items.
pub(crate) fn parallel<J: Sync, T: Send>(jobs: &[J], work: impl Fn(&J) -> T + Sync) -> Vec<T> {
    let threads = std::thread::available_parallelism()
        .map_or(1, usize::from)
        .min(jobs.len());
    let queue = Mutex::new((0..jobs.len()).rev().collect::<Vec<usize>>());
    let done = Mutex::new(Vec::with_capacity(jobs.len()));
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                loop {
                    let Some(index) = queue.lock().expect("no job panics").pop() else {
                        break;
                    };
                    let result = work(&jobs[index]);
                    done.lock().expect("no job panics").push((index, result));
                }
            });
        }
    });
    let mut done = done.into_inner().expect("no job panics");
    done.sort_by_key(|(index, _)| *index);
    done.into_iter().map(|(_, result)| result).collect()
}

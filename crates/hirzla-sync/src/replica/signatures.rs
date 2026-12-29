//! Step 3 of § 6 on several processors. Opening a vault checks the hybrid signature of every
//! operation kept (ADR 0032): nearly all the time of the opening goes there, and each check
//! only depends on its own operation.
//!
//! The work is shared, not the decision: every signature is still checked, once, and the
//! replica applies the answers in the order of the operations, as one thread would.

use std::num::NonZero;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;

use hirzla_vault::model::{DeviceCert, OpId};

use super::Decoded;
use crate::op::verify_signature;

/// Below this many operations, starting threads costs more than it saves.
const MIN_SHARED: usize = 16;
/// Most threads used, the calling one included.
const MAX_THREADS: usize = 8;

/// An operation whose author signature is not checked yet.
pub(super) struct Job {
    pub(super) id: OpId,
    pub(super) decoded: Arc<Decoded>,
    /// Certificates to try, in order, each with the identifier of its member key.
    pub(super) candidates: Vec<(DeviceCert, [u8; 48])>,
}

impl Job {
    /// Rank of the first certificate that verifies the signature.
    fn check(&self) -> Option<usize> {
        self.candidates
            .iter()
            .position(|(cert, _)| verify_signature(&self.decoded.op, cert))
    }
}

/// For each job, in order, the rank of the first certificate that verifies its signature.
pub(super) fn check_all(jobs: &[Job]) -> Vec<Option<usize>> {
    let threads = if jobs.len() < MIN_SHARED {
        1
    } else {
        thread::available_parallelism().map_or(1, NonZero::get)
    };
    check_with(jobs, threads.min(MAX_THREADS))
}

fn check_with(jobs: &[Job], threads: usize) -> Vec<Option<usize>> {
    // Each thread takes the next job when it is done with one: a slow processor (efficiency
    // cores) never holds a share of its own that the others wait for.
    let next = AtomicUsize::new(0);
    let work = || {
        let mut done = Vec::new();
        loop {
            let i = next.fetch_add(1, Ordering::Relaxed);
            let Some(job) = jobs.get(i) else {
                return done;
            };
            done.push((i, job.check()));
        }
    };
    let mut answers: Vec<Option<Option<usize>>> = vec![None; jobs.len()];
    thread::scope(|scope| {
        // A thread the system refuses is only one less: the calling thread takes every job
        // left.
        let helpers: Vec<_> = (1..threads)
            .map_while(|_| thread::Builder::new().spawn_scoped(scope, work).ok())
            .collect();
        let mut done = work();
        for h in helpers {
            done.extend(h.join().unwrap_or_default());
        }
        for (i, answer) in done {
            if let Some(slot) = answers.get_mut(i) {
                *slot = Some(answer);
            }
        }
    });
    // An answer lost with its thread is computed here: never assumed.
    jobs.iter()
        .zip(answers)
        .map(|(job, answer)| answer.unwrap_or_else(|| job.check()))
        .collect()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use crate::control::ControlBody;
    use crate::testing::TestMember;
    use crate::tests::support::{password_edit, World};
    use hirzla_vault::secret::SecretType;

    /// Good, forged and unknown signatures, with the right certificate at various ranks.
    fn jobs() -> (Vec<Job>, Vec<Option<usize>>) {
        let mut w = World::new(&[]);
        for i in 0..24 {
            w.replicas[0]
                .put_secret(
                    None,
                    SecretType::Password,
                    password_edit(&format!("s{i}"), "p"),
                )
                .unwrap();
        }
        let r = &w.replicas[0];
        let good = r.device.cert().clone();
        let other = TestMember::new().device().cert().clone();
        let mut jobs = Vec::new();
        let mut expected = Vec::new();
        for (n, (id, d)) in r.decoded.iter().enumerate() {
            let d = d.as_ref().unwrap();
            let mut decoded = Decoded {
                op: d.op.clone(),
                control: None::<ControlBody>,
            };
            let (certs, answer) = match n % 4 {
                0 => (vec![good.clone()], Some(0)),
                1 => (vec![other.clone(), good.clone()], Some(1)),
                2 => (vec![other.clone()], None),
                _ => {
                    let last = decoded.op.sig.len() - 1;
                    decoded.op.sig[last] ^= 1;
                    (vec![good.clone()], None)
                }
            };
            jobs.push(Job {
                id: *id,
                decoded: Arc::new(decoded),
                candidates: certs.into_iter().map(|c| (c, [0; 48])).collect(),
            });
            expected.push(answer);
        }
        (jobs, expected)
    }

    #[test]
    fn any_number_of_threads_gives_the_same_answers() {
        let (jobs, expected) = jobs();
        assert!(jobs.len() >= MIN_SHARED);
        for threads in [1, 2, 3, 8, 64] {
            assert_eq!(check_with(&jobs, threads), expected, "{threads} threads");
        }
        assert_eq!(check_all(&jobs), expected);
        assert_eq!(check_all(&jobs[..3]), expected[..3]);
        assert!(check_all(&[]).is_empty());
    }
}

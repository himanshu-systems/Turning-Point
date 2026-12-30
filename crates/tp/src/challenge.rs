//! Failures nobody chose, sealed before anything runs. The digest of each is published first; what it is comes out
//! only after the diagnosis was written down, and anybody can check that it is what was sealed.

use serde::Serialize;

use crate::record::{Cause, Status};
use crate::scenarios::{ALL, Kind};
use crate::task::Rng;

pub struct Seal {
    pub kind: Kind,
    pub seed: u64,
    salt: u64,
}

impl Seal {
    /// So many failures of different kinds. The kinds come from the kernel's randomness and not from the seeds, which
    /// the journals show from the start.
    pub fn draw(rounds: usize) -> Vec<Self> {
        let mut kinds: Vec<Kind> = ALL.iter().copied().cycle().take(rounds.next_multiple_of(ALL.len())).collect();
        kinds.chunks_mut(ALL.len()).for_each(|once| Rng::new(Rng::fresh_seed()).shuffle(once));
        kinds.into_iter().take(rounds).map(|kind| Self { kind, seed: Rng::fresh_seed(), salt: Rng::fresh_seed() }).collect()
    }

    pub fn opened(&self) -> String {
        format!("{} seed {:#018x} salt {:016x}", self.kind.name(), self.seed, self.salt)
    }

    pub fn digest(&self) -> String {
        tp_contract::sha256(self.opened().as_bytes())
    }
}

/// One round, after its seal was opened.
#[derive(Clone, Debug, Serialize)]
pub struct Round {
    pub run: String,
    pub sealed: String,
    pub opened: String,
    pub planted: String,
    pub found: Option<Cause>,
    pub status: Option<Status>,
    pub headline: String,
    pub right: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_seal_says_nothing_until_it_is_opened_and_then_cannot_be_changed() {
        let all = ALL.len();
        let seals = Seal::draw(all + 3);
        let kinds: std::collections::HashSet<&str> = seals[..all].iter().map(|s| s.kind.name()).collect();
        assert_eq!((seals.len(), kinds.len()), (all + 3, all), "every kind comes once before one comes twice");
        for pair in seals.windows(2) {
            let other = Seal { kind: pair[1].kind, ..pair[0] };
            assert_eq!(pair[0].digest().len(), 64);
            assert_eq!(pair[0].digest() == other.digest(), pair[0].kind == other.kind);
        }
    }
}

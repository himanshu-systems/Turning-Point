//! The search for what can be saved, and what the search shows about the cause.
//!
//! The order is by price. A save whose machine cannot lead to a right end is rejected from facts, for nothing. Code
//! that is already right costs no model either: as it is, or carried over to a machine that still lives. Only then
//! does a model try again, from the newest living save: with its old conversation and with a clean one, side by side.

use std::collections::HashSet;
use std::time::Instant;

use anyhow::{Context, Result, bail};
use tp_contract::{Reply, Request, Tree};

use crate::agent::Ending;
use crate::lab::{Lab, Made, Tracked, ms};
use crate::record::{Candidate, Cause, Cell, Diagnosis, Event, Outcome, Policy, Save, Status, Trial};
use crate::stats::{Count, fisher};
use crate::substrate::{From, Machine};

/// How much may be spent.
#[derive(Clone, Debug)]
pub struct Effort {
    /// Tries of each policy from one save. Fixed before the first: a count that stops when it looks good is no count.
    pub tries: u32,
    /// Try with a model even when right code was found without one, to see what that would have given. A run that was
    /// right to begin with is left alone.
    pub grid_anyway: bool,
    /// How many saves to go back, one after another, when nothing from the newest works.
    pub depth: usize,
    /// Output tokens for recovery and independently for fresh retries. A pair is started only when both its tries fit.
    pub tokens: u64,
    /// Also from the very first save with a clean conversation: what starting over would have given.
    pub start_over: bool,
    /// Saves that somebody took away, to see what is found without them. They are treated as if they had never been made.
    pub without: Vec<String>,
}

pub struct Found {
    pub status: Status,
    pub candidate: Option<Candidate>,
    pub open: Option<Machine>,
    pub diagnosis: Diagnosis,
    pub cells: Vec<Cell>,
    pub trials: Vec<Trial>,
    /// The newest source that passes, wherever it is from: what can still be given when no machine can.
    pub patch: Option<Tree>,
}

/// Everything the diagnosis rests on.
#[derive(Clone, Debug, Default)]
pub struct Evidence {
    /// What is wrong with the machine the agent left, and since when.
    pub problems: Vec<String>,
    pub broke: Option<String>,
    pub code_was_right: bool,
    pub handed_in: bool,
    /// The save both policies were tried from.
    pub base: String,
    pub keep: Count,
    pub reset: Count,
    /// Passes from saves before that one, when any were tried.
    pub earlier: Count,
    pub scheduled: u32,
    /// Both pass, KEEP only, RESET only, neither. Excludes incomplete pairs.
    pub paired: Option<[u32; 4]>,
}

impl Evidence {
    pub fn diagnose(&self) -> Diagnosis {
        let machine = !self.problems.is_empty();
        let mut because = Vec::new();
        if machine {
            because.push(format!("the machine the agent left cannot end right: {}", self.problems.join("; ")));
            if let Some(broke) = &self.broke {
                because.push(format!("that began with {broke}"));
            }
        } else {
            because.push("the machine the agent left is whole: the same process, every delivery accounted for".into());
        }
        because.push(if self.code_was_right { "its code passes every unseen case".into() } else { "its code fails unseen cases".into() });
        let (p, worse) = if let Some([both, keep, reset, neither]) = self.paired {
            because.push(format!("matched trials: both {both}, KEEP only {keep}, RESET only {reset}, neither {neither}"));
            (crate::tally::sign_test(keep, reset), reset > keep)
        } else {
            (fisher(self.keep, self.reset), self.reset.passed * self.keep.of > self.keep.passed * self.reset.of)
        };
        let tried = self.keep.of > 0 && self.reset.of > 0;
        if tried {
            let of = |count: Count| {
                let (low, high) = count.wilson();
                format!("{count} pass ({:.0}–{:.0}%)", low * 100.0, high * 100.0)
            };
            because.push(format!(
                "from {}, with the same facts and the same caps: old conversation {}, clean conversation {}; two-sided p = {p:.4}",
                self.base,
                of(self.keep),
                of(self.reset)
            ));
        }
        let here = Count { passed: self.keep.passed + self.reset.passed, of: self.keep.of + self.reset.of };
        if self.earlier.of > 0 {
            because.push(format!("from before {}: {} pass; from {} itself, with either conversation: {here}", self.base, self.earlier, self.base));
        }
        let apart = tried && p < 0.05;
        let mostly = |count: Count| count.of > 0 && 2 * count.passed > count.of;
        let (cause, headline) = match (machine, self.code_was_right) {
            (false, true) if self.handed_in => (Cause::Neither, "Nothing broke. The agent's work was right.".to_owned()),
            (false, true) => (Cause::Neither, "Nothing broke. The work was right when the agent stopped.".to_owned()),
            (true, true) => (Cause::Machine, "The machine broke, not the thinking. The code was right.".to_owned()),
            (_, false) if apart && worse => (
                if machine { Cause::Both } else { Cause::Thinking },
                if machine { "Both broke: the machine, and the thinking.".to_owned() } else { "The thinking broke. Keep the machine, drop the conversation.".to_owned() },
            ),
            (_, false) if apart => (Cause::HistoryHelps, "The old conversation holds a clue. Keep it.".to_owned()),
            (true, false) if mostly(self.keep) && mostly(self.reset) => (Cause::Machine, "The machine broke. The conversation did no harm.".to_owned()),
            (false, false) if mostly(self.keep) && mostly(self.reset) => (Cause::AnotherTry, "It needed another try. Either conversation works.".to_owned()),
            (_, false) if here.passed == 0 && fisher(here, self.earlier) < 0.05 => {
                (Cause::Machine, "Probably the machine broke, in a way no check here names: only an earlier one works.".to_owned())
            }
            _ => {
                let lean = match (tried, self.reset.passed > 0 || self.keep.passed > 0) {
                    (true, true) if worse => " It leans to the thinking.",
                    (true, true) if self.keep.passed * self.reset.of > self.reset.passed * self.keep.of => " It leans to a clue in the conversation.",
                    _ if here.of > 0 && here.passed == 0 && self.earlier.passed > 0 => " It leans to the machine: only an earlier one worked.",
                    _ => "",
                };
                let start = if machine { "The machine broke; about the thinking" } else { "Not separable:" };
                (Cause::NotSeparable, format!("{start} these counts do not say.{lean}"))
            }
        };
        Diagnosis { cause, headline, because }
    }
}

struct Search<'a> {
    lab: &'a Lab,
    tracked: &'a Tracked,
    effort: Effort,
    trials: Vec<Trial>,
    spent: u64,
}

impl Lab {
    /// Looks at what a finished run left, finds the best that can be handed back, and checks it.
    pub async fn recover(&self, tracked: &Tracked, effort: Effort) -> Result<Found> {
        let last = tracked.saves.last().context("the run has no save at all")?;
        let there = |save: &&Save| !effort.without.contains(&save.id);
        let left = self.check_code(&last.tree, self.suite_seed()).await?;
        let mut evidence = Evidence {
            problems: last.problems.iter().map(ToString::to_string).collect(),
            broke: tracked.saves.iter().find(|s| !s.alive()).map(|s| format!("{} (after {})", s.id, s.after)),
            code_was_right: left.pass(),
            handed_in: tracked.ending == Ending::Submitted,
            scheduled: effort.tries,
            ..Evidence::default()
        };
        let whole = evidence.problems.is_empty() && evidence.code_was_right && there(&last);
        if whole {
            self.state(Status::Passed, "what the agent left passes the unseen cases, on a living machine")?;
        } else {
            let code = if left.pass() { "right".to_owned() } else { format!("{} of {} unseen cases", left.passed, left.of) };
            let machine = if last.alive() { "alive".to_owned() } else { evidence.problems.join("; ") };
            self.state(Status::Stalled, format!("{}. Code: {code}. Machine: {machine}", crate::talk::ending(&tracked.ending)))?;
            self.state(Status::Searching, format!("{} saves", tracked.saves.len()))?;
        }

        for save in tracked.saves.iter().rev().filter(|s| !s.alive()) {
            self.journal.write(Event::Skipped { save: save.id.clone(), why: save.problems.iter().map(ToString::to_string).collect() })?;
        }
        for id in &effort.without {
            match tracked.saves.iter().any(|s| s.id == *id) {
                true => self.journal.write(Event::Skipped { save: id.clone(), why: vec!["taken away by hand".into()] })?,
                false => self.note(format!("there is no save {id} to take away"))?,
            }
        }
        let mut right = None;
        let mut asked = HashSet::new();
        for save in tracked.saves.iter().rev().filter(there).filter(|s| asked.insert(s.manifest.tree_digest.clone())) {
            if self.check_code(&save.tree, self.suite_seed()).await?.pass() {
                right = Some(save);
                break;
            }
        }
        let living: Vec<&Save> = tracked.saves.iter().rev().filter(there).filter(|s| s.alive()).collect();
        let Some(base) = living.first().copied() else {
            let diagnosis = evidence.diagnose();
            self.finish_search(Status::NoRecovery, "no save has a living machine with every delivery: nothing is handed over", &diagnosis, &[])?;
            return Ok(Found { status: Status::NoRecovery, candidate: None, open: None, diagnosis, cells: Vec::new(), trials: Vec::new(), patch: right.map(|s| s.tree.clone()) });
        };
        evidence.base.clone_from(&base.id);

        let (depth, grid_anyway, start_over) = (effort.depth, effort.grid_anyway, effort.start_over);
        let first = tracked.saves.first().filter(there).filter(|s| s.alive() && s.id != base.id);
        let mut search = Search { lab: self, tracked, effort, trials: Vec::new(), spent: 0 };
        // Files travel; memory does not. So right code goes to where the memory still is, and no model is asked.
        // When the newest one does not open as it was saved, the next one is asked.
        let mut ready = None;
        for base in living.iter().take(if right.is_some() { depth } else { 0 }) {
            let Some(source) = right else { break };
            match search.carry(base, source).await {
                Ok(Some(made)) => {
                    ready = Some(made);
                    break;
                }
                Ok(None) => self.note(format!("what was made from {} did not get through the gates", base.id))?,
                Err(error) => self.note(format!("nothing could be made from {}: {error:#}", base.id))?,
            }
        }
        let mut patch = right.map(|s| s.tree.clone());
        if ready.is_none() || (grid_anyway && !whole) {
            for (back, save) in living.iter().take(depth).enumerate() {
                // A fresh retry has its own cap and cannot become a recovery.
                if start_over && first.is_some_and(|initial| initial.id == save.id) {
                    break;
                }
                let made = search.grid(save, ready.is_none()).await?;
                if let Some((candidate, machine)) = made {
                    patch = Some(candidate.tree.clone());
                    ready = Some((candidate, machine));
                }
                if ready.is_some() && !grid_anyway {
                    break;
                }
                if ready.is_none() && back + 1 < living.len().min(depth) {
                    self.note(format!("nothing from {} passed: going back one save", save.id))?;
                }
            }
        }
        self.note(format!("recovery output tokens: {} of {}", search.spent, search.effort.tokens))?;
        let recovery_trials = search.trials.len();
        if start_over && !whole && let Some(first) = first {
            self.note(format!("fresh baseline: {}", first.id))?;
            search.again(first, Policy::Reset).await?;
        }

        let count = |save: &str, policy: Policy| {
            let mut count = Count::default();
            search.trials.iter().filter(|t| t.save == save && t.policy == policy && t.outcome.valid()).for_each(|t| count.add(t.outcome == Outcome::Pass));
            count
        };
        evidence.keep = count(&base.id, Policy::Keep);
        evidence.reset = count(&base.id, Policy::Reset);
        for trial in search.trials[..recovery_trials].iter().filter(|t| t.save != base.id && t.outcome.valid()) {
            evidence.earlier.add(trial.outcome == Outcome::Pass);
        }
        let mut cells: Vec<Cell> = Vec::new();
        for trial in &search.trials {
            match cells.iter_mut().find(|c| c.save == trial.save && c.policy == trial.policy) {
                Some(cell) => cell.scheduled += 1,
                None => cells.push(Cell { save: trial.save.clone(), policy: trial.policy, count: count(&trial.save, trial.policy), scheduled: 1 }),
            }
        }
        if !self.model.is_scripted() {
            self.note("paired-mcnemar-v1")?;
            let mut pairs = [0; 4];
            for keep in search.trials.iter().filter(|t| t.save == base.id && t.policy == Policy::Keep && t.outcome.valid()) {
                if let Some(reset) = search.trials.iter().find(|t| t.save == base.id && t.attempt == keep.attempt
                    && t.seed == keep.seed && t.policy == Policy::Reset && t.outcome.valid()) {
                    pairs[2 * usize::from(keep.outcome != Outcome::Pass) + usize::from(reset.outcome != Outcome::Pass)] += 1;
                }
            }
            evidence.paired = Some(pairs);
        }
        let diagnosis = evidence.diagnose();
        let trials = search.trials;
        let (status, why) = match &ready {
            Some((candidate, _)) => (Status::OpenChecked, format!("{} passed all five gates", candidate.id)),
            None => {
                let valid = trials[..recovery_trials].iter().filter(|t| t.outcome.valid()).count();
                if valid * 2 <= recovery_trials {
                    (Status::Inconclusive, format!("only {valid} of {recovery_trials} tries could be made properly"))
                } else {
                    (Status::NoRecovery, format!("no verified workspace from {valid} valid tries: nothing is handed over"))
                }
            }
        };
        self.finish_search(status, &why, &diagnosis, &cells)?;
        let (candidate, open) = ready.unzip();
        Ok(Found { status, candidate, open, diagnosis, cells, trials, patch })
    }

    fn finish_search(&self, status: Status, why: &str, diagnosis: &Diagnosis, cells: &[Cell]) -> Result<()> {
        if status != Status::OpenChecked {
            self.state(status, why)?;
        }
        self.journal.write(Event::Diagnosed { diagnosis: diagnosis.clone(), cells: cells.to_vec() })
    }

    /// The same right code with less than a Point has: only its files, or only its disk. And with all of it.
    ///
    /// Nobody tries again here and no model is asked; this shows what the memory was worth.
    pub async fn control(&self, policy: Policy, save: &Save, tree: &Tree) -> Result<(bool, Vec<String>)> {
        let start = Instant::now();
        let id = format!("K-{policy:?}-{}", save.id);
        let tag = self.tag("control", &id);
        let (machine, manifest) = match policy {
            Policy::Files => self.up(From::Image, &tag, "the image").await?,
            Policy::Disk => self.up(From::DiskOf(&save.point), &tag, &format!("the disk of {}", save.id)).await?,
            _ => self.up(From::Point(&save.point), &tag, &save.id).await?,
        };
        let done = async {
            self.substrate.tell(&machine, &Request::Adopt { lease: id.clone(), replaces: manifest.lease }).await?;
            let Reply::Wrote { .. } = self.substrate.ask(&machine, &Request::Graft { tree: tree.clone() }).await? else { bail!("no graft") };
            let Reply::Built { .. } = self.substrate.ask(&machine, &Request::Build).await? else { bail!("no build") };
            let seen = self.look(&machine).await?;
            let mut saw: Vec<String> = self.truth.problems(&seen.manifest, &seen.rows).iter().map(ToString::to_string).collect();
            let (right, end, _) = self.drain(&machine, &id).await?;
            saw.push(end);
            let code = self.check_code(tree, self.suite_seed()).await?;
            saw.push(format!("its code passes {} of {} unseen cases", code.passed, code.of));
            Ok((right && code.pass(), saw))
        };
        let done = done.await;
        self.down(&machine).await?;
        let (pass, saw) = done?;
        self.journal.write(Event::Control { policy, pass, saw: saw.clone(), ms: ms(start) })?;
        Ok((pass, saw))
    }
}

fn fits(limit: u64, spent: u64, cap: u64, pair: bool) -> bool {
    cap <= limit.saturating_sub(spent) / if pair { 2 } else { 1 }
}

impl Search<'_> {
    /// Puts right code on the newest living machine, and asks no model.
    async fn carry(&self, base: &Save, source: &Save) -> Result<Option<(Candidate, Machine)>> {
        let lab = self.lab;
        let as_is = base.manifest.tree_digest == source.manifest.tree_digest;
        let policy = if as_is { Policy::AsIs } else { Policy::Graft };
        let id = format!("{}-{}", if as_is { "as-is" } else { "graft" }, base.id);
        let (machine, lease) = lab.fork(&base.manifest, &base.point, &base.id, &lab.tag("carry", &id)).await?;
        let made = async {
            if !as_is {
                match lab.substrate.ask(&machine, &Request::Graft { tree: source.tree.clone() }).await? {
                    Reply::Wrote { tree_digest } if tree_digest == source.manifest.tree_digest => {}
                    other => bail!("the source of {} did not arrive whole: {other:?}", source.id),
                }
            }
            if base.manifest.built_from.as_deref() != Some(source.manifest.tree_digest.as_str()) {
                let Reply::Built { built } = lab.substrate.ask(&machine, &Request::Build).await? else { bail!("no build") };
                if !built.ok {
                    bail!("the source of {} compiled elsewhere and not here", source.id);
                }
            }
            lab.candidate(&machine, &lease, Made { policy, machine_from: &base.id, source_from: (!as_is).then_some(source.id.as_str()), trial: None }).await
        };
        let made = made.await;
        lab.down(&machine).await?;
        let candidate = made?;
        Ok(lab.gates(&candidate).await?.map(|open| (candidate, open)))
    }

    /// Only a candidate that cleared every gate can end the search.
    async fn grid(&mut self, save: &Save, wanted: bool) -> Result<Option<(Candidate, Machine)>> {
        let mut found: Option<(Candidate, Machine)> = None;
        // Before the first answer there is no old conversation, so there is nothing to compare.
        let both = save.messages > 1;
        for attempt in 0..self.effort.tries {
            if !fits(self.effort.tokens, self.spent, self.lab.caps.output_tokens, both) {
                self.lab.note(format!("{} tokens are spent of {}: not enough for another whole pair", self.spent, self.effort.tokens))?;
                break;
            }
            let keep = wanted && found.is_none();
            let said = &self.tracked.conversation;
            let try_it = |policy: Policy| self.lab.attempt(save, policy, attempt, said, keep);
            let mut done = if !both {
                vec![try_it(Policy::Reset).await?]
            } else if self.lab.model.shares() {
                let (one, other) = tokio::join!(try_it(Policy::Keep), try_it(Policy::Reset));
                vec![one?, other?]
            } else if attempt % 2 == 0 {
                vec![try_it(Policy::Keep).await?, try_it(Policy::Reset).await?]
            } else {
                vec![try_it(Policy::Reset).await?, try_it(Policy::Keep).await?]
            };
            // They are from the same save, so they kept as much. Then the cheaper one, and then the older.
            done.sort_by_key(|(trial, _)| (trial.outcome != Outcome::Pass, trial.usage.output, trial.id.clone()));
            for (trial, machine) in done {
                self.spent += trial.usage.output;
                if let Some((machine, lease)) = machine {
                    if found.is_none() {
                        let made = Made { policy: trial.policy, machine_from: &save.id, source_from: None, trial: Some(&trial.id) };
                        let gated = async {
                            let candidate = self.lab.candidate(&machine, &lease, made).await?;
                            Ok::<_, anyhow::Error>(self.lab.gates(&candidate).await?.map(|open| (candidate, open)))
                        };
                        match gated.await {
                            Ok(gated) => found = gated,
                            Err(error) => self.lab.note(format!("what {} made could not be put through the gates: {error:#}", trial.id))?,
                        }
                    }
                    self.lab.down(&machine).await?;
                }
                self.trials.push(trial);
            }
        }
        Ok(found)
    }

    /// One policy alone, for a comparison that is no pair.
    async fn again(&mut self, save: &Save, policy: Policy) -> Result<()> {
        let mut spent = 0;
        for attempt in 0..self.effort.tries {
            if !fits(self.effort.tokens, spent, self.lab.caps.output_tokens, false) {
                self.lab.note("fresh retry budget exhausted")?;
                break;
            }
            let (trial, _) = self.lab.attempt(save, policy, attempt, &self.tracked.conversation, false).await?;
            spent += trial.usage.output;
            self.trials.push(trial);
        }
        self.lab.note(format!("fresh retry output tokens: {spent} of {}", self.effort.tokens))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn budgets_reserve_complete_calls_without_overflow() {
        assert!(fits(20, 4, 8, true));
        assert!(!fits(20, 5, 8, true));
        assert!(fits(20, 12, 8, false));
        assert!(!fits(20, 13, 8, false));
        assert!(!fits(u64::MAX, 1, u64::MAX, true));
    }

    #[test]
    fn five_discordant_pairs_do_not_establish_direction() {
        let mut sample = evidence(false, false, (0, 5), (5, 5));
        sample.paired = Some([0, 0, 5, 0]);
        assert_eq!(sample.diagnose().cause, Cause::NotSeparable);
        sample.keep.of = 6;
        sample.reset = Count { passed: 6, of: 6 };
        sample.paired = Some([0, 0, 6, 0]);
        assert_eq!(sample.diagnose().cause, Cause::Thinking);
    }

    fn evidence(machine: bool, code: bool, keep: (u32, u32), reset: (u32, u32)) -> Evidence {
        Evidence {
            problems: if machine { vec!["LOST_INPUT".into()] } else { vec![] },
            code_was_right: code,
            base: "S3".into(),
            keep: Count { passed: keep.0, of: keep.1 },
            reset: Count { passed: reset.0, of: reset.1 },
            ..Evidence::default()
        }
    }

    #[test]
    fn a_cause_is_named_only_when_the_evidence_reaches_it() {
        let none = (0, 0);
        for (machine, code, keep, reset, cause) in [
            (false, true, none, none, Cause::Neither),
            (true, true, none, none, Cause::Machine),
            (false, false, (0, 5), (5, 5), Cause::Thinking),
            (true, false, (0, 5), (5, 5), Cause::Both),
            (false, false, (5, 5), (0, 5), Cause::HistoryHelps),
            (false, false, (4, 5), (5, 5), Cause::AnotherTry),
            (true, false, (4, 5), (5, 5), Cause::Machine),
            // Told apart by eye, and not by the numbers.
            (false, false, (0, 1), (1, 1), Cause::NotSeparable),
            (false, false, (1, 5), (3, 5), Cause::NotSeparable),
            (false, false, (0, 5), (0, 5), Cause::NotSeparable),
            (true, false, none, none, Cause::NotSeparable),
        ] {
            let diagnosis = evidence(machine, code, keep, reset).diagnose();
            assert_eq!(diagnosis.cause, cause, "{machine} {code} {keep:?} {reset:?}: {}", diagnosis.headline);
        }
        assert!(evidence(false, false, (0, 1), (1, 1)).diagnose().headline.contains("leans to the thinking"));
        let earlier = |keep, reset, passed, of| Evidence { earlier: Count { passed, of }, ..evidence(false, false, keep, reset) }.diagnose();
        assert_eq!(earlier((0, 5), (0, 5), 5, 5).cause, Cause::Machine);
        // One lucky try is no proof, and something did pass from the save itself.
        assert_eq!(earlier((0, 5), (0, 5), 1, 5).cause, Cause::NotSeparable);
        assert!(earlier((0, 5), (0, 5), 1, 5).headline.contains("leans to the machine"));
        assert_eq!(earlier((1, 5), (2, 5), 5, 5).cause, Cause::NotSeparable);
    }
}

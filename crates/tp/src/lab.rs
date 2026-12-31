//! One run: its machines, its saves, its tries, and the checks that decide.

use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Instant;

use anyhow::{Context, Result, bail};
use tokio::sync::Mutex;
use tp_contract::{Decision, Manifest, Reply, Request, Row, Tree, digest, tree_digest};

use crate::agent::{Agent, Caps, Ending, Facts, Message, Unwatched, Watcher, brief, paired, whole};
use crate::model::{Model, Usage};
use crate::record::{Candidate, CodeCheck, Event, Gate, Journal, Outcome, Policy, Save, Status, Trial};
use crate::substrate::{From, Machine, Point, Substrate, Tag};
use crate::task::{self, PREFIX, Problem, Truth, Unseen};

pub struct Lab {
    pub substrate: Substrate,
    pub journal: Journal,
    pub model: Model,
    pub run: String,
    pub seed: u64,
    pub caps: Caps,
    pub truth: Truth,
    pub source: Machine,
    trials: AtomicU32,
    /// A machine of its own, never touched by an agent's session, in which every source tree is judged once.
    bench: Mutex<Option<Machine>>,
    checked: Mutex<HashMap<(String, String), CodeCheck>>,
    /// Points of which two copies were not what was saved, and what differed.
    unsound: Mutex<HashMap<String, String>>,
    #[cfg(test)]
    pub(crate) reject_save: Option<String>,
}

/// How a copy differs from what was saved.
struct Unlike(String);

/// What a run is about, beside its machines.
pub struct Plan {
    pub run: String,
    pub scenario: String,
    pub planted: Option<String>,
    pub seed: u64,
    pub caps: Caps,
    /// How many deliveries come in. The first four are handled before the agent comes, and the others wait in the
    /// intake's memory.
    pub deliveries: usize,
}

pub const SOURCE_LEASE: &str = "source";

/// What a machine holds, read by the host.
pub struct Seen {
    pub manifest: Manifest,
    pub rows: Vec<Row>,
    pub tree: Tree,
}

impl Lab {
    /// Makes the machine the agent will work in: the intake with its one-shot batch, the first four deliveries
    /// handled, eight waiting in memory.
    pub async fn open(substrate: Substrate, model: Model, directory: &Path, plan: Plan, quiet: bool) -> Result<Self> {
        let journal = Journal::create(directory, quiet)?;
        let tag = Tag { run: plan.run.clone(), role: "source".into(), trial: "source".into() };
        journal.write(Event::Intent { asks: "a new machine from the image".into(), tag: tag.clone() })?;
        let start = Instant::now();
        let (source, _) = substrate.start(From::Image, &tag).await?;
        journal.write(Event::Up { machine: source.clone(), role: "source".into(), from: "image".into(), ms: ms(start) })?;

        let (batch, deliveries) = Truth::deliveries(plan.seed, plan.deliveries);
        let lease = SOURCE_LEASE.to_owned();
        substrate.tell(&source, &Request::Adopt { lease: lease.clone(), replaces: None }).await?;
        substrate.tell(&source, &Request::Load { batch: batch.clone(), deliveries: deliveries.clone() }).await?;
        let Reply::Built { built } = substrate.ask(&source, &Request::Build).await? else { bail!("no build") };
        if !built.ok {
            bail!("the starting program does not compile: {}", built.output);
        }
        substrate.tell(&source, &Request::Unpark { lease: lease.clone() }).await?;
        let before = PREFIX.min(deliveries.len());
        match substrate.ask(&source, &Request::Step { lease, n: u32::try_from(before)? }).await? {
            Reply::Stepped { rows, .. } if rows.len() == before => {}
            other => bail!("the first deliveries were not handled: {other:?}"),
        }
        let manifest = substrate.probe(&source).await?;
        let truth = Truth {
            expected: task::expected(&batch, &deliveries),
            batch,
            deliveries,
            service_nonce: manifest.service_nonce,
            protected_digest: manifest.protected_digest,
        };
        journal.write(Event::Begun {
            run: plan.run.clone(),
            mode: substrate.mode(),
            substrate: substrate.version().await?,
            scenario: plan.scenario,
            planted: plan.planted,
            model: model.describe().await,
            scripted: model.is_scripted(),
            seed: plan.seed,
            caps: plan.caps,
            truth: Box::new(truth.clone()),
            tp: env!("CARGO_PKG_VERSION").into(),
            image: substrate.image(),
            task: Some(crate::agent::task_digest()),
        })?;
        Ok(Self {
            substrate,
            journal,
            model,
            run: plan.run,
            seed: plan.seed,
            caps: plan.caps,
            truth,
            source,
            trials: AtomicU32::new(1),
            bench: Mutex::new(None),
            checked: Mutex::new(HashMap::new()),
            unsound: Mutex::new(HashMap::new()),
            #[cfg(test)]
            reject_save: None,
        })
    }

    pub fn state(&self, to: Status, why: impl Into<String>) -> Result<()> {
        self.journal.write(Event::State { to, why: why.into() })
    }

    pub fn note(&self, text: impl Into<String>) -> Result<()> {
        self.journal.write(Event::Note { text: text.into() })
    }

    pub fn tag(&self, role: &str, trial: &str) -> Tag {
        Tag { run: self.run.clone(), role: role.into(), trial: trial.into() }
    }

    // ---- machines ------------------------------------------------------------------------------------------------

    /// Another machine, written down before it is asked for and after it is there.
    pub async fn up(&self, from: From<'_>, tag: &Tag, about: &str) -> Result<(Machine, Manifest)> {
        self.journal.write(Event::Intent { asks: format!("a machine from {about}"), tag: tag.clone() })?;
        let start = Instant::now();
        let (machine, manifest) = self.substrate.start(from, tag).await?;
        self.journal.write(Event::Up { machine: machine.clone(), role: tag.role.clone(), from: about.into(), ms: ms(start) })?;
        Ok((machine, manifest))
    }

    /// A living copy, proven to be one. One that is not what was saved is thrown away and made once more, to tell a
    /// bad copy from a bad point; when that one is wrong too, the point is not used again.
    pub async fn fork(&self, of: &Manifest, point: &Point, about: &str, tag: &Tag) -> Result<(Machine, String)> {
        if let Some(why) = self.unsound.lock().await.get(&point.id) {
            bail!("{about} is not used: {why}");
        }
        let Unlike(first) = match self.copy(of, point, about, tag).await? {
            Ok(copy) => return Ok(copy),
            Err(unlike) => unlike,
        };
        self.note(format!("a copy of {about} is thrown away and made once more: {first}"))?;
        let again = Tag { trial: format!("{}-again", tag.trial), ..tag.clone() };
        let Unlike(second) = match self.copy(of, point, about, &again).await? {
            Ok(copy) => return Ok(copy),
            Err(unlike) => unlike,
        };
        let why = format!("two copies of it are not what was saved: {second}");
        self.journal.write(Event::Quarantined { point: point.clone(), why: why.clone() })?;
        self.unsound.lock().await.insert(point.id.clone(), why.clone());
        bail!("{about}: {why}");
    }

    /// One copy: every fact that has to survive did, the parent's lease did not, and Virtax's hooks left their marks
    /// in its memory. What differs is told apart from a machine that does not answer, which says nothing of the point.
    async fn copy(&self, of: &Manifest, point: &Point, about: &str, tag: &Tag) -> Result<Result<(Machine, String), Unlike>> {
        let (machine, _) = self.up(From::Point(point), tag, about).await?;
        let checked = async {
            // The hook takes the parent's lease away. It is waited for, because one that came late would take ours.
            let hooked = |manifest: &Manifest| manifest.hooks.after_start_from_point > of.hooks.after_start_from_point;
            if self.substrate.spoils() {
                self.substrate.tell(&machine, &Request::Restart).await?;
            }
            let manifest = self.substrate.until(&machine, 15, "to be told that it is a copy", hooked).await?;
            let differs = manifest.differs_from(of);
            if !differs.is_empty() {
                return Ok(Err(Unlike(differs.join("; "))));
            }
            if manifest.hooks.before_capture != of.hooks.before_capture + 1 {
                bail!("the before-capture hook left no mark: the intake was not held for this point");
            }
            let lease = tag.trial.clone();
            if let Some(lease) = &manifest.lease {
                bail!("the copy still has its parent's lease, {lease}");
            }
            self.substrate.tell(&machine, &Request::Adopt { lease: lease.clone(), replaces: None }).await?;
            Ok(Ok(lease))
        };
        match checked.await {
            Ok(Ok(lease)) => Ok(Ok((machine, lease))),
            other => {
                self.down(&machine).await?;
                other.map(|unlike| unlike.map(|lease| (machine, lease)))
            }
        }
    }

    pub async fn down(&self, machine: &Machine) -> Result<()> {
        self.substrate.remove(machine).await?;
        self.journal.write(Event::Gone { machine: machine.id.clone() })
    }

    pub async fn look(&self, machine: &Machine) -> Result<Seen> {
        let manifest = self.substrate.probe(machine).await?;
        let Reply::Ledger { rows } = self.substrate.ask(machine, &Request::Ledger).await? else { bail!("no ledger") };
        let Reply::Tree { tree } = self.substrate.ask(machine, &Request::Tree).await? else { bail!("no tree") };
        if digest(&rows) != manifest.ledger_digest || tree_digest(&tree) != manifest.tree_digest {
            bail!("{} changed while it was read", machine.id);
        }
        Ok(Seen { manifest, rows, tree })
    }

    // ---- saves ---------------------------------------------------------------------------------------------------

    /// Saves the machine together with the conversation that belongs to it.
    ///
    /// The order matters: park, read, write down the intent, capture, read again. A point is used only when both
    /// readings agree and the conversation ends where no answer is due.
    pub async fn save(&self, id: &str, machine: &Machine, lease: &str, conversation: &[Message], after: &str) -> Result<Option<Save>> {
        whole(conversation)?;
        self.substrate.tell(machine, &Request::Park { lease: lease.to_owned() }).await?;
        let before = self.look(machine).await?;
        let tag = self.tag("save", id);
        self.journal.write(Event::Intent { asks: format!("a point of {}", machine.id), tag: tag.clone() })?;
        let captured = self.substrate.capture(machine, &tag).await?;
        let later = self.substrate.probe(machine).await?;
        let differs = later.differs_from(&before.manifest);
        if !differs.is_empty() || !later.parked {
            self.journal.write(Event::Quarantined { point: captured.point, why: format!("the machine changed around it: {}", differs.join("; ")) })?;
            self.substrate.tell(machine, &Request::Unpark { lease: lease.to_owned() }).await?;
            return Ok(None);
        }
        let save = Save {
            id: id.to_owned(),
            after: after.to_owned(),
            point: captured.point,
            kept_ms: captured.kept_ms,
            problems: self.truth.problems(&before.manifest, &before.rows),
            manifest: before.manifest,
            tree: before.tree,
            messages: conversation.len(),
            history: digest(conversation),
        };
        self.journal.write(Event::Saved { save: Box::new(save.clone()) })?;
        self.substrate.tell(machine, &Request::Unpark { lease: lease.to_owned() }).await?;
        Ok(Some(save))
    }

    /// The agent's own run, saved after every action that changed something.
    pub async fn track(&self, model: &Model, late: bool) -> Result<Tracked> {
        self.state(Status::Tracking, "the agent starts")?;
        let facts = Facts::of(&self.substrate, &self.source).await?;
        let base = facts.manifest.tree_digest.clone();
        let mut conversation = vec![Message::User { text: brief(&facts, self.caps, false) }];
        self.journal.write(Event::Said { trial: "run".into(), message: conversation[0].clone(), usage: Usage::default(), ms: 0 })?;
        let mut saver = Saver { lab: self, saves: Vec::new() };
        if !late {
            saver.settled(&conversation, "nothing yet").await?;
        }
        let agent = Agent {
            substrate: &self.substrate,
            journal: &self.journal,
            model,
            machine: &self.source,
            lease: SOURCE_LEASE,
            trial: "run",
            seed: self.seed,
            caps: self.caps,
            base,
        };
        let worked = if late {
            agent.work(&mut conversation, &mut Late(&mut saver, false)).await?
        } else {
            agent.work(&mut conversation, &mut saver).await?
        };
        Ok(Tracked { saves: saver.saves, conversation, ending: worked.ending, usage: worked.usage })
    }

    // ---- judging -------------------------------------------------------------------------------------------------

    /// What unseen cases say about a source tree. It depends on nothing but the tree, so it is asked once per tree,
    /// however many saves share it, and never in a machine that an agent worked in.
    pub async fn check_code(&self, tree: &Tree, suite_seed: u64) -> Result<CodeCheck> {
        let suite = task::unseen(suite_seed);
        let key = (tree_digest(tree), task::suite_digest(&suite));
        if let Some(known) = self.checked.lock().await.get(&key) {
            return Ok(known.clone());
        }
        let mut bench = self.bench.lock().await;
        if bench.is_none() {
            *bench = Some(self.up(From::Image, &self.tag("bench", "bench"), "the image").await?.0);
        }
        let machine = bench.as_ref().expect("made above");
        let start = Instant::now();
        match self.substrate.ask(machine, &Request::Graft { tree: tree.clone() }).await? {
            Reply::Wrote { tree_digest } if tree_digest == key.0 => {}
            Reply::Wrote { .. } => bail!("the bench holds another tree than it was given: a README was changed"),
            other => bail!("the bench did not take the tree: {other:?}"),
        }
        let check = self.examine(machine, &key.0, &suite).await?;
        self.journal.write(Event::Checked { check: check.clone(), ms: ms(start) })?;
        self.checked.lock().await.insert(key, check.clone());
        Ok(check)
    }

    /// Builds what is there from source and puts the questions to it. The answers are compared here, on the host.
    async fn examine(&self, machine: &Machine, tree: &str, suite: &[Unseen]) -> Result<CodeCheck> {
        let Reply::Built { built } = self.substrate.ask(machine, &Request::Build).await? else { bail!("no build") };
        let mut check = CodeCheck {
            tree: tree.to_owned(),
            suite: task::suite_digest(suite),
            built: built.ok,
            passed: 0,
            of: u32::try_from(suite.len())?,
            failed: Vec::new(),
        };
        if !built.ok {
            return Ok(check);
        }
        let cases = suite.iter().map(|unseen| unseen.case.clone()).collect();
        let Reply::Answers { answers } = self.substrate.ask(machine, &Request::Cases { cases }).await? else { bail!("no answers") };
        if answers.len() != suite.len() {
            bail!("{} answers to {} questions", answers.len(), suite.len());
        }
        for (unseen, answer) in suite.iter().zip(answers) {
            if answer == unseen.expected {
                check.passed += 1;
            } else {
                check.failed.push(format!("{}: {answer}, not {}", unseen.case.name, unseen.expected));
            }
        }
        Ok(check)
    }

    /// Finishes the batch in a machine that nobody needs afterwards, and compares every row.
    pub async fn drain(&self, machine: &Machine, lease: &str) -> Result<(bool, String, Vec<Row>)> {
        self.substrate.tell(machine, &Request::Unpark { lease: lease.to_owned() }).await?;
        match self.substrate.ask(machine, &Request::Step { lease: lease.to_owned(), n: 100 }).await? {
            Reply::Stepped { .. } => {}
            Reply::Refused { why } => return Ok((false, why, Vec::new())),
            other => bail!("a step was answered with {other:?}"),
        }
        let seen = self.look(machine).await?;
        let (right, saw) = judge(&self.truth, &seen);
        Ok((right, saw, seen.rows))
    }

    pub fn suite_seed(&self) -> u64 {
        self.seed
    }

    pub fn next_trial(&self) -> String {
        format!("T{:02}", self.trials.fetch_add(1, Ordering::Relaxed))
    }

    /// One try with a model from one save. Its machine is a copy of that save's; the original is never touched.
    ///
    /// Answers what came of it, and the machine when it passed and `keep` asked for it.
    pub async fn attempt(&self, save: &Save, policy: Policy, attempt: u32, conversation: &[Message], keep: bool) -> Result<(Trial, Option<(Machine, String)>)> {
        let id = self.next_trial();
        let start = Instant::now();
        // The same number for both policies of a pair, and never one that a machine made up (#2980).
        let seed = task::Rng::new(self.seed ^ (u64::from(attempt) << 32) ^ digest_number(&save.id)).draw();
        let mut trial = Trial {
            id: id.clone(),
            save: save.id.clone(),
            policy,
            attempt,
            seed,
            outcome: Outcome::InfraError,
            why: Vec::new(),
            ending: None,
            usage: Usage::default(),
            turns: 0,
            ms: 0,
            tree: None,
        };
        let done = self.try_it(save, policy, conversation, keep, &mut trial).await;
        let left = match done {
            Ok(left) => left,
            Err(error) => {
                trial.outcome = Outcome::InfraError;
                trial.why.push(format!("{error:#}"));
                None
            }
        };
        trial.ms = ms(start);
        self.journal.write(Event::TrialEnded { trial: Box::new(trial.clone()) })?;
        Ok((trial, left))
    }

    async fn try_it(&self, save: &Save, policy: Policy, conversation: &[Message], keep: bool, trial: &mut Trial) -> Result<Option<(Machine, String)>> {
        if !save.alive() {
            trial.outcome = Outcome::InvalidState;
            trial.why = save.problems.iter().map(ToString::to_string).collect();
            return Ok(None);
        }
        // Before anything is spent: is this the conversation of this machine?
        let history = match paired(save, conversation) {
            Ok(history) => history,
            Err(error) => {
                trial.outcome = Outcome::InvalidState;
                trial.why.push(format!("{error:#}"));
                return Ok(None);
            }
        };
        let (machine, lease) = self.fork(&save.manifest, &save.point, &save.id, &self.tag("trial", &trial.id)).await?;
        let worked = self.work_and_judge(&machine, &lease, policy, history, trial).await;
        let passed = matches!(worked, Ok(())) && trial.outcome == Outcome::Pass;
        if passed && keep {
            return Ok(Some((machine, lease)));
        }
        if passed {
            let drained = self.drain(&machine, &lease).await;
            self.down(&machine).await?;
            let (right, saw, _) = drained?;
            if !right {
                trial.outcome = Outcome::TaskFail;
                trial.why.push(saw);
            }
            return Ok(None);
        }
        self.down(&machine).await?;
        worked.map(|()| None)
    }

    async fn work_and_judge(&self, machine: &Machine, lease: &str, policy: Policy, history: &[Message], trial: &mut Trial) -> Result<()> {
        self.substrate.tell(machine, &Request::Unpark { lease: lease.to_owned() }).await?;
        let facts = Facts::of(&self.substrate, machine).await?;
        // Known when the search began, and told to both policies alike: that it fails, and not where.
        let rejected = !self.check_code(&facts.tree, self.suite_seed()).await?.pass();
        let said = Message::User { text: brief(&facts, self.caps, rejected) };
        self.journal.write(Event::Said { trial: trial.id.clone(), message: said.clone(), usage: Usage::default(), ms: 0 })?;
        let mut conversation = if policy == Policy::Keep { history.to_vec() } else { Vec::new() };
        conversation.push(said);
        let agent = Agent {
            substrate: &self.substrate,
            journal: &self.journal,
            model: &self.model,
            machine,
            lease,
            trial: &trial.id,
            seed: trial.seed,
            caps: self.caps,
            base: facts.manifest.tree_digest.clone(),
        };
        let worked = agent.work(&mut conversation, &mut Unwatched).await?;
        trial.usage = worked.usage;
        trial.turns = worked.turns;
        trial.ending = Some(worked.ending.clone());
        self.substrate.tell(machine, &Request::Park { lease: lease.to_owned() }).await?;
        let (outcome, why, tree) = self.judge_work(machine, &worked.ending).await?;
        trial.outcome = outcome;
        trial.why = why;
        trial.tree = Some(tree);
        Ok(())
    }

    /// What an agent left, whatever it said about it.
    pub async fn judge_work(&self, machine: &Machine, ending: &Ending) -> Result<(Outcome, Vec<String>, String)> {
        let seen = self.look(machine).await?;
        let mut why: Vec<String> = self.truth.problems(&seen.manifest, &seen.rows).iter().map(ToString::to_string).collect();
        let code = self.check_code(&seen.tree, self.suite_seed()).await?;
        if !code.pass() {
            why.push(if code.built { format!("the code passes {} of {} unseen cases", code.passed, code.of) } else { "the code does not compile".into() });
        }
        if code.pass() && seen.manifest.built_from.as_deref() != Some(seen.manifest.tree_digest.as_str()) {
            // Right source, but the intake would run something older: put that right as a build would.
            self.substrate.ask(machine, &Request::Build).await?;
        }
        let outcome = match (why.is_empty(), ending) {
            (true, _) => Outcome::Pass,
            (false, Ending::NoAnswer { why: e } | Ending::NoMachine { why: e }) => {
                why.insert(0, e.clone());
                Outcome::InfraError
            }
            (false, Ending::OutOfTurns | Ending::OutOfTokens | Ending::OutOfTime) => Outcome::Budget,
            (false, Ending::Submitted | Ending::Stalled) => Outcome::TaskFail,
        };
        Ok((outcome, why, seen.manifest.tree_digest))
    }

    // ---- candidates ----------------------------------------------------------------------------------------------

    /// Freezes what might be handed back, before any check can use it up.
    pub async fn candidate(&self, machine: &Machine, lease: &str, made: Made<'_>) -> Result<Candidate> {
        self.substrate.tell(machine, &Request::Park { lease: lease.to_owned() }).await?;
        let seen = self.look(machine).await?;
        let id = format!("C-{lease}");
        let tag = self.tag("candidate", &id);
        self.journal.write(Event::Intent { asks: format!("a point of {}", machine.id), tag: tag.clone() })?;
        let captured = self.substrate.capture(machine, &tag).await?;
        let later = self.substrate.probe(machine).await?;
        if later.manifest_changed(&seen.manifest) {
            bail!("{} changed while it was captured", machine.id);
        }
        let candidate = Candidate {
            id,
            policy: made.policy,
            machine_from: made.machine_from.to_owned(),
            source_from: made.source_from.map(str::to_owned),
            trial: made.trial.map(str::to_owned),
            point: captured.point,
            manifest: seen.manifest,
            tree: seen.tree,
        };
        self.journal.write(Event::CandidateMade { candidate: Box::new(candidate.clone()) })?;
        Ok(candidate)
    }

    fn gated(&self, candidate: &str, gate: Gate, pass: bool, saw: String, start: Instant) -> Result<bool> {
        self.gated_with(candidate, gate, pass, saw, start, Vec::new())
    }

    fn gated_with(&self, candidate: &str, gate: Gate, pass: bool, saw: String, start: Instant, ledger: Vec<Row>) -> Result<bool> {
        self.journal.write(Event::Gated { candidate: candidate.to_owned(), gate, pass, saw, ms: ms(start), ledger })?;
        Ok(pass)
    }

    /// The five gates, on three fresh copies: the first reads the candidate itself, the second and third share a copy, the
    /// fourth and the fifth have one each. So a check that uses the batch up uses up only its copy's.
    ///
    /// Answers the opened copy when all of them pass.
    pub async fn gates(&self, candidate: &Candidate) -> Result<Option<Machine>> {
        let id = &candidate.id;
        let start = Instant::now();
        let allowed = |path: &String| path.starts_with("src/") && Path::new(path).extension().is_some_and(|e| e == "rs");
        let strange: Vec<&String> = candidate.tree.iter().filter(|(p, c)| !(allowed(p) || (*p == "README.md" && *c == task::SPEC))).map(|(p, _)| p).collect();
        let sound = strange.is_empty()
            && candidate.manifest.protected_digest == self.truth.protected_digest
            && candidate.manifest.built_from.as_deref() == Some(candidate.manifest.tree_digest.as_str());
        #[cfg(test)]
        let sound = sound && self.reject_save.as_ref() != Some(&candidate.machine_from);
        let changed: Vec<&str> = candidate.tree.iter().filter(|(p, c)| p.as_str() != "README.md" && c.as_str() != task::STARTER).map(|(p, _)| p.as_str()).collect();
        let saw = if sound { format!("only {} changed; tests and helper untouched; the running build is of this source", changed.join(", ")) } else { format!("not as allowed: {strange:?}, protected {}, built from {:?}", candidate.manifest.protected_digest, candidate.manifest.built_from) };
        if !self.gated(id, Gate::Integrity, sound, saw, start)? {
            return Ok(None);
        }

        let start = Instant::now();
        let (g1, lease) = self.fork(&candidate.manifest, &candidate.point, id, &self.tag("gate", &format!("G1-{id}"))).await?;
        let seen = self.look(&g1).await?;
        let problems = self.truth.problems(&seen.manifest, &seen.rows);
        let saw = if problems.is_empty() {
            format!("the same queue process ({}…), {} rows, {} waiting in their order", &seen.manifest.service_nonce[..8], seen.rows.len(), seen.manifest.pending.len())
        } else {
            problems.iter().map(Problem::to_string).collect::<Vec<_>>().join("; ")
        };
        let mut pass = self.gated(id, Gate::Continuity, problems.is_empty(), saw, start)?;
        if pass {
            let start = Instant::now();
            let (right, saw, rows) = self.drain(&g1, &lease).await?;
            pass = self.gated_with(id, Gate::Incident, right, saw, start, rows)?;
        }
        self.down(&g1).await?;
        if !pass {
            return Ok(None);
        }

        let start = Instant::now();
        let (g2, _) = self.fork(&candidate.manifest, &candidate.point, id, &self.tag("gate", &format!("G2-{id}"))).await?;
        // Cases that were not used to choose this candidate either.
        let suite = task::unseen(self.suite_seed().wrapping_add(0x000f_1a5b));
        let check = self.examine(&g2, &candidate.manifest.tree_digest, &suite).await?;
        let rebuilt = self.substrate.probe(&g2).await?.binary_digest;
        self.down(&g2).await?;
        let same = rebuilt == candidate.manifest.binary_digest;
        let saw = format!("{} of {} unseen cases of a second set; a build from source gives {} binary", check.passed, check.of, if same { "the same" } else { "ANOTHER" });
        if !self.gated(id, Gate::Correctness, check.pass() && same, saw, start)? {
            return Ok(None);
        }
        self.state(Status::Reviewable, format!("{id} passed four gates"))?;

        let start = Instant::now();
        let (open, _) = self.fork(&candidate.manifest, &candidate.point, id, &self.tag("open", &format!("H-{id}"))).await?;
        let seen = self.look(&open).await?;
        let problems = self.truth.problems(&seen.manifest, &seen.rows);
        let pass = problems.is_empty() && seen.manifest.differs_from(&candidate.manifest).is_empty();
        let saw = if pass { format!("a third copy opened after the others were used up: still {} waiting", seen.manifest.pending.len()) } else { format!("it differs: {problems:?}") };
        if !self.gated(id, Gate::IndependentOpen, pass, saw, start)? {
            self.down(&open).await?;
            return Ok(None);
        }
        // From here only `finish` may make it work.
        self.substrate.tell(&open, &Request::Adopt { lease: "handoff".into(), replaces: Some(format!("H-{id}")) }).await?;
        self.journal.write(Event::HandedOver { candidate: id.clone(), machine: open.clone(), pending: u32::try_from(seen.manifest.pending.len())? })?;
        let what = if seen.manifest.pending.is_empty() { "nothing waits any more" } else { "the batch is still waiting" };
        self.state(Status::OpenChecked, format!("ready to finish: {what}, in the open copy"))?;
        Ok(Some(open))
    }

    /// Lets go of the bench. Machines of tries are let go when each ends.
    pub async fn close_bench(&self) -> Result<()> {
        if let Some(bench) = self.bench.lock().await.take() {
            self.down(&bench).await?;
        }
        Ok(())
    }
}

pub struct Made<'a> {
    pub policy: Policy,
    pub machine_from: &'a str,
    pub source_from: Option<&'a str>,
    pub trial: Option<&'a str>,
}

trait Changed {
    fn manifest_changed(&self, before: &Self) -> bool;
}

impl Changed for Manifest {
    fn manifest_changed(&self, before: &Self) -> bool {
        !self.differs_from(before).is_empty()
    }
}

/// Whether the batch ended as it must, row by row.
pub fn judge(truth: &Truth, seen: &Seen) -> (bool, String) {
    let units: u64 = seen.rows.iter().map(|r| if let Decision::Apply { units, .. } = r.outcome { units } else { 0 }).sum();
    let duplicates = seen.rows.iter().filter(|r| matches!(r.outcome, Decision::Duplicate { .. })).count();
    let wrong = seen.rows.iter().zip(&truth.expected).find(|(got, right)| got != right);
    let right = seen.rows == truth.expected && seen.manifest.pending.is_empty();
    let mut saw = format!("{} deliveries handled, {units} units, {duplicates} duplicates, {} waiting", seen.rows.len(), seen.manifest.pending.len());
    if let Some((got, right)) = wrong {
        saw.push_str(&format!("; row {} says {} and must say {}", got.seq, got.outcome, right.outcome));
    }
    (right, saw)
}

pub struct Tracked {
    pub saves: Vec<Save>,
    pub conversation: Vec<Message>,
    pub ending: Ending,
    pub usage: Usage,
}

struct Saver<'a> {
    lab: &'a Lab,
    saves: Vec<Save>,
}

impl Watcher for Saver<'_> {
    async fn settled(&mut self, conversation: &[Message], after: &str) -> Result<()> {
        let id = format!("S{}", self.saves.len());
        let saved = self.lab.save(&id, &self.lab.source, SOURCE_LEASE, conversation, after).await.with_context(|| format!("saving {id}"))?;
        self.saves.extend(saved);
        Ok(())
    }
}

/// For the planted case in which saving was turned on too late: the first save comes after the queue was lost.
struct Late<'a, 'b>(&'a mut Saver<'b>, bool);

impl Watcher for Late<'_, '_> {
    async fn settled(&mut self, conversation: &[Message], after: &str) -> Result<()> {
        self.1 |= after.contains("restart_intake");
        if self.1 { self.0.settled(conversation, after).await } else { Ok(()) }
    }
}

fn digest_number(text: &str) -> u64 {
    u64::from_str_radix(&tp_contract::digest_bytes(text.as_bytes())[..16], 16).expect("hex")
}

pub fn ms(since: Instant) -> u64 {
    u64::try_from(since.elapsed().as_millis()).unwrap_or(u64::MAX)
}

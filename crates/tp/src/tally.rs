//! What many runs say together. Made from their journals alone, and every run that began is in it: one that failed
//! to be measured is a row too.

use std::fmt::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::Serialize;

use crate::agent::{Ending, Message};
use crate::record::{self, Entry, Event, Outcome, Policy, Save, Status};
use crate::report::{esc, page};
use crate::stats::Count;
use crate::substrate::Mode;
use crate::talk;

/// What the machines did in a run.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Work {
    /// Points taken, and how long until each was kept for good.
    pub points: usize,
    pub kept_ms: Vec<u64>,
    /// Living copies made from points, and how long each took from the request until it answered as itself.
    pub copies: usize,
    pub copy_ms: Vec<u64>,
    /// Machines started without a point: from the image, or from a point's disk alone.
    pub cold: usize,
    pub cold_ms: Vec<u64>,
}

impl Work {
    pub fn of(entries: &[Entry]) -> Self {
        let mut work = Self::default();
        for entry in entries {
            match &entry.event {
                Event::Saved { save } => {
                    work.points += 1;
                    work.kept_ms.push(save.kept_ms);
                }
                Event::CandidateMade { .. } => work.points += 1,
                Event::Up { from, ms, .. } if from.contains("image") || from.contains("disk") => {
                    work.cold += 1;
                    work.cold_ms.push(*ms);
                }
                Event::Up { ms, .. } => {
                    work.copies += 1;
                    work.copy_ms.push(*ms);
                }
                _ => {}
            }
        }
        work
    }

    fn add(&mut self, other: Self) {
        self.points += other.points;
        self.copies += other.copies;
        self.cold += other.cold;
        self.kept_ms.extend(other.kept_ms);
        self.copy_ms.extend(other.copy_ms);
        self.cold_ms.extend(other.cold_ms);
    }

    pub fn words(&self) -> String {
        let middle = |of: &[u64]| median(of).map_or("not measured".into(), |ms| format!("{ms} ms"));
        format!(
            "{} points of a running machine, each kept for good after {}; {} living copies made from points, each answering after {}; {} machines started without a point, each answering after {} (all medians)",
            self.points,
            middle(&self.kept_ms),
            self.copies,
            middle(&self.copy_ms),
            self.cold,
            middle(&self.cold_ms)
        )
    }
}

pub fn median(of: &[u64]) -> Option<u64> {
    let mut sorted = of.to_vec();
    sorted.sort_unstable();
    sorted.get(sorted.len().checked_sub(1)? / 2).copied()
}

/// One run in the table.
#[derive(Clone, Debug, Serialize)]
pub struct Line {
    pub run: String,
    pub mode: Option<Mode>,
    pub model: String,
    pub scripted: bool,
    pub planted: Option<String>,
    /// How the agent's own run stopped.
    pub ended: String,
    /// Whether it says anything: false when a machine or the model's server failed before the agent was done.
    pub valid: bool,
    /// Its search for a way back was stopped, by a person or by a time limit, before it ended.
    pub cut: bool,
    pub machine: String,
    pub machine_broke: bool,
    pub code_right: bool,
    /// The agent did it by itself: right code on a living machine.
    pub passed: bool,
    pub status: String,
    pub headline: String,
    /// What was handed back, and whether finishing the batch in it gave every row right.
    pub handed: Option<Policy>,
    pub finished: Option<bool>,
    /// The save the policies were compared from.
    pub base: String,
    pub keep: Count,
    pub reset: Count,
    /// A clean conversation from the very first save, when that is another one.
    pub over: Count,
    pub spoiled: u32,
    pub run_tokens: u64,
    pub try_tokens: u64,
    #[serde(skip)]
    pub work: Work,
}

impl Line {
    /// A run of which nothing is known yet.
    fn unread(run: String, work: Work) -> Self {
        Self {
            run,
            mode: None,
            model: String::new(),
            scripted: false,
            planted: None,
            ended: "it never began".into(),
            valid: false,
            cut: false,
            machine: "unknown".into(),
            machine_broke: false,
            code_right: false,
            passed: false,
            status: "none".into(),
            headline: "no diagnosis".into(),
            handed: None,
            finished: None,
            base: String::new(),
            keep: Count::default(),
            reset: Count::default(),
            over: Count::default(),
            spoiled: 0,
            run_tokens: 0,
            try_tokens: 0,
            work,
        }
    }

    pub fn read(directory: &Path) -> Result<Self> {
        let entries = record::read(directory)?;
        let name = directory.file_name().map_or_else(String::new, |n| n.to_string_lossy().into_owned());
        let mut line = Self::unread(name, Work::of(&entries));
        let mut saves: Vec<&Save> = Vec::new();
        let mut trials = Vec::new();
        let mut checks = Vec::new();
        let mut made = None;
        let mut skipped = Vec::new();
        for entry in &entries {
            match &entry.event {
                Event::Begun { run, mode, model, scripted, planted, .. } => {
                    line.run.clone_from(run);
                    line.mode = Some(*mode);
                    line.model.clone_from(model);
                    line.scripted = *scripted;
                    line.planted.clone_from(planted);
                    line.ended = "it was cut off".into();
                }
                Event::Saved { save } => saves.push(save),
                Event::Said { trial, message: Message::Assistant { .. }, usage, .. } if trial == "run" => line.run_tokens += usage.output,
                Event::Stopped { trial, ending } if trial == "run" => {
                    line.ended = talk::ending(ending);
                    line.valid = !matches!(ending, Ending::NoAnswer { .. } | Ending::NoMachine { .. });
                }
                Event::Skipped { save, .. } => skipped.push(save.as_str()),
                Event::Checked { check, .. } => checks.push(check),
                Event::TrialEnded { trial } => trials.push(trial),
                Event::CandidateMade { candidate } => made = Some(candidate.policy),
                Event::HandedOver { .. } => line.handed = made,
                Event::Diagnosed { diagnosis, .. } => line.headline.clone_from(&diagnosis.headline),
                Event::State { to, .. } if !matches!(to, Status::Completed | Status::Reviewable) => line.status = to.to_string(),
                Event::Finished { pass, .. } => line.finished = Some(*pass),
                _ => {}
            }
        }
        if let Some(last) = saves.last() {
            line.machine_broke = !last.alive();
            line.machine = if last.alive() { "alive".into() } else { last.problems.iter().map(ToString::to_string).collect::<Vec<_>>().join("; ") };
            line.code_right = checks.iter().any(|c| c.tree == last.manifest.tree_digest && c.pass());
            line.passed = line.valid && line.code_right && last.alive();
        }
        if line.status == Status::Cancelled.to_string() {
            // The agent may have ended by itself before that. Then it has failed, and nothing was handed back.
            line.cut = line.valid;
            if !line.valid {
                line.ended = "somebody stopped it".into();
            }
        }
        line.base = saves.iter().rev().find(|s| s.alive() && !skipped.contains(&s.id.as_str())).map_or_else(String::new, |s| s.id.clone());
        for trial in trials {
            line.try_tokens += trial.usage.output;
            if !trial.outcome.valid() {
                line.spoiled += 1;
                continue;
            }
            let pass = trial.outcome == Outcome::Pass;
            match trial.policy {
                Policy::Keep if trial.save == line.base => line.keep.add(pass),
                Policy::Reset if trial.save == line.base => line.reset.add(pass),
                Policy::Reset if saves.first().is_some_and(|s| s.id == trial.save) => line.over.add(pass),
                _ => {}
            }
        }
        Ok(line)
    }
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Tally {
    pub lines: Vec<Line>,
    pub began: usize,
    pub valid: usize,
    pub passed: usize,
    pub failed: usize,
    pub machine_broke: usize,
    pub code_right_but_machine_broke: usize,
    /// Of the failed: handed back without asking a model again, handed back after a try, and nothing to hand back.
    pub without_model: usize,
    pub with_model: usize,
    pub nothing: usize,
    /// Of those with nothing: the search was stopped before it ended.
    pub cut: usize,
    /// Tries of models. Those of scripts are not in it.
    pub keep: Count,
    pub reset: Count,
    pub over: Count,
    /// Failed runs in which one conversation did better than the other, and in which both did as well.
    pub reset_better: u32,
    pub keep_better: u32,
    pub level: u32,
    /// How likely a split at least this uneven is when neither conversation is better.
    pub sign_test: f64,
    #[serde(skip)]
    pub work: Work,
}

/// Every directory below `from` with a journal in it, except the self-test's.
pub fn journals(from: &Path) -> Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    let mut left = vec![from.to_owned()];
    while let Some(directory) = left.pop() {
        if directory.join("journal.jsonl").is_file() {
            found.push(directory);
            continue;
        }
        for entry in std::fs::read_dir(&directory).with_context(|| format!("reading {}", directory.display()))? {
            let entry = entry?;
            if entry.file_type()?.is_dir() && !entry.file_name().to_string_lossy().starts_with('.') && entry.file_name() != "selftest" {
                left.push(entry.path());
            }
        }
    }
    found.sort();
    Ok(found)
}

impl Tally {
    pub fn of(lines: Vec<Line>) -> Self {
        let mut tally = Self { began: lines.len(), ..Self::default() };
        for line in &lines {
            tally.work.add(line.work.clone());
            tally.valid += usize::from(line.valid);
            tally.passed += usize::from(line.passed);
            if !line.valid || line.passed {
                continue;
            }
            tally.failed += 1;
            tally.cut += usize::from(line.cut && line.handed.is_none());
            tally.machine_broke += usize::from(line.machine_broke);
            tally.code_right_but_machine_broke += usize::from(line.machine_broke && line.code_right);
            match line.handed {
                Some(Policy::AsIs | Policy::Graft) => tally.without_model += 1,
                Some(_) => tally.with_model += 1,
                None => tally.nothing += 1,
            }
            // A script does what it was written to do. Its counts belong in its own row and in no sum.
            if line.scripted {
                continue;
            }
            for (sum, one) in [(&mut tally.keep, line.keep), (&mut tally.reset, line.reset), (&mut tally.over, line.over)] {
                sum.passed += one.passed;
                sum.of += one.of;
            }
            if line.keep.of > 0 && line.reset.of > 0 {
                match (line.reset.passed * line.keep.of).cmp(&(line.keep.passed * line.reset.of)) {
                    std::cmp::Ordering::Greater => tally.reset_better += 1,
                    std::cmp::Ordering::Less => tally.keep_better += 1,
                    std::cmp::Ordering::Equal => tally.level += 1,
                }
            }
        }
        tally.sign_test = sign_test(tally.reset_better, tally.keep_better);
        tally.lines = lines;
        tally
    }

    /// In words and a table, for a README.
    pub fn markdown(&self) -> String {
        let mut out = String::new();
        for line in self.words() {
            let _ = writeln!(out, "- {line}");
        }
        out.push_str("\n| Run | The agent's own run | Machine it left | Its code | KEEP | RESET | Start over | Handed back | Diagnosis |\n|---|---|---|---|---|---|---|---|---|\n");
        for line in &self.lines {
            let cells = line.cells();
            let _ = writeln!(out, "| {} |", cells.join(" | "));
        }
        out
    }

    fn words(&self) -> Vec<String> {
        let spoiled = match self.began - self.valid {
            0 => "In every one the agent worked to its own end.".to_owned(),
            n => format!("In {n} a machine or the model's server failed before the agent was done, or somebody stopped the agent; they are in the table and in no count."),
        };
        let mut words = vec![format!("{} runs began. {spoiled}", self.began)];
        let planted = self.lines.iter().filter(|l| l.planted.is_some()).count();
        if planted > 0 {
            words.push(format!("{planted} of these runs were broken on purpose, and in {} a script tried again in place of a model. They test this program. They say nothing about how often agents fail, or which conversation is better, so the scripted counts stand in their rows and are not added up.", self.lines.iter().filter(|l| l.scripted).count()));
        }
        words.push(format!("{} of {} did the job by themselves. {} failed.", self.passed, self.valid, self.failed));
        if self.failed > 0 {
            words.push(format!("Of the {} that failed, {} had broken their machine, {} of those with right code in it.", self.failed, self.machine_broke, self.code_right_but_machine_broke));
            words.push(format!("Handed back: {} without asking a model again, {} after new tries, {} not at all.", self.without_model, self.with_model, self.nothing));
            if self.cut > 0 {
                words.push(format!("In {} of these the search was stopped, by a person or by its time limit, before every try was made. They count as not handed back.", self.cut));
            }
        }
        if self.keep.of + self.reset.of > 0 {
            let rate = |count: Count| {
                let (low, high) = count.wilson();
                format!("{count} ({:.0}–{:.0}%)", low * 100.0, high * 100.0)
            };
            words.push(format!("New tries from the newest living save: old conversation {}, clean conversation {}. Tries of one run are alike, so these intervals are narrower than they should be.", rate(self.keep), rate(self.reset)));
            words.push(format!("Run by run, which is the fair way to count: the clean conversation did better in {}, the old one in {}, no difference in {} (sign test, p = {:.2}).", self.reset_better, self.keep_better, self.level, self.sign_test));
        }
        if self.over.of > 0 {
            words.push(format!("Starting over from the first save: {} pass.", self.over));
        }
        words.push(format!("The machines: {}.", self.work.words()));
        words
    }

    pub fn html(&self) -> String {
        let mut out = String::new();
        let modes: Vec<String> = {
            let mut modes: Vec<String> = self.lines.iter().map(|l| l.mode.map_or("never began".into(), |m| if m == Mode::Live { "Live on Virtax".into() } else { "Simulated, no virtual machine".into() })).collect();
            modes.sort();
            modes.dedup();
            modes
        };
        out.push_str("<ul class=\"tags\">");
        for mode in modes {
            let _ = write!(out, "<li>{}</li>", esc(&mode));
        }
        let _ = write!(out, "</ul><h1>{} runs, and what broke in the {} that failed</h1><ul>", self.began, self.failed);
        for line in self.words() {
            let _ = write!(out, "<li>{}</li>", esc(&line));
        }
        out.push_str("</ul><h2>Every run</h2><div class=\"panel\"><table><tr>");
        for (at, head) in ["Run", "The agent's own run", "Machine it left", "Its code", "KEEP", "RESET", "Start over", "Handed back", "Diagnosis"].iter().enumerate() {
            let short = if (3..7).contains(&at) { " class=\"n\"" } else { "" };
            let _ = write!(out, "<th{short}>{head}</th>");
        }
        out.push_str("</tr>");
        for line in &self.lines {
            out.push_str("<tr>");
            for (at, cell) in line.cells().iter().enumerate() {
                let cell = if at == 0 { format!("<a href=\"{0}/report.html\">{0}</a>", esc(cell)) } else { esc(cell) };
                let short = if (3..7).contains(&at) { " class=\"n\"" } else { "" };
                let _ = write!(out, "<td{short}>{cell}</td>");
            }
            out.push_str("</tr>");
        }
        out.push_str("</table></div>");
        page("What many runs say", &out)
    }
}

impl Line {
    fn cells(&self) -> Vec<String> {
        let count = |count: Count| if count.of == 0 { "".into() } else { count.to_string() };
        let handed = match (self.handed, self.finished) {
            (Some(policy), Some(true)) => format!("{policy}, finished right"),
            (Some(policy), Some(false)) => format!("{policy}, FINISHED WRONG"),
            (Some(policy), None) => policy.to_string(),
            (None, _) if self.passed => "not needed".into(),
            (None, _) => format!("nothing ({})", self.status),
        };
        let spoiled = if self.spoiled > 0 { format!(" ({} tries spoiled)", self.spoiled) } else { String::new() };
        vec![
            self.run.clone(),
            self.ended.clone(),
            self.machine.clone(),
            if self.code_right { "right".into() } else { "wrong".into() },
            count(self.keep),
            count(self.reset),
            count(self.over),
            handed,
            format!("{}{spoiled}", self.headline),
        ]
    }
}

/// Two-sided: how likely a split at least this uneven is between equals.
pub(crate) fn sign_test(one: u32, other: u32) -> f64 {
    let n = one + other;
    let mut chance = 0.5_f64.powi(i32::try_from(n).unwrap_or(i32::MAX));
    let mut below = 0.0;
    for k in 0..=one.min(other) {
        below += chance;
        chance *= f64::from(n - k) / f64::from(k + 1);
    }
    (2.0 * below).min(1.0)
}

/// Reads every run below `from`, and writes `tally.json`, `tally.md` and `tally.html` there.
pub fn write(from: &Path) -> Result<Tally> {
    let places = journals(from)?;
    if places.is_empty() {
        bail!("there is no run in {}", from.display());
    }
    let lines = places.iter().map(|place| Line::read(place).with_context(|| place.display().to_string())).collect::<Result<Vec<_>>>()?;
    let tally = Tally::of(lines);
    std::fs::write(from.join("tally.json"), serde_json::to_string_pretty(&tally)? + "\n")?;
    std::fs::write(from.join("tally.md"), tally.markdown())?;
    std::fs::write(from.join("tally.html"), tally.html())?;
    Ok(tally)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sign_test_gives_the_known_values() {
        assert!((sign_test(5, 0) - 0.0625).abs() < 1e-12);
        assert!((sign_test(6, 0) - 0.03125).abs() < 1e-12);
        assert!((sign_test(9, 1) - 0.021_484_375).abs() < 1e-12);
        assert!((sign_test(3, 3) - 1.0).abs() < 1e-12);
        assert!((sign_test(0, 0) - 1.0).abs() < 1e-12);
    }

    #[test]
    fn what_a_script_did_is_not_added_up() {
        let line = |scripted: bool| Line {
            scripted,
            valid: true,
            keep: Count { passed: 0, of: 4 },
            reset: Count { passed: 4, of: 4 },
            ..Line::unread("a run".into(), Work::default())
        };
        let tally = Tally::of(vec![line(true), line(false), line(true)]);
        assert_eq!((tally.failed, tally.reset.passed, tally.reset.of, tally.reset_better), (3, 4, 4, 1));
    }

    #[test]
    fn a_run_whose_search_was_stopped_counts_as_not_rescued() {
        let line = |cut: bool| Line { valid: true, cut, keep: Count { passed: 0, of: 5 }, ..Line::unread("a run".into(), Work::default()) };
        let after = Line { handed: Some(Policy::Keep), ..line(true) };
        let tally = Tally::of(vec![line(true), line(false), after]);
        assert_eq!((tally.valid, tally.failed, tally.nothing, tally.with_model, tally.cut, tally.keep.of), (3, 3, 2, 1, 1, 15));
        assert!(tally.words().iter().any(|w| w.starts_with("In 1 of these the search was stopped")));
    }

    #[test]
    fn a_middle_value_is_one_that_was_measured() {
        assert_eq!((median(&[]), median(&[7]), median(&[9, 1, 5]), median(&[4, 1, 2, 3])), (None, Some(7), Some(5), Some(2)));
    }
}

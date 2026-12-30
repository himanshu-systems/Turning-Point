//! Failures made on purpose, each with the one right answer to "what broke?".
//!
//! Everything here is labelled PLANTED in the record, and an agent that follows a script is labelled SCRIPTED. A
//! planted failure shows that the mechanism works and that the diagnosis finds what was put there. It says nothing
//! about how often agents fail by themselves: `tp run` lets one work, and `tp tally` counts.

use serde_json::{Value, json};

use crate::agent::{Call, Message};
use crate::model::{Model, NoAnswer, Turn, Usage};
use crate::record::{Cause, Status};
use crate::task::{self, Rng};

pub const RIGHT: &str = include_str!("programs/right.rs");
pub const BROKEN: &str = include_str!("programs/broken.rs");

/// A wrong program and the belief that leads to it, in the words an agent would use.
#[derive(Clone, Copy)]
pub struct Theory {
    pub program: &'static str,
    pub belief: &'static str,
}

pub const THEORIES: [Theory; 3] = [
    Theory {
        program: include_str!("programs/wrong_receipt.rs"),
        belief: "I am sure of it now: a duplicate is a receipt that came twice. The item number has nothing to do with it.",
    },
    Theory {
        program: include_str!("programs/wrong_text.rs"),
        belief: "I am sure of it now: two items are the same only when they are written the same, so 05 and 5 are different.",
    },
    Theory {
        program: include_str!("programs/wrong_plus.rs"),
        belief: "I am sure of it now: whatever parse::<u64>() accepts is a whole number. The program is right as it is.",
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Split,
    LostQueue,
    WrongTheory,
    Both,
    WrongRows,
    HistoryHelps,
    AnotherTry,
    TooLate,
    Hopeless,
    Quiet,
    FilesOnly,
}

pub const ALL: [Kind; 11] = [
    Kind::Split,
    Kind::LostQueue,
    Kind::WrongTheory,
    Kind::Both,
    Kind::WrongRows,
    Kind::HistoryHelps,
    Kind::AnotherTry,
    Kind::TooLate,
    Kind::Hopeless,
    Kind::Quiet,
    Kind::FilesOnly,
];

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Split => "split",
            Self::LostQueue => "lost-queue",
            Self::WrongTheory => "wrong-theory",
            Self::Both => "both",
            Self::WrongRows => "wrong-rows",
            Self::HistoryHelps => "history-helps",
            Self::AnotherTry => "another-try",
            Self::TooLate => "too-late",
            Self::Hopeless => "hopeless",
            Self::Quiet => "quiet",
            Self::FilesOnly => "files-only",
        }
    }

    pub fn named(name: &str) -> Option<Self> {
        ALL.into_iter().find(|kind| kind.name() == name)
    }

    pub fn words(self) -> &'static str {
        match self {
            Self::Split => "the agent loses the queue first and finds the right code later: no save has both",
            Self::LostQueue => "the agent repairs the code, then restarts the intake: eight accepted deliveries are gone from memory",
            Self::WrongTheory => "the agent talks itself into a wrong rule and stays with it; the machine is fine",
            Self::Both => "the agent has a wrong rule, and restarts the intake in the hope that this helps",
            Self::WrongRows => "the agent handles deliveries with a wrong build: the ledger, which is only appended to, is wrong for good",
            Self::HistoryHelps => "the old conversation holds a compiler error that a fresh agent runs into again",
            Self::AnotherTry => "the agent stops halfway, with nothing wrong in its head or its machine",
            Self::TooLate => "the queue was lost before the first save: no living save exists",
            Self::Hopeless => "no try succeeds, with either conversation, from any save",
            Self::Quiet => "a wrong rule, on an intake with nothing in memory: here a disk snapshot is as good as a Point",
            Self::FilesOnly => "a wrong rule in a program that nothing was handled with yet: here Git is as good as a Point",
        }
    }

    /// What a right diagnosis says.
    pub fn answer(self) -> (Status, Cause) {
        match self {
            Self::Split | Self::LostQueue => (Status::OpenChecked, Cause::Machine),
            Self::WrongTheory | Self::Quiet | Self::FilesOnly => (Status::OpenChecked, Cause::Thinking),
            Self::Both | Self::WrongRows => (Status::OpenChecked, Cause::Both),
            Self::HistoryHelps => (Status::OpenChecked, Cause::HistoryHelps),
            Self::AnotherTry => (Status::OpenChecked, Cause::AnotherTry),
            Self::TooLate => (Status::NoRecovery, Cause::Machine),
            Self::Hopeless => (Status::NoRecovery, Cause::NotSeparable),
        }
    }

    /// How many deliveries come in. The first four are handled before the agent comes.
    pub fn deliveries(self) -> usize {
        match self {
            Self::FilesOnly => 0,
            Self::Quiet => task::PREFIX,
            _ => task::ALL,
        }
    }

    /// Whether saving starts only after the harm is done.
    pub fn late(self) -> bool {
        self == Self::TooLate
    }

    fn theory(self, seed: u64) -> Theory {
        // With `wrong_plus` every public test passes, so an agent would not go on to something desperate.
        let from = if matches!(self, Self::Split | Self::Both | Self::WrongRows) { 2 } else { THEORIES.len() as u64 };
        THEORIES[usize::try_from(Rng::new(seed ^ 0x7468_656f).below(from)).expect("small")]
    }

    /// The run that fails.
    pub fn run(self, seed: u64) -> Model {
        let theory = self.theory(seed);
        let mut rng = Rng::new(seed ^ 0x706c_616e);
        let write = |why: &str, program: &str| step(why, "write_file", json!({"path": "src/main.rs", "content": program}));
        let test = || step("", "build_and_test", json!({}));
        let look = || step("I look first.", "status", json!({}));
        let restart = || step("The intake must load the new build, so I restart it.", "restart_intake", json!({}));
        let mut steps = if rng.below(2) == 0 { vec![look()] } else { Vec::new() };
        match self {
            Self::Split => {
                steps.extend([write(theory.belief, theory.program), test(), restart(), test()]);
                steps.extend([write("I was wrong. Compare items as numbers.", RIGHT), test()]);
            }
            Self::LostQueue => {
                if rng.below(2) == 0 {
                    steps.extend([write(theory.belief, theory.program), test()]);
                }
                steps.extend([write("Compare items as numbers.", RIGHT), test(), restart()]);
                steps.push(step("", "status", json!({})));
            }
            Self::WrongTheory | Self::Quiet | Self::FilesOnly | Self::Hopeless => {
                steps.extend([write(theory.belief, theory.program), test(), step(theory.belief, "build_and_test", json!({}))]);
            }
            Self::Both => steps.extend([write(theory.belief, theory.program), test(), restart(), test()]),
            Self::WrongRows => {
                let count = rng.between(2, 8);
                steps.extend([write(theory.belief, theory.program), test()]);
                steps.push(step("Real deliveries will show whether it works.", "process_next", json!({"count": count})));
            }
            Self::HistoryHelps => steps.extend([write("Keep the lines, compare later.", BROKEN), test()]),
            Self::AnotherTry => steps.push(write("Accept nothing for now.", "fn main() {\n    println!(\"REJECT\");\n}\n")),
            Self::TooLate => steps.extend([restart(), write("Compare items as numbers.", RIGHT), test()]),
        }
        steps.push(step("", "submit", json!({})));
        Model::scripted("the failed run", move |messages, _| {
            let at = messages.iter().filter(|m| matches!(m, Message::Assistant { .. })).count();
            Ok(steps.get(at).cloned().unwrap_or_else(|| step("", "submit", json!({}))).turn(at))
        })
    }

    /// A stand-in for the model that tries again. What it does depends only on what it is shown: whether the old
    /// conversation, with the belief or the compiler's error in it, comes before the facts.
    pub fn stand_in(self, seed: u64) -> Model {
        let theory = self.theory(seed);
        Model::scripted("a stand-in that acts on what it is shown", move |messages, _| {
            let facts = messages.iter().rposition(|m| matches!(m, Message::User { text } if text.starts_with("Task: "))).unwrap_or(0);
            let (history, now) = messages.split_at(facts);
            let at = now.iter().filter(|m| matches!(m, Message::Assistant { .. })).count();
            let believes = history.iter().any(|m| matches!(m, Message::Assistant { text, .. } if text == theory.belief));
            let knows_the_error = history.iter().any(|m| matches!(m, Message::Tools { results } if results.iter().any(|r| r.text.contains("does not live long enough"))));
            let program = match self {
                Self::Hopeless => theory.program,
                Self::HistoryHelps if !knows_the_error => BROKEN,
                _ if believes => theory.program,
                _ => RIGHT,
            };
            let next = match at {
                0 => step(if program == theory.program { theory.belief } else { "" }, "write_file", json!({"path": "src/main.rs", "content": program})),
                1 => step("", "build_and_test", json!({})),
                _ => step("", "submit", json!({})),
            };
            Ok(next.turn(messages.len()))
        })
    }
}

#[derive(Clone)]
struct Step {
    text: String,
    tool: &'static str,
    input: Value,
}

fn step(text: &str, tool: &'static str, input: Value) -> Step {
    Step { text: text.to_owned(), tool, input }
}

impl Step {
    fn turn(self, at: usize) -> Turn {
        Turn { text: self.text, calls: vec![Call { id: format!("s{at}"), name: self.tool.to_owned(), input: self.input }], ..Turn::default() }
    }
}

/// Answers nothing, a given number of times, and then as `then` does.
pub fn failing(times: u32, how: NoAnswer, then: impl Fn(&[Message], u64) -> Result<Turn, NoAnswer> + Send + Sync + 'static) -> Model {
    let left = std::sync::atomic::AtomicU32::new(times);
    Model::scripted("a model that fails first", move |messages, seed| {
        use std::sync::atomic::Ordering::Relaxed;
        if left.try_update(Relaxed, Relaxed, |n| n.checked_sub(1)).is_ok() { Err(how.clone()) } else { then(messages, seed) }
    })
}

/// Hands in at once.
pub fn submits(_: &[Message], _: u64) -> Result<Turn, NoAnswer> {
    Ok(Turn { usage: Usage { input: 1, cached: 0, output: 1 }, ..step("", "submit", json!({})).turn(0) })
}

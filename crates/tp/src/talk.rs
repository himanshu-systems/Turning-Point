//! What a person at the terminal sees while a run goes on: the journal's entries in one line each.

use std::io::IsTerminal;

use crate::agent::{Ending, Message};
use crate::record::{Event, Gate, Outcome};

fn paint(code: &str, text: &str) -> String {
    if std::io::stdout().is_terminal() || std::env::var_os("TP_COLOR").is_some() {
        format!("\x1b[{code}m{text}\x1b[0m")
    } else {
        text.to_owned()
    }
}

pub fn bold(text: &str) -> String {
    paint("1", text)
}

pub fn good(text: &str) -> String {
    paint("32", text)
}

pub fn bad(text: &str) -> String {
    paint("31", text)
}

pub fn dim(text: &str) -> String {
    paint("2", text)
}

fn mark(pass: bool) -> String {
    if pass { good("PASS") } else { bad("FAIL") }
}

pub fn ending(ending: &Ending) -> String {
    match ending {
        Ending::Submitted => "it handed its work in".into(),
        Ending::Stalled => "it is stuck: the same tests failed on the same source three times".into(),
        Ending::OutOfTurns => "its turns are used up".into(),
        Ending::OutOfTokens => "its tokens are used up".into(),
        Ending::OutOfTime => "its time is used up".into(),
        Ending::NoAnswer { why } | Ending::NoMachine { why } => why.clone(),
    }
}

pub fn gate(gate: Gate) -> &'static str {
    match gate {
        Gate::Integrity => "1 integrity",
        Gate::Continuity => "2 continuity",
        Gate::Incident => "3 incident",
        Gate::Correctness => "4 correctness",
        Gate::IndependentOpen => "5 independent open",
    }
}

fn first_line(text: &str) -> String {
    tp_contract::clip(text.trim().lines().next().unwrap_or_default(), 110)
}

/// Prints one line, or nothing for what only matters to the record.
pub fn tell(event: &Event) {
    let line = match event {
        Event::Begun { run, mode, substrate, scenario, planted, model, .. } => {
            let planted = planted.as_ref().map(|p| format!("\n  {} {p}", bold("PLANTED")));
            format!("{} {run}  {scenario}\n  {} {substrate}\n  model {model}{}", bold("run"), bold(&mode.to_string()), planted.unwrap_or_default())
        }
        Event::State { to, why } => format!("{} {}", bold(&format!("[{to}]")), why),
        Event::Up { machine, role, from, ms } => dim(&format!("  + {} for {role}, from {from}, {ms} ms", machine.id)),
        Event::Saved { save } => {
            let health = if save.alive() { good("alive") } else { bad(&save.problems.iter().map(ToString::to_string).collect::<Vec<_>>().join("; ")) };
            format!("  {} after {}  {} rows, {} waiting, {} messages, kept in {} ms  {health}", bold(&save.id), save.after, save.manifest.ledger_rows, save.manifest.pending.len(), save.messages, save.kept_ms)
        }
        Event::Quarantined { point, why } => format!("  {} {}: {why}", bad("not used"), point.id),
        Event::Said { trial, message, ms, .. } => match message {
            Message::Assistant { text, calls, .. } => {
                let calls: Vec<&str> = calls.iter().map(|c| c.name.as_str()).collect();
                dim(&format!("    {trial} {:.1} s  {} {}", crate::talk::seconds(*ms), calls.join(", "), first_line(text)))
            }
            Message::Tools { results } => dim(&format!("    {trial}        {}", results.iter().map(|r| first_line(&r.text)).collect::<Vec<_>>().join(" | "))),
            Message::User { .. } => return,
        },
        Event::Stopped { trial, ending: end } => dim(&format!("    {trial} stops: {}", ending(end))),
        Event::Checked { check, .. } => format!("  code {}  {} of {} unseen cases  {}", &check.tree[..8], check.passed, check.of, mark(check.pass())),
        Event::Skipped { save, why } => format!("  {save} {} {}", bad("rejected before any model call:"), why.join("; ")),
        Event::TrialEnded { trial } => {
            let outcome = trial.outcome.to_string();
            let outcome = if trial.outcome == Outcome::Pass { good(&outcome) } else { bad(&outcome) };
            format!("  {} {} from {} #{}  {outcome}  {:.0} s, {} tokens out  {}", trial.id, bold(&trial.policy.to_string()), trial.save, trial.attempt, seconds(trial.ms), trial.usage.output, trial.why.join("; "))
        }
        Event::CandidateMade { candidate } => format!("  {} {} machine of {}{}", bold(&candidate.id), candidate.policy, candidate.machine_from, candidate.source_from.as_ref().map(|s| format!(", source of {s}")).unwrap_or_default()),
        Event::Gated { gate: which, pass, saw, .. } => format!("    gate {:<20} {}  {saw}", gate(*which), mark(*pass)),
        Event::Control { policy, pass, saw, .. } => format!("  control {:<11} {}  {}", policy.to_string(), mark(*pass), saw.join("; ")),
        Event::Diagnosed { diagnosis, .. } => format!("{} {}\n{}", bold("diagnosis:"), bold(&diagnosis.headline), diagnosis.because.iter().map(|b| format!("  - {b}")).collect::<Vec<_>>().join("\n")),
        Event::HandedOver { machine, pending, .. } => format!("  {} in {}: {pending} deliveries wait. `tp finish` finishes them, once.", good("ready to finish"), machine.id),
        Event::Finished { pass, saw, .. } => format!("{} {}  {saw}", bold("finished:"), mark(*pass)),
        Event::Kept { why, .. } => dim(&format!("  {why}")),
        Event::Note { text } => dim(&format!("  {text}")),
        Event::Intent { .. } | Event::Gone { .. } => return,
    };
    println!("{line}");
}

pub fn seconds(ms: u64) -> f64 {
    std::time::Duration::from_millis(ms).as_secs_f64()
}

//! One page that shows a run: made from its journal alone, with nothing fetched from anywhere.
//!
//! The picture is a track diagram, as in a signal box. A run has two rails, the machine and the conversation, tied
//! together at every save. Where one of them broke, the line is cut; a recovery is a branch that takes over only the
//! rails that still hold.

use std::collections::HashMap;
use std::fmt::Write;

use anyhow::Result;
use base64::Engine;
use tp_contract::Row;

use crate::agent::Message;
use crate::finish::Past;
use crate::record::{Candidate, Cell, CodeCheck, Diagnosis, Entry, Event, Outcome, Policy, Save, Status, Trial};
use crate::substrate::Mode;
use crate::talk;
use crate::task::Problem;
use crate::tally::Work;

#[derive(Default)]
struct Page<'a> {
    saves: Vec<&'a Save>,
    checks: HashMap<&'a str, &'a CodeCheck>,
    trials: Vec<&'a Trial>,
    candidate: Option<&'a Candidate>,
    diagnosis: Option<&'a Diagnosis>,
    cells: &'a [Cell],
    status: Option<(Status, &'a str)>,
    finished: Option<(bool, &'a str)>,
    ledger: &'a [Row],
    handed: Option<u32>,
}

pub fn esc(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn passed(pass: bool) -> &'static str {
    if pass { r#"<span class="ok">✓ pass</span>"# } else { r#"<span class="no">✗ fail</span>"# }
}

/// The page around any report, with its typeface in it.
pub fn page(title: &str, body: &str) -> String {
    let font = |weight: u32, bytes: &[u8]| {
        let data = base64::engine::general_purpose::STANDARD.encode(bytes);
        format!("@font-face{{font-family:Overpass;font-weight:{weight};src:url(data:font/woff2;base64,{data}) format('woff2')}}")
    };
    format!(
        "<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>{}</title>\n<style>{}{}\n{}</style></head>\n<body><main>\n{body}\n</main><div id=\"tip\" role=\"status\"></div><script>{}</script></body></html>\n",
        esc(title),
        font(400, include_bytes!("../assets/overpass-latin-400-normal.woff2")),
        font(700, include_bytes!("../assets/overpass-latin-700-normal.woff2")),
        include_str!("../assets/report.css"),
        include_str!("../assets/report.js"),
    )
}

pub fn run(entries: &[Entry]) -> Result<String> {
    let past = Past::read(entries.to_vec())?;
    let mut page_ = Page::default();
    let mut begun = None;
    for entry in entries {
        match &entry.event {
            Event::Begun { .. } => begun = Some(&entry.event),
            Event::Saved { save } => page_.saves.push(save),
            Event::Checked { check, .. } => {
                page_.checks.entry(&check.tree).or_insert(check);
            }
            Event::TrialEnded { trial } => page_.trials.push(trial),
            Event::HandedOver { pending, .. } => page_.handed = Some(*pending),
            Event::CandidateMade { candidate } => page_.candidate = Some(candidate),
            Event::Diagnosed { diagnosis, cells } => {
                page_.diagnosis = Some(diagnosis);
                page_.cells = cells;
            }
            Event::State { to, why } if *to != Status::Completed => page_.status = Some((*to, why)),
            Event::Finished { pass, saw, ledger, .. } => {
                page_.finished = Some((*pass, saw));
                page_.ledger = ledger;
            }
            _ => {}
        }
    }
    let Some(Event::Begun { run, mode, substrate, planted, model, scripted, seed, caps, tp, image, task, .. }) = begun else { anyhow::bail!("no beginning") };
    let mut out = String::new();
    let p = &page_;

    // ---- what happened ----
    let mut tags = vec![(*mode == Mode::Live, if *mode == Mode::Live { "Live on Virtax" } else { "Simulated, no virtual machine" })];
    tags.push((false, if planted.is_some() { "Planted failure" } else { "Natural run" }));
    if *scripted {
        tags.push((false, "Scripted stand-in for the model"));
    }
    out.push_str("<ul class=\"tags\">");
    for (solid, tag) in tags {
        write!(out, "<li{}>{tag}</li>", if solid { " class=\"solid\"" } else { "" })?;
    }
    out.push_str("</ul>");
    let headline = p.diagnosis.map_or("This run did not come to a diagnosis", |d| d.headline.as_str());
    write!(out, "<h1>{}</h1>", esc(headline))?;
    if let Some(planted) = planted {
        write!(out, "<p>What was broken on purpose: {}.</p>", esc(planted))?;
    }
    write!(out, "<p>{}</p>", outcome(p))?;

    // ---- the diagram ----
    out.push_str("<div class=\"panel\"><div class=\"key\"><span><i style=\"border-color:var(--machine)\"></i>The machine: its memory, processes and disk</span><span><i style=\"border-color:var(--thinking)\"></i>The thinking: the agent's conversation</span><span><i style=\"border-color:var(--dead);border-top-style:dashed\"></i>Cannot end right any more</span></div>");
    out.push_str(&diagram(p)?);
    out.push_str("</div><p class=\"soft\" style=\"margin-top:8px\">Each number is a save: a Virtax Point of the whole machine, together with exactly the messages said until then. Point at one for its facts.</p>");

    if let Some(diagnosis) = p.diagnosis {
        out.push_str("<h2>Why it says so</h2><ul>");
        for line in &diagnosis.because {
            write!(out, "<li>{}</li>", esc(line))?;
        }
        out.push_str("</ul>");
    }

    // ---- what was kept ----
    if let (Some(last), Some(candidate), Some(_)) = (p.saves.last(), p.candidate, p.handed) {
        let came = past.truth.deliveries.len();
        let gone = |problems: &[Problem]| problems.iter().map(|p| match p { Problem::LostInput { receipts } => receipts.len(), Problem::WrongRow { .. } => 1, _ => 0 }).sum::<usize>();
        let wrong = |problems: &[Problem]| problems.iter().filter(|p| matches!(p, Problem::WrongRow { .. })).count();
        let cases = |tree: &str| p.checks.get(tree).map_or("not asked".to_owned(), |c| if c.built { format!("{} of {}", c.passed, c.of) } else { "does not compile".into() });
        let same = |nonce: &str| if nonce == past.truth.service_nonce { "yes" } else { "no" };
        out.push_str("<h2>What was kept</h2><div class=\"panel\"><table><tr><th></th><th>The machine the agent left</th><th>The machine handed back</th></tr>");
        for (what, left, back) in [
            ("Deliveries accounted for", format!("{} of {came}", came - gone(&last.problems)), format!("{came} of {came}")),
            ("Right rows in the ledger", (last.manifest.ledger_rows as usize - wrong(&last.problems)).to_string(), candidate.manifest.ledger_rows.to_string()),
            ("Still waiting in memory", last.manifest.pending.len().to_string(), candidate.manifest.pending.len().to_string()),
            ("The queue's process is the one from the start", same(&last.manifest.service_nonce).into(), same(&candidate.manifest.service_nonce).into()),
            ("Unseen cases its code passes", cases(&last.manifest.tree_digest), cases(&candidate.manifest.tree_digest)),
        ] {
            write!(out, "<tr><td>{what}</td><td>{left}</td><td>{back}</td></tr>")?;
        }
        out.push_str("</table></div>");
    }

    // ---- what it changes ----
    let right = || p.saves.iter().rev().find(|s| p.checks.get(s.manifest.tree_digest.as_str()).is_some_and(|c| c.built && c.passed == c.of)).map(|s| &s.tree);
    if let Some(tree) = p.candidate.map(|c| &c.tree).filter(|_| p.handed.is_some()).or_else(|| p.diagnosis.and_then(|_| right())) {
        write!(out, "<h2>What the right code changes</h2><p>{}Also in <code>recovered/change.patch</code>, for <code>patch -p1</code> in <code>guest/workspace</code>.</p><details><summary>The patch</summary><pre>", if p.handed.is_some() { "" } else { "Code only: the deliveries that are gone do not come back with it. " })?;
        for line in crate::finish::change(tree).lines() {
            let class = match line.as_bytes().first() { Some(b'+') => "ok", Some(b'-') => "no", _ => "" };
            writeln!(out, "<span class=\"{class}\">{}</span>", esc(line))?;
        }
        out.push_str("</pre></details>");
    }

    // ---- gates ----
    let gated: Vec<_> = entries.iter().filter_map(|e| if let Event::Gated { candidate, gate, pass, saw, ms, .. } = &e.event { Some((candidate, gate, pass, saw, ms)) } else { None }).collect();
    if !gated.is_empty() {
        out.push_str("<h2>Five gates before anything is handed back</h2><p>They work on three fresh copies, so a check that uses the deliveries up uses up only those of its copy. The agent saw none of them.</p><div class=\"panel\"><table><tr><th>Gate</th><th>Result</th><th>What was seen</th><th class=\"n\">Took</th></tr>");
        for (_, gate, pass, saw, ms) in &gated {
            let name = talk::gate(**gate);
            write!(out, "<tr><td>{}</td><td>{}</td><td>{}</td><td class=\"n\">{:.1} s</td></tr>", name, passed(**pass), esc(saw), talk::seconds(**ms))?;
        }
        out.push_str("</table></div>");
    }

    // ---- the end of the batch ----
    if !p.ledger.is_empty() {
        out.push_str("<h2>The finished batch</h2><p>Every row of the ledger, as it was read from the machine that was handed back.</p><div class=\"panel\"><table><tr><th class=\"n\">Row</th><th>Receipt</th><th>Item, as written</th><th class=\"n\">Units</th><th>Decision</th><th>As expected</th></tr>");
        for (at, row) in p.ledger.iter().enumerate() {
            let right = past.truth.expected.get(at) == Some(row);
            write!(out, "<tr><td class=\"n\">{}</td><td>{}</td><td>{}</td><td class=\"n\">{}</td><td>{}</td><td>{}</td></tr>", row.seq, esc(&row.delivery.receipt), esc(&row.delivery.item), esc(&row.delivery.units), esc(&row.outcome.to_string()), if right { "<span class=\"ok\">✓</span>" } else { "<span class=\"no\">✗</span>" })?;
        }
        out.push_str("</table></div>");
    }

    // ---- tries ----
    if !p.trials.is_empty() {
        out.push_str("<h2>Every try</h2><p>Same machine, same facts, same caps. KEEP goes on with the old conversation, RESET starts a new one. A try that a machine or the model's server spoiled is listed and counted for neither.</p><div class=\"panel\"><table><tr><th>Try</th><th>Policy</th><th>From</th><th>Result</th><th>Why</th><th class=\"n\">Turns</th><th class=\"n\">Tokens out</th><th class=\"n\">Took</th></tr>");
        for trial in &p.trials {
            let result = if trial.outcome == Outcome::Pass { passed(true).to_owned() } else { format!("<span class=\"no\">✗ {}</span>", trial.outcome.to_string().to_lowercase().replace('_', " ")) };
            let why = if trial.why.is_empty() { "every row right".to_owned() } else { trial.why.join("; ") };
            write!(out, "<tr><td>{}</td><td>{}</td><td>{}</td><td>{result}</td><td>{}</td><td class=\"n\">{}</td><td class=\"n\">{}</td><td class=\"n\">{:.0} s</td></tr>", trial.id, trial.policy, trial.save, esc(&why), trial.turns, trial.usage.output, talk::seconds(trial.ms))?;
        }
        out.push_str("</table></div>");
    }

    // ---- controls ----
    let controls: Vec<_> = entries.iter().filter_map(|e| if let Event::Control { policy, pass, saw, .. } = &e.event { Some((policy, pass, saw)) } else { None }).collect();
    if !controls.is_empty() {
        out.push_str("<h2>What the memory was worth</h2><p>The same right code, with less than a Point holds. No model is asked here.</p><div class=\"panel\"><table><tr><th>Given back</th><th>Result</th><th>What was seen</th></tr>");
        for (policy, pass, saw) in controls {
            let name = match policy {
                Policy::Files => "Only the files, in a new machine (as Git gives)",
                Policy::Disk => "Only the disk, booted (as a disk snapshot gives)",
                _ => "The whole Point, with its memory",
            };
            write!(out, "<tr><td>{name}</td><td>{}</td><td>{}</td></tr>", passed(*pass), esc(&saw.join("; ")))?;
        }
        out.push_str("</table></div>");
    }

    // ---- saves ----
    out.push_str("<h2>Every save</h2><div class=\"panel\"><table><tr><th>Save</th><th>After</th><th class=\"n\">Ledger rows</th><th class=\"n\">Waiting</th><th>Machine</th><th>Code</th><th class=\"n\">Messages</th><th class=\"n\">Kept after</th></tr>");
    for save in &p.saves {
        let machine = if save.alive() { "<span class=\"ok\">✓ alive</span>".to_owned() } else { format!("<span class=\"no\">✗</span> {}", esc(&save.problems.iter().map(ToString::to_string).collect::<Vec<_>>().join("; "))) };
        write!(out, "<tr><td>{}</td><td>{}</td><td class=\"n\">{}</td><td class=\"n\">{}</td><td>{machine}</td><td>{}</td><td class=\"n\">{}</td><td class=\"n\">{} ms</td></tr>", save.id, esc(&save.after.replace('_', " ")), save.manifest.ledger_rows, save.manifest.pending.len(), code(p, save), save.messages, save.kept_ms)?;
    }
    out.push_str("</table></div>");

    write!(out, "<p class=\"soft\" style=\"margin-top:10px\">In this run: {}.</p>", esc(&Work::of(entries).words()))?;

    // ---- conversations ----
    out.push_str("<h2>What was said</h2>");
    let mut said: Vec<(&str, Vec<&Message>)> = Vec::new();
    for entry in entries {
        if let Event::Said { trial, message, .. } = &entry.event {
            match said.iter_mut().find(|(name, _)| name == trial) {
                Some((_, messages)) => messages.push(message),
                None => said.push((trial, vec![message])),
            }
        }
    }
    for (name, messages) in said {
        let title = if name == "run" { "The run that was saved".to_owned() } else { p.trials.iter().find(|t| t.id == name).map_or(name.to_owned(), |t| format!("{} ({}, from {})", t.id, t.policy, t.save)) };
        write!(out, "<details><summary>{}, {} messages</summary>", esc(&title), messages.len())?;
        for message in messages {
            match message {
                Message::User { text } => write!(out, "<b>Told to it</b><pre>{}</pre>", esc(text))?,
                Message::Assistant { text, calls, .. } => {
                    write!(out, "<b>It said</b><pre>{}", esc(text))?;
                    for call in calls {
                        let input = call.input.get("content").and_then(|c| c.as_str()).map_or_else(|| call.input.to_string(), |c| format!("{}\n{c}", call.input["path"].as_str().unwrap_or_default()));
                        write!(out, "\n[{}] {}", esc(&call.name), esc(&input))?;
                    }
                    out.push_str("</pre>");
                }
                Message::Tools { results } => {
                    for result in results {
                        write!(out, "<b>Answer of {}</b><pre>{}</pre>", esc(&result.name), esc(&result.text))?;
                    }
                }
            }
        }
        out.push_str("</details>");
    }

    // ---- limits and evidence ----
    out.push_str("<h2>What this page does not show</h2><ul>");
    if *mode == Mode::Simulated {
        out.push_str("<li>No virtual machine took part. Directories stood in for machines, so nothing here is evidence about Virtax.</li>");
    }
    if planted.is_some() {
        out.push_str("<li>The failure was made on purpose. It shows that the search finds what was put there, not how often agents fail like this.</li>");
    }
    if *scripted {
        out.push_str("<li>Whoever tried again followed a script that acts on whether the old conversation is there. Its counts test this program, not a model.</li>");
    }
    out.push_str("<li>The diagnosis is about this one run, this one kind of task and this model.</li></ul>");
    let same = [("Image of its machines", image), ("Digest of the task", task)].iter().filter_map(|(what, is)| is.as_ref().map(|is| format!("<dt>{what}</dt><dd>{}</dd>", esc(is)))).collect::<String>();
    let journal: Vec<String> = entries.iter().map(|e| serde_json::to_string(e).unwrap_or_default()).collect();
    write!(
        out,
        "<h2>Evidence</h2><dl><dt>Run</dt><dd>{}</dd><dt>Ran on</dt><dd>{}</dd><dt>Model that tried again</dt><dd>{}</dd><dt>Seed</dt><dd>{seed}</dd><dt>Caps for one try</dt><dd>{} turns, {} tokens out, {} s</dd><dt>Journal</dt><dd>{} entries, sha-256 {}</dd><dt>Program</dt><dd>tp {}</dd>{same}</dl>",
        esc(run),
        esc(substrate),
        esc(model),
        caps.turns,
        caps.output_tokens,
        caps.seconds,
        entries.len(),
        tp_contract::sha256((journal.join("\n") + "\n").as_bytes()),
        esc(tp),
    )?;
    Ok(page(&format!("{run}: {headline}"), &out))
}

fn code(p: &Page<'_>, save: &Save) -> String {
    match p.checks.get(save.manifest.tree_digest.as_str()) {
        Some(check) if check.pass() => "<span class=\"ok\">✓ right</span>".into(),
        Some(check) if check.built => format!("<span class=\"no\">✗</span> {} of {} unseen cases", check.passed, check.of),
        Some(_) => "<span class=\"no\">✗</span> does not compile".into(),
        None => "<span class=\"soft\">not needed</span>".into(),
    }
}

fn outcome(p: &Page<'_>) -> String {
    let tokens: u64 = p.trials.iter().map(|t| t.usage.output).sum();
    let spent = match (p.trials.len(), tokens) {
        (0, _) => "No model was asked.".to_owned(),
        (tries, 0) => format!("It took {tries} scripted tries."),
        (tries, tokens) => format!("It took {tries} tries, in which the model wrote {tokens} tokens."),
    };
    match (p.candidate, p.handed) {
        (Some(candidate), Some(pending)) => {
            let what = match candidate.policy {
                Policy::AsIs => format!("The machine of {} is handed back as it was", candidate.machine_from),
                Policy::Graft => format!("The code of {} was put into the still living machine of {}, and that is handed back", candidate.source_from.as_deref().unwrap_or("a later save"), candidate.machine_from),
                Policy::Keep => format!("A new try from {} with the old conversation is handed back", candidate.machine_from),
                _ => format!("A new try from {} with a clean conversation is handed back", candidate.machine_from),
            };
            let end = match p.finished {
                Some((true, saw)) => format!(" It was then finished, once: {}.", esc(saw)),
                Some((false, saw)) => format!(" Finishing it went wrong: {}.", esc(saw)),
                None => String::new(),
            };
            let waiting = if pending == 0 { "Nothing was waiting in memory.".to_owned() } else { format!("All {pending} deliveries that waited in memory are still there.") };
            format!("{what}. {waiting} {spent}{end}")
        }
        _ => format!("Nothing is handed back: {}. {spent}", p.status.map_or("the run did not end".into(), |(_, why)| esc(why))),
    }
}

const STEP: usize = 124;
const LEFT: usize = 118;

fn diagram(p: &Page<'_>) -> Result<String> {
    let x = |at: usize| LEFT + at * STEP;
    let place = |id: &str| p.saves.iter().position(|s| s.id == id).map(x);
    let (machine, thinking) = (74, 118);
    let last = x(p.saves.len().saturating_sub(1));
    let mut branches: Vec<&Cell> = p.cells.iter().collect();
    branches.sort_by_key(|cell| (std::cmp::Reverse(place(&cell.save)), cell.policy));
    let carried = p.candidate.filter(|c| p.handed.is_some() && matches!(c.policy, Policy::Graft | Policy::AsIs));
    let rows = branches.len() + usize::from(carried.is_some());
    let height = 182 + rows * 74;
    let reach = |from: Option<usize>, more: usize| from.unwrap_or(0) + more;
    let widest = branches.iter().map(|cell| reach(place(&cell.save), 176 + 22 * p.trials.len().div_ceil(2) + 290)).max().unwrap_or(0);
    let width = (last + 60).max(widest).max(carried.map_or(0, |_| last + 400)).max(1000);
    let mut s = String::new();
    write!(s, "<svg viewBox=\"0 0 {width} {height}\" style=\"max-width:{width}px\" role=\"img\" aria-label=\"The run as two rails with a save at every step\">")?;
    let line = |x1: usize, y1: usize, x2: usize, y2: usize, color: &str, dead: bool| {
        format!("<line x1=\"{x1}\" y1=\"{y1}\" x2=\"{x2}\" y2=\"{y2}\" stroke=\"var(--{})\" stroke-width=\"5\" stroke-linecap=\"round\"{}/>", if dead { "dead" } else { color }, if dead { " stroke-dasharray=\"2 11\"" } else { "" })
    };
    write!(s, "<text x=\"0\" y=\"{}\" class=\"small\">Machine</text><text x=\"0\" y=\"{}\" class=\"small\">Thinking</text>", machine + 5, thinking + 5)?;

    // The run itself. The machine's rail is cut where the first save that cannot end right follows a living one.
    let mut cut = None;
    for (at, save) in p.saves.iter().enumerate() {
        let from = if at == 0 { x(0) - 34 } else { x(at - 1) };
        let was = at == 0 || p.saves[at - 1].alive();
        if was && !save.alive() {
            let middle = usize::midpoint(from, x(at));
            s.push_str(&line(from, machine, middle - 12, machine, "machine", false));
            s.push_str(&line(middle + 14, machine, x(at), machine, "machine", true));
            cut = Some((middle, save));
        } else {
            s.push_str(&line(from, machine, x(at), machine, "machine", !save.alive()));
        }
        s.push_str(&line(from, thinking, x(at), thinking, "thinking", false));
    }

    // Branches, one row each, from the save they start at.
    let mut y = 214;
    for cell in &branches {
        let Some(from) = place(&cell.save) else { continue };
        let chosen = p.candidate.is_some_and(|c| p.handed.is_some() && c.policy == cell.policy && c.machine_from == cell.save);
        let end = from + 176;
        s.push_str(&bend(from, machine, y, end, "machine"));
        if cell.policy == Policy::Keep {
            s.push_str(&bend(from + 9, thinking, y + 18, end, "thinking"));
        } else {
            write!(s, "<circle cx=\"{}\" cy=\"{}\" r=\"6\" fill=\"var(--panel)\" stroke=\"var(--thinking)\" stroke-width=\"4\"/>", from + 62, y + 18)?;
            s.push_str(&line(from + 70, y + 18, end, y + 18, "thinking", false));
        }
        let name = if cell.policy == Policy::Keep { "KEEP the conversation" } else { "RESET the conversation" };
        let trials: Vec<&&Trial> = p.trials.iter().filter(|t| t.save == cell.save && t.policy == cell.policy).collect();
        for (at, trial) in trials.iter().enumerate() {
            let cx = end + 20 + at * 22;
            let (color, mark) = match trial.outcome {
                Outcome::Pass => ("good", "✓"),
                outcome if outcome.valid() => ("bad", "✗"),
                _ => ("dead", "?"),
            };
            let tip = format!("{} {}\n{}\n{} tokens out, {:.0} s", trial.id, trial.outcome, if trial.why.is_empty() { "every row right".into() } else { trial.why.join("\n") }, trial.usage.output, talk::seconds(trial.ms));
            write!(s, "<g data-tip=\"{}\"><circle cx=\"{cx}\" cy=\"{}\" r=\"9\" fill=\"var(--{color})\"/><text x=\"{cx}\" y=\"{}\" text-anchor=\"middle\" class=\"mark\" font-size=\"12\">{mark}</text></g>", esc(&tip), y + 9, y + 13)?;
        }
        let words = end + 26 + trials.len() * 22;
        write!(s, "<text x=\"{words}\" y=\"{}\" class=\"name\">{} pass</text>", y + 5, cell.count)?;
        write!(s, "<text x=\"{words}\" y=\"{}\" class=\"small\">{name}{}</text>", y + 23, if chosen { ", and handed back" } else { "" })?;
        y += 74;
    }
    if let Some(candidate) = carried
        && let Some(from) = place(&candidate.machine_from)
    {
        let source = candidate.source_from.as_deref().and_then(place);
        let end = source.map_or(from + 150, |source| source + 60).max(from + 150);
        s.push_str(&bend(from, machine, y, end, "machine"));
        if let Some(source) = source {
            write!(s, "<path d=\"M{source} {} V{}\" stroke=\"var(--ink)\" stroke-width=\"2.5\" fill=\"none\"/><path d=\"M{} {} l7 12 l7 -12 z\" fill=\"var(--ink)\"/>", thinking + 9, y - 14, source - 7, y - 16)?;
            write!(s, "<text x=\"{}\" y=\"{}\" class=\"small\">only its code</text>", source + 10, y - 24)?;
        }
        write!(s, "<circle cx=\"{}\" cy=\"{y}\" r=\"10\" fill=\"var(--good)\"/><text x=\"{}\" y=\"{}\" text-anchor=\"middle\" class=\"mark\" font-size=\"13\">✓</text>", end + 14, end + 14, y + 4)?;
        write!(s, "<text x=\"{}\" y=\"{}\" class=\"name\">Handed back</text><text x=\"{}\" y=\"{}\" class=\"small\">{}, no model asked</text>", end + 32, y, end + 32, y + 18, if source.is_some() { "right code on living memory" } else { "as it was saved" })?;
    }

    // Stations last, on top of every rail.
    for (at, save) in p.saves.iter().enumerate() {
        let x = x(at);
        let check = p.checks.get(save.manifest.tree_digest.as_str());
        let machine_says = if save.alive() { "Machine alive".to_owned() } else { save.problems.iter().map(ToString::to_string).collect::<Vec<_>>().join("\n") };
        let code_says = check.map_or("Code not checked: not needed".to_owned(), |c| if c.built { format!("Code passes {} of {} unseen cases", c.passed, c.of) } else { "Code does not compile".into() });
        let tip = format!("{}, after {}\n{machine_says}\n{} rows in the ledger, {} waiting in memory\n{code_says}\n{} messages\nKept for good after {} ms", save.id, save.after.replace('_', " "), save.manifest.ledger_rows, save.manifest.pending.len(), save.messages, save.kept_ms);
        write!(s, "<g class=\"station\" tabindex=\"0\" data-tip=\"{}\"><rect class=\"plate\" x=\"{}\" y=\"30\" width=\"72\" height=\"136\" rx=\"4\" fill=\"transparent\"/>", esc(&tip), x - 36)?;
        write!(s, "<line x1=\"{x}\" y1=\"{machine}\" x2=\"{x}\" y2=\"{thinking}\" stroke=\"var(--ink)\" stroke-width=\"3\"/>")?;
        write!(s, "<circle cx=\"{x}\" cy=\"{machine}\" r=\"8\" fill=\"var(--{})\" stroke=\"var(--panel)\" stroke-width=\"2\"/><circle cx=\"{x}\" cy=\"{thinking}\" r=\"8\" fill=\"var(--thinking)\" stroke=\"var(--panel)\" stroke-width=\"2\"/>", if save.alive() { "machine" } else { "dead" })?;
        write!(s, "<text x=\"{x}\" y=\"50\" text-anchor=\"middle\" class=\"name\">{}</text><text x=\"{x}\" y=\"147\" text-anchor=\"middle\" class=\"small\">{}</text>", save.id, esc(short(&save.after)))?;
        if let Some(check) = check {
            let (color, words) = if check.pass() { ("good", "✓ code right") } else { ("bad", "✗ code wrong") };
            write!(s, "<text x=\"{x}\" y=\"163\" text-anchor=\"middle\" style=\"fill:var(--{color});font-size:13px;font-weight:700\">{words}</text>")?;
        }
        s.push_str("</g>");
    }
    if let Some((x, save)) = cut {
        write!(s, "<path d=\"M{} {} l16 24 M{} {} l-16 24\" stroke=\"var(--bad)\" stroke-width=\"5\" stroke-linecap=\"round\"/>", x - 7, machine - 12, x + 9, machine - 12)?;
        let words = match save.problems.first() {
            Some(crate::task::Problem::LostInput { receipts }) => format!("{} deliveries lost", receipts.len()),
            Some(crate::task::Problem::WrongRow { .. }) => "wrong rows, for good".into(),
            Some(_) => "no longer the same".into(),
            None => String::new(),
        };
        write!(s, "<text x=\"{x}\" y=\"20\" text-anchor=\"middle\" style=\"fill:var(--bad);font-size:14px;font-weight:700\">{words}</text>")?;
    }
    s.push_str("</svg>");
    Ok(s)
}

/// A rail that leaves another at a switch and runs on beside it.
fn bend(x: usize, from: usize, to: usize, end: usize, color: &str) -> String {
    format!("<path d=\"M{x} {from} V{} Q{x} {to} {} {to} H{end}\" stroke=\"var(--{color})\" stroke-width=\"5\" fill=\"none\" stroke-linecap=\"round\"/>", to - 22, x + 22)
}

fn short(after: &str) -> &str {
    match after {
        "nothing yet" => "start",
        "write_file" => "wrote code",
        "build_and_test" => "built, tested",
        "process_next" => "used deliveries",
        "restart_intake" => "restarted",
        _ => "several steps",
    }
}

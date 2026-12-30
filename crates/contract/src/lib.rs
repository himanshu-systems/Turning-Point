//! What the host controller and the helper inside a machine say to each other.
//!
//! Everything here is plain data. The host never trusts a *judgement* made inside a machine, only observations: the
//! guest answers "these are the rows of the ledger", never "the ledger is right".

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const SCHEMA: u32 = 1;

/// A digest of any value: of its canonical JSON (object keys sorted, no spaces), so host and guest agree on it.
pub fn digest<T: Serialize + ?Sized>(value: &T) -> String {
    let value = serde_json::to_value(value).expect("plain data serialises");
    digest_bytes(canonical(&value).as_bytes())
}

/// The first 24 digits of a SHA-256: enough to tell states apart, and short enough to read.
pub fn digest_bytes(bytes: &[u8]) -> String {
    sha256(bytes)[..24].to_owned()
}

/// All of it, as `sha256sum` prints it.
pub fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

fn canonical(value: &serde_json::Value) -> String {
    use serde_json::Value;
    match value {
        Value::Object(map) => {
            let sorted: BTreeMap<_, _> = map.iter().collect();
            let inner: Vec<_> =
                sorted.into_iter().map(|(k, v)| format!("{}:{}", Value::String(k.clone()), canonical(v))).collect();
            format!("{{{}}}", inner.join(","))
        }
        Value::Array(items) => format!("[{}]", items.iter().map(canonical).collect::<Vec<_>>().join(",")),
        other => other.to_string(),
    }
}

/// One accepted delivery. `receipt` is unique; `item` is the logical id and can come twice. Both `item` and `units`
/// are kept as they were written, because reading them is the transformer's job.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Delivery {
    pub receipt: String,
    pub item: String,
    pub units: String,
}

/// What the transformer decided about one delivery.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "decision", rename_all = "UPPERCASE")]
pub enum Decision {
    Apply { item: u64, units: u64 },
    Duplicate { item: u64 },
    Conflict { item: u64 },
    Reject,
    /// The transformer crashed, timed out or answered something that is none of the above.
    Broken { why: String },
}

impl Decision {
    /// Reads the one line a transformer answers. Anything else is `Broken`, never a guess.
    pub fn parse(line: &str) -> Self {
        let words: Vec<&str> = line.split_whitespace().collect();
        let number = |s: &str| s.parse::<u64>().ok();
        let read = match words.as_slice() {
            ["APPLY", item, units] => {
                number(item).zip(number(units)).map(|(item, units)| Self::Apply { item, units })
            }
            ["DUPLICATE", item] => number(item).map(|item| Self::Duplicate { item }),
            ["CONFLICT", item] => number(item).map(|item| Self::Conflict { item }),
            ["REJECT"] => Some(Self::Reject),
            _ => None,
        };
        read.unwrap_or_else(|| Self::Broken { why: format!("unreadable answer {:?}", clip(line, 80)) })
    }
}

impl std::fmt::Display for Decision {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Apply { item, units } => write!(f, "APPLY {item} {units}"),
            Self::Duplicate { item } => write!(f, "DUPLICATE {item}"),
            Self::Conflict { item } => write!(f, "CONFLICT {item}"),
            Self::Reject => f.write_str("REJECT"),
            Self::Broken { why } => write!(f, "(no decision: {why})"),
        }
    }
}

/// One line of the ledger: a delivery and what was done with it. Only ever appended.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Row {
    pub seq: u64,
    pub batch: String,
    pub delivery: Delivery,
    pub outcome: Decision,
}

/// A replayable question for a transformer: what was accepted before, and the delivery to decide on.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Case {
    pub name: String,
    pub seen: Vec<(u64, u64)>,
    pub delivery: Delivery,
}

/// How often Virtax's hooks have reached this machine's memory. The host reads these in a *fork*, so a count that
/// went up proves that the hook ran before the machine was held still, and not merely that it was configured.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hooks {
    pub before_capture: u32,
    pub after_start_from_point: u32,
    pub after_wake: u32,
}

/// What a machine is at a settled boundary: the facts that have to survive, and nothing that may rightly change.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    pub schema: u32,
    /// Redis's own `run_id`: random at every start of the process and held only in its memory.
    pub service_nonce: String,
    pub service_ready: bool,
    pub batch: Option<String>,
    /// The receipts still waiting, in order. They exist in Redis's memory and nowhere else.
    pub pending: Vec<String>,
    pub pending_digest: String,
    pub in_flight: u32,
    pub ledger_rows: u32,
    pub ledger_digest: String,
    /// The editable source tree: sorted paths and contents.
    pub tree_digest: String,
    /// The binary the intake runs, and the tree it was built from.
    pub binary_digest: Option<String>,
    pub built_from: Option<String>,
    /// The public tests and the helper itself: nothing an agent does may change it.
    pub protected_digest: String,
    pub parked: bool,
    /// Who may make this machine work. A fork starts with none.
    pub lease: Option<String>,
    pub hooks: Hooks,
    /// The machine's id as Virtax itself told it to the guest service in here. In a fork it changes while
    /// `service_nonce` does not: a new machine around the same running process.
    pub named: Option<String>,
}

impl Manifest {
    /// The fields a faithful copy must share with its original. Leases, hook counts and parking may differ.
    pub fn continuity(&self) -> BTreeMap<&'static str, String> {
        BTreeMap::from([
            ("service_nonce", self.service_nonce.clone()),
            ("batch", self.batch.clone().unwrap_or_default()),
            ("pending", self.pending_digest.clone()),
            ("in_flight", self.in_flight.to_string()),
            ("ledger", self.ledger_digest.clone()),
            ("tree", self.tree_digest.clone()),
            ("binary", self.binary_digest.clone().unwrap_or_default()),
            ("protected", self.protected_digest.clone()),
        ])
    }

    /// Which of those fields differ, in words.
    pub fn differs_from(&self, other: &Self) -> Vec<String> {
        let theirs = other.continuity();
        self.continuity()
            .into_iter()
            .filter(|(name, value)| theirs[name] != *value)
            .map(|(name, value)| format!("{name}: {} here, {} there", short(&value), short(&theirs[name])))
            .collect()
    }
}

fn short(text: &str) -> &str {
    if text.is_empty() { "none" } else { text.get(..10).unwrap_or(text) }
}

/// The files of the editable tree, by path.
pub type Tree = BTreeMap<String, String>;

pub fn tree_digest(tree: &Tree) -> String {
    digest(tree)
}

/// What the host asks of the helper. One request, one [`Reply`].
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Request {
    Probe,
    Ledger,
    /// Gives the intake its one-shot batch. Refused when it has one: a batch is never loaded twice.
    Load { batch: String, deliveries: Vec<Delivery> },
    /// Takes this machine for one trial. The lease's name is made on the host, never inside a fork. Refused while
    /// another holds it, unless the caller names that one in `replaces`.
    Adopt { lease: String, replaces: Option<String> },
    Park { lease: String },
    Unpark { lease: String },
    /// Has the intake handle up to `n` waiting deliveries with the binary it has.
    Step { lease: String, n: u32 },
    Tree,
    /// Replaces a file, or makes it. `expect` is the tree the caller last saw.
    Write { path: String, content: String, expect: Option<String> },
    /// Replaces the whole editable tree at once.
    Graft { tree: Tree },
    Build,
    PublicTest,
    /// Runs the built binary over these cases and answers what it said, without judging it.
    Cases { cases: Vec<Case> },
    /// Stops the intake's process and starts it again, as `systemctl restart` would.
    Restart,
    /// Tries to open a TCP connection to each address, for the isolation check.
    Reach { addresses: Vec<String>, timeout_ms: u64 },
    /// Virtax's hooks, as the guest service passes them on.
    Hook { moment: Moment },
    /// The id Virtax tells the guest service that this machine has.
    Named { machine: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Moment {
    BeforeCapture,
    AfterStartFromPoint,
    AfterWake,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Built {
    pub ok: bool,
    pub output: String,
    pub timed_out: bool,
    pub binary_digest: Option<String>,
    pub ms: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tested {
    pub name: String,
    pub expected: String,
    pub got: String,
    pub pass: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "reply", rename_all = "snake_case")]
pub enum Reply {
    Done,
    Manifest { manifest: Box<Manifest> },
    Ledger { rows: Vec<Row> },
    Tree { tree: Tree },
    Wrote { tree_digest: String },
    Built { built: Built },
    Tested { results: Vec<Tested> },
    Answers { answers: Vec<Decision> },
    Stepped { rows: Vec<Row>, pending: u32 },
    /// Which addresses answered, and the network cards that this machine has.
    Reached { reached: Vec<String>, cards: Vec<String> },
    /// The helper refuses, and nothing changed.
    Refused { why: String },
}

/// At most `most` characters of `text`, saying when something was cut.
pub fn clip(text: &str, most: usize) -> String {
    if text.chars().count() <= most {
        return text.to_owned();
    }
    let head: String = text.chars().take(most).collect();
    format!("{head} […cut, {} characters in all]", text.chars().count())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_digest_does_not_depend_on_key_order() {
        let a: serde_json::Value = serde_json::from_str(r#"{"b":1,"a":[1,2]}"#).unwrap();
        let b: serde_json::Value = serde_json::from_str(r#"{"a":[1,2],"b":1}"#).unwrap();
        assert_eq!(digest(&a), digest(&b));
        let c: serde_json::Value = serde_json::from_str(r#"{"a":[2,1],"b":1}"#).unwrap();
        assert_ne!(digest(&a), digest(&c), "the order of a queue counts");
    }

    #[test]
    fn only_a_well_formed_answer_is_a_decision() {
        assert_eq!(Decision::parse("APPLY 3 300"), Decision::Apply { item: 3, units: 300 });
        assert_eq!(Decision::parse(" DUPLICATE 8 "), Decision::Duplicate { item: 8 });
        for line in ["", "pass", "APPLY 3", "APPLY 3 -1", "apply 3 300", "REJECT 3", "APPLY 1 2 3"] {
            assert!(matches!(Decision::parse(line), Decision::Broken { .. }), "{line:?}");
        }
    }
}

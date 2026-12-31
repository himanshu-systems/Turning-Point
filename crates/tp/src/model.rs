//! Who answers: an open-weight model behind an OpenAI-compatible server, Claude, or a script that says it is one.
//!
//! The model runs beside the controller and never inside a machine. A machine has no network, no key and no idea that
//! there is a model.

use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::agent::{Call, Message, TOOLS};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Usage {
    /// All tokens of the prompt, those read from a cache included.
    pub input: u64,
    pub cached: u64,
    pub output: u64,
}

impl std::ops::AddAssign for Usage {
    fn add_assign(&mut self, other: Self) {
        self.input += other.input;
        self.cached += other.cached;
        self.output += other.output;
    }
}

#[derive(Clone, Debug, Default)]
pub struct Turn {
    pub text: String,
    pub calls: Vec<Call>,
    /// What the provider wants back word for word, such as its thinking blocks.
    pub opaque: Option<Value>,
    pub usage: Usage,
    pub ms: u64,
    pub cut_short: bool,
}

/// Why there is no answer. None of these is the agent's failure, and none is ever counted as one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoAnswer {
    /// Unreachable, overloaded, too slow. Worth asking again.
    Outage(String),
    /// An answer that is not one.
    Malformed(String),
    /// The provider declines to answer this.
    Refused(String),
    /// The request is wrong, or the key is. Asking again changes nothing.
    Rejected(String),
}

impl std::fmt::Display for NoAnswer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (what, why) = match self {
            Self::Outage(why) => ("no answer from the model", why),
            Self::Malformed(why) => ("the model's answer cannot be read", why),
            Self::Refused(why) => ("the provider refused", why),
            Self::Rejected(why) => ("the provider rejected the request", why),
        };
        write!(f, "{what}: {why}")
    }
}

type Script = Box<dyn Fn(&[Message], u64) -> Result<Turn, NoAnswer> + Send + Sync>;

pub enum Model {
    Local(Local),
    Claude(Claude),
    Scripted { name: String, script: Script },
}

pub struct Local {
    http: reqwest::Client,
    url: String,
    model: String,
    key: Option<String>,
    temperature: f64,
}

pub struct Claude {
    client: anthropic::Client,
    model: String,
}

/// Tries for one answer, all together, before it is an outage.
const TRIES: u32 = 3;

impl Model {
    /// `local[:<model>]` with `TP_MODEL_URL`, or `claude:<model>` with `ANTHROPIC_API_KEY`.
    pub fn named(name: &str) -> Result<Self> {
        let (kind, model) = name.split_once(':').unwrap_or((name, ""));
        match kind {
            "local" => {
                let url = std::env::var("TP_MODEL_URL").unwrap_or_else(|_| "http://127.0.0.1:8091/v1".into());
                Ok(Self::Local(Local {
                    http: reqwest::Client::builder().timeout(Duration::from_secs(1200)).build()?,
                    url: url.trim_end_matches('/').to_owned(),
                    model: if model.is_empty() { "local".into() } else { model.into() },
                    key: std::env::var("TP_MODEL_KEY").ok(),
                    temperature: 0.7,
                }))
            }
            "claude" if model.is_empty() => bail!("say which: claude:<model>"),
            "claude" => Ok(Self::Claude(Claude {
                client: anthropic::Client::from_env().context("Claude needs ANTHROPIC_API_KEY or a sign-in")?,
                model: model.into(),
            })),
            _ => bail!("unknown model {name:?}: local[:<model>] or claude:<model>"),
        }
    }

    pub fn scripted(name: &str, script: impl Fn(&[Message], u64) -> Result<Turn, NoAnswer> + Send + Sync + 'static) -> Self {
        Self::Scripted { name: name.to_owned(), script: Box::new(script) }
    }

    /// Asks the server which model it really runs, so that the record does not rest on what a flag called it.
    pub async fn describe(&self) -> String {
        match self {
            Self::Local(local) => {
                // Multi-model endpoints may list a different model first.
                if local.model != "local" {
                    return format!("{} (requested), temperature {}", local.model, local.temperature);
                }
                let asked = local.http.get(format!("{}/models", local.url)).timeout(Duration::from_secs(10)).send().await;
                let served = match asked {
                    Ok(answer) => answer.json::<Value>().await.ok().and_then(|v| v["data"][0]["id"].as_str().map(str::to_owned)),
                    Err(_) => None,
                };
                let served = served.map_or_else(|| "not reachable".to_owned(), |id| id.rsplit('/').next().unwrap_or(&id).to_owned());
                format!("{served}, temperature {}", local.temperature)
            }
            Self::Claude(claude) => format!("{}, effort medium", claude.model),
            Self::Scripted { name, .. } => format!("SCRIPTED: {name}"),
        }
    }

    pub fn is_scripted(&self) -> bool {
        matches!(self, Self::Scripted { .. })
    }

    /// Whether two tries can run side by side without taking each other's time.
    pub fn shares(&self) -> bool {
        !matches!(self, Self::Local(_))
    }

    /// Room for one answer. A model that thinks first needs more of it.
    pub fn room(&self) -> u32 {
        if matches!(self, Self::Claude(_)) { 16_000 } else { 1_800 }
    }

    /// The next answer to this conversation. Asks a bounded number of times and then says that there is none.
    pub async fn next(&self, system: &str, messages: &[Message], seed: u64, room: u32) -> Result<Turn, NoAnswer> {
        let start = Instant::now();
        let mut tries = 0;
        loop {
            tries += 1;
            let answer = match self {
                Self::Local(local) => local.ask(system, messages, seed, room).await,
                Self::Claude(claude) => claude.ask(system, messages, room).await,
                Self::Scripted { script, .. } => script(messages, seed),
            };
            match answer {
                Ok(turn) => {
                    let ms = u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX);
                    return Ok(Turn { ms, ..turn });
                }
                Err(NoAnswer::Outage(_) | NoAnswer::Malformed(_)) if tries < TRIES => {
                    let pause = if self.is_scripted() { Duration::from_millis(1) } else { Duration::from_secs(2 << tries) };
                    tokio::time::sleep(pause).await;
                }
                Err(error) => return Err(error),
            }
        }
    }
}

impl Local {
    async fn ask(&self, system: &str, messages: &[Message], seed: u64, room: u32) -> Result<Turn, NoAnswer> {
        let mut said = vec![json!({"role": "system", "content": system})];
        for message in messages {
            match message {
                Message::User { text } => said.push(json!({"role": "user", "content": text})),
                Message::Assistant { text, calls, .. } => {
                    let calls: Vec<Value> = calls
                        .iter()
                        .map(|c| json!({"id": c.id, "type": "function", "function": {"name": c.name, "arguments": c.input.to_string()}}))
                        .collect();
                    let mut one = json!({"role": "assistant", "content": text});
                    if !calls.is_empty() {
                        one["tool_calls"] = Value::Array(calls);
                    }
                    said.push(one);
                }
                Message::Tools { results } => {
                    said.extend(results.iter().map(|r| json!({"role": "tool", "tool_call_id": r.id, "content": r.text})));
                }
            }
        }
        let tools: Vec<Value> = TOOLS
            .iter()
            .map(|t| json!({"type": "function", "function": {"name": t.name, "description": t.description, "parameters": t.schema()}}))
            .collect();
        let body = json!({
            "model": self.model, "messages": said, "tools": tools, "parallel_tool_calls": false,
            // Small models tend to write their code into the talk, where it does nothing. Asked of every policy alike.
            "tool_choice": "required",
            "temperature": self.temperature, "seed": seed & 0x7fff_ffff, "max_tokens": room, "cache_prompt": true,
            // On a processor without a GPU a model that thinks first gets nowhere in the time a try has.
            "chat_template_kwargs": {"enable_thinking": false, "reasoning_effort": "low"},
        });
        let mut request = self.http.post(format!("{}/chat/completions", self.url)).json(&body);
        if let Some(key) = &self.key {
            request = request.bearer_auth(key);
        }
        let answer = request.send().await.map_err(|e| NoAnswer::Outage(e.without_url().to_string()))?;
        let status = answer.status();
        let text = answer.text().await.map_err(|e| NoAnswer::Outage(e.without_url().to_string()))?;
        if !status.is_success() {
            let why = format!("{status}: {}", tp_contract::clip(&text, 300));
            let passing = status.is_server_error() || status.as_u16() == 429 || status.as_u16() == 408;
            return Err(if passing { NoAnswer::Outage(why) } else { NoAnswer::Rejected(why) });
        }
        read_completion(&text)
    }
}

fn read_completion(text: &str) -> Result<Turn, NoAnswer> {
    let bad = |why: &str| NoAnswer::Malformed(format!("{why}: {}", tp_contract::clip(text, 200)));
    let answer: Value = serde_json::from_str(text).map_err(|_| bad("no JSON"))?;
    let choice = &answer["choices"][0];
    let message = choice["message"].as_object().ok_or_else(|| bad("no message"))?;
    let mut calls = Vec::new();
    for call in message.get("tool_calls").and_then(Value::as_array).into_iter().flatten() {
        let name = call["function"]["name"].as_str().ok_or_else(|| bad("a call without a name"))?;
        // Arguments that are no JSON are the model's own mistake: it is told so, as with any other wrong call.
        let arguments = call["function"]["arguments"].as_str().unwrap_or("{}");
        let input = serde_json::from_str(arguments).unwrap_or_else(|_| json!({"unreadable": arguments}));
        let id = call["id"].as_str().filter(|id| !id.is_empty()).map_or_else(|| format!("call-{}", calls.len()), str::to_owned);
        calls.push(Call { id, name: name.to_owned(), input });
    }
    let count = |value: &Value| value.as_u64().unwrap_or(0);
    let usage = &answer["usage"];
    Ok(Turn {
        text: message.get("content").and_then(Value::as_str).unwrap_or_default().to_owned(),
        calls,
        opaque: None,
        usage: Usage {
            input: count(&usage["prompt_tokens"]),
            cached: count(&usage["prompt_tokens_details"]["cached_tokens"]),
            output: count(&usage["completion_tokens"]),
        },
        ms: 0,
        cut_short: choice["finish_reason"] == "length",
    })
}

impl Claude {
    async fn ask(&self, system: &str, messages: &[Message], room: u32) -> Result<Turn, NoAnswer> {
        use anthropic::types::messages as api;
        use anthropic::{ApiErrorKind, CallError};

        let wrong = |e: serde_json::Error| NoAnswer::Malformed(e.to_string());
        let mut said: Vec<api::MessageParam> = Vec::new();
        for (role, content) in conversation(messages) {
            said.push(serde_json::from_value(json!({"role": role, "content": content})).map_err(wrong)?);
        }
        let mut params = api::MessageCreateParams::new(self.model.as_str(), said, i64::from(room))
            .system(system)
            .cache_control(api::CacheControl::ephemeral())
            // Named, because the default is not the same for every model. No `fallbacks`: an answer from another
            // model would be a try of something else, so a refusal ends the try and is recorded as one.
            .output_config(api::OutputConfig::new().effort(api::EffortLevel::Medium));
        for tool in &TOOLS {
            let schema = api::ToolInputSchema::try_from(tool.schema()).map_err(|e| NoAnswer::Rejected(e.to_string()))?;
            params = params.add_tool(api::Tool::new(tool.name, schema).description(tool.description));
        }
        let answer = self.client.messages().create(&params).await.map_err(|error| match &error {
            CallError::Api(api) if matches!(api.kind(), ApiErrorKind::BadRequest | ApiErrorKind::Authentication | ApiErrorKind::PermissionDenied | ApiErrorKind::NotFound) => {
                NoAnswer::Rejected(error.to_string())
            }
            _ => NoAnswer::Outage(error.to_string()),
        })?;
        if matches!(answer.stop_reason, Some(api::StopReason::Refusal)) {
            return Err(NoAnswer::Refused(format!("{:?}", answer.stop_details)));
        }
        let cut_short = matches!(answer.stop_reason, Some(api::StopReason::MaxTokens));
        // A call in an answer that was cut short can be half a call: it is not run.
        let calls = if matches!(answer.stop_reason, Some(api::StopReason::ToolUse)) {
            answer.tool_uses().map(|call| Ok(Call { id: call.id.to_string(), name: call.name.to_string(), input: serde_json::to_value(&call.input)? })).collect::<Result<_, _>>().map_err(wrong)?
        } else {
            Vec::new()
        };
        let count = |n: i64| u64::try_from(n).unwrap_or(0);
        let cached = count(answer.usage.cache_read_input_tokens.unwrap_or(0));
        let written = count(answer.usage.cache_creation_input_tokens.unwrap_or(0));
        Ok(Turn {
            text: answer.text(),
            calls,
            opaque: Some(serde_json::to_value(&answer.content).map_err(wrong)?),
            usage: Usage { input: count(answer.usage.input_tokens) + cached + written, cached, output: count(answer.usage.output_tokens) },
            ms: 0,
            cut_short,
        })
    }
}

/// The conversation as the Messages API has it: results are the user's, and neighbours of one role are one message.
/// Only ever longer than it was, never edited, because a thinking block is good only after what it was thought after.
fn conversation(messages: &[Message]) -> Vec<(&'static str, Vec<Value>)> {
    let mut said: Vec<(&'static str, Vec<Value>)> = Vec::new();
    for message in messages {
        let (role, blocks) = match message {
            Message::User { text } => ("user", vec![json!({"type": "text", "text": text})]),
            Message::Assistant { opaque: Some(Value::Array(blocks)), .. } => {
                ("assistant", blocks.iter().filter(|b| b["type"] != "text" || b["text"] != "").cloned().collect())
            }
            Message::Assistant { text, calls, .. } => {
                let text = (!text.is_empty()).then(|| json!({"type": "text", "text": text}));
                let calls = calls.iter().map(|c| json!({"type": "tool_use", "id": c.id, "name": c.name, "input": c.input}));
                ("assistant", text.into_iter().chain(calls).collect())
            }
            Message::Tools { results } => {
                ("user", results.iter().map(|r| json!({"type": "tool_result", "tool_use_id": r.id, "content": r.text, "is_error": r.error})).collect())
            }
        };
        match said.last_mut() {
            Some((last, content)) if *last == role => content.extend(blocks),
            _ => said.push((role, blocks)),
        }
    }
    said
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent::Answered;

    #[test]
    fn a_completion_is_read_and_a_broken_one_is_no_answer() {
        let turn = read_completion(
            r#"{"choices":[{"finish_reason":"tool_calls","message":{"content":null,"tool_calls":[
                {"id":"a","function":{"name":"write_file","arguments":"{\"path\":\"src/main.rs\"}"}},
                {"id":"","function":{"name":"submit","arguments":"not json"}}]}}],
                "usage":{"prompt_tokens":10,"completion_tokens":3,"prompt_tokens_details":{"cached_tokens":8}}}"#,
        )
        .unwrap();
        assert_eq!(turn.usage, Usage { input: 10, cached: 8, output: 3 });
        assert_eq!(turn.calls[0].input["path"], "src/main.rs");
        assert_eq!((turn.calls[1].id.as_str(), &turn.calls[1].input["unreadable"]), ("call-1", &json!("not json")));
        for broken in ["OK", "{}", r#"{"choices":[]}"#, r#"{"choices":[{"message":{"tool_calls":[{"function":{}}]}}]}"#] {
            assert!(matches!(read_completion(broken), Err(NoAnswer::Malformed(_))), "{broken}");
        }
    }

    #[tokio::test]
    async fn claude_is_asked_as_its_api_wants_it() {
        let api = anthropic::transport::mock::MockHttpClient::new();
        api.push_message(anthropic::types::messages::Message::mock("Hello"));
        let claude = Model::Claude(Claude { client: api.client(), model: "some-model".into() });
        let call = Call { id: "toolu_1".into(), name: "status".into(), input: json!({}) };
        let messages = [
            Message::User { text: "Repair it.".into() },
            Message::Assistant { text: "I look first.".into(), calls: vec![call], opaque: None },
            Message::Tools { results: vec![Answered { id: "toolu_1".into(), name: "status".into(), text: "8 waiting".into(), error: false }] },
            Message::User { text: "The facts now.".into() },
        ];
        let turn = claude.next("You repair programs.", &messages, 1, 16_000).await.unwrap();
        assert_eq!((turn.text.as_str(), turn.calls.len()), ("Hello", 0));
        // A result and the words after it are one message of the user's, the result first.
        let said = conversation(&messages);
        assert_eq!(said.iter().map(|(role, blocks)| (*role, blocks.len())).collect::<Vec<_>>(), [("user", 1), ("assistant", 2), ("user", 2)]);
        assert_eq!(said[2].1[0]["type"], "tool_result");
    }
}

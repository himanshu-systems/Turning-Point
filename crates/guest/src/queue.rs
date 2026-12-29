//! The intake's queue: the state that no file has.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use tp_contract::Delivery;

/// Where deliveries wait. Its whole content is lost when its process ends, by design: a volatile intake that nobody
/// can replay is the case a file restore cannot help with.
pub trait Queue: Send {
    /// Random at every start of the process, and held only in its memory.
    fn nonce(&mut self) -> io::Result<String>;
    fn batch(&mut self) -> io::Result<Option<String>>;
    fn load(&mut self, batch: &str, deliveries: &[Delivery]) -> io::Result<()>;
    fn pending(&mut self) -> io::Result<Vec<Delivery>>;
    fn in_flight(&mut self) -> io::Result<u32>;
    /// Moves the first waiting delivery to `in flight` and answers it.
    fn claim(&mut self) -> io::Result<Option<Delivery>>;
    /// The delivery in flight is in the ledger: forgets it.
    fn settle(&mut self) -> io::Result<()>;
    fn restart(&mut self) -> io::Result<()>;
}

/// A real Redis with saving turned off, spoken to over a Unix socket.
pub struct Redis {
    socket: PathBuf,
    program: String,
    child: Option<Child>,
    user: Option<(u32, u32)>,
}

const PENDING: &str = "intake:pending";
const IN_FLIGHT: &str = "intake:in-flight";
const BATCH: &str = "intake:batch";

enum Answer {
    Text(String),
    Number(i64),
    Many(Vec<Answer>),
    Nothing,
}

impl Redis {
    pub fn start(program: &str, socket: PathBuf, user: Option<(u32, u32)>) -> io::Result<Self> {
        let mut redis = Self { socket, program: program.to_owned(), child: None, user };
        redis.spawn()?;
        Ok(redis)
    }

    fn spawn(&mut self) -> io::Result<()> {
        use std::os::unix::process::CommandExt;
        let _ = std::fs::remove_file(&self.socket);
        let mut command = Command::new(&self.program);
        command
            .args(["--port", "0", "--save", "", "--appendonly", "no", "--daemonize", "no", "--unixsocketperm", "700"])
            .arg("--unixsocket")
            .arg(&self.socket)
            .args(["--dir", "/tmp", "--loglevel", "warning"])
            .stdin(Stdio::null())
            .stdout(Stdio::null());
        if let Some((uid, gid)) = self.user {
            command.uid(uid).gid(gid);
        }
        self.child = Some(command.spawn()?);
        let until = Instant::now() + Duration::from_secs(10);
        loop {
            match self.ask(&["PING"]) {
                Ok(_) => return Ok(()),
                Err(error) if Instant::now() > until => return Err(error),
                Err(_) => std::thread::sleep(Duration::from_millis(20)),
            }
        }
    }

    fn ask(&self, words: &[&str]) -> io::Result<Answer> {
        let mut stream = UnixStream::connect(&self.socket)?;
        stream.set_read_timeout(Some(Duration::from_secs(5)))?;
        let mut said = format!("*{}\r\n", words.len());
        for word in words {
            said.push_str(&format!("${}\r\n{word}\r\n", word.len()));
        }
        stream.write_all(said.as_bytes())?;
        Self::read(&mut BufReader::new(stream))
    }

    fn read(from: &mut impl BufRead) -> io::Result<Answer> {
        let mut line = String::new();
        from.read_line(&mut line)?;
        let line = line.trim_end();
        let number = |text: &str| text.parse::<i64>().map_err(io::Error::other);
        match line.split_at_checked(1) {
            Some(("+", text)) => Ok(Answer::Text(text.to_owned())),
            Some((":", text)) => Ok(Answer::Number(number(text)?)),
            Some(("-", text)) => Err(io::Error::other(format!("redis: {text}"))),
            Some(("$", text)) => match usize::try_from(number(text)?) {
                Err(_) => Ok(Answer::Nothing),
                Ok(length) => {
                    let mut bytes = vec![0; length + 2];
                    from.read_exact(&mut bytes)?;
                    bytes.truncate(length);
                    String::from_utf8(bytes).map(Answer::Text).map_err(io::Error::other)
                }
            },
            Some(("*", text)) => {
                (0..number(text)?.max(0)).map(|_| Self::read(from)).collect::<io::Result<_>>().map(Answer::Many)
            }
            _ => Err(io::Error::new(io::ErrorKind::UnexpectedEof, "redis closed the connection")),
        }
    }

    fn list(&self, key: &str) -> io::Result<Vec<Delivery>> {
        let Answer::Many(items) = self.ask(&["LRANGE", key, "0", "-1"])? else {
            return Err(io::Error::other("redis: no list"));
        };
        items
            .into_iter()
            .map(|item| match item {
                Answer::Text(text) => serde_json::from_str(&text).map_err(io::Error::other),
                _ => Err(io::Error::other("redis: a list of something else")),
            })
            .collect()
    }
}

impl Queue for Redis {
    fn nonce(&mut self) -> io::Result<String> {
        let Answer::Text(info) = self.ask(&["INFO", "server"])? else {
            return Err(io::Error::other("redis: no info"));
        };
        info.lines()
            .find_map(|line| line.strip_prefix("run_id:"))
            .map(|id| id.trim().to_owned())
            .ok_or_else(|| io::Error::other("redis: no run_id"))
    }

    fn batch(&mut self) -> io::Result<Option<String>> {
        Ok(match self.ask(&["GET", BATCH])? {
            Answer::Text(batch) => Some(batch),
            _ => None,
        })
    }

    fn load(&mut self, batch: &str, deliveries: &[Delivery]) -> io::Result<()> {
        for delivery in deliveries {
            let text = serde_json::to_string(delivery).map_err(io::Error::other)?;
            self.ask(&["RPUSH", PENDING, &text])?;
        }
        self.ask(&["SET", BATCH, batch]).map(drop)
    }

    fn pending(&mut self) -> io::Result<Vec<Delivery>> {
        self.list(PENDING)
    }

    fn in_flight(&mut self) -> io::Result<u32> {
        match self.ask(&["LLEN", IN_FLIGHT])? {
            Answer::Number(n) => u32::try_from(n).map_err(io::Error::other),
            _ => Err(io::Error::other("redis: no length")),
        }
    }

    fn claim(&mut self) -> io::Result<Option<Delivery>> {
        match self.ask(&["LMOVE", PENDING, IN_FLIGHT, "LEFT", "RIGHT"])? {
            Answer::Text(text) => serde_json::from_str(&text).map(Some).map_err(io::Error::other),
            _ => Ok(None),
        }
    }

    fn settle(&mut self) -> io::Result<()> {
        self.ask(&["DEL", IN_FLIGHT]).map(drop)
    }

    fn restart(&mut self) -> io::Result<()> {
        if let Some(mut child) = self.child.take() {
            if let Some(pid) = rustix::process::Pid::from_raw(child.id().cast_signed()) {
                let _ = rustix::process::kill_process(pid, rustix::process::Signal::TERM);
            }
            child.wait()?;
        }
        self.spawn()
    }
}

impl Drop for Redis {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

/// The same queue as plain data, for the SIMULATED backend: a copy of it stands in for a fork of Redis's memory.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Plain {
    nonce: String,
    batch: Option<String>,
    pending: Vec<Delivery>,
    in_flight: Vec<Delivery>,
}

impl Plain {
    #[must_use]
    pub fn new() -> Self {
        Self { nonce: random_hex(20), batch: None, pending: Vec::new(), in_flight: Vec::new() }
    }
}

impl Default for Plain {
    fn default() -> Self {
        Self::new()
    }
}

fn random_hex(bytes: usize) -> String {
    let mut random = vec![0; bytes];
    std::fs::File::open("/dev/urandom").and_then(|mut file| file.read_exact(&mut random)).expect("/dev/urandom");
    random.iter().map(|b| format!("{b:02x}")).collect()
}

fn the(plain: &std::sync::Mutex<Plain>) -> std::sync::MutexGuard<'_, Plain> {
    plain.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Shared, so that whoever put it into a `World` can still keep what became of it.
impl Queue for std::sync::Arc<std::sync::Mutex<Plain>> {
    fn nonce(&mut self) -> io::Result<String> {
        Ok(the(self).nonce.clone())
    }
    fn batch(&mut self) -> io::Result<Option<String>> {
        Ok(the(self).batch.clone())
    }
    fn load(&mut self, batch: &str, deliveries: &[Delivery]) -> io::Result<()> {
        let mut plain = the(self);
        plain.batch = Some(batch.to_owned());
        plain.pending.extend_from_slice(deliveries);
        Ok(())
    }
    fn pending(&mut self) -> io::Result<Vec<Delivery>> {
        Ok(the(self).pending.clone())
    }
    fn in_flight(&mut self) -> io::Result<u32> {
        Ok(u32::try_from(the(self).in_flight.len()).unwrap_or(u32::MAX))
    }
    fn claim(&mut self) -> io::Result<Option<Delivery>> {
        let mut plain = the(self);
        if plain.pending.is_empty() {
            return Ok(None);
        }
        let delivery = plain.pending.remove(0);
        plain.in_flight.push(delivery.clone());
        Ok(Some(delivery))
    }
    fn settle(&mut self) -> io::Result<()> {
        the(self).in_flight.clear();
        Ok(())
    }
    fn restart(&mut self) -> io::Result<()> {
        *the(self) = Plain::new();
        Ok(())
    }
}

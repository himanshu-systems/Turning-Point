pub mod queue;
pub mod run;
pub mod service;
pub mod world;

use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;

use tp_contract::{Reply, Request};

/// Where the supervisor listens inside a machine. Root's alone.
pub const SOCKET: &str = "/run/tp/supervisor.sock";

/// One request to the supervisor, and its answer.
pub fn ask(socket: &Path, request: &Request) -> io::Result<Reply> {
    let mut stream = UnixStream::connect(socket)?;
    let mut line = serde_json::to_string(request).map_err(io::Error::other)?;
    line.push('\n');
    stream.write_all(line.as_bytes())?;
    let mut answer = String::new();
    BufReader::new(stream).read_line(&mut answer)?;
    serde_json::from_str::<Result<Reply, String>>(&answer).map_err(io::Error::other)?.map_err(io::Error::other)
}

//! `tp-guest boot` is what the machine runs: it starts Redis and then serves requests on a socket only root can open.
//! `tp-guest rpc` passes one request from its input to it, and is what the host runs with `machine.exec`.
//! `tp-guest service` is what Virtax's init runs beside them, for its hooks.
//! `tp-guest tick` speaks every millisecond: whoever listens hears how long the machine is held still.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use tp_guest::queue::Redis;
use tp_guest::world::World;

const REDIS_USER: (u32, u32) = (990, 990);
const AGENT_USER: (u32, u32) = (991, 991);

fn main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let done = match words.as_slice() {
        ["boot"] => boot(),
        ["rpc"] => rpc(),
        ["tick"] => tick(),
        ["service", socket] => tokio::runtime::Runtime::new()
            .and_then(|runtime| runtime.block_on(tp_guest::service::serve(Path::new(socket))).map_err(|e| io::Error::other(e.to_string()))),
        _ => Err(io::Error::other("usage: tp-guest boot | rpc | tick | service <socket>")),
    };
    match done {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("tp-guest: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}

fn tick() -> io::Result<()> {
    let (start, mut out) = (std::time::Instant::now(), io::stdout());
    while start.elapsed().as_secs() < 20 {
        out.write_all(b".")?;
        out.flush()?;
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    Ok(())
}

fn rpc() -> io::Result<()> {
    let mut said = String::new();
    io::stdin().read_to_string(&mut said)?;
    let request = serde_json::from_str(&said).map_err(io::Error::other)?;
    let reply = tp_guest::ask(Path::new(tp_guest::SOCKET), &request)?;
    println!("{}", serde_json::to_string(&reply).map_err(io::Error::other)?);
    Ok(())
}

fn boot() -> io::Result<()> {
    std::fs::create_dir_all("/run/tp/redis")?;
    std::os::unix::fs::chown("/run/tp/redis", Some(REDIS_USER.0), Some(REDIS_USER.1))?;
    std::fs::set_permissions("/run/tp/redis", std::fs::Permissions::from_mode(0o700))?;
    let redis = Redis::start("redis-server", "/run/tp/redis/redis.sock".into(), Some(REDIS_USER))?;
    let rustc = std::env::var("TP_RUSTC").unwrap_or_else(|_| "rustc".into());
    let world = World::open(Path::new("/"), Box::new(redis), &rustc, Some(AGENT_USER))?;
    let world = Arc::new(Mutex::new(world));

    let _ = std::fs::remove_file(tp_guest::SOCKET);
    let listener = UnixListener::bind(tp_guest::SOCKET)?;
    std::fs::set_permissions(tp_guest::SOCKET, std::fs::Permissions::from_mode(0o600))?;
    println!("the intake runs");
    for stream in listener.incoming() {
        let world = Arc::clone(&world);
        let mut stream = stream?;
        // One at a time through the lock: a boundary is settled when the request before it has been answered.
        std::thread::spawn(move || {
            let mut line = String::new();
            let answer = BufReader::new(&stream)
                .read_line(&mut line)
                .and_then(|_| serde_json::from_str(&line).map_err(io::Error::other))
                .and_then(|request| world.lock().unwrap_or_else(PoisonError::into_inner).answer(request))
                .map_err(|error| error.to_string());
            let mut text = serde_json::to_string(&answer).unwrap_or_default();
            text.push('\n');
            let _ = stream.write_all(text.as_bytes());
        });
    }
    Ok(())
}

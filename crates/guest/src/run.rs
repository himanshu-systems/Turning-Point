//! Running what an agent wrote: as nobody in particular, for a bounded time, with bounded output.

use std::io::{self, Read, Write};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub struct Ran {
    pub code: Option<i32>,
    pub out: String,
    pub err: String,
    pub timed_out: bool,
}

pub struct Limits {
    pub time: Duration,
    pub output: usize,
    pub memory_mib: u32,
}

/// Runs a fixed argv. With `user`, as that user and under `prlimit`; without (the simulated backend, on a developer's
/// computer), as the caller.
pub fn run(argv: &[&str], cwd: &Path, stdin: &str, user: Option<(u32, u32)>, limits: &Limits) -> io::Result<Ran> {
    let seconds = limits.time.as_secs() + 1;
    let mut command = if let Some((uid, gid)) = user {
        let mut command = Command::new("/usr/bin/prlimit");
        command
            .arg(format!("--cpu={seconds}"))
            .arg(format!("--as={}", u64::from(limits.memory_mib) << 20))
            .args(["--nproc=128", "--fsize=134217728", "--core=0", "--"])
            .args(argv);
        command.uid(uid).gid(gid);
        command
    } else {
        let mut command = Command::new(argv[0]);
        command.args(&argv[1..]);
        command
    };
    command
        .current_dir(cwd)
        .env_clear()
        .env("PATH", "/usr/local/bin:/usr/bin:/bin")
        .env("TMPDIR", cwd)
        .process_group(0)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command.spawn()?;
    let group = rustix::process::Pid::from_child(&child);
    let mut input = child.stdin.take().expect("piped");
    let stdin = stdin.to_owned();
    // A program that never reads must not hold us up; it gets a broken pipe and so do we.
    let typing = std::thread::spawn(move || drop(input.write_all(stdin.as_bytes())));
    let out = reading(child.stdout.take().expect("piped"), limits.output);
    let err = reading(child.stderr.take().expect("piped"), limits.output);
    let until = Instant::now() + limits.time;
    let mut pause = Duration::from_micros(200);
    let (code, timed_out) = loop {
        if let Some(status) = child.try_wait()? {
            break (status.code(), false);
        }
        if Instant::now() >= until {
            break (None, true);
        }
        std::thread::sleep(pause);
        pause = (pause * 2).min(Duration::from_millis(20));
    };
    // Whatever it started goes with it, finished or not: nothing an agent wrote may run on past its turn.
    let _ = rustix::process::kill_process_group(group, rustix::process::Signal::KILL);
    let _ = child.wait();
    let _ = typing.join();
    let text = |bytes: Vec<u8>| String::from_utf8_lossy(&bytes).into_owned();
    Ok(Ran { code, out: text(out.join().unwrap_or_default()), err: text(err.join().unwrap_or_default()), timed_out })
}

fn reading(mut from: impl Read + Send + 'static, most: usize) -> std::thread::JoinHandle<Vec<u8>> {
    std::thread::spawn(move || {
        let mut kept = Vec::new();
        let _ = from.by_ref().take(most as u64).read_to_end(&mut kept);
        let _ = io::copy(&mut from, &mut io::sink());
        kept
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn limits(ms: u64) -> Limits {
        Limits { time: Duration::from_millis(ms), output: 100, memory_mib: 512 }
    }

    #[test]
    fn a_program_that_does_not_end_is_ended_with_its_children() {
        let start = Instant::now();
        let ran = run(&["/bin/sh", "-c", "sleep 60 & sleep 60"], Path::new("/"), "", None, &limits(200)).unwrap();
        assert!(ran.timed_out);
        assert!(start.elapsed() < Duration::from_secs(5));
    }

    #[test]
    fn output_is_bounded_and_a_program_that_reads_nothing_is_fine() {
        let ran = run(&["/bin/sh", "-c", "yes | head -c 100000"], Path::new("/"), &"x".repeat(1 << 20), None, &limits(5000))
            .unwrap();
        assert_eq!((ran.code, ran.out.len()), (Some(0), 100));
    }
}

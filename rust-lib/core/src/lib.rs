//! Keeps a Freenet node running, as a program of its own, for as long as somebody needs it.

mod probe;
mod unpack;

use serde::Serialize;
use std::{
    collections::BTreeSet,
    fs, io,
    net::TcpListener,
    path::{Path, PathBuf},
    process::{Child, Command, ExitStatus, Stdio},
    sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

/// The Freenet release that comes with the module. `freenet.nix` has the same.
pub const VERSION: &str = "1.0.2";

const RUN: &str = include_str!("run.sh");
/// How often a node is looked at while it starts or ends, and while it runs.
const SOON: Duration = Duration::from_millis(250);
const CALM: Duration = Duration::from_secs(5);
/// The longest wait before a node that ended by itself is started again.
const LONGEST_WAIT: Duration = Duration::from_secs(60);
/// After running this long, a node that ends is started again without a wait.
const STABLE: Duration = Duration::from_secs(60);
/// How long unloading waits for the node. The host gives modules 3 seconds. `run.sh` goes on without us.
const FAREWELL: Duration = Duration::from_millis(2500);
/// Of our environment, what the node gets: how to reach the network, and nothing that configures another Freenet.
const PASSED_ON: &[&str] = &[
    "PATH",
    "TZ",
    "SSL_CERT_FILE",
    "SSL_CERT_DIR",
    "HTTPS_PROXY",
    "HTTP_PROXY",
    "ALL_PROXY",
    "NO_PROXY",
    "https_proxy",
    "http_proxy",
    "all_proxy",
    "no_proxy",
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    #[default]
    Stopped,
    Starting,
    Running,
    Stopping,
}

/// As `module.lidl` describes it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Status {
    pub state: State,
    pub address: Option<String>,
    pub peers: Option<usize>,
    pub version: &'static str,
    pub users: BTreeSet<String>,
    pub problem: Option<String>,
}

#[derive(Default)]
struct Shared {
    status: Status,
    /// Somebody asked for the node, so a wait before the next try ends.
    hurry: bool,
    /// The program that ran last has ended.
    ended: bool,
    closing: bool,
    closed: bool,
}

struct Inner {
    archive: PathBuf,
    dir: PathBuf,
    changed: Box<dyn Fn() + Send + Sync>,
    shared: Mutex<Shared>,
    wake: Condvar,
}

/// The node. Dropping it ends the program.
pub struct Node {
    inner: Arc<Inner>,
    keeper: Option<JoinHandle<()>>,
}

impl Node {
    /// `archive` is Freenet's release, and `dir` where the node keeps its data. `changed` is told when `status` has
    /// something new.
    pub fn new(archive: &Path, dir: &Path, changed: impl Fn() + Send + Sync + 'static) -> Self {
        let inner = Arc::new(Inner {
            archive: archive.into(),
            dir: dir.into(),
            changed: Box::new(changed),
            shared: Mutex::new(Shared { status: Status { version: VERSION, ..Status::default() }, ..Shared::default() }),
            wake: Condvar::new(),
        });
        let keeper = thread::spawn({
            let inner = inner.clone();
            move || inner.keep()
        });
        Self { inner, keeper: Some(keeper) }
    }

    pub fn status(&self) -> Status {
        self.inner.lock().status.clone()
    }

    pub fn start(&self, user: &str) {
        self.inner.lock().hurry = true;
        self.inner.update(|s| {
            s.users.insert(user.into());
        });
    }

    pub fn stop(&self, user: &str) {
        self.inner.update(|s| {
            s.users.remove(user);
        });
    }

    /// Ends the node for good, and waits a moment for it.
    pub fn close(&self) {
        let mut shared = self.inner.lock();
        shared.closing = true;
        self.inner.wake.notify_all();
        drop(self.inner.wake.wait_timeout_while(shared, FAREWELL, |s| !s.closed));
    }
}

impl Drop for Node {
    fn drop(&mut self) {
        self.inner.lock().closing = true;
        self.inner.wake.notify_all();
        if let Some(keeper) = self.keeper.take() {
            let _ = keeper.join();
        }
    }
}

impl Shared {
    fn wanted(&self) -> bool {
        !self.closing && !self.status.users.is_empty()
    }
}

impl Inner {
    fn lock(&self) -> MutexGuard<'_, Shared> {
        self.shared.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Changes the status, and tells of it if it is another one now.
    fn update(&self, change: impl FnOnce(&mut Status)) {
        let mut shared = self.lock();
        let before = shared.status.clone();
        change(&mut shared.status);
        let changed = shared.status != before;
        self.wake.notify_all();
        drop(shared);
        if changed {
            (self.changed)();
        }
    }

    /// Waits while the node is wanted and runs, at most this long. Whether it is still wanted.
    fn wanted_after(&self, wait: Duration) -> bool {
        self.wake.wait_timeout_while(self.lock(), wait, |s| s.wanted() && !s.ended).unwrap_or_else(PoisonError::into_inner).0.wanted()
    }

    fn keep(&self) {
        let mut wait = Duration::ZERO;
        loop {
            let until = Instant::now() + wait;
            loop {
                let mut shared = self.lock();
                if shared.closing {
                    shared.closed = true;
                    self.wake.notify_all();
                    return;
                }
                let left = until.saturating_duration_since(Instant::now());
                if !shared.wanted() {
                    if shared.status.state != State::Stopped {
                        drop(shared);
                        self.update(|s| {
                            if s.users.is_empty() {
                                s.state = State::Stopped;
                            }
                        });
                        continue;
                    }
                    drop(self.wake.wait(shared));
                } else if shared.hurry || left.is_zero() {
                    shared.hurry = false;
                    break;
                } else {
                    drop(self.wake.wait_timeout(shared, left));
                }
            }
            self.update(|s| s.state = State::Starting);
            let began = Instant::now();
            let problem = self.run().unwrap_or_else(|e| Some(format!("Freenet can't be started: {e}")));
            wait = match problem {
                Some(_) if began.elapsed() < STABLE => (wait * 2).clamp(Duration::from_secs(1), LONGEST_WAIT),
                _ => Duration::ZERO,
            };
            self.update(|s| {
                // For whoever is left. Without anybody, the wait above makes it stopped.
                s.state = State::Starting;
                (s.address, s.peers) = (None, None);
                s.problem = problem;
            });
        }
    }

    /// Runs the node until nobody needs it, or until it ends by itself: then answers why.
    fn run(&self) -> io::Result<Option<String>> {
        let program = unpack::program(&self.archive, &self.dir.join("program"), VERSION)?;
        let output = self.dir.join("output.log");
        // The system picks a free one. Not Freenet's own 7509, which is for a node that the person installed.
        let port = TcpListener::bind("127.0.0.1:0")?.local_addr()?.port();
        let address = format!("127.0.0.1:{port}");
        if !self.wanted_after(Duration::ZERO) {
            return Ok(None);
        }
        self.lock().ended = false;
        let mut child = self.spawn(&program, port, &output)?;
        let input = child.stdin.take();
        thread::scope(move |scope| {
            let end = scope.spawn(move || {
                let status = child.wait();
                self.lock().ended = true;
                self.wake.notify_all();
                status
            });
            let ended = || end.join().unwrap_or_else(|_| Err(io::Error::other("lost sight of it")));
            let mut running = false;
            loop {
                if self.lock().ended {
                    return Ok(Some(why(ended()?, &fs::read(&output).unwrap_or_default())));
                }
                let peers = probe::peers(&address);
                running |= peers.is_some();
                self.update(|s| {
                    s.state = if peers.is_some() { State::Running } else { State::Starting };
                    s.address = peers.map(|_| address.clone());
                    s.peers = peers;
                    // Without a network it can answer for a minute, reach nobody, and end again.
                    if peers > Some(0) {
                        s.problem = None;
                    }
                });
                if !self.wanted_after(if running { CALM } else { SOON }) {
                    break;
                }
            }
            self.update(|s| {
                s.state = State::Stopping;
                (s.address, s.peers) = (None, None);
            });
            // `run.sh` waits for this.
            drop(input);
            ended()?;
            Ok(None)
        })
    }

    fn spawn(&self, program: &Path, port: u16, output: &Path) -> io::Result<Child> {
        let place = |name: &str| -> io::Result<PathBuf> {
            let dir = self.dir.join(name);
            fs::create_dir_all(&dir)?;
            Ok(dir)
        };
        let mut command = Command::new("/bin/sh");
        command.args(["-c", RUN, "sh"]).arg(program).arg("network");
        command.args(["--ws-api-address", "127.0.0.1", "--ws-api-port", &port.to_string()]);
        // Updates come with the module: the node must not replace the program in a package.
        command.args(["--telemetry-enabled=false", "--disable-auto-update", "--shutdown-drain-secs", "1", "--log-level", "warn"]);
        command.arg("--config-dir").arg(place("config")?).arg("--data-dir").arg(place("data")?).arg("--log-dir").arg(place("log")?);
        if let Ok(more) = fs::read_to_string(self.dir.join("test-arguments")) {
            command.args(more.lines());
        }
        // Freenet also keeps notes in the home directory, where those of the person's own node are.
        command.env_clear().env("HOME", place("home")?);
        command.envs(PASSED_ON.iter().filter_map(|name| Some((name, std::env::var_os(name)?))));
        let output = fs::File::create(output)?;
        command.current_dir(&self.dir).stdin(Stdio::piped()).stdout(output.try_clone()?).stderr(output).spawn()
    }
}

/// Why the node ended, in its own words if it left any. It ends its output with "Error: ..." and a list of causes.
fn why(status: ExitStatus, output: &[u8]) -> String {
    let output = String::from_utf8_lossy(output);
    let lines: Vec<&str> = output.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    let from = lines.iter().rposition(|l| l.starts_with("Error: ")).unwrap_or(lines.len().saturating_sub(1));
    let words: Vec<&str> = lines[from..]
        .iter()
        .filter(|l| **l != "Caused by:")
        .map(|l| match l.split_once(": ") {
            Some((label, rest)) if label == "Error" || label.parse::<u8>().is_ok() => rest,
            _ => l,
        })
        .collect();
    let words: String = words.join(": ").chars().take(500).collect();
    if words.is_empty() { format!("Freenet ended with {status}") } else { format!("Freenet ended with {status}: {words}") }
}

#[cfg(test)]
mod tests {
    use super::why;
    use std::{os::unix::process::ExitStatusExt as _, process::ExitStatus};

    #[test]
    fn says_why_the_node_ended() {
        let status = ExitStatus::from_raw(1 << 8);
        let output = b"Starting\n\nError: failed while loading node config\n\nCaused by:\n    0: no gateway\n    1: io error: gone\n";
        assert_eq!(why(status, output), "Freenet ended with exit status: 1: failed while loading node config: no gateway: io error: gone");
        assert_eq!(why(status, b"sh: 1: freenet: not found\n"), "Freenet ended with exit status: 1: sh: 1: freenet: not found");
        assert_eq!(why(status, b""), "Freenet ended with exit status: 1");
    }
}

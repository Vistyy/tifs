use std::{
    env,
    io::{self, BufRead, BufReader, Read},
    os::windows::process::CommandExt,
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::mpsc::{self, Receiver, TryRecvError},
    thread,
    time::{Duration, Instant},
};
use tifs::Attention;
use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

pub type Reading = Result<Attention, String>;

fn diagnostic(line: &[u8]) -> String {
    serde_json::from_slice::<serde_json::Value>(line)
        .ok()
        .and_then(|v| v.get("error")?.get("message")?.as_str().map(str::to_owned))
        .unwrap_or_else(|| String::from_utf8_lossy(line).trim().to_owned())
}
const RETRY_DELAY: Duration = Duration::from_secs(5);
const SNAPSHOT_DEADLINE: Duration = Duration::from_secs(15);

enum Event {
    Snapshot(Instant, Reading),
    Diagnostic(String),
}

struct Session {
    ssh: Child,
    events: Receiver<Event>,
    deadline: Instant,
    diagnostic: Option<String>,
}

impl Session {
    fn start(host: &str) -> io::Result<Self> {
        let system =
            env::var_os("SystemRoot").ok_or_else(|| io::Error::other("SystemRoot is missing"))?;
        let (output, stdout) = io::pipe()?;
        let (errors, stderr) = io::pipe()?;
        let (send, events) = mpsc::sync_channel(2);
        let notes = send.clone();
        thread::Builder::new()
            .name("SSH diagnostics".into())
            .spawn(move || {
                let mut reader = BufReader::new(errors);
                let mut buf = Vec::new();
                loop {
                    buf.clear();
                    let note = match reader.by_ref().take(2048).read_until(b'\n', &mut buf) {
                        Ok(0) => break,
                        Ok(n) => {
                            if n == 2048
                                && !buf.ends_with(b"\n")
                                && let Err(e) = reader.skip_until(b'\n')
                            {
                                return notes.send(Event::Diagnostic(e.to_string()));
                            }
                            diagnostic(&buf)
                        }
                        Err(e) => {
                            return notes.send(Event::Diagnostic(e.to_string()));
                        }
                    };
                    if !note.is_empty() {
                        notes.send(Event::Diagnostic(note))?;
                    }
                }
                Ok(())
            })?;
        thread::Builder::new()
            .name("Herdr snapshots".into())
            .spawn(move || {
                let mut reader = BufReader::new(output);
                let mut frame = Vec::new();
                loop {
                    frame.clear();
                    let reading = match reader
                        .by_ref()
                        .take(4 * 1024 * 1024)
                        .read_until(b'\n', &mut frame)
                    {
                        Ok(0) => break,
                        Ok(_) if frame.last() != Some(&b'\n') => {
                            Err("Incomplete or oversized Herdr snapshot".into())
                        }
                        Ok(_) => Attention::from_snapshot(&frame),
                        Err(error) => Err(error.to_string()),
                    };
                    let failed = reading.is_err();
                    if send.send(Event::Snapshot(Instant::now(), reading)).is_err() || failed {
                        break;
                    }
                }
            })?;
        let ssh = Command::new(PathBuf::from(system).join(r"System32\OpenSSH\ssh.exe"))
            .creation_flags(CREATE_NO_WINDOW)
            .args(["-T", "-S", "none", "-oBatchMode=yes", "-oStrictHostKeyChecking=yes", "-oClearAllForwardings=yes", "-oForwardAgent=no", "-oConnectTimeout=5",
                "-oServerAliveInterval=5", "-oServerAliveCountMax=2", "--", host,
                "sh -c 'while :; do timeout -k 1 8 herdr --session default agent list || exit $?; sleep 2 || exit $?; done'"])
            .stdin(Stdio::null()).stdout(stdout).stderr(stderr).spawn()?;
        Ok(Self {
            ssh,
            events,
            deadline: Instant::now() + SNAPSHOT_DEADLINE,
            diagnostic: None,
        })
    }

    fn poll(&mut self, now: Instant) -> Result<Option<Attention>, String> {
        let mut latest = None;
        for _ in 0..32 {
            match self.events.try_recv() {
                Ok(Event::Snapshot(received_at, snapshot)) => {
                    latest = Some(snapshot?);
                    self.deadline = received_at + SNAPSHOT_DEADLINE;
                    self.diagnostic = None;
                }
                Ok(Event::Diagnostic(note)) => self.diagnostic = Some(note),
                Err(TryRecvError::Disconnected) => return Err("SSH connection closed".into()),
                Err(TryRecvError::Empty) => break,
            }
        }
        if now >= self.deadline {
            return Err("No Herdr snapshot for 15 seconds".into());
        }
        Ok(latest)
    }

    fn stop(&mut self) -> io::Result<()> {
        if self.ssh.try_wait()?.is_none() {
            self.ssh.kill()?;
            self.ssh.wait()?;
        }
        Ok(())
    }
}

pub struct Monitor {
    host: String,
    session: Option<Session>,
    retry_at: Instant,
    reading: Option<Reading>,
}

impl Monitor {
    pub fn failure(&self) -> Option<&str> {
        self.reading.as_ref()?.as_ref().err().map(String::as_str)
    }

    pub fn host(&self) -> &str {
        &self.host
    }

    pub fn new(host: String) -> Self {
        Self {
            host,
            session: None,
            retry_at: Instant::now(),
            reading: None,
        }
    }

    pub fn poll(&mut self) -> io::Result<Option<&Reading>> {
        let now = Instant::now();
        if self.session.is_none() && now >= self.retry_at {
            match Session::start(&self.host) {
                Ok(session) => self.session = Some(session),
                Err(error) => {
                    self.reading = Some(Err(format!("Couldn't start OpenSSH: {error}")));
                    self.retry_at = now + RETRY_DELAY;
                }
            }
        }
        if let Some(session) = self.session.as_mut() {
            match session.poll(now) {
                Ok(Some(snapshot)) => self.reading = Some(Ok(snapshot)),
                Ok(None) => (),
                Err(reason) => {
                    let status = session.ssh.try_wait()?;
                    session.stop()?;
                    let until = Instant::now() + Duration::from_millis(100);
                    while Instant::now() < until {
                        match session
                            .events
                            .recv_timeout(until.saturating_duration_since(Instant::now()))
                        {
                            Ok(Event::Diagnostic(note)) => session.diagnostic = Some(note),
                            Ok(Event::Snapshot(..)) => (),
                            Err(_) => break,
                        }
                    }
                    let detail = match (session.diagnostic.take(), status.and_then(|s| s.code())) {
                        (Some(note), _) => format!("{reason}: {note}"),
                        (None, Some(124)) => "The remote Herdr query timed out".into(),
                        (None, Some(code)) => format!("{reason} (exit {code})"),
                        _ => reason,
                    };
                    self.reading = Some(Err(detail));
                    self.session = None;
                    self.retry_at = now + RETRY_DELAY;
                }
            }
        }
        Ok(self.reading.as_ref())
    }

    pub fn stop(&mut self) -> io::Result<()> {
        if let Some(mut session) = self.session.take() {
            session.stop()?;
        }
        Ok(())
    }
}

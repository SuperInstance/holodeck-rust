//! Who may connect, and the limits on what a connection may send.

use std::collections::VecDeque;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncReadExt};

/// The variable holding the token that connections must send.
const TOKEN_VAR: &str = "HOLODECK_TOKEN";
/// The variable holding the number of paid AI commands allowed per minute.
const LIMIT_VAR: &str = "HOLODECK_AI_CALLS_PER_MINUTE";
const DEFAULT_LIMIT: usize = 2;
const TOKEN_LENGTH: usize = 16;
/// The longest line that is read.
const MAX_LINE: u64 = 8 * 1024;
pub const LOGIN_WAIT: Duration = Duration::from_secs(10);
pub const NAME_WAIT: Duration = Duration::from_secs(60);
pub const IDLE_WAIT: Duration = Duration::from_secs(30 * 60);

#[derive(Clone)]
pub struct Config {
    pub token: Option<Arc<str>>,
    pub ai_limit: Arc<RateLimit>,
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        let token = std::env::var(TOKEN_VAR).ok().filter(|t| !t.is_empty());
        if let Some(t) = &token {
            if t.len() < TOKEN_LENGTH || !t.bytes().all(|b| b.is_ascii_graphic()) {
                return Err(format!(
                    "{TOKEN_VAR} needs at least {TOKEN_LENGTH} visible ASCII characters"
                ));
            }
        }
        let limit = match std::env::var(LIMIT_VAR) {
            Ok(v) => v
                .parse()
                .map_err(|_| format!("{LIMIT_VAR} must be a whole number"))?,
            Err(_) => DEFAULT_LIMIT,
        };
        Ok(Self {
            token: token.map(Arc::from),
            ai_limit: Arc::new(RateLimit::new(limit)),
        })
    }

    /// Fails for an address that other machines can reach when no token is set.
    pub fn check(&self, addrs: &[SocketAddr]) -> Result<(), String> {
        if self.token.is_none() && !addrs.iter().all(|a| a.ip().is_loopback()) {
            return Err(format!(
                "HOLODECK_HOST can be reached from other machines, so set {TOKEN_VAR}"
            ));
        }
        Ok(())
    }
}

/// At most `limit` in any 60 seconds, for all connections together.
pub struct RateLimit {
    limit: usize,
    used: Mutex<VecDeque<Instant>>,
}

impl RateLimit {
    fn new(limit: usize) -> Self {
        Self {
            limit,
            used: Mutex::new(VecDeque::new()),
        }
    }

    pub fn allow(&self) -> bool {
        let mut used = self.used.lock().unwrap_or_else(|e| e.into_inner());
        while used
            .front()
            .is_some_and(|t| t.elapsed() >= Duration::from_secs(60))
        {
            used.pop_front();
        }
        if used.len() >= self.limit {
            return false;
        }
        used.push_back(Instant::now());
        true
    }
}

/// The next line without its ending, or `None` at the end of the stream.
/// A line that is too long, or too slow to arrive, is an error.
pub async fn read_line<R: AsyncBufRead + Unpin>(
    reader: &mut R,
    wait: Duration,
) -> std::io::Result<Option<String>> {
    let mut line = Vec::new();
    let mut limited = reader.take(MAX_LINE + 1);
    let read = tokio::time::timeout(wait, limited.read_until(b'\n', &mut line))
        .await
        .map_err(|_| std::io::Error::other("waited too long for a line"))??;
    if read == 0 {
        return Ok(None);
    }
    if line.len() as u64 > MAX_LINE {
        return Err(std::io::Error::other("line too long"));
    }
    while matches!(line.last(), Some(b'\n' | b'\r')) {
        line.pop();
    }
    Ok(Some(String::from_utf8_lossy(&line).into_owned()))
}

/// Remove control characters, so one player cannot rewrite another's screen.
pub fn clean(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_control())
        .collect::<String>()
        .trim()
        .to_string()
}

/// Compare without stopping at the first difference.
pub fn same_token(given: &[u8], token: &[u8]) -> bool {
    let mut difference = given.len() ^ token.len();
    for (i, &expected) in token.iter().enumerate() {
        difference |= usize::from(given.get(i).copied().unwrap_or(0) ^ expected);
    }
    std::hint::black_box(difference) == 0
}

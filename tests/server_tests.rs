use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

struct Server(Child, u16);
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn command(envs: &[(&str, &str)]) -> (Command, u16) {
    let port = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let mut c = Command::new(env!("CARGO_BIN_EXE_holodeck-rust"));
    c.env_remove("HOLODECK_HOST")
        .env_remove("HOLODECK_TOKEN")
        .env_remove("DEEPINFRA_API_KEY")
        .env("HOLODECK_PORT", port.to_string())
        .envs(envs.iter().copied())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    (c, port)
}

fn start(envs: &[(&str, &str)]) -> Server {
    let (mut c, port) = command(envs);
    let s = Server(c.spawn().unwrap(), port);
    for _ in 0..100 {
        if TcpStream::connect(("127.0.0.1", port)).is_ok() {
            return s;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    panic!("server did not start");
}

/// Send the lines, then `quit`, and return all the server said.
fn talk(s: &Server, lines: &[&str]) -> String {
    let mut c = TcpStream::connect(("127.0.0.1", s.1)).unwrap();
    c.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    for l in lines {
        let _ = writeln!(c, "{l}");
    }
    let _ = writeln!(c, "quit");
    let mut out = Vec::new();
    let _ = c.read_to_end(&mut out);
    String::from_utf8_lossy(&out).into_owned()
}

#[test]
fn long_multibyte_name_is_served() {
    let s = start(&[]);
    let name = format!("{}é and more", "a".repeat(31));
    assert!(talk(&s, &[&name]).contains("Fair winds"));
}

#[test]
fn a_name_in_use_is_refused() {
    let s = start(&[]);
    let mut first = TcpStream::connect(("127.0.0.1", s.1)).unwrap();
    writeln!(first, "Twin").unwrap();
    let mut r = BufReader::new(first.try_clone().unwrap());
    let mut line = String::new();
    while !line.contains("[SIM]") {
        line.clear();
        r.read_line(&mut line).unwrap();
    }
    assert!(talk(&s, &["Twin"]).contains("in use"));
}

#[test]
fn an_over_long_line_ends_the_session() {
    let s = start(&[]);
    let long = "x".repeat(20_000);
    let out = talk(&s, &["Ann", &long, "status"]);
    assert!(!out.contains("Ship Status"), "{out}");
}

#[test]
fn whole_chat_message_is_kept() {
    let s = start(&[]);
    let out = talk(
        &s,
        &[
            "Ann",
            "go bridge",
            "go ten-forward",
            "chat one two three",
            "chatlog",
        ],
    );
    assert!(out.contains("Ann: one two three"), "{out}");
}

#[test]
fn other_addresses_need_a_long_token() {
    for token in [None, Some("short")] {
        let mut envs = vec![("HOLODECK_HOST", "0.0.0.0")];
        envs.extend(token.map(|t| ("HOLODECK_TOKEN", t)));
        let (mut c, _) = command(&envs);
        let mut child = c.spawn().unwrap();
        std::thread::sleep(Duration::from_secs(1));
        let status = child.try_wait().unwrap();
        let _ = child.kill();
        let _ = child.wait();
        assert!(status.is_some_and(|s| !s.success()), "{token:?}");
    }
}

#[test]
fn token_is_asked_first_when_set() {
    let s = start(&[("HOLODECK_TOKEN", "0123456789abcdef")]);
    assert!(!talk(&s, &["Ann"]).contains("Harbor"));
    assert!(talk(&s, &["AUTH 0123456789abcdef", "Ann"]).contains("Fair winds"));
}

#[test]
fn paid_calls_are_limited() {
    let s = start(&[
        ("HOLODECK_AI_CALLS_PER_MINUTE", "0"),
        ("DEEPINFRA_API_KEY", "unused"),
    ]);
    let out = talk(&s, &["Ann", "refreshnpcs"]);
    assert!(out.contains("Limit reached"), "{out}");
}

#[test]
fn another_ai_service_can_be_used() {
    use std::io::{BufRead, BufReader, Read, Write};
    let service = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/chat", service.local_addr().unwrap());
    let seen = std::thread::spawn(move || {
        let (mut stream, _) = service.accept().unwrap();
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        let (mut head, mut length) = (String::new(), 0);
        loop {
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            let lower = line.to_lowercase();
            if let Some(n) = lower.strip_prefix("content-length:") {
                length = n.trim().parse().unwrap();
            }
            head.push_str(&line);
            if line.trim().is_empty() {
                break;
            }
        }
        let mut body = vec![0; length];
        reader.read_exact(&mut body).unwrap();
        stream
            .write_all(b"HTTP/1.1 500 no\r\ncontent-length: 0\r\nconnection: close\r\n\r\n")
            .unwrap();
        head + &String::from_utf8(body).unwrap()
    });
    let s = start(&[
        ("HOLODECK_AI_URL", &url),
        ("HOLODECK_AI_MODEL", "my-model"),
        ("DEEPINFRA_API_KEY", "none"),
    ]);
    talk(&s, &["Ann", "refreshnpcs"]);
    let seen = seen.join().unwrap();
    assert!(seen.starts_with("POST /chat "), "{seen}");
    assert!(seen.contains("my-model"), "{seen}");
}

use std::io::{ErrorKind, Read, Write};
use std::net::TcpStream;
use std::time::Duration;

// The line to the browser: text messages over a web socket on this computer.
pub struct Wire {
    to: TcpStream,
    // Bytes that came, but are no whole message yet.
    came: Vec<u8>,
    text: Vec<u8>,
    sent: u32,
}

const GONE: &str = "The browser went away.";
const ANSWER: Duration = Duration::from_secs(10);
const LARGEST: usize = 256 << 20;

fn lost(e: impl std::fmt::Display) -> String {
    eprintln!("the line to the browser broke: {e}");
    GONE.into()
}

impl Wire {
    pub fn open(port: u16, path: &str) -> Result<Self, String> {
        let mut to = TcpStream::connect(("127.0.0.1", port)).map_err(lost)?;
        to.set_nodelay(true).map_err(lost)?;
        to.set_read_timeout(Some(ANSWER)).map_err(lost)?;
        let ask = format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n\r\n");
        to.write_all(ask.as_bytes()).map_err(lost)?;
        let mut came = Vec::new();
        let end = loop {
            if let Some(at) = came.windows(4).position(|w| w == b"\r\n\r\n") {
                break at + 4;
            }
            let mut some = [0; 1024];
            match to.read(&mut some).map_err(lost)? {
                0 => return Err(GONE.into()),
                n => came.extend_from_slice(&some[..n]),
            }
        };
        let head = String::from_utf8_lossy(&came[..end]).into_owned();
        if !head.starts_with("HTTP/1.1 101") {
            return Err(lost(head.lines().next().unwrap_or_default()));
        }
        came.drain(..end);
        Ok(Self {
            to,
            came,
            text: Vec::new(),
            sent: 0,
        })
    }

    fn send(&mut self, kind: u8, body: &[u8]) -> Result<(), String> {
        let mut out = vec![0x80 | kind];
        match body.len() {
            n if n < 126 => out.push(0x80 | n as u8),
            n if n < 1 << 16 => {
                out.push(0x80 | 126);
                out.extend((n as u16).to_be_bytes());
            }
            n => {
                out.push(0x80 | 127);
                out.extend((n as u64).to_be_bytes());
            }
        }
        // The rules of web sockets want every message mixed with a number. Here it keeps nothing secret.
        self.sent = self.sent.wrapping_add(0x9e37_79b9);
        let mix = self.sent.to_be_bytes();
        out.extend(mix);
        out.extend(body.iter().zip(mix.iter().cycle()).map(|(b, m)| b ^ m));
        self.to.write_all(&out).map_err(lost)
    }

    pub fn say(&mut self, text: &str) -> Result<(), String> {
        self.send(1, text.as_bytes())
    }

    // One piece of a message, once all of it is there: whether it is the last, its kind, its body.
    fn piece(&mut self) -> Result<Option<(bool, u8, Vec<u8>)>, String> {
        let c = &self.came;
        if c.len() < 2 {
            return Ok(None);
        }
        let (head, len) = match c[1] & 0x7f {
            126 if c.len() < 4 => return Ok(None),
            127 if c.len() < 10 => return Ok(None),
            126 => (4, u16::from_be_bytes([c[2], c[3]]) as usize),
            127 => (
                10,
                u64::from_be_bytes(c[2..10].try_into().unwrap()) as usize,
            ),
            n => (2, n as usize),
        };
        if len > LARGEST {
            return Err(lost("a message that is too large"));
        }
        if c.len() < head + len {
            return Ok(None);
        }
        let (last, kind) = (c[0] & 0x80 != 0, c[0] & 0x0f);
        let body = self.came.drain(..head + len).skip(head).collect();
        Ok(Some((last, kind, body)))
    }

    // The next message, or `None` when none comes in this time.
    pub fn hear(&mut self, wait: Duration) -> Result<Option<String>, String> {
        let wait = wait.max(Duration::from_millis(1));
        self.to.set_read_timeout(Some(wait)).map_err(lost)?;
        let mut some = vec![0; 1 << 16];
        loop {
            while let Some((last, kind, body)) = self.piece()? {
                match kind {
                    8 => return Err(GONE.into()),
                    9 => self.send(10, &body)?,
                    10 => {}
                    _ => {
                        self.text.extend(body);
                        if last {
                            let text = std::mem::take(&mut self.text);
                            return Ok(Some(String::from_utf8_lossy(&text).into_owned()));
                        }
                    }
                }
            }
            match self.to.read(&mut some) {
                Ok(0) => return Err(GONE.into()),
                Ok(n) => self.came.extend_from_slice(&some[..n]),
                Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                    return Ok(None)
                }
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                Err(e) => return Err(lost(e)),
            }
        }
    }
}

#[cfg(test)]
#[path = "wire_tests.rs"]
mod tests;

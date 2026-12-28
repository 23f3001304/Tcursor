use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, Default)]
pub struct Asked {
    // The first line and the headers, as they came.
    pub head: String,
    pub body: Vec<u8>,
}

impl Asked {
    pub fn header(&self, name: &str) -> Option<String> {
        let own = |l: &str| {
            let (n, v) = l.split_once(':')?;
            n.eq_ignore_ascii_case(name).then(|| v.trim().to_string())
        };
        self.head.lines().find_map(own)
    }

    pub fn json(&self) -> serde_json::Value {
        serde_json::from_slice(&self.body).unwrap()
    }
}

pub struct Answer {
    pub status: u16,
    pub head: String,
    pub body: Vec<u8>,
    // Breaks the connection after so many bytes of the body.
    pub cut: Option<usize>,
}

impl Answer {
    pub fn new(status: u16, body: impl Into<Vec<u8>>) -> Self {
        Self {
            status,
            head: String::new(),
            body: body.into(),
            cut: None,
        }
    }
}

// A server on this computer that remembers what it was asked.
pub struct Fake {
    pub host: String,
    asked: Arc<Mutex<Vec<Asked>>>,
}

fn request(s: &TcpStream) -> Option<Asked> {
    let mut r = BufReader::new(s.try_clone().ok()?);
    let mut asked = Asked::default();
    loop {
        let mut line = String::new();
        r.read_line(&mut line).ok().filter(|n| *n > 0)?;
        if line.trim().is_empty() {
            break;
        }
        asked.head += &line;
    }
    let len = asked.header("content-length").and_then(|n| n.parse().ok());
    asked.body = vec![0; len.unwrap_or(0)];
    r.read_exact(&mut asked.body).ok()?;
    Some(asked)
}

impl Fake {
    // `say` gets how many requests came before, and the request.
    pub fn new(say: impl Fn(usize, &Asked) -> Answer + Send + 'static) -> Self {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let host = format!("http://{}", l.local_addr().unwrap());
        let asked = Arc::new(Mutex::new(Vec::new()));
        let seen = asked.clone();
        std::thread::spawn(move || {
            for (n, s) in l.incoming().enumerate() {
                let Ok(mut s) = s else { return };
                let Some(one) = request(&s) else { continue };
                let a = say(n, &one);
                seen.lock().unwrap().push(one);
                let len = a.body.len();
                let _ = write!(
                    s,
                    "HTTP/1.1 {} X\r\nconnection: close\r\ncontent-length: {len}\r\n{}\r\n",
                    a.status, a.head
                );
                let _ = s.write_all(&a.body[..a.cut.unwrap_or(len).min(len)]);
            }
        });
        Self { host, asked }
    }

    // Serves these files, also from the middle on, and breaks off after `cut` bytes of each answer.
    pub fn files(files: Vec<(&'static str, Vec<u8>)>, cut: Option<usize>) -> Self {
        Self::new(move |_, a| {
            let way = a.head.split(' ').nth(1).unwrap_or_default();
            let Some((_, all)) = files.iter().find(|(n, _)| way == format!("/{n}")) else {
                return Answer::new(404, "");
            };
            let from = a.header("range").map(|r| {
                let r = r.trim_start_matches("bytes=").trim_end_matches('-');
                r.parse::<usize>().unwrap()
            });
            let status = if from.is_some() { 206 } else { 200 };
            Answer {
                cut,
                ..Answer::new(status, &all[from.unwrap_or(0)..])
            }
        })
    }

    pub fn asked(&self) -> Vec<Asked> {
        self.asked.lock().unwrap().clone()
    }
}

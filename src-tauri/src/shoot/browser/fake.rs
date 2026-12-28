use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

// The other end of the line in tests.
pub struct Far(pub TcpStream);

impl Far {
    pub fn piece(&mut self, last: bool, kind: u8, body: &[u8]) {
        let mut out = vec![(last as u8) << 7 | kind];
        match body.len() {
            n if n < 126 => out.push(n as u8),
            n if n < 1 << 16 => {
                out.push(126);
                out.extend((n as u16).to_be_bytes());
            }
            n => {
                out.push(127);
                out.extend((n as u64).to_be_bytes());
            }
        }
        out.extend(body);
        self.0.write_all(&out).unwrap();
    }

    pub fn say(&mut self, text: &str) {
        self.piece(true, 1, text.as_bytes());
    }

    // The kind and the body of what came, with the mixing taken away. `None` at the end.
    pub fn hear(&mut self) -> Option<(u8, String)> {
        let mut head = [0; 2];
        self.0.read_exact(&mut head).ok()?;
        assert!(head[1] & 0x80 != 0, "what goes to a server is mixed");
        let len = match head[1] & 0x7f {
            126 => {
                let mut n = [0; 2];
                self.0.read_exact(&mut n).ok()?;
                u16::from_be_bytes(n) as usize
            }
            127 => {
                let mut n = [0; 8];
                self.0.read_exact(&mut n).ok()?;
                u64::from_be_bytes(n) as usize
            }
            n => n as usize,
        };
        let mut mix = [0; 4];
        self.0.read_exact(&mut mix).ok()?;
        let mut body = vec![0; len];
        self.0.read_exact(&mut body).ok()?;
        body.iter_mut()
            .zip(mix.iter().cycle())
            .for_each(|(b, m)| *b ^= m);
        Some((head[0] & 0x0f, String::from_utf8(body).unwrap()))
    }
}

// Listens on a port, shakes hands and lets `then` play the browser.
pub fn far(then: impl FnOnce(Far) + Send + 'static) -> u16 {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let (mut s, _) = l.accept().unwrap();
        let mut head = Vec::new();
        while !head.ends_with(b"\r\n\r\n") {
            let mut b = [0];
            s.read_exact(&mut b).unwrap();
            head.push(b[0]);
        }
        s.write_all(b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\n\r\n")
            .unwrap();
        then(Far(s));
    });
    port
}

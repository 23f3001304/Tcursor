use super::{Ask, Told};
use crate::objects::find::Mask;
use std::io::{BufRead, Error, ErrorKind, Read, Result, Write};

// What the two programs say to each other. First the question as one line of JSON. Then a picture goes one way and
// what was found in it comes back, again and again until the input ends.
const HELLO: &str = "tcursor finder 1";
const NOTHING: u8 = 0;
const THERE: u8 = 1;
const BROKEN: u8 = 2;
// The largest answer that makes sense: a mask of 4096 by 4096.
const MOST: u32 = 1 << 24;

fn odd(what: &str) -> Error {
    Error::new(ErrorKind::InvalidData, what.to_string())
}

fn number(from: &mut impl Read) -> Result<u32> {
    let mut b = [0; 4];
    from.read_exact(&mut b)?;
    Ok(u32::from_le_bytes(b))
}

fn many(from: &mut impl Read, n: u32) -> Result<Vec<u8>> {
    if n > MOST {
        return Err(odd("too much"));
    }
    let mut b = vec![0; n as usize];
    from.read_exact(&mut b)?;
    Ok(b)
}

pub fn ask(to: &mut impl Write, ask: &Ask) -> Result<()> {
    writeln!(to, "{}", serde_json::to_string(ask)?)?;
    to.flush()
}

pub fn asked(from: &mut impl BufRead) -> Result<Ask> {
    let mut line = String::new();
    from.read_line(&mut line)?;
    Ok(serde_json::from_str(&line)?)
}

pub fn hello(to: &mut impl Write) -> Result<()> {
    writeln!(to, "\n{HELLO}")?;
    to.flush()
}

// Skips whatever a library may have written first.
pub fn begun(from: &mut impl BufRead) -> Result<()> {
    let mut line = String::new();
    while from.read_line(&mut line)? > 0 {
        if line.trim_end() == HELLO {
            return Ok(());
        }
        line.clear();
    }
    Err(odd("it never began"))
}

pub fn picture(to: &mut impl Write, rgb: &[u8], first: bool) -> Result<()> {
    to.write_all(&[first as u8])?;
    to.write_all(rgb)?;
    to.flush()
}

// Whether it is a first one. `None` once there are no more.
pub fn seen(from: &mut impl Read, rgb: &mut [u8]) -> Result<Option<bool>> {
    let mut first = [0];
    if from.read(&mut first)? == 0 {
        return Ok(None);
    }
    from.read_exact(rgb)?;
    Ok(Some(first[0] == 1))
}

pub fn tell(to: &mut impl Write, told: &std::result::Result<Told, String>) -> Result<()> {
    match told {
        Ok(Told::Nothing) => to.write_all(&[NOTHING])?,
        Ok(Told::There(m)) => {
            to.write_all(&[THERE])?;
            to.write_all(&(m.w as u32).to_le_bytes())?;
            to.write_all(&(m.h as u32).to_le_bytes())?;
            to.write_all(&m.px)?;
        }
        Err(why) => {
            to.write_all(&[BROKEN])?;
            to.write_all(&(why.len() as u32).to_le_bytes())?;
            to.write_all(why.as_bytes())?;
        }
    }
    to.flush()
}

pub fn told(from: &mut impl Read) -> Result<std::result::Result<Told, String>> {
    let mut kind = [0];
    from.read_exact(&mut kind)?;
    match kind[0] {
        NOTHING => Ok(Ok(Told::Nothing)),
        THERE => {
            let (w, h) = (number(from)?, number(from)?);
            let px = many(from, w.saturating_mul(h))?;
            let (w, h) = (w as usize, h as usize);
            match px.is_empty() {
                true => Ok(Ok(Told::Nothing)),
                false => Ok(Ok(Told::There(Mask { w, h, px }))),
            }
        }
        BROKEN => {
            let long = number(from)?;
            let why = many(from, long)?;
            Ok(Err(String::from_utf8_lossy(&why).into_owned()))
        }
        _ => Err(odd("an answer nobody knows")),
    }
}

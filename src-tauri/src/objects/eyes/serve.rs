use super::talk;
use super::{Ask, Eyes};
use std::io::{BufReader, BufWriter, Read, Write};

// The other side: answers every picture until there are no more.
pub fn serve(
    from: impl Read,
    to: impl Write,
    open: impl FnOnce(&Ask) -> Result<Box<dyn Eyes>, String>,
) -> std::io::Result<()> {
    let (mut from, mut to) = (BufReader::new(from), BufWriter::new(to));
    let ask = talk::asked(&mut from)?;
    talk::hello(&mut to)?;
    let mut eyes = open(&ask);
    let mut rgb = vec![0; ask.bytes()];
    while let Some(first) = talk::seen(&mut from, &mut rgb)? {
        let told = match &mut eyes {
            Ok(e) => e.look(&rgb, first),
            Err(why) => Err(why.clone()),
        };
        talk::tell(&mut to, &told)?;
    }
    Ok(())
}

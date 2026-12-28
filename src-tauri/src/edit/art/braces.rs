// What a text is made of: what stands there as it is, and what stands between braces and is filled in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Bit<'a> {
    Plain(&'a str),
    Inside(&'a str),
}

// Two braces side by side are one that is meant as it is.
pub fn bits(text: &str) -> Vec<Bit<'_>> {
    let (mut out, mut rest) = (Vec::new(), text);
    while let Some(i) = rest.find(['{', '}']) {
        let (before, brace, after) = (&rest[..i], &rest[i..=i], &rest[i + 1..]);
        out.push(Bit::Plain(before));
        if let Some(more) = after.strip_prefix(brace) {
            out.push(Bit::Plain(brace));
            rest = more;
        } else if brace == "}" {
            out.push(Bit::Plain(brace));
            rest = after;
        } else if let Some((inside, more)) = after.split_once('}') {
            out.push(Bit::Inside(inside.trim()));
            rest = more;
        } else {
            rest = after;
            break;
        }
    }
    out.push(Bit::Plain(rest));
    out
}

#[cfg(test)]
#[path = "braces_tests.rs"]
mod tests;

pub struct Words<'a> {
    pub rest: &'a str,
}

impl Words<'_> {
    pub fn skip(&mut self) {
        let sign = |c: char| c.is_ascii_whitespace() || c == ',';
        self.rest = self.rest.trim_start_matches(sign);
    }

    pub fn letter(&mut self) -> Option<char> {
        self.skip();
        let c = self.rest.chars().next().filter(char::is_ascii_alphabetic)?;
        self.rest = &self.rest[1..];
        Some(c)
    }

    pub fn more(&mut self) -> bool {
        self.skip();
        let c = self.rest.chars().next();
        c.is_some_and(|c| c.is_ascii_digit() || "+-.".contains(c))
    }

    pub fn number(&mut self) -> Result<f32, String> {
        self.skip();
        let bytes = self.rest.as_bytes();
        let (mut i, mut dot, mut power) = (0, false, false);
        while let Some(c) = bytes.get(i) {
            match c {
                b'0'..=b'9' => {}
                b'+' | b'-' if i == 0 || matches!(bytes[i - 1], b'e' | b'E') => {}
                b'.' if !dot && !power => dot = true,
                b'e' | b'E' if !power && i > 0 => power = true,
                _ => break,
            }
            i += 1;
        }
        let v = self.rest[..i].parse::<f32>().ok().filter(|v| v.is_finite());
        let near: String = self.rest.chars().take(12).collect();
        self.rest = &self.rest[i..];
        v.ok_or_else(|| format!("a number is missing at \"{near}\""))
    }

    // The two switches of an arc may be written without a space.
    pub fn switch(&mut self) -> Result<bool, String> {
        self.skip();
        let c = self.rest.chars().next();
        let on = match c {
            Some('0') => false,
            Some('1') => true,
            _ => return Err("an arc needs 0 or 1 for its two switches".into()),
        };
        self.rest = &self.rest[1..];
        Ok(on)
    }
}

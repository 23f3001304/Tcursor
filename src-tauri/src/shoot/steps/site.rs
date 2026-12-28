// The one website a demo plays on.
#[derive(Clone, Debug, PartialEq)]
pub struct Site {
    pub address: String,
    pub host: String,
    pub port: Option<u16>,
}

const NO: &str = "This is no address of a website. It should look like https://example.com.";

impl Site {
    pub fn of(address: &str) -> Result<Self, String> {
        let given = address.trim();
        let (kind, rest) = given.split_once("://").unwrap_or(("https", given));
        if !["http", "https"].contains(&kind.to_ascii_lowercase().as_str()) {
            return Err(NO.into());
        }
        let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
        let (whole, path) = rest.split_at(end);
        // A name before the host may carry a password.
        if whole.contains(['@', '\\']) || given.contains(char::is_whitespace) {
            return Err(NO.into());
        }
        let (host, port) = match whole.rsplit_once(':') {
            Some((h, port)) => (h, Some(port.parse().map_err(|_| NO)?)),
            None => (whole, None),
        };
        let host = host.trim_end_matches('.').to_lowercase();
        let letters = |c: char| c.is_alphanumeric() || c == '-' || c == '.';
        let named = host.contains('.') && !host.starts_with('.') && !host.contains("..");
        if !host.chars().all(letters) || !(named || host == "localhost") {
            return Err(NO.into());
        }
        Ok(Self {
            address: format!("{}://{whole}{path}", kind.to_ascii_lowercase()),
            host,
            port,
        })
    }

    // The same site, or a part of it: shop.example.com belongs to example.com and to www.example.com.
    // Another port is another program, so it is another site.
    pub fn holds(&self, address: &str) -> bool {
        let Ok(to) = Self::of(address) else {
            return false;
        };
        let own = self.host.strip_prefix("www.").unwrap_or(&self.host);
        let part = to.host.strip_suffix(own);
        self.port == to.port && part.is_some_and(|h| h.is_empty() || h.ends_with('.'))
    }
}

# src-tauri/src/shoot/steps/site.rs

The one website a demo plays on. Everything else is closed to it.

## Site

```rust
pub struct Site { pub address: String, pub host: String, pub port: Option<u16> }
```

The address as it is opened, its host in small letters and its port when one was given.

## NO

```rust
const NO: &str = "This is no address of a website. It should look like https://example.com.";
```

What is said about something that is no address.

## Site::of

```rust
pub fn of(address: &str) -> Result<Self, String>
```

Reads an address. `https://` is added when nothing stands there. Files, scripts, settings pages and addresses with a password in them are turned down.

## Site::holds

```rust
pub fn holds(&self, address: &str) -> bool
```

Whether another address belongs to this site: the same host or a part of it, on the same port.

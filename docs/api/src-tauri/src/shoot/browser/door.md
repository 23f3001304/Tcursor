# src-tauri/src/shoot/browser/door.rs

Hears what the browser tells unasked, and answers the questions that hold a page up. This is where a demo is kept on its site.

## Door

```rust
pub struct Door { pub site: Option<Site>, pub main: String, pub turned_away: Option<String>, pub loading: bool, on_the_way: HashSet<String> }
```

The site, the main frame, what is loading, and where the page wanted to go and was not let.

## Door::hear

```rust
pub fn hear(&mut self, method: &str, p: &Value) -> Option<(&'static str, Value)>
```

Takes one event and gives the message to send back, if there is one. Dialogs are closed without agreeing, new windows are closed.

## Door::asks

```rust
fn asks(&mut self, p: &Value) -> (&'static str, Value)
```

Lets the browser load a page or not. Pages that are set into the page are let through.

## Door::quiet

```rust
pub fn quiet(&self) -> bool
```

Whether nothing is being fetched.

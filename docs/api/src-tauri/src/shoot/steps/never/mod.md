# src-tauri/src/shoot/steps/never/mod.rs

What TCursor does not do in somebody's name: type passwords and numbers of cards, sign in, buy, publish, delete, agree. What the demo typed itself is sent only when the person allowed it. The rules look at the thing itself (its name, its kind, its form, where it leads), never at what a step calls it. The words are kept in several languages.

## SECRET

```rust
const SECRET: &str;
```

Said about private fields.

## NUMBER

```rust
const NUMBER: &str = "This looks like the number of a card, an account or a person. TCursor never types such numbers.";
```

Said about numbers of cards, accounts and people.

## SIGN

```rust
const SIGN: &str = "This signs in or makes an account. Do that yourself in TCursor's browser window. The demo goes on afterwards.";
```

Said about signing in and new accounts.

## PAY

```rust
const PAY: &str = "This buys, books or pays for something. TCursor never does that.";
```

Said about buying, booking and paying.

## SEND

```rust
const SEND: &str = "This sends or publishes something. TCursor never does that.";
```

Said about sending and publishing.

## ASK

```rust
const ASK: &str;
```

Said about sending what the demo typed, which the person can allow.

## May

```rust
pub struct May { pub send: bool }
```

What the person allowed for one demo. INVARIANT: `send` opens only buttons that send words, such as "Send message": no publishing, no answers to people, no form that asks for an address.

## May::holds

```rust
fn holds(self, why: &str) -> bool
```

Whether this refusal is lifted.

## GONE

```rust
const GONE: &str = "This deletes something. TCursor never does that.";
```

Said about deleting.

## TERMS

```rust
const TERMS: &str = "This agrees to terms in your name. Only you can do that.";
```

Said about agreeing to something.

## OUT

```rust
const OUT: &str = "This opens another program or a file. A demo stays on its page.";
```

Said about links that open another program.

## HUMAN

```rust
pub const HUMAN: &str;
```

Said when a site asks whether somebody is a human.

## SHORT

```rust
const SHORT: usize = 1500;
```

A page with less text than this can be a question for humans.

## private

```rust
fn private(f: &Field) -> bool
```

Whether a field asks for something private, by its kind, by what browsers are told about it and by its names.

## form

```rust
fn form(of: &Form) -> Result<(), String>
```

Whether a form may be sent off. Not when it asks for a password, an e-mail address or a telephone number.

## typing

```rust
pub fn typing(t: &Thing) -> Result<(), String>
```

Whether something may be typed into this.

## deed

```rust
fn deed(name: &str) -> Option<&'static str>
```

What a button with this name would do that TCursor never does.

## drawn

```rust
pub fn drawn(t: &Thing, what: &str) -> Result<(), String>
```

The same for a place on a drawing, such as a window that tells nothing about its parts. There the words of the step decide. Nothing shows there who gets what is sent, so sending is never allowed on a drawing, whatever the person said.

## pressing

```rust
pub fn pressing(t: &Thing, may: May) -> Result<(), String>
```

Whether this may be pressed.

## enter

```rust
pub fn enter(t: &Thing, may: May) -> Result<(), String>
```

Whether Enter may be pressed while this has the keys, since that presses the button of its form.

## theirs

```rust
pub fn theirs(why: &str) -> bool
```

Whether the person can do this part, after which the demo can go on.

## allowable

```rust
pub fn allowable(why: &str) -> bool
```

Whether the person can lift this refusal by allowing it.

## human

```rust
pub fn human(title: &str, words: &str) -> bool
```

Whether a page wants to know if somebody is there.

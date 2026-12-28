# src-tauri/src/shoot/steps/mod.rs

The small language a demo is written in, and the check that every list passes before anything is started.

## Act

```rust
pub enum Act { Open, Wait, Click, Type, Press, Scroll, Hover, Drag, Moment }
```

What a step does. Written in JSON as the value of `do`, in small letters.

## ACTS

```rust
pub const ACTS: [&str; 9] = [ "open", "wait", "click", "type", "press", "scroll", "hover", "drag", "moment", ];
```

The names of all acts, for the schema that models get.

## KEYS

```rust
pub const KEYS: [&str; 10] = [ "Enter", "Escape", "Tab", "Backspace", "ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight", "PageDown", "PageUp", ];
```

The keys a step may press. Letters are typed with `type`.

## Step

```rust
pub struct Step { pub act: Act, pub on: String, pub text: String, pub secs: f32, pub by: [f32; 2], pub sees: String }
```

One step: `on` is the thing it is about, by its name, `text` the words, the address, the key or the name of a moment, `secs` a wait, `by` how far to drag in parts of the picture, `sees` what has to be there afterwards.

## none

```rust
fn none(v: &f32) -> bool
```

Whether a number was not given, so that it is not written.

## still

```rust
fn still(v: &[f32; 2]) -> bool
```

Whether nothing is dragged, so that it is not written.

## Shot

```rust
pub struct Shot { pub at: String, pub show: String, pub tall: bool, pub sends: bool, pub secs: f32, pub steps: Vec<Step> }
```

A whole demo: where, what to show in the person's words, wide or upright, whether the person allowed that what it types is sent, about how long, and the steps.

## WINDOW

```rust
pub const WINDOW: &str = "window:";
```

How `at` begins when the demo plays in an open window instead of on a website.

## MOST_STEPS

```rust
pub const MOST_STEPS: usize = 40;
```

The most steps a demo has.

## MOST_WORDS

```rust
pub const MOST_WORDS: usize = 400;
```

The most letters a name or a text has.

## LONGEST_WAIT

```rust
const LONGEST_WAIT: f32 = 20.0;
```

The longest wait of one step, in seconds.

## schema

```rust
pub fn schema() -> Value
```

A step as a JSON schema, for models that write them.

## Step::new

```rust
pub fn new(act: Act, on: &str, text: &str) -> Self
```

A step with an act, a thing and a text. Everything else is empty.

## Step::say

```rust
pub fn say(&self) -> String
```

The step as a line for people, such as `Click "Start a plan"`.

## Step::wrong

```rust
fn wrong(&self) -> Option<&'static str>
```

What the step lacks, as the end of a sentence. `None` when it is complete.

## Shot::window

```rust
pub fn window(&self) -> Option<&str>
```

The title of the window it plays in, or `None` for a website.

## Shot::may

```rust
pub fn may(&self) -> May
```

What the person allowed for it.

## Shot::typed

```rust
pub fn typed(&self) -> Vec<&str>
```

Everything the demo types, so that the person can see what would be sent.

## Shot::check

```rust
pub fn check(&self) -> Result<(), String>
```

Whether the list may be played at all: complete steps, one site, no private words. The error names the step.

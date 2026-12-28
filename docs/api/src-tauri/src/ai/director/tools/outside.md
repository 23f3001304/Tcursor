# src-tauri/src/ai/director/tools/outside.rs

The tools that reach out of the edit: `look_at_page` and `shoot` film a website, `run_in` runs a script in Blender or After Effects. INVARIANT: of a website they give back only words and boxes, never a picture; what `run_in` made is shown (`proof`). None of them starts before the person agreed to the site or the script (`consent`).

## Outside

```rust
pub struct Outside { pub project: Option<PathBuf>, pub watch: Watch }
```

What these tools need in a run: the folder of the recording and somebody who watches and may stop them.

## PATIENCE

```rust
const PATIENCE: Duration = Duration::from_secs(120);
```

How long a tool waits for the answer of the user.

## LONGEST_SCRIPT

```rust
const LONGEST_SCRIPT: usize = 60_000;
```

The most letters of a script.

## ADDRESS

```rust
const ADDRESS: Field = must( "at", Kind::Words(400), "The address of the website, as the user gave it.", );
```

The field for the address.

## TALL

```rust
const TALL: Field = may("tall", Kind::Flag, "Upright, as on a phone.");
```

The field for an upright film.

## SENDS

```rust
const SENDS: Field;
```

The field that says the steps send what they type. The user is then shown the very words.

## LOOK_AT_PAGE

```rust
pub const LOOK_AT_PAGE: Tool;
```

The tool. What is on a page, also after some steps.

## SHOOT

```rust
pub const SHOOT: Tool;
```

The tool. Rehearses and films, and gives the name of the recording and the moments.

## RUN_IN

```rust
pub const RUN_IN: Tool;
```

The tool. Runs a script and gives the names on the shelf.

## wanted

```rust
fn wanted(shot: &Shot, host: String) -> What
```

What the user is asked for: the site, or the very words when the steps send them. INVARIANT: other words are asked for again.

## wants_site

```rust
fn wants_site(shot: &Shot, watch: &Watch) -> Result<(), String>
```

Checks the list and asks the user: for the site, or for the words that would be sent there.

## stopped

```rust
fn stopped(s: Stop) -> String
```

Why a demo ended, for an AI, and what the user can do about it.

## look

```rust
pub fn look(watch: &Watch, a: &Args) -> Result<Reply, String>
```

Runs `look_at_page`.

## moment

```rust
fn moment(m: &Mark) -> String
```

One step as a line: from when to when, what, the click, the box.

## shoot

```rust
pub fn shoot(watch: &Watch, a: &Args) -> Result<Reply, String>
```

Runs `shoot`.

## run_in

```rust
fn run_in(w: &mut Workspace, a: &Args) -> Result<Reply, String>
```

Runs `run_in`. The sieve comes before the question, so that nobody is asked about a script that cannot run anyway.

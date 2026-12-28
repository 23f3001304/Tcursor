# src-tauri/src/shoot/page/set.rs

The page as a stage. Its time stands still until `pass` moves it on by a sixtieth of a second, and then one picture is taken. That makes the film even on every computer, and loading is never seen.

## SCRIPTS

```rust
const SCRIPTS: [&str; 3] = [ include_str!("clock.js"), include_str!("tree.js"), include_str!("tidy.js"), ];
```

The three scripts that run in every page before its own.

## WIDE

```rust
pub const WIDE: [f32; 2] = [1280.0, 720.0];
```

The size of a wide page in points.

## TALL

```rust
pub const TALL: [f32; 2] = [450.0, 800.0];
```

The size of an upright page in points.

## LEAST

```rust
const LEAST: u32 = 6;
```

After this many pictures without a change one is taken anyway.

## LOAD

```rust
const LOAD: Duration = Duration::from_secs(25);
```

How long a page may take to load.

## SETTLE

```rust
const SETTLE: Duration = Duration::from_millis(400);
```

How long nothing may be fetched until a page counts as loaded.

## Set

```rust
pub struct Set
```

The browser, the size, the film while there is one, and the time since something was typed.

## Set::new

```rust
pub fn new(web: Browser, tall: bool) -> Result<Self, String>
```

Gets a browser ready. The person can still use it like any other.

## Set::close_the_door

```rust
pub fn close_the_door(&mut self, site: Site) -> Result<(), String>
```

From here on the page's time is held, its size is fixed and it stays on its site.

## Set::tell

```rust
pub(super) fn tell(&mut self, method: &str, params: Value) -> Result<Value, String>
```

Asks the browser.

## Set::ask

```rust
pub(super) fn ask(&mut self, script: &str) -> Result<Value, String>
```

Asks the page, and once more when it has just made way for another one.

## Set::arrive

```rust
pub(super) fn arrive(&mut self) -> Result<(), String>
```

Waits until a page is loaded, stops at questions for humans, and tidies up.

## Set::tidy

```rust
fn tidy(&mut self) -> Result<(), String>
```

Answers or hides cookie questions and notes what was done.

## Set::memory

```rust
pub fn memory(&mut self) -> Result<Value, String>
```

What the page keeps for itself on this computer.

## Set::remember

```rust
pub fn remember(&mut self, memory: &Value) -> Result<(), String>
```

Puts that back, so that filming begins where the rehearsal began.

## Set::pixels

```rust
pub fn pixels(&self) -> (u32, u32)
```

The size of the film.

## Set::shoot

```rust
pub(super) fn shoot(&mut self, how: Value) -> Result<Vec<u8>, String>
```

Takes one picture.

## Set::film

```rust
pub(super) fn film(&mut self, moved: bool) -> Result<(), String>
```

Gives the film its next picture, the last one again when nothing moved.

## Set::mouse

```rust
pub(super) fn mouse(&mut self, [x, y]: [f32; 2], kind: &str, more: Value) -> Result<(), String>
```

Tells the page about the mouse.

## Set::press

```rust
pub(super) fn press(&mut self, keys: [Value; 2]) -> Result<(), String>
```

Tells the page about a key.

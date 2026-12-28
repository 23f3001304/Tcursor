# src-tauri/src/platform/windows/desk/tree.rs

What Windows knows about the parts of a window. Every part keeps its number as long as it is the same part. When the window asks for a password anywhere, everything in it counts as signing in, and the rules for that hold.

## OWN

```rust
const OWN: &str = "This is a window of TCursor itself. Choose another one.";
```

Said about a window of TCursor.

## NO_TREE

```rust
const NO_TREE: &str = "Windows does not tell what is in this window.";
```

Said when UI Automation gives nothing.

## MOST

```rust
const MOST: i32 = 3000;
```

More parts than this are not read.

## PATIENCE_MS

```rust
const PATIENCE_MS: u32 = 5000;
```

How long a program may take to answer.

## Tree

```rust
pub struct Tree { pane: Pane, all: IUIAutomation, asked: IUIAutomationCacheRequest, known: Vec<IUIAutomationElement>, secret: bool }
```

The parts of one window.

## Tree::of

```rust
pub fn of(target: TargetId, platform: Arc<Platform>) -> Result<Self, String>
```

Opens the tree of a window. Never one of TCursor, where the person answers what an AI may do.

## Tree::read

```rust
fn read(window: HWND, pid: u32, platform: Arc<Platform>) -> Result<Self, String>
```

Opens it without that check, for the test.

## Tree::window

```rust
pub fn window(&self) -> HWND
```

The window.

## Tree::number

```rust
fn number(&mut self, e: &IUIAutomationElement) -> u32
```

The number of a part.

## Tree::thing

```rust
fn thing(&mut self, e: &IUIAutomationElement) -> Option<Thing>
```

A part in the words of a page.

## Tree::stack

```rust
fn stack(&self, [x, y]: [f32; 2]) -> Vec<IUIAutomationElement>
```

What lies at a place, from the inside out.

## Tree::bounds

```rust
fn bounds(&mut self) -> Result<[f32; 4], String>
```

See `Pane::bounds`.

## Tree::program

```rust
fn program(&mut self) -> String
```

See `Pane::program`.

## Tree::title

```rust
fn title(&mut self) -> String
```

See `Pane::title`.

## Tree::front

```rust
fn front(&mut self) -> bool
```

See `Pane::front`.

## Tree::ours

```rust
fn ours(&mut self, at: [f32; 2]) -> bool
```

See `Pane::ours`.

## Tree::picture

```rust
fn picture(&mut self, part: Option<[f32; 4]>) -> Result<View, String>
```

See `Pane::picture`.

## Tree::parts

```rust
fn parts(&mut self) -> Result<Vec<Thing>, String>
```

Reads all parts at once, without those that are switched off or hidden. Parts above and below the window stay, since it can be scrolled to them.

## Tree::at

```rust
fn at(&mut self, at: [f32; 2]) -> Result<Option<Thing>, String>
```

The part at a place. The words on a button are the button.

## Tree::again

```rust
fn again(&mut self, id: u32) -> Result<Option<Thing>, String>
```

Reads one part again.

## Tree::holds

```rust
fn holds(&mut self, id: u32, at: [f32; 2]) -> Result<bool, String>
```

Whether a part is among those at a place.

## Tree::focus

```rust
fn focus(&mut self) -> Result<Option<Thing>, String>
```

The part with the keys, when it is in this program.

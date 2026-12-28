# src-tauri/src/ai/director/draft/workspace.rs

One recording on the AI's table.

## MOST_PICTURES

The most pictures of one run, 28. Every picture is sent again with each question that follows it, so they are most of what a run costs.

## Workspace

```rust
pub struct Workspace {
    pub outside: Outside,
    pub take: Take,
    pub has_webcam: bool,
    pub draft: EditDoc,
    pub board: Board,
    pub sketch: Vec<String>,
    pub drawn: Option<Box<dyn Fn(&[String]) + Send>>,
    pub steps: Vec<Step>,
    pub done: Option<String>,
    pub eyes: Box<dyn Eyes>,
    pub pictures: usize,
    pub making: Making,
    pub(super) sight: Sight,
}
```

The facts about the recording, the draft, the steps so far, the closing words once the AI is ready (`done`), the eyes, and what they found on the screen so far (`sight.md`, `stirs.md`). `making` is what the tools that make pictures need, `outside` what the tools need that reach out of the edit (`tools/outside.md`). `board` is the storyboard, `sketch` its pages as addresses that hold the picture, and `drawn` hears of them as soon as they are drawn. Nothing here writes the project.

## open

```rust
pub fn open(paths: &ProjectPaths) -> Result<Workspace, AiError>
```

Loads the recording, starts the draft as a copy of the user's edit, and lets the run make pictures as the user has set it up.

## with

The same from a recording that is loaded already, with any eyes. Tests use it.

## ends_ms

```rust
pub fn ends_ms(&self) -> u32
```

The last moment a tool or an op may name: the end of the recording, or of the last scene.

## clock

The clock of the draft as it is now.

## edit

```rust
pub fn edit(&mut self, ops: Vec<EditOp>) -> Option<Vec<Act>>
```

Applies the ops that make up one edit, all or none. `None` means that they left the draft as it was.

## push_step

Adds a step. Ids are `s1`, `s2` and so on.

## take_over

Brings in a plan that was made on the same draft by a Claude with its own workspace.

## plan

What is offered to the user now. It can be asked for at any time, also after an error.

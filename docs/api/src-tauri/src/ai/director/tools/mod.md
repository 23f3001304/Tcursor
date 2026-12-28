# src-tauri/src/ai/director/tools/mod.rs

The tools, defined once: name, description, schema and function. The Claude driver and the MCP server both read `TOOLS`, so they cannot drift apart.

## assets

`list_assets`. See `assets.md`.

## designs

`find_design`. See `designs.md`.

## drawings

`find_icons`. See `drawings.md`.

## edit

`read_edit`, `apply`, `check` and `finish`. See `edit.md`.

## facts

`look_at_recording`. See `facts.md`.

## how

`how_to`. See `how.md`.

## looks

`list_looks`. See `looks.md`.

## objects

`find_object` and `list_objects`. See `objects.md`.

## making

`make_picture`, `make_model` and `split_picture`. See `making.md`.

## outside

`look_at_page`, `shoot` and `run_in`. See `outside.md`.

## screen

`look_at_screen`. See `screen.md`.

## seeing

`see` and `see_motion`. See `seeing.md`.

## sketch

`storyboard`. See `sketch.md`.

## went

Which scenes an op moved. See `went.md`.

## Reply

```rust
pub struct Reply { pub text: String, pub pictures: Vec<Vec<u8>>, pub error: bool }
```

What a tool answers: words, JPEG pictures, and whether it failed.

## text

An answer of words only.

## error

An answer that says what was wrong, so that the AI can put it right.

## Run

The function behind a tool.

## Tool

`title` is what the user reads while it runs. `timed` adds the sentence about the clock to the description.

## TOOLS

All of them, in the order in which they are usually needed.

## say

The description for the AI.

## schema

The JSON schema of the input.

## doing

```rust
pub fn doing(&self, given: &Value) -> String
```

The line the user reads while it runs: the reason of an edit if there is one, else the title.

## ALONE

The names of the tools that need no recording, so an AI may film a demo before there is one.

## run_alone

Checks the input of such a tool and runs it.

## tool

A tool by its name.

## run

```rust
pub fn run(t: &Tool, w: &mut Workspace, given: &Value) -> Reply
```

Checks the input, runs the tool, and turns a refusal into an answer. A panic in the tool is caught and becomes an answer too (see `fault`). *Why:* over MCP a panic ended the whole program, so the AI lost its draft and could not know what had caused it.

Times may lie on a scene, up to `Workspace::ends_ms`.

## fault

```rust
fn fault(e: Box<dyn std::any::Any + Send>) -> String
```

What the AI reads when a tool panicked: the reason, that the draft is still there, and that the last change is the likeliest cause.

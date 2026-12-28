# src-tauri/src/ai/director/desk/commands.rs

What the interface can call. Everything that takes time runs beside the main thread.

## ModelLine

A model on offer.

## Status

Everything the interface may know: the choice, the models, the line for the MCP server, and of the key only whether there is one.

## status

Puts it together.

## paths

The project of a folder.

## aside

Runs something beside the main thread.

## director_status

The present state.

## director_choose

Changes the way, the model or the agreement.

## director_set_key

```rust
#[tauri::command]
pub async fn director_set_key(key: String) -> Result<Status, String>
```

Stores the key with the system. An empty one takes the stored one away. The key is never sent back.

## RUNNING

The Stop flag of each recording an AI works on.

## begin

A new flag. A new request for a recording ends the one before it.

## director_stop

Sets the flag.

## Now

One line of what is being done, with the recording it belongs to.

## Sketch

```rust
struct Sketch { folder: String, pages: Vec<String> }
```

The pages of a storyboard, with the recording they belong to.

## director_run

```rust
#[tauri::command]
pub async fn director_run(app: AppHandle, folder: String, ask: AiAsk) -> Result<Plan, AiError>
```

Runs a request and sends the event `director-now` for each line on the way, and `director-sketch` whenever the storyboard is drawn. While a picture is made the line carries how far it is, as in "Painting, 42 %". A stop ends that too.

## director_keep

Keeps a plan without the steps in `off`.

## director_waiting

The plan that waits beside a project, if there is one.

## director_drop_waiting

Removes it.

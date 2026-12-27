# src-tauri/src/ai/director/desk/run.rs

One request from beginning to end.

## KEY_NAME

The name under which the key is stored.

## driver

```rust
pub fn driver(c: &Choice, secrets: &dyn SecretPort, paths: &ProjectPaths) -> Result<Box<dyn Driver>, AiError>
```

The AI for this choice. Refuses before the user agreed, whatever the interface did, and when there is no key.

## direct

```rust
pub fn direct(driver, ws, ask, tell, stop) -> Result<Plan, AiError>
```

Runs it. What was ready when it broke off or was stopped is still offered, with a note that says why it ended. Only a run without any step gives its error back.

## Kept

The edit after keeping, and the reasons of the steps that no longer fit.

## keep

```rust
pub fn keep(paths: &ProjectPaths, plan: &Plan, off: &[String]) -> Result<Kept, String>
```

Repeats the plan on the saved edit under the project's lock, saves once, and removes the waiting file.

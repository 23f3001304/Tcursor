# src-tauri/src/session/record/keep/claim.rs

Says which take folder is being recorded right now, in a way that a crash cannot leave wrong.

## Claim

```rust
pub struct Claim { file: File, path: PathBuf }
```

`recording.lock` in the take's folder, held with an operating system lock by the TCursor that records it. Windows lets go of that lock when the program ends, however it ends. So the file alone means "a take was started here and never stopped", and the lock tells whether it is still running. *Why not a process id in the file:* ids are used again by other programs. *Why it matters that a running take is told apart:* TCursor can be open twice.

## Claim::take

```rust
pub fn take(folder: &Path) -> Option<Self>
```

Creates and locks the file. `None` when that fails; the take then records as usual, it only cannot be recovered. Called once the capture has started, so a take that never began leaves nothing to recover.

## Claim::abandoned

```rust
pub fn abandoned(folder: &Path) -> Option<Self>
```

The claim of a take whose program is gone, locked by the caller now. `None` when there is no such file (an ordinary folder) or somebody still holds it.

## Claim::running

```rust
pub fn running(base: &Path) -> bool
```

Whether some TCursor records a take in `base` right now. It only tries the locks and takes none, so a take that waits to be recovered stays as it is. Making pictures asks it, because the graphics card belongs to the recording.

## Claim::release

```rust
pub fn release(self)
```

Lets go and deletes the file: the take was stopped properly, or has been recovered.

### Behaviors

- `only_a_take_whose_program_is_gone_counts_as_abandoned`
- `a_take_that_runs_is_seen_from_outside_and_one_that_was_left_is_not`

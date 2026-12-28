# src-tauri/src/shelf/roots.rs

Which folders are searched for assets: the `assets` folder of the projects that were read, and the user's shelf.

## MOST

The most projects that are remembered, 24. Tests may open any number, since they run side by side.

## OPEN

The `assets` folders of those projects, the one read last at the end.

## home

```rust
pub fn home() -> PathBuf
```

The user's shelf. When there is no config folder it lies in the temporary folder. In a trial it is the shelf of the test bench (`make/setup.md`, `BENCH`).

## within

The `assets` folder of a project.

## also

```rust
pub fn also(project: &Path)
```

Searches this project's copies first from now on. It runs when a project's edit is read (`edit/seed.md`).

## near

```rust
pub fn near() -> Vec<PathBuf>
```

The folders to list: the project read last, then the user's shelf.

## plain

```rust
pub(super) fn plain(id: &str) -> bool
```

INVARIANT: an id is one folder name of 1 to 64 lower case letters, digits and `-`. A project from somewhere else cannot lead out of the shelf.

## find

```rust
pub(super) fn find(id: &str) -> Option<PathBuf>
```

The folder of an id: all remembered projects, the newest first, then the user's shelf.

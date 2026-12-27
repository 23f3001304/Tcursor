# setup/src-tauri/src/programs.rs

Is TCursor open, and asking it to close.

NSIS run with `/S` ends a running TCursor on the spot, and with it a recording that is still running. So
the setup closes it first, politely, and by the time NSIS starts there is nothing left to end. The app
saves a running recording by itself when its window is asked to close.

Only programs in the same Windows session are looked at, as NSIS does.

## Patience

How long each kind of waiting may take. `busy` is the total, `hung` is for a window that does not answer,
`windowless` for a program that has no window to ask.

## PATIENCE

What the window uses. Two minutes for `busy`, because saving a long recording takes a while. The trial
uses seconds.

## Program

A running TCursor and its windows.

## is_open

Has a window. A helper without one is not something a person would call open.

## show

Brings the open TCursor to the front, so "Open" never starts a second one.

## to_front

Also out of the taskbar.

## close_all

```rust
pub fn close_all(dir: Option<&Path>, patience: &Patience, waiting: impl FnMut()) -> bool
```

Asks every window once with `WM_CLOSE`, then waits. False means that something is still open; nothing was
ended by force and nothing was changed, and the window says so.

A program without a window is Claude's link to TCursor (`mcp`), which cannot be asked. It holds no data, so
it is ended after a moment. `dir` adds whatever else still runs from the install folder, such as ffmpeg,
because its files could not be replaced.

## running

By program name, plus everything that runs from `dir`.

## collect

Only visible windows that belong to no other window. The hidden ones are the program's own plumbing.

## processes

Id and file name of everything that runs.

## session

The Windows session of a process.

## opened

Opens a process, asks one thing, closes it again.

## lies_in

Does this process run from that folder or below it?

## is_below

Compares whole folder names without regard to case, so `TCursorOther` is not inside `TCursor`.

## end

For helpers only.

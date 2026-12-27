# setup/src-tauri/src/job.rs

One job at a time, an install or an uninstall, on a thread of its own. The page hears `setup://tick` while
it runs and `setup://done` at its end.

## Stop

Why a job ended early. `StillOpen` has its own screen, because there the person can do something: nothing
was changed and nothing went wrong.

## failed

Shorthand for the other kind.

## Done

What `setup://done` carries. `message` is empty unless something failed.

## busy

Read by the guard that asks before the window closes.

## start

A second start while a job runs does nothing, so a double click is harmless.

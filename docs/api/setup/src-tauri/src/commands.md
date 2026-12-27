# setup/src-tauri/src/commands.rs

What the window asks for. Every decision is made on this side, where it can be tested; `setup/ui/app.js` only
paints.

## LICENSE

`src-tauri/installer/eula.rtf`, flattened to text by `build.rs`, so the sheet in the window and the page of the
plain installer show the same words.

## CLOSE_ALLOWED

Set once the person said yes to closing in the middle of a job.

## Info

What the first screen needs: both versions, the state, whether TCursor is open, and the fine print.
`expected_mb` is 0 when this build could not measure the payload, and the size is then not shown.

## setup_info

Asked at the start, and again whenever the window comes back to the front while its first screen shows. An
app that was closed, updated or removed in the meantime is then shown as it is.

## start_install

Install, update, repair and going back are one command. It looks at the computer again, so it never acts on
what an old screen said.

## start_remove

`settings` is the switch on the question.

## launch_app

Opens the installed TCursor, or brings the open one to the front. The window closes only after this worked.

## license_text

The text for the sheet.

## copy_log

The log, also written to disk, so the path the window names is up to date.

## allow_close

The "Yes" of "Close anyway?". It does not end the installer that runs: stopping that halfway would leave an
install nobody can remove.

## may_close

Read by the guard in `main`.

# setup/src-tauri/src/found.rs

What is on this computer already, and what that means for this setup. The answer comes from the
registry, never from a guessed folder, so a TCursor that was installed somewhere else is found too.

Two copies are possible: the one NSIS made for this user (`Own`) and the one the MSI made for everyone
(`Shared`). When both are there, the user's own one counts.

## Own

`version` and the install folder `dir`.

## Own::app

The program itself.

## Own::cleaner

The uninstaller NSIS wrote.

## Shared

`code` is the product code `msiexec /x` wants. `dir` is empty when the MSI did not register a folder.

## Found

Both copies. `Found::default()` is a computer without TCursor.

## Found::version

Of the copy that counts.

## Found::app

The program of the copy that counts, or nothing when its folder is unknown.

## Found::state

What the window offers: `New` install, `Older` update, `Same` and `Newer` open. `Broken` is a copy that
is registered while its program is gone, for example after a virus scanner took it; that is a repair.

## State

Sent to the page in lower case.

## compare

```rust
pub fn compare(theirs: &str, ours: &str) -> State
```

By version number, with `semver`, so 0.10.0 is newer than 0.9.0 and a release candidate is older than its
release. A version nobody can read counts as old, so an update is what gets offered.

## look

Reads the registry again. Cheap enough to do every time the window gets the focus.

## own

The copy of this user. A key without any program or uninstaller behind it is not an installed TCursor.

## shared

Looks for the name, the publisher and `WindowsInstaller = 1`, because an MSI gets a new product code with
every version.

## destination

Where the next install lands. The registered folder first. Then the folder of the last install, which NSIS
keeps after an uninstall and goes back to. Then `%LOCALAPPDATA%\TCursor`, which is what the bundler's
`currentUser` mode means.

## local

`%LOCALAPPDATA%`.

## roaming

`%APPDATA%`.

## system

The folder of `msiexec.exe`.

## unquoted

NSIS registers its folder in quotes.

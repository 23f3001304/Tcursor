# src-tauri/src/platform/windows/secrets.rs

The Windows Credential Manager. The user finds the entries there as `TCursor/<name>`, and can remove them there too.

## Win32Secrets

The store.

## target

The name of an entry.

## get

Reads one. Anything that is not text counts as none.

## put

Writes one, for this user on this computer.

## forget

Removes one. One that is not there is fine.

# setup/src-tauri/src/settings.rs

Deleting what TCursor remembers, for somebody who switched that on while uninstalling: settings, the list of
recent projects, downloaded speech models, added cursor sets, the data of the web view and the saved API key.

## forget

Deletes the folders, the saved keys, and the registry key in which NSIS keeps the last install folder.

## folders

`%APPDATA%\TCursor` is where the app's `settings::store::config_path` points. If the app ever keeps
something elsewhere, this list has to follow.

## keys

The names in the Windows Credential Manager that begin with `TCursor/`. Only the names are read.

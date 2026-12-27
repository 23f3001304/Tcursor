# src-tauri/src/platform/windows/words.rs

The reader that comes with Windows (`Windows.Media.Ocr`). It works without a network, for the languages the user has installed. Nothing leaves the computer.

## Win32Words

The adapter.

## read

Copies the pixels into a bitmap of the system and reads it. Single letters can be wrong: "13°" was read as "130".

## Win32Words::read

No words when the size does not fit or the reader fails.

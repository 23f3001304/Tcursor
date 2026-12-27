# src-tauri/src/ports/words.rs

Reading what is written in a picture, as a port so that each system can bring its own reader.

## Word

A word with its box in pixels.

## WordsPort

A reader.

## WordsPort::read

Takes pixels with blue first, four bytes each, and gives back lines of words. A picture that cannot be read has none.

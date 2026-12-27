# src-tauri/src/ai/director/check/pace.rs

Things that have to do with time.

## READ_START_MS

The time to notice words, before the first is read.

## READ_WORD_MS

The time to read a word.

## READ_LEAST_MS

The least time for any words.

## DEAD_MS

A stretch without anything happening is worth a word from here on.

## WORD_EDGE_MS

How far a cut may reach into a word. The edges of words are measured no better than this.

## read_ms

How long it takes to read so many words.

## gone

Blocks that lie wholly in a part that is cut out, named by the op that made them and their id.

## unread

Words that are gone before they can be read. Reading time is time in the finished video: a title over a part that plays twice as fast stands there half as long.

## cut_words

Cuts that begin or end in the middle of a spoken word, by the times of the captions.

## dead

Long stretches of the finished video where nothing moves and nobody speaks. A text, an effect or a mark on it counts as something happening.

# src-tauri/src/ai/screen/find/lettering.rs

Turns read lines into blocks of text as people see them: a heading with the line below it, a paragraph, a label with its figure.

## APART

A gap this many times as wide as the letters are high starts a new piece in the same line.

## CLOSE

The largest gap between two lines of one block, against the taller line.

## SHIFT

How far the left edges or the middles of two lines of one block may be apart, against the taller line.

## Block

A block of text, with its lowest line to measure the next one against.

## area

The box of a word in shares of the picture.

## on

The smallest surface something lies on.

## pieces

Lines cut at wide gaps and at the edge of a surface, because the reader joins everything that stands at one height.

## blocks

Pieces put together to blocks, from top to bottom.

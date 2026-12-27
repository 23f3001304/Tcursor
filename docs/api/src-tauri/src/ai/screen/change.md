# src-tauri/src/ai/screen/change.rs

Where two frames differ, and what that is called.

## COLS

Cells across.

## ROWS

Cells down.

## STEP

The colour step that counts as a change.

## SAMPLES

How many samples of a cell have to make it.

## AROUND

A changed part is said as the surface around it when that is no more than this many times as large.

## SMALL

A surface this small, such as a button or a row, is always said as a whole.

## cells

Which cells changed.

## change

The changed parts, largest first. Cells with a gap of one between them are one part, so that a word stays whole. Frames of different sizes count as changed everywhere.

## named

A changed part as the thing that is there now. Without a fitting surface it is the box around what lies in it, with up to three names.

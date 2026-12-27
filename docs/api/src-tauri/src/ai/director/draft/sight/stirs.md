# src-tauri/src/ai/director/draft/sight/stirs.rs

What the screen does by itself: something arrives, a list loads, a chart runs, letters are typed. The clicks alone do not tell this.

## STEP_MS

One picture every so often is compared with the one before it.

## LONGEST_MS

A longer recording is not gone through.

## LEAST

A smaller change is a blinking line or a clock.

## CLICK_MS

What changes so soon after a click belongs to the click (`sight.md`).

## MOST

How many stretches are told, the largest ones.

## SHORTEST_REST_MS

What is left of a dead stretch must be this long to be told.

## Stir

A stretch, and the box around everything that changes in it.

## found

Neighbours that differ, put together to stretches.

## Workspace::stirs

All of them, found once.

## Workspace::moments

Everything that happens in the recording, in order. A stretch in which the screen does something is not called dead or still.

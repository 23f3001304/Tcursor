# src-tauri/src/ai/director/check/zooms.rs

What can be wrong with zooms, by what they really show.

## TOUCH_MS

Zooms with no more than this between them are one camera that travels.

## REST_MS

The least time wide between two zooms that do not touch, in the finished video.

## LONG_MS

Longer than this one framing is a still picture.

## SEEN

How much of a new page has to be in the picture while it appears.

## rest

From when to when a zoom stands still.

## restless

A zoom that goes out right before the next goes in.

## cut_in_half

Zooms whose edge runs through words or small things.

## long

Zooms that stay too long.

## missed

Clicks that come while the camera is still on its way or that lie outside of the picture, and new pages that are only partly shown.

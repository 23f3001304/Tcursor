# src-tauri/src/ai/director/tools/assets.rs

The tool `list_assets`: what the user has added for graphics.

## MOST

The most assets listed.

## MOST_NAMES

The most part names of a drawing that are written out.

## SIDE

The longer side of the picture that is sent, at most.

## GROUND

The grey under transparent places, so they can be seen.

## LIST_ASSETS

The tool. Without `id` it lists, with `id` it shows one.

## said

One line: id, name, size, what it is, the parts of a drawing or model, the movements of a model, and for a made one its words and seed.

## seen

An asset's picture as a small JPEG.

## assets

The answer. The list takes the open project's assets first and then the user's, each id once. For one `id` a picture is sent with the line. A drawing has none, and the answer says to look at it with `see` in a graphic.

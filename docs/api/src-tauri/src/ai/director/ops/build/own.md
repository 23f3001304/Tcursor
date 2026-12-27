# src-tauri/src/ai/director/ops/build/own.rs

The ops `text` and `effect`, and changes to the looks they made. The edit drops a faulty change without a word, so everything is tried here first and the reason is given back to the AI.

## object

A field of the op that is a JSON object.

## tried

`made::patched`, with `"made"` in front of the error.

## spoken

`words::patched`, with `"words"` in front of the error.

## sliders

Checks `set` against the knobs of the effect and their ranges. `null` puts one back.

## dressed

Gives a text the `line-up` motion when nothing was said about how it moves.

## on_letters

Refuses an effect for a text that does not work on its letters.

## text

A new free text: a `free-text` look with `words` and, if given, `made`. A `made` must work on letters (`words: true`, or sheets `of` words). A ready-made effect that brings its own letters has the given `words` laid over them; otherwise, without `made`, the usual movement is added.

## change_of

The `made` change, with `like` folded into it.

## whole_fits

Refuses `whole` for an effect on a cut, and an effect that works on letters.

## effect

A new written effect, as one of the four made looks by what it lies on. It needs `like` or `made`. With `whole`, the times may be left out.

## with

The `LookChange` of an effect: whole, strength, sliders, box, the `made` change and the layer.

## change

Changes a look made by either op. For a text, `text` and `words` change the words, and `like` keeps what the text says unless a new `text` is given. Effects are checked with the same rules as when new; `whole: false` on a whole one needs times.

# src-tauri/src/ai/director/drive/claude/stream.rs

The answer comes in small pieces. This puts them together again.

## Answer

The blocks, why the answer ended, and the tokens that were not served from the cache.

## Parts

An answer that is not complete yet.

## grow

Adds text to a block.

## broken

An answer that ends too early is worth another try.

## usage

Notes the tokens. The service sends the totals more than once, so the largest counts.

## delta

Every block goes back to the AI exactly as it came, its thinking and the signature included. The service refuses a conversation that was changed.

## event

One event of the stream. `true` when the answer is complete.

## close

Ends a block. The input of a tool only becomes JSON here, when all of it is there.

## read

```rust
pub fn read(from: impl BufRead, gone: &AtomicBool) -> Result<Answer, Fault>
```

Reads until the answer is complete or nobody wants it any more.

# src-tauri/src/ai/llm/budget.rs

How much of the model's window a request needs. Ollama's default window is small and it drops what does not fit without saying so. So the window is asked for by size.

## tokens

```rust
pub fn tokens(text: &str) -> u32
```

A high estimate of the tokens in `text`, without a tokenizer: three Latin letters or spaces to a token, and one token for every digit, mark or letter of another script. Current models spend a token on every digit, and the transcript is mostly digits, so the usual "four characters to a token" is far too low here.

## window

```rust
pub fn window(system: &str, user: &str, images: usize) -> u32
```

The `num_ctx` to ask for: both texts, the pictures and room for the answer, rounded up to `WINDOW_STEP` and kept between `MIN_WINDOW` and `MAX_WINDOW`. *Why steps:* Ollama reloads the model whenever the window changes, so requests of about the same size should ask for the same one.

## room

```rust
pub fn room(system: &str, images: usize) -> u32
```

What is left for the user message in the largest window. `brief` thins the transcript to it.

## besides

Everything in the window except the user message.

## WINDOW_STEP

2048.

## MIN_WINDOW

8192.

## MAX_WINDOW

32768. A larger one costs more memory than most graphics cards have left next to the model.

## ANSWER_TOKENS

4096, room for the answer, and also its limit (`num_predict`), so a model that will not stop is stopped.

## IMAGE_TOKENS

640 for one picture.

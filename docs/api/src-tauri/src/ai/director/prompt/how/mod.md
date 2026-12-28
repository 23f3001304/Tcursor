# src-tauri/src/ai/director/prompt/how/mod.rs

What the director looks up only when it writes its own text, effect or graphic, so that other runs do not pay for it. The words are in the `.md` files beside this one; tests check their examples work and every function and name is explained.

## TOPICS

The topics: `text`, `movement`, `marks`, `texture`, `effects`, `graphics`, `charts`, `drawing`, `space`, `scenes`, `formulas`, `demos`.

`scenes` holds film without the recording, the camera over a sheet (`view`) and the recording inside a graphic (`@screen`, `@cam`, `@12.5`). `demos` holds how a website is filmed and how Blender and After Effects are worked.

## part

```rust
pub fn part(about: &str) -> Option<&'static str>
```

The guide for a topic, or `None`.

# src-tauri/src/export/looks/ink/pen/own.rs

Shader code that belongs to one text or one written effect.

## Own

```rust
pub struct Own {
    pub key: String,
    pub ink: Option<String>,
    pub fx: Option<String>,
}
```

`ink` replaces the plain end of `ink.wgsl`, `fx` the plain part of the text pass (or is the whole `made` shader). `key` names the code in the pipeline cache, so two different codes must never share a key.

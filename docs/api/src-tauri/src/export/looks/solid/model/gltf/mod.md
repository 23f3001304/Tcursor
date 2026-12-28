# src-tauri/src/export/looks/solid/model/gltf/mod.rs

The `.gltf` and `.glb` file: its parts and its movements. `bytes` reads the numbers, `looks` the materials and `shape` the bodies.

## read

```rust
pub fn read(bytes: &[u8], more: More, decode: Decode) -> Result<Model, String>
```

Reads the file. What it needs but cannot be read is said by name. Pictures may be PNG, JPEG or WebP: the program that makes models from pictures writes WebP.

### Behaviors

- `what_cannot_be_read_is_said_in_one_sentence`
- `only_files_next_to_it_are_asked_for`
- `parts_that_hang_on_themselves_are_taken_once`
- `a_model_whose_pictures_are_webp_keeps_them`
- `a_file_that_asks_for_too_much_is_refused`
- `no_broken_file_stops_the_program`

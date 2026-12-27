# src-tauri/src/edit/art/patch/focus.rs

A chart can hold up rows by name (`focus`). When a change brings another table, such a row may be gone. The old name is then dropped without a message, and only a name that the change itself brings is a mistake (`check/mod.md`).

## names

```rust
fn names(art: &Art) -> HashSet<(String, String)>
```

Every focused name of every chart, with the table name the chart wrote.

## forget

```rust
pub fn forget(art: &mut Art, old: &Art)
```

Drops the focus names that were there before and that no row of that table has. Rows are looked up under the table name the chart writes in `data`; an empty name means the first table.

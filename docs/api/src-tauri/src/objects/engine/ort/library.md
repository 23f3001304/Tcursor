# src-tauri/src/objects/engine/ort/library.rs

ONNX Runtime as a library that is loaded while the program runs. It is fetched on demand and is not a part of TCursor.

## Api

```rust
pub struct Api { table: *const *const c_void, _library: Library }
```

Its table of functions.

## Own

```rust
pub struct Own<'a> { pub api: &'a Api, pub it: Any, pub release: usize }
```

Something the library has made, released when this goes.

## Runtime

```rust
pub struct Runtime { pub env: Any, pub memory: Any, pub cards: Vec<Any>, pub api: Api }
```

The library with its environment and the graphics cards it can use. Models keep it alive.

## name

```rust
pub fn name(s: &str) -> CString
```

A text as the library takes it.

## wide

```rust
pub fn wide(p: &File) -> Vec<u16>
```

A path as Windows takes it.

## Api::get

```rust
pub unsafe fn get<F: Copy>(&self, at: usize) -> F
```

The function at a place of the table.

## Api::ok

```rust
pub fn ok(&self, s: Status) -> Result<(), String>
```

Turns the library's answer into an error with its own words.

## Api::made

```rust
pub fn made(&self, call: impl FnOnce(*mut Any) -> Status) -> Result<Any, String>
```

What a function gives back through its last argument.

## Api::own

```rust
pub fn own(&self, release: usize, call: impl FnOnce(*mut Any) -> Status) -> Result<Own<'_>, String>
```

The same, with the function that releases it.

## Api::kind

```rust
pub fn kind(&self, tensor: Any) -> Result<Kind, String>
```

Which kind of numbers a tensor has.

## Runtime::open

```rust
pub fn open(library: &File, card: Option<&File>) -> Result<Rc<Runtime>, String>
```

Loads the library, and the part of it that works on a graphics card if one is given. Without that part the processor does the work.

## Runtime::on_card

```rust
pub fn on_card(&self) -> bool
```

Whether a graphics card does the work.

## cards

```rust
unsafe fn cards(api: &Api, env: Any, library: &File) -> Result<Vec<Any>, String>
```

Loads the part for graphics cards and takes the first card that it can use.

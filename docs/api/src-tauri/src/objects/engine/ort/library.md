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
pub struct Runtime { pub env: Any, pub memory: Any, pub cards: Vec<Any>, vulkan: Option<Library>, pub api: Api }
```

The library with what it needs to run models, the graphics cards it can use, and Vulkan when it is there.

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

## Runtime::options

```rust
pub fn options(&self) -> Vec<[CString; 2]>
```

How it is to work on the card: over Vulkan when the driver has it. By itself the part for the card takes Direct3D 12, and where Windows is in developer mode a preview of it, whose compiler fails on NVIDIA cards. Over Vulkan one picture of a person took 12 ms on an RTX 5080, and 40 to 70 ms on the processor beside it.

## vulkan

```rust
fn vulkan() -> Option<Library>
```

Loads Vulkan from the folder of Windows. It must be there before the first model is opened, because the part for the card does not find it by itself.

## cards

```rust
unsafe fn cards(api: &Api, env: Any, library: &File) -> Result<Vec<Any>, String>
```

Loads the part for graphics cards and takes the first card that it can use.

# src-tauri/src/bridge/blender.rs

Blender: started without a window, with its own settings instead of the person's, and with its network switched off.

## Blender

```rust
pub struct Blender;
```

The program.

## KIT

```rust
const KIT: [(&str, &[u8]); 6]
```

Materials (`tc_matter.py`), shapes (`tc_shape.py`), soft bodies, knitting and wool with loose fibres (`tc_soft.py`), light (`tc_light.py`), movement, camera and render (`tc_shot.py`), all of them under one name (`tc.py`), and a font. A script takes it with `from tc import *`. The render draws a try first and then takes the size and the number of rays that fit into the time. On a full graphics card it works on the processor.

## newest

```rust
fn newest(home: &Path) -> Option<PathBuf>
```

The newest version in the folder where Blender installs itself.

## Blender::key

```rust
fn key(&self) -> &'static str
```

`blender`.

## Blender::name

```rust
fn name(&self) -> &'static str
```

The name for people.

## Blender::find

```rust
fn find(&self) -> Option<PathBuf>
```

The newest installed one, or the one from the shop of Windows.

## Blender::ending

```rust
fn ending(&self) -> &'static str
```

`py`.

## Blender::frame

```rust
fn frame(&self) -> &'static str
```

`frame.py`.

## Blender::kit

```rust
fn kit(&self) -> &'static [(&'static str, &'static [u8])]
```

The files of `KIT`.

## Blender::refused

```rust
fn refused(&self) -> &'static str
```

Words that lead out of Blender: other programs, the network, the system, the person's settings and files.

## Blender::orders

```rust
fn orders(&self, program: &Path, folder: &Path) -> Vec<Command>
```

One order: Blender in the background with the frame.

# src-tauri/src/export/preview/look_stills.rs

Draws the cards of the effects list: the user's own recording with one look on it, small, drawn by the export's renderer.

## card

What a card shows for a key: a catalogue look, a ready-made effect or a part of a free text (`look_stills/card.md`).

## MAX_WIDTH

```rust
const MAX_WIDTH: u32 = 640;
```

The largest long edge a card can ask for.

## BOX

```rust
const BOX: [f32; 4]
```

The made-up box for a look that needs one, as shares of the picture (x, y, width, height).

## PARTS

```rust
const PARTS: [[f32; 4]; 4]
```

The made-up parts for a look that needs several.

## MOMENTS

```rust
const MOMENTS: [f32; 4]
```

Which shares of the recording a look that needs stills shows.

## LookStill

```rust
pub struct LookStill { pub look: String, pub jpeg: String }
```

One card: the look's key and its picture as base64 JPEG.

## Cards

```rust
pub(crate) struct Cards { folder: String, edge: u32, view: DraftView, film_ms: u32 }
```

The renderer for the cards, kept between calls because opening it is the slow part.

## CardsSession

```rust
#[derive(Default)]
pub struct CardsSession(WarmSlot<Cards>);
```

Managed Tauri state holding the one `Cards`.

## bare

```rust
fn bare(doc: &EditDoc) -> EditDoc
```

The project without anything that would cover the look: zooms, looks, captions, texts, camera moves and effects. Blur and pixelate stay, so private things are not shown in a card.

## sample

```rust
fn sample(e: &Entry, start_ms: u32, film_ms: u32) -> Look
```

A look of this catalog entry at `start_ms`, with default strength and the made-up box, parts and stills it needs.

## Cards::open

```rust
fn open(folder: &str, edge: u32, doc: &EditDoc, system: &dyn SystemPort) -> Result<Cards>
```

A renderer at the card's size, without the webcam.

## Cards::draw

```rust
pub(crate) fn draw(&mut self, card: Card, at_ms: u32) -> Result<Vec<u8>>
```

One card as JPEG. The look is started so that its best moment falls on `at_ms`; a card with `click` gets a made-up click at its start.

## draw_all

```rust
fn draw_all(slot: &CardsSession, system: &dyn SystemPort, (folder, at_ms, looks, width): (&str, u32, &[String], u32)) -> Result<Vec<LookStill>, String>
```

Draws every asked look. The width is clamped and made even. Unknown keys and blur looks are left out, and so is a card that fails to draw (logged).

## look_stills

```rust
#[tauri::command]
pub async fn look_stills(folder: String, at_ms: u32, looks: Vec<String>, width: u32, app: tauri::AppHandle) -> Result<Vec<LookStill>, String>
```

`draw_all` on a blocking thread.

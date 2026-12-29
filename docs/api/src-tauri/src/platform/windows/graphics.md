# src-tauri/src/platform/windows/graphics.rs

What is free on the graphics card. DXGI names the cards and their size. What all programs together use comes from the counters that the Task Manager shows, because DXGI only tells a program about itself.

## real

```rust
fn real(d: &DXGI_ADAPTER_DESC1) -> bool
```

Whether this is a card. Drawing by software is not one, and neither is the stand-in of Windows: on a computer without a driver for its card, such as many virtual ones, it is listed first and not marked as software.

## cards

```rust
fn cards() -> Vec<DXGI_ADAPTER_DESC1>
```

All real cards.

## counted

```rust
fn counted(counter: PCWSTR) -> Option<Vec<(String, u64)>>
```

The values of a counter in bytes, one for each card, with the name that holds the card's number.

## free_of_computer

```rust
fn free_of_computer() -> u64
```

The free memory of the computer in bytes, for cards that have none of their own.

## best

```rust
fn best() -> Vec<DXGI_ADAPTER_DESC1>
```

The card with the most memory of its own, which is the one that local models are run on. Windows may list one card more than once, for example while a program shows a second screen that is not real, so there can be several.

## taken

```rust
fn taken(of: &[LUID], counted: &[(String, u64)]) -> Option<u64>
```

What is taken, in bytes, of the first of these cards that has a count. Of a card that is listed twice only one entry has one.

## card_id

```rust
pub fn card_id() -> Option<[u32; 2]>
```

The maker and the number of that card.

## card

```rust
pub fn card() -> Option<Card>
```

What all programs together have left of it. A card with under 1.5 GB of its own shares the memory of the computer, so that counts.

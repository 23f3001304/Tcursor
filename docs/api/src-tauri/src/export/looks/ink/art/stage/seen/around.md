# src-tauri/src/export/looks/ink/art/stage/seen/around.rs

The box of a stage, and which pixels of it are drawn.

## Around

```rust
pub struct Around {
    pub on: Frame,
    pub room: f32,
    pub corner: [f32; 2],
}
```

The box that is looked at, what lies around it, and the corner from which the places of the things count.

## Around::whole

```rust
pub fn whole(&self) -> Frame
```

The box with its room. The picture covers this.

## Around::root

```rust
pub fn root(&self) -> Place
```

From sheet units with y down to the units of the scene with y up. The shorter side of the whole box is 1, and its middle the middle of the box.

## free

```rust
pub fn free(pen: &Pen, l: &Live, [_, _, w, h]: Frame) -> [f32; 2]
```

How wide and high a box can be seen when the drawing covers a page of other proportions. Views fill this and not the box.

## End

```rust
pub enum End {
    Soft,
    Sharp,
    Page,
}
```

How the picture of a stage ends: its light and shadows go out before its box does (`Soft`), it is cut off there (`Sharp`), or its floor goes on to the edge of the page (`Page`). On a page that leans there is no `Page`.

## End::on

```rust
fn on(self, pen: &Pen) -> End
```

The end that a picture can have on this page.

## note

```rust
pub fn note(pen: &mut Pen, all: Frame, end: End)
```

Remembers in `Pen::seen` which part of a box can be seen, for a page that is drawn twice.

## pixels

```rust
pub fn pixels(pen: &mut Pen, all: Frame, end: End) -> Option<(Window, [usize; 2], Frame)>
```

As many pixels as the box takes on the page, at most `SHARP` on a side and 2.4 million in all. What lies beyond the edge of the page is left out, with a little more for what still moves the picture.

A page that is drawn twice for one frame gets the same picture both times: the one that covers what is seen at either of them. Otherwise the two would not be taken for the same thing, and it would be drawn twice.

# src-tauri/src/edit/art/svg/dress.rs

How an element is painted, with what it takes over from the elements around it.

## Dress

```rust
pub struct Dress { pub fill: String, pub fill_much: f32, pub line: String, pub line_much: f32, pub thick: f32, pub dash: Option<[f32; 2]>, pub odd: bool, pub hidden: bool, pub size: f32, pub weight: u16, pub family: String, pub anchor: String }
```

The defaults are those of SVG: black fill, no stroke, stroke width 1, letters of 16.

## Rules

```rust
pub type Rules = HashMap<String, Vec<(String, String)>>;
```

The rules of `<style>` by selector. Only a single class, id or element name matches.

## pairs

The `key: value` pairs of a style, with `!important` taken off.

## rules

The rules of the style sheets of a file.

## KEYS

The attributes that are looked at.

## said

```rust
pub fn said(n: &Node, rules: &Rules) -> HashMap<String, String>
```

What is said about an element. Later ones win: its attributes, then the rules for its name, classes and id, then its own `style`.

## Dress::with

The dress of a child: this one with what the child says. `inherit` keeps the value.

## Dress::font

The font of the app that is nearest to the family: typewriter, poster, classic, or empty for the usual one.

## written

A colour and its opacity as a drawing writes it, `#rrggbb/0.50`. Empty when nothing would be seen.

## shades

```rust
fn shades(n: &Node, all: &HashMap<&str, &Node>, rules: &Rules, much: f32) -> Option<Fill>
```

A gradient as up to four colours picked evenly from its stops. Stops may be inherited through `href`. A radial gradient runs from top to bottom.

## filled

The fill of a colour or of `url(#..)`, or `None` for no fill.

## lined

The colour of a stroke. A gradient gives its first colour.

# src-tauri/src/ai/plan/offer.rs

What the model may answer with this time, as a JSON schema for the server and as words for the prompt. It depends on the request: without one only the six kinds that tidy a recording are offered, and an item can be changed or removed only when there is one.

## Offer

```rust
pub struct Offer<'a> { pub asked: bool, pub items: &'a Items }
```

## Offer::shapes

The kinds of new edit on offer: all of them when asked, else those that do not need asking (`ProposalKind::needs_asking`).

## Offer::schema

```rust
pub fn schema(&self) -> Node
```

An object with `plan`, `edits` and `note`, in that order. `edits` is a list whose items follow one of the variants:

- One per kind of new edit.
- `change` with an `id`, one per changeable value, so an answer cannot say "change" and leave out what changes. The ids are listed, so it cannot name one that does not exist.
- `change_all` and `remove_all` with `what`, `after` and `before`, for requests about many items. `ops::alter::each` works out which ones they are.
- `remove` with an `id`.

*Why `plan`:* models of this size choose first and reason afterwards. With `why` as the only place to think, one listed the wrong zoom and then explained in `why` that it was wrong. `plan` is written before anything is chosen. It is not read by the code.

### Behaviors

- The schema's keys come in a fixed order (`node`), which the server keeps.

## Offer::lines

The same variants as text for the prompt, one line each.

## Offer::fields

Every value that appears in them, once, for the list of explanations.

## Offer::handles

The ids on offer, by kind of item. Empty when nothing was asked.

## Offer::sorts

What `remove_all` can be about: the kinds that are present, and `everything`.

## Whom

Whether an edit makes something new, is about one item, or about all of a sort.

## alike

The values that make sense for many items at once. Times, boxes and words belong to one item.

## keys

Field names as they appear in a prompt line, with `?` for the optional ones.

## changes

One variant for each value that can change.

## edit

One variant of an edit.

## EVERYTHING

`"everything"`, all kinds of item at once.

## ALL

`"_all"`, the ending that turns `remove` into `remove_all`.

# src-tauri/src/shoot/run/plan.rs

Finds the steps for one sentence of the person.

## MOST

```rust
const MOST: usize = 12;
```

The most steps of a plan.

## MOST_WRONG

```rust
const MOST_WRONG: usize = 3;
```

So many steps may go wrong until the plan ends.

## MOST_STOPS

```rust
const MOST_STOPS: usize = 4;
```

The most headings of a walk.

## LONG_NAME

```rust
const LONG_NAME: usize = 70;
```

A longer heading is a text and no stop.

## walk

```rust
pub fn walk(things: &[Thing], [_, h]: [f32; 2]) -> Vec<Step>
```

A calm walk down the page from heading to heading and back up, spread over the whole page. For when there is no model.

## plan

```rust
pub fn plan(stage: &mut dyn Stage, eyes: &mut dyn Eyes, show: &str, watch: &Watch) -> Result<Vec<Step>, String>
```

Lets the model look, takes the step it proposes, looks again. Every step goes through the same rules as in a demo, and the model hears what did not work. INVARIANT: a step that is not allowed never comes into the plan.

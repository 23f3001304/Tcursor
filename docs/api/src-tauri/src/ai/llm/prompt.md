# src-tauri/src/ai/llm/prompt.rs

The instructions the director sends. Pure and deterministic. What the model may answer is written by `plan::offer`, from the same tables as the schema, so the two always agree.

## system_prompt

```rust
pub fn system_prompt(offer: &Offer, sees: bool) -> String
```

### Inputs

- `offer` - what may be answered this time. Whether something was asked decides the job, the kinds and whether there are examples.
- `sees` - whether pictures go along.

### Returns

What the transcript's lines mean, whether there are pictures, the job, the edits with their values, the rules, and the form of the answer. With an ask, five short examples too.

### Behaviors

- A model without pictures is told that it does not know what is on the screen, and to say so when the request needs it.
- Every kind on offer is named, and no other.
- Every line format the transcript can print is explained.
- The examples follow the schema.

## LINES

The transcript's line formats. They must match `plan::transcript` and `context::items`.

## EDIT_LINES

One line on the list of what is already edited. Left out when there is none.

## EYES

For a model that gets pictures: how to match them with their times.

## BLIND

For one that gets none.

## ASKED

The job when the user asked for something: that and nothing extra, and what "this", "here", "all" and "the second" mean.

## LOOK_OVER

The job when nobody asked: few edits, and none is a good answer.

## RULES

Times, lengths and the two lines of text the user sees (`why` and `note`).

## EXAMPLES

Five requests with their answers, each for something that went wrong without it: changing an item instead of adding one beside it, "faster" for a value where smaller is faster, a whole stretch at once, cutting what somebody says, and admitting that something cannot be done. They use handles and times unlike a real recording's first ones, so that copying one is noticed.

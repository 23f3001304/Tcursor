# src-tauri/src/ai/director/drive/claude/mod.rs

The Claude API with the user's own key: a loop of question, tools, answer.

## send

One request with its retries. See `send.md`.

## stream

Putting an answer together. See `stream.md`.

## HOST

The address of the service.

## PACE

The first pause before another try. Tests use a shorter one.

## ANSWER_TOKENS

The longest single answer.

## MOST_TURNS

The most rounds of one run.

## MOST_TOKENS

The most new tokens of one run. Those from the cache are not counted, since they cost a tenth or less. At the end the user gets the steps that are ready.

## WRAP_UP_AT

From here on the AI is told to finish.

## WRAP_UP_TURNS

It is told so this many rounds before the last one too.

## Model

The id of a model, its name and a few words about it.

## MODELS

The choice. The first one is what everybody starts with.

## Claude

Address, key, model and pace. The key can only be read by `send::post`.

## said

One message.

## words

A piece of text.

## result

The answer of a tool with its pictures.

## counted

```rust
fn counted(blocks: Vec<Value>) -> Vec<Value>
```

When the service let a second model take over in the middle, what the first one had begun does not count: its tool calls are not run, and they and its thinking are not sent back.

## spoken

The text of an answer.

## new

The key comes as a `Secret`, which cannot be printed.

## falls_back

Whether another model may take over when this one declines. The smallest has none.

## body

```rust
fn body(&self, talk: &[Value]) -> Value
```

The request. The guide, the tools and everything said so far are marked for the cache, so each round only pays for what is new.

## work

Runs the tools the AI asked for, and tells the user what is going on. All results go back in one message. It stops between two tools when the user wants that.

## direct

### Implementation

1. Send the conversation and wait for the whole answer.
2. Tools: run them, end if `finish` was among them or the budget is used up, else go on with the results.
3. Words only: they become the note of the plan. This is how the AI asks something back.
4. Declined or broken off: an error. The tools of such an answer are not run.

### Behaviors

- The conversation only grows. Nothing in it is changed afterwards; the service refuses one that was.

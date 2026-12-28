# src-tauri/src/shoot/steps/never/numbers.rs

Numbers and keys that are never typed, wherever they should go.

## KEYS

```rust
const KEYS: [&str; 7] = [ "sk-", "ghp_", "github_pat_", "xoxb-", "AKIA", "AIza", "-----BEGIN", ];
```

How keys of services begin.

## luhn

```rust
fn luhn(digits: &[u32]) -> bool
```

Whether the digits are the number of a card, by its check digit.

## iban

```rust
fn iban(word: &str) -> bool
```

Whether the word is the number of a bank account, by its check digits.

## numbers

```rust
fn numbers(text: &str) -> Vec<Vec<u32>>
```

The runs of digits in a text, with spaces and lines inside them left out.

## person

```rust
fn person(word: &str) -> bool
```

Whether the word has the form of a social security number.

## words

```rust
pub fn words(text: &str) -> Result<(), String>
```

Turns down text that is never typed anywhere: numbers of cards, accounts and people, and keys of services.

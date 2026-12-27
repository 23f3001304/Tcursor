# setup/src-tauri/src/registry.rs

Reading the registry, and forgetting one key of our own. Nothing here writes, except `write`, which exists
only in tests.

## Hive

This user, or the whole computer.

## text

A text value, or nothing when it is missing or empty. The name `""` is the default value of the key.

## number

A 32-bit value, or nothing when it is missing or of another kind.

## children

The names of the keys below a key.

## forget

Deletes `parent\child` with everything in it, and the parent once it holds nothing else.

## is_empty

No keys and no values. A key that cannot be opened is not called empty.

## write

For tests.

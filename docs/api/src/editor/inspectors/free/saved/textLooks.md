# src/editor/inspectors/free/saved/textLooks.ts

The looks and motions a person saved, kept in the app's settings. Their names are checked by `panels/layout/named.ts`.

## Keep

```ts
export type Keep = "look" | "motion" | "both";
```

## KEEPS

```ts
export const KEEPS: { value: Keep; label: string; title: string }[]
```

## kept

```ts
export function kept(w: WholeWords, keep: Keep): WordsChange
```

What is saved: a look without the words, their place, size and side, a motion with everything that moves, also what is empty, or both.

## hasLook

```ts
export const hasLook = (t: TextLook): boolean
```

## hasMotion

```ts
export const hasMotion = (t: TextLook): boolean
```

Whether anything of the movement is kept: steps, loops, formulas, shapes, bending or finish.

## saysOf

```ts
export const saysOf = (t: TextLook): string
```

## addTextLook

```ts
export function addTextLook<S extends WithTexts>(s: S, name: string, words: WordsChange): S
```

## renameTextLook

```ts
export function renameTextLook<S extends WithTexts>(s: S, id: string, name: string): S
```

## removeTextLook

```ts
export const removeTextLook = <S extends WithTexts>(s: S, id: string): S
```

### Behaviours

- `keeps a look without the words, their place, their size and their side`
- `keeps a motion with everything that moves, also what is empty`
- `brings in the ready-made part before what was changed on it`
- `says what one holds`
- `adds, renames and removes in the app's settings`
- `wants a name that is not taken`

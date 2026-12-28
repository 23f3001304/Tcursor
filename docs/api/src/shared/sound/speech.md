# src/shared/sound/speech.ts

Small questions about something that was said.

## heardWords

```ts
export function heardWords({ words, part, ms }: Speech): CaptionWord[]
```

The words that are heard. A block that was pulled shorter leaves some away.

## heardText

```ts
export const heardText = (s: Speech): string =>
  heardWords(s)
    .map((w) => w.text)
    .join(" ");
```

The same as one text, which is the name of the block.

## longMs

```ts
export const longMs = ({ part, ms }: Speech): number => (part ? part[1] - part[0] : ms);
```

How long it is heard.

## sayOf

```ts
export const sayOf = ({ say, voice, how, pace, language }: Speech): Say => ({
  say,
  voice,
  how,
  pace,
  language,
});
```

What was asked for, to ask for it again with a change.

## paragraphs

```ts
export const paragraphs = (text: string): string[] =>
  text
    .split(/\n+/)
    .map((p) => p.trim())
    .filter((p) => /[\p{L}\p{N}]/u.test(p));
```

The paragraphs of a text. Each becomes a block of its own.

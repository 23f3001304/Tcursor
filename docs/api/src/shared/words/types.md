# src/shared/words/types.ts

The types of a free text: what a project keeps, the same with everything filled in, and a change to it.

## Words

```ts
export interface Words {
  text: string;
  face?: Partial<Face>;
  ink?: Partial<Omit<Ink, "finish" | "stuff">> & { finish?: Partial<Finish>[]; stuff?: Partial<Stuff> };
  accent?: Partial<Omit<Accent, "stuff">> & { stuff?: Partial<Stuff> | null };
  back?: Partial<Back>;
  spot?: Partial<Spot>;
  show?: Show;
  from?: Partial<Pose>;
  steps?: Partial<Step>[];
  waves?: Partial<Wave>[];
  play?: Partial<Play>[];
  marks?: Partial<Mark>[];
  warp?: Partial<Warp>;
  air?: Partial<Air>;
  finish?: Partial<Finish>[];
  trail?: number;
  echo?: Partial<Echo>;
  behind?: Partial<Behind>;
  style?: string;
  motion?: string;
}
```

What is stored on a look as `words`. Only what is not as usual is there.

## WholeWords

```ts
export interface WholeWords {
  text: string;
  face: Face;
  ink: Ink;
  accent: Accent;
  back: Back;
  spot: Spot;
  show: Show;
  from: Pose;
  steps: Step[];
  waves: Wave[];
  play: Play[];
  marks: Mark[];
  warp: Warp;
  air: Air;
  finish: Finish[];
  trail: number;
  echo: Echo;
  behind: Behind;
  style: string;
  motion: string;
}
```

The same with every value, which is what the page and the stage read.

## WordsChange

```ts
export type WordsChange = { [K in Exclude<keyof Words, "text">]?: Laid<NonNullable<Words[K]>> } & {
  text?: string;
  like?: string;
};
```

What `add_look` and `update_look` take. Parts are laid over parts, a list replaces the list, and `null` puts something back. `like` begins with a ready text.

### Used by

`words.ts`, `edit.ts`, `editOps.ts` and the page of a free text.

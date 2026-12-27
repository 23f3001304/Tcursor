# src/shared/looks/catalog.ts

Every effect that exists, read from the one JSON file the engine also reads (`src-tauri/src/export/looks/catalog.json`), so a name or a setting is never written down twice.

## LookPlace

```ts
export type LookPlace = "depth" | "point" | "click" | "blur" | "cut" | "light" | "words";
```

Which step of the picture an effect works on. Of each place only one shows at a time.

## LookGroup

```ts
export type LookGroup = "depth" | "clicks" | "movement" | "light" | "point-out" | "words" | "business" | "own";
```

The tab it is listed under. Not the same as its place. `own` are the four plain effects that one somebody made lies on; they are listed nowhere.

## LookNeed

```ts
export type LookNeed = "rect" | "parts" | "stills";
```

What the person can point at: one box, several boxes, or moments.

## Named

```ts
export interface Named<K extends string = string> { key: K; name: string }
```

## LookSetting

```ts
export interface LookSetting extends Named {
  kind: "pick" | "amount" | "colour" | "words";
  choices?: Named[]; first: LookValue; when?: { key: string; is: string };
}
```

`first` is the value it starts with. `when` names another setting and the choice it must have before this one means anything.

## LookEntry

```ts
export interface LookEntry extends Named {
  group: LookGroup; place: LookPlace; say: string; secs: number;
  whole: boolean; steady: boolean; needs: LookNeed[]; set: LookSetting[];
}
```

`say` is the line shown on its page. `secs` is its natural length. `whole` means it is added for the whole video. `steady` means it has no strength.

## LookMix

```ts
export interface LookMix extends Named {
  say: string; parts: { look: string; strength?: number; set?: Record<string, LookValue> }[];
}
```

## GROUPS

```ts
export const GROUPS: readonly Named<LookGroup>[]
```

## LOOKS

```ts
export const LOOKS: readonly LookEntry[]
```

## MIXES

```ts
export const MIXES: readonly LookMix[]
```

## entryOf

```ts
export const entryOf = (key: string): LookEntry | undefined
```

`undefined` for an effect from a newer version, so callers must have an answer for that.

## mixOf

```ts
export const mixOf = (key: string): LookMix | undefined
```

## inGroup

```ts
export const inGroup = (group: LookGroup): LookEntry[]
```

## groupName

```ts
export const groupName = (group: LookGroup): string
```

## lookName

```ts
export const lookName = (key: string): string
```

"Effect" for one it does not know.

### Behaviours

`catalog.test.ts`: every effect once and in a group that exists; every setting can be shown by a control; a mix has only effects that exist, each at a place of its own.

# src/shared/ipc/make.ts

The commands and events of `src-tauri/src/make/commands.rs`.

## MakeKind

```ts
export type MakeKind = "object" | "character" | "scene" | "texture" | "photo";
```

The kinds of pictures.

## MakeAsk

```ts
export interface MakeAsk
```

A request.

## MakeService

```ts
export type MakeService = "google" | "openai" | "tripo" | "elevenlabs";
```

The services.

## MakePack

```ts
export interface MakePack {
  key: "pictures" | "models" | "voices" | "expressive";
  size: string;
  left: string;
  begun: boolean;
  busy: boolean;
}
```

What can be fetched, with sizes in words.

## MakeStatus

```ts
export interface MakeStatus {
  pictures: "here" | "google" | "openai";
  models: "off" | "here" | "tripo";
  voices: "windows" | "here" | "elevenlabs" | "google";
  folder: string;
  keys: MakeService[];
  packs: MakePack[];
  no_picture: string | null;
  no_model: string | null;
}
```

How making is set up.

## MakeNow

```ts
export interface MakeNow
```

How far something is.

## MakeChange

```ts
export type MakeChange = Partial<Pick<MakeStatus, "pictures" | "models" | "voices" | "folder">>;
```

What can be changed.

## makeStatus

```ts
export const makeStatus = ()
```

The status.

## makeChoose

```ts
export const makeChoose = (change: MakeChange)
```

Changes a choice.

## makeSetKey

```ts
export const makeSetKey = (of: MakeService, key: string)
```

Keeps a key. An empty one removes it.

## makeFetch

```ts
export const makeFetch = (key: MakePack["key"])
```

Fetches a pack.

## makeFetchStop

```ts
export const makeFetchStop = ()
```

Stops that.

## makeRemove

```ts
export const makeRemove = (key: MakePack["key"])
```

Removes a pack.

## onMakeFetch

```ts
export const onMakeFetch = (heard: (now: MakeNow)
```

Hears how far the fetching is.

## makeStart

```ts
export const makeStart = (ask: MakeAsk)
```

Makes something.

## makeStop

```ts
export const makeStop = ()
```

Stops that.

## onMakeNow

```ts
export const onMakeNow = (heard: (now: MakeNow)
```

Hears how far the making is.

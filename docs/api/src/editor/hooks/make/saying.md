# src/editor/hooks/make/saying.ts

What is typed and picked on "Say this", and the saying itself. Both go on when another page is opened.

## SayState

```ts
export interface SayState {
  next: Say;
  now: MakeNow | null;
  error: string;
}
```

The next request, how far the running one is, and what went wrong.

## useSaying

```ts
export const useSaying = state.use;
```

The state on a page.

## write

```ts
export const write = (change: Partial<Say>) => set({ next: { ...state.get().next, ...change }, error: "" });
```

Changes the next request.

## complain

```ts
export const complain = (error: string) => set({ error });
```

Shows a sentence about what went wrong.

## stopSaying

```ts
export const stopSaying = ipc.voiceStop;
```

Stops it.

## loadSpeakers

```ts
export const loadSpeakers = () => …
```

Asks who can speak now.

## useSpeakers

```ts
export function useSpeakers()
```

The same on a page, with the reason when nobody can.

## sayAll

```ts
export async function sayAll(folder: string, of: Say): Promise<Speech[]>
```

Says each paragraph, one after another. Nothing comes back when it was stopped or did not work.

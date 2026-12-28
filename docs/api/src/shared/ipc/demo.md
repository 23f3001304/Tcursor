# src/shared/ipc/demo.ts

The calls for demos and for the questions of an AI. The Rust side is `src-tauri/src/shoot/commands.rs` and
`src-tauri/src/consent/commands.rs`.

## Act

```ts
export type Act = "open" | "wait" | "click" | "type" | "press" | "scroll" | "hover" | "drag" | "moment"
```

What a step does.

## DemoStep

```ts
export interface DemoStep { do: Act; on?: string; text?: string; secs?: number; by?: [number, number]; sees?: string }
```

One step. `on` is the name of a thing on the page, `sees` something that has to be there afterwards.

## Shot

```ts
export interface Shot { at: string; show: string; tall: boolean; steps: DemoStep[]; sends?: boolean }
```

A whole demo. `at` is an address or the id of an open window. `sends` says that the person allowed what the steps type to be sent off.

## DemoStop

```ts
export interface DemoStop { step: number; why: string; person: boolean; ask: boolean }
```

Why it ended. `person` says that only the person can do this part, `ask` that they can allow it.

## DemoNow

```ts
export interface DemoNow { line: string; part: number }
```

What is being done now, and how much of it is behind us.

## demoReady

```ts
export const demoReady: () => Promise<{ eyes: boolean; open: boolean }>
```

Whether the local model is there, and whether the browser window is open.

## demoPlan

```ts
export const demoPlan: (at: string, show: string, tall: boolean) => Promise<DemoStep[]>
```

The steps TCursor would take. Throws a `DemoStop`, like the next three.

## demoFilm

```ts
export const demoFilm: (shot: Shot) => Promise<string>
```

Records the demo and gives the folder of the recording.

## demoStop

```ts
export const demoStop: () => Promise<void>
```

Stops what is going on.

## demoOpen

```ts
export const demoOpen: (at: string) => Promise<void>
```

Opens the page in TCursor's browser window, where the person can sign in.

## demoClose

```ts
export const demoClose: () => Promise<void>
```

Closes that window.

## onDemoNow

```ts
export const onDemoNow: (heard: (now: DemoNow) => void) => Promise<UnlistenFn>
```

Hears what is being done.

## Ask

```ts
export type Ask = { id: string; text: string } & ({ kind: "site"; host: string } | { kind: "words"; host: string; words: string } | { kind: "scripts"; program: string; project: string })
```

A question that waits for the person.

## asksWaiting

```ts
export const asksWaiting: () => Promise<Ask[]>
```

The questions that wait.

## asksAnswer

```ts
export const asksAnswer: (id: string, yes: boolean) => Promise<void>
```

Answers one.

# src/editor/panels/effects/tabs.ts

Which tab of the Effects page is open.

## EffectTab

```ts
export type EffectTab = "studio" | "yours" | "basics" | Exclude<LookGroup, "own"> | "mixes";
```

## TABS

```ts
export const TABS: { value: EffectTab; label: string }[]
```

Studio, Yours, Basics, the seven groups of the catalogue and the mixes.

## sectionsOf

```ts
export function sectionsOf(tab: EffectTab, things: readonly Thing[]): { name: string; things: Thing[] }[]
```

The headings of a tab and what stands under each. Every tab has one, but Studio has the groups of the ready-made effects, and Words has the groups of the ready texts and then "More word effects".

## readTab

```ts
export function readTab(): EffectTab
```

The tab that was open last, kept on this computer. The first time it is Studio.

## openTab

```ts
export function openTab(tab: EffectTab): void
```

Opens a tab from anywhere, also while the page is not open yet: the Cursor page uses it for click effects, and the ask field for a setting.

## useTab

```ts
export function useTab(): [EffectTab, (tab: EffectTab) => void]
```

## tabOf

```ts
export function tabOf(t: Thing): EffectTab
```

Where a thing is listed. Ready-made ones are under Studio, kept ones under Yours, and the four older effects under Point out.

## tabName

```ts
export const tabName = (tab: EffectTab): string
```

## SPOTLIGHT

```ts
export const SPOTLIGHT = "Spotlight all the time";
```

The name of the switch, which is also how the ask field finds it.

## tabForSetting

```ts
export const tabForSetting = (name: string): EffectTab
```

# src/editor/shell/settings/making/MakingSettings.tsx

The page "Pictures and voices" of the settings: where pictures and 3D models are made, who speaks, and the keys for services.

## PICTURES

```tsx
const PICTURES: { value: MakeStatus["pictures"]; label: string }[] = [
```

Where pictures can be made.

## MODELS

```tsx
const MODELS: { value: MakeStatus["models"]; label: string }[] = [
```

Where 3D models can be made.

## ABOUT

```tsx
const ABOUT
```

What the user should know about each service before giving it a key.

## MakingSettings

```ts
export function MakingSettings({ voices }: { voices?: boolean })
```

The page. `voices` opens it where somebody chooses who speaks. What has to be downloaded for a choice is offered right below it (`models/ModelRow.md`).

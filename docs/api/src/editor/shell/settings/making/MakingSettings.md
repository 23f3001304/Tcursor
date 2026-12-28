# src/editor/shell/settings/making/MakingSettings.tsx

The part "Making pictures" of the settings: where pictures and 3D models are made, what is fetched for it, keys and the folder.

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

```tsx
export function MakingSettings({ open }: { open?: SettingsAt })
```

The part. `open` says what the settings were opened for, and brings it into sight.

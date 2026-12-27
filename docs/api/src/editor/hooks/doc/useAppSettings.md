# src/editor/hooks/doc/useAppSettings.ts

Reads and changes the app's own settings from the editor.

## useAppSettings

```ts
export function useAppSettings()
```

`app` is `null` until they are read. `write` reads them again before it changes them, because another window may have written since, and changes run one after the other. Two pages can show the same settings at once, such as the effects somebody kept, so every open page hears what another one wrote.

### Used by

`useSavedLooks`, the page of a free text, the Effects page and the page of an effect.

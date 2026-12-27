# src/editor/ask/box/showSetting.ts

Opens the tool page that has a setting and points at it.

## showSetting

```ts
export function showSetting(s: Setting, open: (section: Setting["section"]) => void): void
```

Opens the section (and its fold, for a `deep` setting, or the right shelf on the Effects page), waits for the page to finish opening, then scrolls to the element with `data-name` equal to the setting's name and flashes it. A setting is found only by that attribute, so its name in `SETTINGS` must match the page.

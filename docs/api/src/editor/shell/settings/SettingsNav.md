# src/editor/shell/settings/SettingsNav.tsx

The pages of the settings.

## SettingsPage

```ts
export type SettingsPage = "general" | "ai" | "making" | "models"
```

Which one is open.

## PAGES

```ts
const PAGES
```

All of them.

## Coming

```ts
function Coming()
```

How far a download is, beside "AI models", so that it is seen on every page.

## SettingsNav

```ts
export function SettingsNav({ page, onPage }: { page: SettingsPage; onPage: (p: SettingsPage) => void })
```

The list on the left.

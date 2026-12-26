# src/shared/ipc/takes.ts

The recordings on this computer: the list of recent ones, and the ones a crash cut off. Re-exported by `ipc.ts`.

## RecentProject

```ts
export interface RecentProject {
  folder: string; name: string; opened_unix_ms: number;
  duration_ms: number | null; poster: string | null;
}
```

One recording on the Recordings page (Rust `recents::Recent`). `duration_ms` and `poster` (the path of a picture from the take) are read from the project folder each time and are `null` when it has none.

## listRecentProjects

```ts
export const listRecentProjects = () => invoke<RecentProject[]>("list_recent_projects")
```

### Returns

`Promise<RecentProject[]>` - the last opened first. A recording whose folder is gone is left out.

### Used by

`RecordingsPage` (`src/hud/pages/RecordingsPage.tsx`).

## recoverTakes

```ts
export const recoverTakes = (): Promise<string[]>
```

The folders of takes that a crash or a power cut ended, now openable (`src-tauri/src/session/project/recover.rs`). Each is named once: a second call returns an empty list.

### Used by

- `src/hud/pages/useRescued.ts`

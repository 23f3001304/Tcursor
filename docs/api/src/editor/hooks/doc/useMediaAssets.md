# src/editor/hooks/doc/useMediaAssets.ts

Everything the editor has to build on disk before it can show anything: the project manifest, the filmstrip thumbnails, the volume values of the two audio tracks, the silences, the mixed preview audio, and the proxy video the Stage actually plays. Split out of `useEditorData.ts` - the proxy source is a small state machine (manifest gate, ready ref, retry tick) rather than another one-line fetch, and the media it sits beside are all `ensure*` calls that build a file rather than read one.

## useMediaAssets

```ts
export function useMediaAssets(folder: string, quality: number, setPlaying: (p: boolean) => void,
  saved: EditDoc["settings"] | undefined): {
  thumbs: string[]; sound: Sound; silences: [number, number][];
  audioUrl: string; srcUrl: string; webcamSrc: string; retryMedia: () => void;
}
```

`setPlaying` is `useEditorData`'s own play-state setter, passed in for one reason: the proxy-source effect must pause playback before a `src` swap. Nothing else here touches it.

`saved` is the settings in the edit file, as last read or written, and `undefined` until the recording has opened. Not the settings on screen: Rust reads the offset and the volumes from the FILE, and the document on screen is ahead of it while a save is on its way.

**Preprocessed-project detection.** `getProjectManifest(folder)` resolves into ONE state object `manifest: { ready: boolean; preprocessed: boolean }` - `preprocessed` is whether `preprocess_project` already built this project's editor-preview media, `ready` is whether that read has resolved at all (`preprocessed` defaults to `false` until it has). Internal-only (not returned). Kept as a single object rather than two separate `useState` pairs specifically so the proxy-source effect below can key its dependency array on `manifest` alone: keying on `preprocessed` alone missed the case where a legacy/un-preprocessed project (or a corrupt/failed manifest read) resolves `preprocessed: false` - the same value as the pre-read default - so only `ready` actually flips, an object identity change the effect always sees even though the primitive it cares about didn't change. `manifest.ready` gates the proxy-source effect - without it, a preprocessed project would briefly load the raw 4K `video.mp4` before swapping to its proxy, a perceptible "first load feels laggy" flash.

**Joining the pieces (`[folder]`).** `joinSegments` runs first. A take whose camera or microphone was switched is recorded in pieces, and Rust joins them after a recording; this call does the same for an old project that was never joined, and returns at once for every other take. Until it answers, `webcamSrc` is empty and nothing that reads the sound is asked for, so no half take is loaded and no file is held open while it is replaced. A failure is let through: the first piece then plays alone.

**Timeline media.** `ensureThumbs` fills `thumbs` (as many as fit, `THUMB_HEIGHT` px high) once per folder, and `detectSilences` fills `silences` once the pieces are joined.

**The volume values (`[folder, opened, offset]`).** `opened` means that the edit file is read and the pieces are joined. `audioPeaks` for the microphone and the computer sound, each on its own, so one track that cannot be read does not hide the other. Asked for again when `audio_offset_ms` is saved, because Rust moves the values by it. The old ones stay on the timeline until the new ones arrive.

**The preview's sound (`[folder, opened, offset, mic, system]`).** `ensurePreviewAudio` mixes both tracks with the saved offset and volumes and returns the file's path, which `useMediaPlayback` then plays. Every mix has its own name, so a new path means a new sound. It used to be asked for once per folder, so a changed volume or offset was heard only after the recording was opened again. After the first mix a change waits `MIX_SETTLE_MS` (300 ms): a slider saves many times during one drag, and each mix is a run of FFmpeg.

**Proxy source (`[folder, quality, manifest, reloadTick]`).** Pauses playback first (`setPlaying(false)`) so a `src` remount can't restart playback from 0, and resets an internal "proxy ready" ref when `folder` itself changes. Waits for `manifest.ready` before doing anything, so a preprocessed project never briefly loads raw 4K. The actual branching (raw fast-path vs. known-proxy-path vs. `ensureProxy` fetch) is `planProxySrc` (`editorData.ts`), a pure helper the effect just applies: an `immediate` filename sets `srcUrl` right away as a fast-load placeholder, a `known` filename IS the final source (no transcode - guaranteed already on disk), and `fetch: true` calls `ensureProxy(folder, quality)` and hot-swaps `srcUrl` once it resolves.

**`retryMedia` / `reloadTick`.** `retryMedia = useCallback(() => setReloadTick((t) => t + 1), [])` - `useCallback`'d (render hygiene pass; `setReloadTick` is a `useState` setter, permanently stable, so this holds forever) so `Stage`'s `onRetryMedia` prop (`React.memo`'d) stays stable across renders. `reloadTick` is in the proxy effect's own deps, so calling `retryMedia` re-runs it even though `folder`/`quality`/`manifest` haven't changed - useful on the `fetch` branch (a genuinely fresh `ensureProxy` attempt: the case a corrupted/still-writing proxy file could plausibly resolve on a second try). On the `immediate`/`known` branches, `planProxySrc` resolves to the exact same filename every time, so re-running the effect alone does NOT force a reload (`setSrcUrl` with an unchanged string is a React no-op) - `Stage`'s Retry handler additionally calls `screen.current?.load()` directly on the `<video>` element to cover that case (see `Stage.md`).

Every effect here uses the standard `live` cleanup-token guard - see `useEditorData.md`.

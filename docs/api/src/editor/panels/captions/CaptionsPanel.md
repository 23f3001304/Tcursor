# src/editor/panels/captions/CaptionsPanel.tsx

The Captions page: write captions from what was said, style them, and read them back. Shown by `shell/side/SectionPage.tsx`.

## CaptionsPanel

```tsx
export function CaptionsPanel({ asr, doc, applyOp, saveDocSettings, sel, onSeek, onSel }: {
  asr: Transcribe; doc: EditDoc;
  applyOp: (op: EditOp) => Promise<EditDoc | null>;
  saveDocSettings: (s: EditDoc["settings"]) => void;
  sel: string | null;
  onSeek: (ms: number) => void; onSel: (id: string | null) => void;
})
```

**No captions yet.** A "Write captions" button, a note about the first-time model download, and the speech model and language in a fold. Progress and errors show under the button.

**With captions.** A "Show captions" switch, the three looks (Box, Plain, Word), the lines, and a fold with tuning, speech settings, "Write them again", "Reset the look" and "Delete all captions". Picking a line seeks to it and selects it, so its text is edited where every other block is edited.

When something was said for the film, "Take them from the narration" makes captions from its words without speech recognition.

Writing again and deleting ask first, because words corrected by hand would be lost. Both clear the selection before they run.

"Reset the look" writes `DEFAULT_CAPTION_STYLE` and keeps the model and language. Choosing a model that is not multilingual sets the language to English.

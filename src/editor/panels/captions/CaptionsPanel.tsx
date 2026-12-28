import { useState } from "react";
import type { EditDoc, EditOp } from "../../../shared/edit";
import { isSpeech } from "../../../shared/sound/catalog";
import type { CaptionStyle } from "../../../hud/settings/settings";
import { Btn, Cards, Disclosure, Item, Picker, Segmented, SwitchRow } from "../../controls/Controls";
import { ConfirmDialog } from "../../controls/surfaces/ConfirmDialog";
import type { Transcribe } from "../../hooks/doc/useTranscribe";
import { Glyph } from "../../shell/glyphs/Glyph";
import { CaptionTuning } from "./CaptionTuning";
import { DEFAULT_CAPTION_STYLE, LOOK_PARTS, lookOf, type CaptionLook } from "./captionLook";
import { Doing } from "./Doing";
import { Lines } from "./Lines";
import { LANGUAGES, doing, firstTimeNote, modelLabel } from "./modelCopy";

const LOOKS = (["box", "plain", "word"] as CaptionLook[]).map((value) => ({
  value,
  label: { box: "Box", plain: "Plain", word: "Word" }[value],
  art: (
    <span className={`e-look l-${value}`}>
      <em>So</em> <em>it’s</em>
    </span>
  ),
}));

type Ask = "again" | "clear" | null;

export function CaptionsPanel({
  asr,
  doc,
  applyOp,
  saveDocSettings,
  sel,
  onSeek,
  onSel,
}: {
  asr: Transcribe;
  doc: EditDoc;
  applyOp: (op: EditOp) => Promise<EditDoc | null>;
  saveDocSettings: (s: EditDoc["settings"]) => void;
  sel: string | null;
  onSeek: (ms: number) => void;
  onSel: (id: string | null) => void;
}) {
  const [ask, setAsk] = useState<Ask>(null);
  const style = doc.settings.captions;
  const caps = doc.captions;
  const set = (patch: Partial<CaptionStyle>) =>
    saveDocSettings({ ...doc.settings, captions: { ...style, ...patch } });
  const model = asr.models.find((m) => m.id === style.model);
  const busy = doing(asr.phase);
  const note = firstTimeNote(model);
  const state = (
    <>
      {busy && <Doing label={busy} pct={asr.pct} />}
      {asr.error && (
        <p className="e-err" role="alert">
          {asr.error}
        </p>
      )}
    </>
  );
  const told = !!doc.sounds?.some(isSpeech) && (
    <Btn kind="soft" disabled={!!busy} onClick={() => void applyOp({ op: "caption_speech" })}>
      Take them from the narration
    </Btn>
  );
  const speech = asr.models.length > 0 && (
    <>
      <Picker
        value={style.model}
        ariaLabel="Speech model"
        options={asr.models.map((m) => ({ value: m.id, label: modelLabel(m) }))}
        onChange={(id) => {
          const multi = asr.models.find((m) => m.id === id)?.multilingual;
          set({ model: id, language: multi ? style.language : "en" });
        }}
      />
      {model?.multilingual && (
        <Segmented
          value={style.language}
          options={LANGUAGES}
          onChange={(language) => set({ language })}
          ariaLabel="Language"
        />
      )}
    </>
  );
  if (!caps.length)
    return (
      <>
        <Item className="e-blank">
          <span className="e-tile t-captions lit">
            <Glyph of="captions" size={34} />
          </span>
          <p>Turns what you say into text you can read, correct and search. It runs on this computer.</p>
          {!busy && (
            <Btn kind="solid" disabled={!model} onClick={() => asr.write(style.model)}>
              Write captions
            </Btn>
          )}
          {told}
          {!busy && note && <p className="e-note small">{note}</p>}
          {state}
        </Item>
        {!busy && speech && (
          <Item>
            <Disclosure id="captions">{speech}</Disclosure>
          </Item>
        )}
      </>
    );
  return (
    <>
      <Item>
        <SwitchRow label="Show captions" on={style.enabled} onChange={(enabled) => set({ enabled })} />
        <Cards label="Look" options={LOOKS} value={lookOf(style)} onChange={(v) => set(LOOK_PARTS[v])} />
        {state}
      </Item>
      <Item>
        <Lines
          captions={caps}
          sel={sel}
          onApply={applyOp}
          onPick={(c) => {
            onSeek(c.start_ms);
            onSel(c.id);
          }}
        />
      </Item>
      <Item>
        <Disclosure id="captions">
          <CaptionTuning style={style} accent={doc.settings.ui.accent} set={set} />
          <h3>Speech</h3>
          {speech}
          <Btn kind="soft" disabled={!!busy || !model} onClick={() => setAsk("again")}>
            Write them again
          </Btn>
          {told}
          <Btn
            kind="soft"
            onClick={() => set({ ...DEFAULT_CAPTION_STYLE, model: style.model, language: style.language })}
          >
            Reset the look
          </Btn>
          <Btn kind="soft" onClick={() => setAsk("clear")}>
            Delete all captions
          </Btn>
        </Disclosure>
      </Item>
      <ConfirmDialog
        open={ask !== null}
        title={ask === "again" ? "Write the captions again?" : "Delete all captions?"}
        body={
          ask === "again"
            ? "New captions replace the ones you have, so words you corrected by hand are lost."
            : "Every line goes, with the words you corrected by hand. Undo brings them back."
        }
        confirmLabel={ask === "again" ? "Write again" : "Delete"}
        danger
        onCancel={() => setAsk(null)}
        onConfirm={() => {
          setAsk(null);
          onSel(null);
          if (ask === "again") asr.write(style.model);
          else void applyOp({ op: "clear_captions" });
        }}
      />
    </>
  );
}

import { useEffect, useRef, type KeyboardEvent, type MouseEvent } from "react";
import type { Caption, EditDoc, EditOp } from "../../../shared/edit";
import { insideSpan, nextCaption } from "../../inspectors/caption/captionEdit";
import { useMenu } from "../../menu/MenuHost";
import { tidy } from "../../menu/types";
import { useTimeOf, useTimeStore } from "../../model/timeStore";
import { captionAt } from "../../stage/fx/captionPreview";
import { clock } from "../../util/clock";

type Apply = (op: EditOp) => Promise<EditDoc | null>;

export function lineOp(cap: Caption, text: string): EditOp | null {
  const next = text.trim();
  if (next === cap.text.trim()) return null;
  return next ? { op: "update_caption", id: cap.id, text: next } : { op: "remove_caption", id: cap.id };
}

export function Lines({
  captions,
  sel,
  onPick,
  onApply,
}: {
  captions: Caption[];
  sel: string | null;
  onPick: (c: Caption) => void;
  onApply: Apply;
}) {
  const menu = useMenu();
  const time = useTimeStore();
  const now = useTimeOf((ms) => captionAt(captions, ms)?.id ?? null);
  const list = useRef<HTMLOListElement>(null);
  const lit = sel ?? now;
  useEffect(() => {
    if (list.current?.contains(document.activeElement)) return;
    list.current?.querySelector<HTMLElement>("[aria-current=true]")?.scrollIntoView?.({ block: "nearest" });
  }, [lit]);
  const more = (e: MouseEvent, c: Caption) => {
    e.preventDefault();
    const at = Math.round(time.get());
    const next = nextCaption(captions, c.id);
    menu.open(
      { x: e.clientX, y: e.clientY },
      {
        title: "Caption",
        hint: "",
        items: tidy([
          { label: "Play from here", run: () => onPick(c) },
          {
            label: "Split at the playhead",
            off: !insideSpan(c, at),
            run: () => void onApply({ op: "split_caption", id: c.id, at_ms: at }),
          },
          {
            label: "Join with the next one",
            off: !next,
            run: () => void onApply({ op: "merge_captions", id: c.id }),
          },
          "-",
          {
            label: "Delete",
            bad: true,
            run: () => void onApply({ op: "remove_caption", id: c.id }),
          },
        ]),
      },
    );
  };
  const keys = (e: KeyboardEvent<HTMLTextAreaElement>, c: Caption) => {
    e.stopPropagation();
    if (e.key !== "Enter" && e.key !== "Escape") return;
    e.preventDefault();
    if (e.key === "Escape") e.currentTarget.value = c.text;
    e.currentTarget.blur();
  };
  return (
    <ol className="e-lines" ref={list}>
      {captions.map((c) => (
        <li key={c.id} aria-current={c.id === lit} onContextMenu={(e) => more(e, c)}>
          <button type="button" aria-label={`Go to ${clock(c.start_ms, 0)}`} onClick={() => onPick(c)}>
            {clock(c.start_ms, 0)}
          </button>
          <textarea
            key={c.text}
            aria-label={`Caption at ${clock(c.start_ms, 0)}`}
            rows={1}
            defaultValue={c.text}
            onFocus={() => onPick(c)}
            onKeyDown={(e) => keys(e, c)}
            onBlur={(e) => {
              const op = lineOp(c, e.currentTarget.value);
              if (op) void onApply(op);
            }}
          />
        </li>
      ))}
    </ol>
  );
}

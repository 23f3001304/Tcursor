import { useCallback, useRef, useState } from "react";
import { applyEditOp, getEdit, saveEdit } from "../../../shared/ipc";
import type { EditDoc, EditOp } from "../../../shared/edit";
import { withScenes } from "../../../shared/math/scenes";
import { createQueue } from "../../util/opQueue";
import { useUndoToast } from "../../shell/dialogs/Toast";
import { useTimeMap } from "../stage/useTimeMap";
import { useEditorData } from "./useEditorData";
import { useEditHistory } from "./useEditHistory";
import { useExportState } from "./useExportState";
import { useDocSettings } from "./useDocSettings";

const UNSAVED = "That change was not saved";
// These do not move the camera or the layout, so nothing worked out from the document is read again.
const DRAWN_ONLY = /_(effect|looks?|mix|object|sounds?)$/;

export function useEditorSession(folder: string, quality: number, vidDurMs: number) {
  const [rev, setRev] = useState(0);
  const { msg: toast, onSwap, push: pushToast, dismiss: dismissToast } = useUndoToast();
  const enqueue = useRef(createQueue()).current;
  const data = useEditorData(folder, rev, quality);
  const { doc, setDoc, markSaved, setNotice } = data;
  const exportState = useExportState(pushToast);
  const docRef = useRef(doc);
  docRef.current = doc;

  const filmed = vidDurMs > 0 ? vidDurMs : (doc?.trim.out_ms ?? 0);
  const dur = doc ? withScenes(doc, filmed) : filmed;
  const { map, outDoc } = useTimeMap(doc, filmed);
  const bumpRev = useCallback(() => {
    markSaved(docRef.current);
    setRev((r) => r + 1);
  }, [markSaved]);
  const save = useCallback(
    async (d: EditDoc): Promise<void> => {
      try {
        await saveEdit(folder, d);
        setNotice(null);
        bumpRev();
      } catch (e) {
        const again = async () => void (docRef.current && (await save(docRef.current)));
        setNotice({ title: UNSAVED, text: String(e), onRetry: () => void enqueue(again) });
      }
    },
    [folder, enqueue, setNotice, bumpRev],
  );
  const { record, unrecord, undo, redo, canUndo, canRedo } = useEditHistory(
    docRef,
    setDoc,
    save,
    enqueue,
    onSwap,
  );

  const applyOp = useCallback(
    (op: EditOp): Promise<EditDoc | null> =>
      enqueue(async () => {
        const token = docRef.current ? record(docRef.current) : null;
        try {
          const d = await applyEditOp(folder, op);
          setDoc(d);
          docRef.current = d;
          setNotice(null);
          if (DRAWN_ONLY.test(op.op)) markSaved(d);
          else bumpRev();
          return d;
        } catch (e) {
          if (token) unrecord(token);
          const onRetry = () => void applyOp(op);
          setNotice({ title: UNSAVED, text: String(e), onRetry });
          return null;
        }
      }),
    [enqueue, record, unrecord, folder, setDoc, setNotice, markSaved, bumpRev],
  );
  const reloadDoc = useCallback(() => {
    void enqueue(async () => {
      try {
        const d = await getEdit(folder);
        if (docRef.current) record(docRef.current);
        setDoc(d);
        docRef.current = d;
        setNotice(null);
        bumpRev();
      } catch (e) {
        setNotice({ title: "Your edits did not open", text: String(e), onRetry: reloadDoc });
      }
    });
  }, [enqueue, record, folder, setDoc, setNotice, bumpRev]);
  const { saveDocSettings } = useDocSettings(docRef, setDoc, record, save, enqueue);

  return {
    ...data,
    docRef,
    dur,
    filmed,
    map,
    outDoc,
    enqueue,
    record,
    bumpRev,
    applyOp,
    reloadDoc,
    undo,
    redo,
    canUndo,
    canRedo,
    exportState,
    saveDocSettings,
    toast,
    pushToast,
    dismissToast,
  };
}

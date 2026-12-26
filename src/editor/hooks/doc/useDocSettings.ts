import { useCallback, type RefObject } from "react";
import type { EditDoc } from "../../../shared/edit";
import type { RecordToken } from "./useEditHistory";

export function useDocSettings(
  docRef: RefObject<EditDoc | null>,
  setDoc: (d: EditDoc) => void,
  record: (current: EditDoc) => RecordToken,
  save: (d: EditDoc) => Promise<void>,
  enqueue: <T>(fn: () => Promise<T>) => Promise<T>,
) {
  const saveDocSettings = useCallback(
    (nextSettings: EditDoc["settings"]) =>
      enqueue(async () => {
        const doc = docRef.current;
        if (!doc) return;
        record(doc);
        const newDoc = { ...doc, settings: nextSettings };
        setDoc(newDoc);
        docRef.current = newDoc;
        await save(newDoc);
      }),
    [docRef, record, setDoc, save, enqueue],
  );

  return { saveDocSettings };
}

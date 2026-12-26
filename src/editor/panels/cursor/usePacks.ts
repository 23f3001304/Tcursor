import { useEffect, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import {
  createPackTemplate,
  fileSrc,
  importCursorPack,
  listCursorPacks,
  type CursorPackInfo,
} from "../../../shared/ipc";

export const spriteOf = (pack: CursorPackInfo | undefined, kind = "arrow"): string =>
  pack?.dir && pack.files[kind] ? fileSrc(`${pack.dir}\\${pack.files[kind]}`) : "";

const folder = (title: string) =>
  open({ directory: true, multiple: false, title })
    .then((d) => (typeof d === "string" ? d : null))
    .catch(() => null);

export function usePacks(onPick: (id: string) => void) {
  const [packs, setPacks] = useState<CursorPackInfo[]>([]);
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  useEffect(() => {
    let live = true;
    listCursorPacks()
      .then((p) => live && setPacks(p))
      .catch(() => {});
    return () => {
      live = false;
    };
  }, []);
  const doing = async (work: () => Promise<void>, failed: string) => {
    setError("");
    setBusy(true);
    try {
      await work();
    } catch (e) {
      setError(typeof e === "string" ? e : failed);
    } finally {
      setBusy(false);
    }
  };
  const add = async () => {
    const dir = await folder("Choose a folder of cursor pictures");
    if (!dir) return;
    await doing(async () => {
      const got = await importCursorPack(dir);
      setPacks((all) => [...all.filter((p) => p.id !== got.id), got]);
      onPick(got.id);
    }, "That folder has no cursor pictures in it.");
  };
  const starter = async () => {
    const dir = await folder("Choose where to put the starter folder");
    if (!dir) return;
    await doing(async () => {
      const made = await createPackTemplate(dir);
      await revealItemInDir(made).catch(() => {});
    }, "The starter folder could not be written there.");
  };
  return { packs, error, busy, add, starter };
}

import { useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { ASSET_FILES } from "../../../../shared/ipc/graphics";
import { addAsset, dropAssets } from "../../../hooks/assets/assets";

const MOST_BYTES = 400 * 2 ** 20;
const TOO_LARGE = "This file is too large. Up to 400 MB can be added.";
const NOTHING = "Folders cannot be dropped here. Drop the files in them.";
const FAILED = "That file could not be added. Pick a picture, an SVG, a GIF, a clip or a 3D model.";

export function useAddFiles() {
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const choose = async () => {
    setError("");
    const files = await open({
      multiple: true,
      title: "Choose what to add",
      filters: [{ name: "Pictures, drawings, clips and 3D models", extensions: ASSET_FILES }],
    }).catch(() => null);
    if (!files?.length) return;
    setBusy(true);
    // One file that does not work does not keep the others out.
    for (const file of files) {
      try {
        await addAsset(file);
      } catch (e) {
        setError(typeof e === "string" ? e : FAILED);
      }
    }
    setBusy(false);
  };
  const take = async (files: readonly File[]) => {
    // A folder comes as a file without a kind and without bytes.
    const real = files.filter((f) => f.size > 0);
    const fine = real.filter((f) => f.size <= MOST_BYTES);
    setError(fine.length < real.length ? TOO_LARGE : real.length ? "" : NOTHING);
    if (!fine.length) return;
    setBusy(true);
    try {
      const missed = await dropAssets(fine);
      if (missed) setError(missed);
    } catch (e) {
      setError(typeof e === "string" ? e : FAILED);
    }
    setBusy(false);
  };
  return { busy, error, choose, take, fail: setError };
}

export type AddFiles = ReturnType<typeof useAddFiles>;

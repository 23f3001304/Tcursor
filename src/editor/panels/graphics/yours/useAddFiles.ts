import { useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { ASSET_FILES } from "../../../../shared/ipc/graphics";
import { addAsset } from "../../../hooks/assets/assets";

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
  return { busy, error, choose, fail: setError };
}

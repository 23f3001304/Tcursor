import { useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import type { BackgroundSettings } from "../../../hud/settings/settings";
import { fileSrc, importBackgroundAsset, removeBackgroundAsset } from "../../../shared/ipc";
import { assetKindOf, thumbRel } from "./backgroundAsset";

const KINDS = ["png", "jpg", "jpeg", "webp", "gif", "mp4", "webm", "mov"];
const FAILED = "That file could not be used. Pick a png, jpg, webp, gif, mp4, webm or mov.";

export function useOwnPicture(
  folder: string,
  bg: BackgroundSettings,
  setBg: (patch: Partial<BackgroundSettings>) => void,
) {
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const asset = bg.asset ?? null;
  const choose = async () => {
    setError("");
    const file = await open({
      multiple: false,
      title: "Choose a picture or video for the background",
      filters: [{ name: "Picture or video", extensions: KINDS }],
    }).catch(() => null);
    if (!file || Array.isArray(file)) return;
    setBusy(true);
    try {
      const got = await importBackgroundAsset(folder, file);
      setBg({ kind: got.kind, asset: got.rel_path });
    } catch (e) {
      setError(typeof e === "string" ? e : FAILED);
    } finally {
      setBusy(false);
    }
  };
  const show = () => {
    const kind = asset && assetKindOf(asset);
    if (kind) setBg({ kind });
  };
  const remove = async () => {
    if (!asset) return;
    setError("");
    await removeBackgroundAsset(folder, asset).catch(() => {});
    setBg(bg.kind === "image" || bg.kind === "video" ? { kind: "mesh", asset: null } : { asset: null });
  };
  const picture = asset ? fileSrc(`${folder}\\${thumbRel(asset).split("/").join("\\")}`) : "";
  return { asset, busy, error, picture, choose, show, remove };
}

import { useCallback, useEffect, useState } from "react";
import { listAudioInputs, listDisplays } from "../../shared/ipc";
import { isOwnProcessWindow, type AudioInfo, type DisplayInfo } from "./selectDevices";

export interface CameraInfo {
  id: string;
  label: string;
}

export const listCameras = async (): Promise<CameraInfo[]> =>
  ((await navigator.mediaDevices?.enumerateDevices()) ?? [])
    .filter((d) => d.kind === "videoinput")
    .map((d, i) => ({ id: d.deviceId, label: d.label || `Camera ${i + 1}` }));

export function useDevices(camLive: boolean) {
  const [targets, setTargets] = useState<DisplayInfo[]>([]);
  const [mics, setMics] = useState<AudioInfo[] | null>(null);
  const [cameras, setCameras] = useState<CameraInfo[] | null>(null);

  const findTargets = useCallback(() => {
    listDisplays()
      .then((all) => setTargets(all.filter((t) => !isOwnProcessWindow(t))))
      .catch(() => {});
  }, []);

  useEffect(() => {
    const look = () => {
      findTargets();
      listAudioInputs()
        .then(setMics)
        .catch(() => setMics([]));
    };
    look();
    navigator.mediaDevices?.addEventListener("devicechange", look);
    return () => navigator.mediaDevices?.removeEventListener("devicechange", look);
  }, [findTargets]);

  useEffect(() => {
    let live = true;
    const look = () =>
      listCameras()
        .then((found) => live && setCameras(found))
        .catch(() => live && setCameras([]));
    void look();
    navigator.mediaDevices?.addEventListener("devicechange", look);
    return () => {
      live = false;
      navigator.mediaDevices?.removeEventListener("devicechange", look);
    };
  }, [camLive]);

  return { targets, findTargets, mics, cameras };
}

import { useCallback, useEffect, useRef, useState } from "react";
import {
  audioPeaks,
  DEFAULT_PROXY_HEIGHT,
  detectSilences,
  ensurePreviewAudio,
  ensureProxy,
  ensureThumbs,
  fileSrc,
  getProjectManifest,
  joinSegments,
} from "../../../shared/ipc";
import type { AudioPeaks } from "../../../shared/ipc";
import type { EditDoc } from "../../../shared/edit";
import { planProxySrc } from "../../model/editorData";

const AS_MANY_AS_FIT = 0;
const THUMB_HEIGHT = 80;

export interface Sound {
  mic: AudioPeaks | null;
  system: AudioPeaks | null;
}
const SILENT: Sound = { mic: null, system: null };
const NO_SPANS: [number, number][] = [];
const MIX_SETTLE_MS = 300;

export function useMediaAssets(
  folder: string,
  quality: number,
  setPlaying: (p: boolean) => void,
  saved: EditDoc["settings"] | undefined,
) {
  const [thumbs, setThumbs] = useState<string[]>([]);
  const [sound, setSound] = useState(SILENT);
  const [silences, setSilences] = useState(NO_SPANS);
  const [audioUrl, setAudioUrl] = useState("");
  const [srcUrl, setSrcUrl] = useState("");
  const [manifest, setManifest] = useState({ ready: false, preprocessed: false });
  const [joined, setJoined] = useState("");
  const whole = joined === folder;

  useEffect(() => {
    let live = true;
    joinSegments(folder)
      .catch(() => {})
      .then(() => {
        if (live) setJoined(folder);
      });
    return () => {
      live = false;
    };
  }, [folder]);

  useEffect(() => {
    let live = true;
    setManifest({ ready: false, preprocessed: false });
    getProjectManifest(folder)
      .then((m) => {
        if (live) setManifest({ ready: true, preprocessed: m.preprocessed });
      })
      .catch(() => {
        if (live) setManifest({ ready: true, preprocessed: false });
      });
    return () => {
      live = false;
    };
  }, [folder]);

  useEffect(() => {
    let live = true;
    ensureThumbs(folder, AS_MANY_AS_FIT, THUMB_HEIGHT)
      .then((p) => {
        if (live) setThumbs(p.map(fileSrc));
      })
      .catch(() => {});
    return () => {
      live = false;
    };
  }, [folder]);

  useEffect(() => {
    setSound(SILENT);
    setSilences(NO_SPANS);
    if (!whole) return;
    let live = true;
    detectSilences(folder)
      .then((got) => {
        if (live) setSilences(got);
      })
      .catch(() => {});
    return () => {
      live = false;
    };
  }, [folder, whole]);

  const opened = whole && saved !== undefined;
  const { audio_offset_ms: offset, audio_mic_volume: mic, audio_sys_volume: system } = saved ?? {};
  useEffect(() => {
    if (!opened) return;
    let live = true;
    for (const which of ["mic", "system"] as const)
      audioPeaks(folder, which)
        .then((got) => {
          if (live) setSound((s) => ({ ...s, [which]: got }));
        })
        .catch(() => {});
    return () => {
      live = false;
    };
  }, [folder, opened, offset]);

  const mixedRef = useRef("");
  useEffect(() => {
    if (!opened) return;
    let live = true;
    const mix = () => {
      mixedRef.current = folder;
      ensurePreviewAudio(folder)
        .then((p) => {
          if (live) setAudioUrl(p ? fileSrc(p) : "");
        })
        .catch(() => {});
    };
    const wait = setTimeout(mix, mixedRef.current === folder ? MIX_SETTLE_MS : 0);
    return () => {
      live = false;
      clearTimeout(wait);
    };
  }, [folder, opened, offset, mic, system]);

  const proxyReadyRef = useRef(false);
  const lastFolderRef = useRef(folder);
  const [reloadTick, setReloadTick] = useState(0);
  const retryMedia = useCallback(() => setReloadTick((t) => t + 1), []);
  useEffect(() => {
    setPlaying(false);
    if (lastFolderRef.current !== folder) {
      lastFolderRef.current = folder;
      proxyReadyRef.current = false;
    }
    if (!manifest.ready) return;
    const plan = planProxySrc(quality, DEFAULT_PROXY_HEIGHT, manifest.preprocessed, proxyReadyRef.current);
    if (plan.immediate) setSrcUrl(fileSrc(`${folder}\\${plan.immediate}`));
    if (plan.known) {
      setSrcUrl(fileSrc(`${folder}\\${plan.known}`));
      proxyReadyRef.current = true;
      return;
    }
    if (!plan.fetch) return;
    let live = true;
    ensureProxy(folder, quality)
      .then((p) => {
        if (live) {
          setSrcUrl(fileSrc(p));
          proxyReadyRef.current = true;
        }
      })
      .catch(() => {});
    return () => {
      live = false;
    };
  }, [folder, quality, manifest, reloadTick]);

  const webcamSrc = whole ? fileSrc(`${folder}\\webcam.webm`) : "";
  return { thumbs, sound, silences, audioUrl, srcUrl, webcamSrc, retryMedia };
}

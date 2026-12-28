import { useCallback, useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { transcribeProject, whisperModels } from "../../../shared/ipc";
import type { AsrProgress, WhisperModelDto } from "../../../shared/ipc";
import type { ModelKey } from "../../../shared/ipc/models";
import { fetchModel, useFar, useModels, useReady } from "../models/models";
import type { Phase } from "../../panels/captions/modelCopy";

export interface Transcribe {
  models: WhisperModelDto[];
  phase: Phase;
  pct: number;
  error: string | null;
  transcribe: () => void;
  write: (modelId: string) => void;
}

export function useTranscribe(folder: string, onDone?: () => void): Transcribe {
  const [models, setModels] = useState<WhisperModelDto[]>([]);
  const [phase, setPhase] = useState<Phase>("idle");
  const [pct, setPct] = useState(0);
  const [error, setError] = useState<string | null>(null);
  const doneRef = useRef(onDone);
  doneRef.current = onDone;
  // The download it waits for.
  const [awaited, setAwaited] = useState<ModelKey | null>(null);
  const ready = useReady();

  const refreshModels = useCallback(() => {
    whisperModels()
      .then(setModels)
      .catch(() => {});
  }, []);
  useEffect(refreshModels, [refreshModels, ready]);

  useEffect(() => {
    let live = true;
    const offs: (() => void)[] = [];
    const on = <T>(name: string, cb: (p: T) => void) => {
      void listen<T>(name, (e) => {
        if (live) cb(e.payload);
      }).then((off) => {
        if (live) offs.push(off);
        else off();
      });
    };
    on<AsrProgress>("asr-progress", (p) => {
      setPhase(p.phase === "decode" ? "decoding" : "transcribing");
      setPct(Math.max(0, Math.min(100, p.pct)));
    });
    on<number>("asr-done", () => {
      setPhase("idle");
      setPct(0);
      doneRef.current?.();
    });
    on<string>("asr-error", (m) => {
      setPhase("idle");
      setError(m);
    });
    return () => {
      live = false;
      for (const off of offs) off();
    };
  }, []);

  const transcribe = useCallback(() => {
    setError(null);
    setPhase("decoding");
    setPct(0);
    transcribeProject(folder).catch((e: unknown) => {
      setPhase("idle");
      setError(String(e));
    });
  }, [folder]);

  // The model comes first when it is not there yet. It is a download like any other, so it can be stopped, or
  // go wrong, on the page of the models too.
  const packs = useModels()?.packs;
  const far = useFar();
  const pack = packs?.find((p) => p.key === awaited);
  useEffect(() => {
    if (!pack || pack.state === "waiting" || pack.state === "fetching") return;
    setAwaited(null);
    if (pack.state === "failed") setError(pack.why);
    if (pack.state !== "ready") return;
    refreshModels();
    transcribe();
  }, [pack, refreshModels, transcribe]);

  const write = useCallback(
    (id: string) => {
      const model = models.find((m) => m.id === id);
      if (!model || model.installed) return transcribe();
      setError(null);
      fetchModel(model.pack)
        .then(() => setAwaited(model.pack))
        .catch((e: unknown) => setError(String(e)));
    },
    [models, transcribe],
  );

  const coming = pack && (far?.key === pack.key ? far.far : pack.have / pack.bytes);
  return {
    models,
    phase: coming === undefined ? phase : "downloading",
    pct: coming === undefined ? pct : Math.round(coming * 100),
    error,
    transcribe,
    write,
  };
}

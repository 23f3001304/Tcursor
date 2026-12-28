import { useEffect, useState } from "react";
import {
  getEdit,
  setCapturable,
  cameraTrack,
  previewLayout,
  previewLayouts,
  clickTrack,
} from "../../../shared/ipc";
import type { EditDoc } from "../../../shared/edit";
import type { CamSample, ClickSample, PreviewLayout, LayoutPresets } from "../../../shared/ipc";
import type { Notice } from "../../stage/StageNotice";
import { useCursorData } from "./useCursorData";
import { useFilmSounds } from "./useFilmSounds";
import { useLostEdits } from "./useLostEdits";
import { useMediaAssets } from "./useMediaAssets";
import { usePreviewBg } from "./usePreviewBg";

export function useEditorData(folder: string, rev: number, quality: number) {
  const [doc, setDoc] = useState<EditDoc | null>(null);
  const [saved, markSaved] = useState<EditDoc | null>(null);
  const [notice, setNotice] = useState<Notice | null>(null);
  const [opening, setOpening] = useState(0);
  const [track, setTrack] = useState<CamSample[]>([]);
  const [layout, setLayout] = useState<PreviewLayout | null>(null);
  const [layoutPresets, setLayoutPresets] = useState<LayoutPresets | null>(null);
  const [clicks, setClicks] = useState<ClickSample[]>([]);
  const [playing, setPlaying] = useState(false);

  useEffect(() => {
    let live = true;
    getEdit(folder)
      .then((d) => {
        if (!live) return;
        setDoc(d);
        markSaved(d);
      })
      .catch((e) => {
        const onRetry = () => {
          setNotice(null);
          setOpening((n) => n + 1);
        };
        if (live) setNotice({ title: "Your edits did not open", text: String(e), onRetry });
      });
    void setCapturable(true);
    return () => {
      live = false;
    };
  }, [folder, opening]);
  useEffect(() => {
    let live = true;
    cameraTrack(folder)
      .then((d) => {
        if (live) setTrack(d);
      })
      .catch(() => {});
    return () => {
      live = false;
    };
  }, [folder, rev]);
  useEffect(() => {
    let live = true;
    previewLayout(folder)
      .then((d) => {
        if (live) setLayout(d);
      })
      .catch(() => {});
    return () => {
      live = false;
    };
  }, [folder, rev]);
  useEffect(() => {
    let live = true;
    previewLayouts(folder)
      .then((d) => {
        if (live) setLayoutPresets(d);
      })
      .catch(() => {});
    return () => {
      live = false;
    };
  }, [folder, rev]);
  useEffect(() => {
    let live = true;
    clickTrack(folder)
      .then((d) => {
        if (live) setClicks(d);
      })
      .catch(() => {});
    return () => {
      live = false;
    };
  }, [folder]);

  useLostEdits(folder, !!doc, setNotice);
  const bg = usePreviewBg(folder, doc);
  const cursor = useCursorData(folder, doc);
  const media = useMediaAssets(folder, quality, setPlaying, saved?.settings);
  const film = useFilmSounds(folder, saved);

  return {
    doc,
    setDoc,
    markSaved,
    notice,
    setNotice,
    track,
    layout,
    layoutPresets,
    clicks,
    bg,
    ...cursor,
    ...media,
    film,
    playing,
    setPlaying,
  };
}

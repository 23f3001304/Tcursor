import { useEffect, useRef, useState } from "react";
import { fileSrc, filmSounds } from "../../../shared/ipc";
import type { EditDoc } from "../../../shared/edit";

export interface FilmAudio {
  url: string;
  waves: Record<string, number[]>;
}
export const NO_FILM_AUDIO: FilmAudio = { url: "", waves: {} };
const SETTLE_MS = 250;

// What changes how the added sounds are mixed. Everything else about the film leaves them alone.
const heardIn = ({ sounds, trim, cuts, speed, clips, settings }: EditDoc): string =>
  JSON.stringify([sounds, trim, cuts, speed, clips, settings.audio_mic_volume, settings.audio_offset_ms]);

export function useFilmSounds(folder: string, saved: EditDoc | null): FilmAudio {
  const [film, setFilm] = useState(NO_FILM_AUDIO);
  const mixed = useRef("");
  const some = !!saved?.sounds?.length;
  const heard = saved && some ? heardIn(saved) : "";

  useEffect(() => {
    if (!some) {
      setFilm(NO_FILM_AUDIO);
      mixed.current = "";
      return;
    }
    let live = true;
    const mix = () => {
      mixed.current = folder;
      filmSounds(folder)
        .then(({ path, waves }) => {
          if (live) setFilm({ url: path ? fileSrc(path) : "", waves });
        })
        .catch(() => {});
    };
    const wait = setTimeout(mix, mixed.current === folder ? SETTLE_MS : 0);
    return () => {
      live = false;
      clearTimeout(wait);
    };
  }, [folder, some, heard]);

  return film;
}

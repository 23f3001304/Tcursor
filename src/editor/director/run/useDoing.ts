import { useCallback, useEffect, useRef, useState } from "react";
import { directorStop, onDirectorNow, onDirectorSketch } from "../../../shared/ipc/director";

const MOST = 5;
// "Painting, 40 %" and "Painting, 45 %" are the same thing going on.
const what = (line = "") => line.replace(/, \d+ %$/, "");

// The lines of a running director, and the way to end it. A closed editor ends it too: nobody
// would see the answer, and each picture costs the user money.
export function useDoing(folder: string) {
  const [doing, setDoing] = useState<string[]>([]);
  const [sketch, setSketch] = useState<string[]>([]);
  const running = useRef(false);

  useEffect(() => {
    const sub = onDirectorNow((now) => {
      if (!running.current || now.folder !== folder) return;
      setDoing((all) => {
        const before = what(all[all.length - 1]) === what(now.line) ? all.slice(0, -1) : all;
        return [...before, now.line].slice(-MOST);
      });
    });
    const drawn = onDirectorSketch((now) => {
      if (running.current && now.folder === folder) setSketch(now.pages);
    });
    return () => void Promise.all([sub, drawn]).then((all) => all.forEach((off) => off()));
  }, [folder]);
  useEffect(
    () => () => {
      if (running.current) void directorStop(folder);
    },
    [folder],
  );

  const during = useCallback(async <T>(work: () => Promise<T>): Promise<T> => {
    const clear = () => {
      setDoing([]);
      setSketch([]);
    };
    running.current = true;
    clear();
    try {
      return await work();
    } finally {
      running.current = false;
      clear();
    }
  }, []);
  return { doing, sketch, running, during };
}

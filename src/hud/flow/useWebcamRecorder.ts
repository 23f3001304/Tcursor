import { useRef } from "react";
import { appendWebcam, markWebcamSegment } from "../../shared/ipc";

export type WebcamStopAction = "skip" | "stop";
export function webcamStopAction(state: RecordingState | null): WebcamStopAction {
  return state === null || state === "inactive" ? "skip" : "stop";
}

export function raceStopOrTimeout(onDone: Promise<void>, timeoutMs: number): Promise<"stopped" | "timeout"> {
  return Promise.race([
    onDone.then((): "stopped" => "stopped"),
    new Promise<"timeout">((res) => setTimeout(() => res("timeout"), timeoutMs)),
  ]);
}

export function useWebcamRecorder(onErr: (text: string) => void = () => {}) {
  const rec = useRef<MediaRecorder | null>(null);
  const chain = useRef<Promise<void>>(Promise.resolve());
  const folder = useRef<string>("");
  const segment = useRef(1);
  const held = useRef(false);

  function start(stream: MediaStream | null, dest: string, seg = 1) {
    if (!stream) return;
    folder.current = dest;
    segment.current = seg;
    chain.current = Promise.resolve();
    let broken = false;
    const mr = new MediaRecorder(stream, { mimeType: "video/webm" });
    mr.onstart = () => {
      markWebcamSegment(seg).catch((e) => onErr(`The camera may be out of step with the screen: ${e}`));
      if (held.current && mr.state === "recording") mr.pause();
    };
    mr.ondataavailable = (e) => {
      if (!e.data.size || broken) return;
      const f = folder.current,
        s = segment.current;
      chain.current = chain.current
        .then(() => e.data.arrayBuffer())
        .then((buf) => appendWebcam(f, new Uint8Array(buf), s))
        .catch((e) => {
          if (!broken) onErr(`The camera could not be saved: ${e}. The take goes on without it.`);
          broken = true;
        });
    };
    mr.start(1000);
    rec.current = mr;
  }

  function hold(on: boolean) {
    held.current = on;
    const mr = rec.current;
    if (on && mr?.state === "recording") mr.pause();
    if (!on && mr?.state === "paused") mr.resume();
  }

  async function stop(): Promise<void> {
    const mr = rec.current;
    rec.current = null;
    if (webcamStopAction(mr?.state ?? null) === "skip") {
      await chain.current;
      return;
    }
    const mrLive = mr as MediaRecorder;
    const stopped = new Promise<void>((res) => {
      mrLive.onstop = () => res();
    });
    try {
      mrLive.stop();
    } catch {
      await chain.current;
      return;
    }
    await raceStopOrTimeout(stopped, 4000);
    await chain.current;
  }

  return { start, stop, hold, folder: () => folder.current, segment: () => segment.current };
}

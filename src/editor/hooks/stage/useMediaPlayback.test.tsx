// @vitest-environment jsdom
import { act } from "react";
import { createRoot } from "react-dom/client";
import { expect, it, vi } from "vitest";
import { useMediaPlayback } from "./useMediaPlayback";

const media = () =>
  ({
    currentTime: 0,
    volume: 1,
    muted: false,
    play: vi.fn(() => Promise.resolve()),
    pause: vi.fn(),
  }) as unknown as HTMLVideoElement & HTMLAudioElement;

it("carries a new mix on from where the video is, playing or not", () => {
  (globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
  const [screen, audio] = [media(), media()];
  const at = <T,>(current: T) => ({ current });
  const refs = { screenRef: at(screen), webcamRef: at(null), audioRef: at(audio), screenBRef: at(null) };
  const playRef = at(false);
  const Harness = ({ playing, audioSrc }: { playing: boolean; audioSrc: string }) => {
    playRef.current = playing;
    useMediaPlayback({
      ...refs,
      playRef,
      playing,
      audioSrc,
      src: "v.mp4",
      muted: false,
      volume: 1,
      timeMs: 4000,
      preseekMs: null,
    });
    return null;
  };
  const root = createRoot(document.createElement("div"));
  const show = (playing: boolean, audioSrc: string) =>
    act(() => root.render(<Harness playing={playing} audioSrc={audioSrc} />));
  show(false, "a.m4a");
  show(true, "a.m4a");
  vi.mocked(audio.play).mockClear();
  vi.mocked(screen.play).mockClear();
  audio.currentTime = 0;
  show(true, "b.m4a");
  expect(audio.currentTime).toBe(4);
  expect(audio.play).toHaveBeenCalledTimes(1);
  expect(screen.play).not.toHaveBeenCalled();
  show(false, "b.m4a");
  audio.currentTime = 0;
  vi.mocked(audio.play).mockClear();
  show(false, "c.m4a");
  expect(audio.currentTime).toBe(4);
  expect(audio.play).not.toHaveBeenCalled();
  act(() => root.unmount());
});

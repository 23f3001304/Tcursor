import type { CSSProperties, RefObject, SyntheticEvent } from "react";
import { StageNotice } from "./StageNotice";

const WHY: Record<number, string> = {
  1: "Loading stopped before it finished.",
  2: "The file could not be read from the disk.",
  3: "The video is damaged or uses a format this computer cannot play.",
  4: "The file is missing, or this computer cannot play it.",
};
export const mediaError = (code: number | undefined): string =>
  WHY[code ?? 0] ?? "Something went wrong while opening the video.";

const HIDDEN: CSSProperties = {
  position: "absolute",
  width: 1,
  height: 1,
  opacity: 0,
  pointerEvents: "none",
};

export function StageMedia({
  screenRef,
  screenBRef,
  wantsScreenB,
  webcamRef,
  audioRef,
  filmRef,
  src,
  webcamSrc,
  audioSrc,
  filmSrc,
  err,
  onRetry,
  onScreenLoadedData,
  onScreenSeeked,
  onScreenEnded,
  onScreenLoadedMetadata,
  onScreenError,
  onWebcamLoadedData,
  onWebcamSeeked,
}: {
  screenRef: RefObject<HTMLVideoElement | null>;
  screenBRef: RefObject<HTMLVideoElement | null>;
  wantsScreenB: boolean;
  webcamRef: RefObject<HTMLVideoElement | null>;
  audioRef: RefObject<HTMLAudioElement | null>;
  filmRef: RefObject<HTMLAudioElement | null>;
  src: string;
  webcamSrc: string;
  audioSrc: string;
  filmSrc: string;
  err: string | null;
  onRetry: () => void;
  onScreenLoadedData: () => void;
  onScreenSeeked: () => void;
  onScreenEnded: (e: SyntheticEvent<HTMLVideoElement>) => void;
  onScreenLoadedMetadata: (e: SyntheticEvent<HTMLVideoElement>) => void;
  onScreenError: (e: SyntheticEvent<HTMLVideoElement>) => void;
  onWebcamLoadedData: () => void;
  onWebcamSeeked: () => void;
}) {
  return (
    <>
      {src && (
        <video
          ref={screenRef}
          src={src}
          muted
          playsInline
          preload="auto"
          style={HIDDEN}
          onLoadedData={onScreenLoadedData}
          onSeeked={onScreenSeeked}
          onEnded={onScreenEnded}
          onLoadedMetadata={onScreenLoadedMetadata}
          onError={onScreenError}
        />
      )}
      {src && wantsScreenB && (
        <video
          ref={screenBRef}
          src={src}
          muted
          playsInline
          preload="auto"
          style={HIDDEN}
          onSeeked={onScreenSeeked}
        />
      )}
      {webcamSrc && (
        <video
          ref={webcamRef}
          src={webcamSrc}
          muted
          playsInline
          preload="auto"
          style={HIDDEN}
          onLoadedData={onWebcamLoadedData}
          onSeeked={onWebcamSeeked}
        />
      )}
      {audioSrc && <audio ref={audioRef} src={audioSrc} preload="auto" />}
      {filmSrc && <audio ref={filmRef} src={filmSrc} preload="auto" />}
      {err && <StageNotice title="The video did not open" text={err} onRetry={onRetry} />}
    </>
  );
}

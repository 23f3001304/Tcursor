import { useEffect, useRef } from "react";
import type { MakeChange, MakeStatus } from "../../../../shared/ipc/make";
import { Segmented } from "../../../controls/Controls";
import { loadSpeakers } from "../../../hooks/make/saying";
import { PackRow } from "./PackRow";
import { ServiceKey } from "./ServiceKey";

const VOICES: { value: MakeStatus["voices"]; label: string }[] = [
  { value: "windows", label: "Windows" },
  { value: "here", label: "This computer" },
  { value: "elevenlabs", label: "ElevenLabs" },
  { value: "google", label: "Google" },
];
const ABOUT = {
  elevenlabs:
    "Make a key at elevenlabs.io and paste it here. ElevenLabs takes the credits of your account for everything that is said, also for the samples, and gets your words.",
  google:
    "Make a key at aistudio.google.com and paste it here. Google charges your account for everything that is said, also for the samples, and gets your words.",
};

// Who says what is written.
export function VoiceFields({
  status,
  first,
  choose,
  tried,
}: {
  status: MakeStatus;
  first?: boolean;
  choose: (change: MakeChange) => void;
  tried: (work: Promise<unknown>) => void;
}) {
  const at = useRef<HTMLHeadingElement>(null);
  useEffect(() => {
    if (first) at.current?.scrollIntoView?.({ block: "start" });
  }, [first]);
  const { voices, packs, keys } = status;
  const [small, large] = (["voices", "expressive"] as const).map((k) => packs.find((p) => p.key === k)!);
  // "Say this" behind the settings shows the voices that are there now.
  const now = [voices, keys, small.left, large.left].join();
  const seen = useRef(now);
  useEffect(() => {
    if (seen.current !== now) void loadSpeakers();
    seen.current = now;
  }, [now]);
  return (
    <>
      <h3 ref={at}>Speaking</h3>
      <Segmented
        ariaLabel="Whose voices speak"
        value={voices}
        options={VOICES}
        onChange={(next) => choose({ voices: next })}
      />
      {voices === "windows" && (
        <p>Free and always there, but they sound read out. The others sound like somebody telling it.</p>
      )}
      {voices === "here" && (
        <>
          <p>
            Free, and nothing leaves this computer. It fetches Phonon once, which has five English voices and
            needs no graphics card.
          </p>
          <PackRow pack={small} tried={tried} />
          {(!small.left || large.begun) && (
            <>
              <p>
                Qwen3-TTS has nine more. They speak ten languages and do as you say, such as "calm and close",
                but want a graphics card with 6 GB.
              </p>
              <PackRow pack={large} tried={tried} />
            </>
          )}
        </>
      )}
      {(voices === "elevenlabs" || voices === "google") && (
        <ServiceKey of={voices} say={ABOUT[voices]} keys={keys} />
      )}
    </>
  );
}

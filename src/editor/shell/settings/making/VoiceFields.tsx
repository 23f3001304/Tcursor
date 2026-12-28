import { useEffect, useRef } from "react";
import type { MakeChange, MakeStatus } from "../../../../shared/ipc/make";
import { Segmented } from "../../../controls/Controls";
import { loadSpeakers } from "../../../hooks/make/saying";
import { useModel } from "../../../hooks/models/models";
import { ModelRow } from "../models/ModelRow";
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
}: {
  status: MakeStatus;
  first?: boolean;
  choose: (change: MakeChange) => void;
}) {
  const at = useRef<HTMLHeadingElement>(null);
  useEffect(() => {
    if (first) at.current?.scrollIntoView?.({ block: "start" });
  }, [first]);
  const { voices, keys } = status;
  const [small, large] = [useModel("voices"), useModel("expressive")];
  // "Say this" behind the settings shows the voices that are there now.
  const now = [voices, keys, small?.state === "ready", large?.state === "ready"].join();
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
            Free, and nothing leaves this computer. It downloads Phonon once, which has five English voices
            and needs no graphics card.
          </p>
          <ModelRow of="voices" />
          {(small?.state === "ready" || !!large?.have) && (
            <>
              <p>
                Qwen3-TTS has nine more. They speak ten languages and do as you say, such as "calm and close",
                but want a graphics card with 6 GB.
              </p>
              <ModelRow of="expressive" />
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

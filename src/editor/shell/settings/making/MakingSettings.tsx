import { useState } from "react";
import type { MakeChange, MakeStatus } from "../../../../shared/ipc/make";
import { Segmented } from "../../../controls/Controls";
import { chooseMaking, useMakeStatus } from "../../../hooks/make/setup";
import { ModelRow } from "../models/ModelRow";
import { gb } from "../models/copy";
import { ServiceKey } from "./ServiceKey";
import { VoiceFields } from "./VoiceFields";
import "../../../director/way/ai.css";

const PICTURES: { value: MakeStatus["pictures"]; label: string }[] = [
  { value: "here", label: "This computer" },
  { value: "google", label: "Google" },
  { value: "openai", label: "OpenAI" },
];
const MODELS: { value: MakeStatus["models"]; label: string }[] = [
  { value: "off", label: "Off" },
  { value: "here", label: "This computer" },
  { value: "tripo", label: "Tripo" },
];
const ABOUT = {
  google:
    "Make a key at aistudio.google.com and paste it here. Google charges your account a few cents for each picture, and gets your words and the pictures it should look like.",
  openai:
    "Make a key at platform.openai.com and paste it here. OpenAI charges your account a few cents for each picture, and gets your words and the pictures it should look like.",
  tripo:
    "Make a key at platform.tripo3d.ai and paste it here. Tripo charges your account about 40 cents for each model, and gets the picture it is made from.",
};

// `voices`: whether it opens where somebody chooses who speaks.
export function MakingSettings({ voices: speaking }: { voices?: boolean }) {
  const status = useMakeStatus();
  const [error, setError] = useState("");
  if (!status) return null;

  const { pictures, models, keys, card } = status;
  const tried = (work: Promise<unknown>) => {
    setError("");
    work.catch((e) => setError(String(e)));
  };
  const choose = (change: MakeChange) => tried(chooseMaking(change));
  const service = (of: keyof typeof ABOUT) => <ServiceKey of={of} say={ABOUT[of]} keys={keys} />;
  return (
    <section className="e-group e-ai">
      <h3>Making pictures</h3>
      <Segmented
        ariaLabel="Where pictures are made"
        value={pictures}
        options={PICTURES}
        onChange={(next) => choose({ pictures: next })}
      />
      {pictures === "here" ? (
        <>
          <p>
            Free, and nothing leaves this computer. It downloads FLUX.2 klein and two helpers once and wants a
            graphics card.
          </p>
          <ModelRow of="pictures" />
        </>
      ) : (
        service(pictures)
      )}
      <h3>Making 3D models</h3>
      <Segmented
        ariaLabel="Where 3D models are made"
        value={models}
        options={MODELS}
        onChange={(next) => choose({ models: next })}
      />
      {models === "off" && <p>An experiment. It turns a picture of one thing into a model you can turn.</p>}
      {models === "here" && (
        <>
          <p>
            An experiment. It downloads TRELLIS.2 once, wants a strong graphics card, and takes some minutes
            for each model. A part of it, DINOv3, comes under the licence of Meta.
          </p>
          <ModelRow of="models" />
        </>
      )}
      {models === "tripo" && service("tripo")}
      <VoiceFields status={status} first={speaking} choose={choose} />
      {(pictures === "here" || models === "here") && card && (
        <p>
          {`Your graphics card has ${gb(card.free)} of ${gb(card.all)} free. TCursor takes only what is free, always leaves some for your other programs, and paints smaller when it gets tight.`}
        </p>
      )}
      {error && (
        <p className="e-err" role="alert">
          {error}
        </p>
      )}
    </section>
  );
}

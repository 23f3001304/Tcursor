import { useEffect, useRef, useState } from "react";
import { open as ask } from "@tauri-apps/plugin-dialog";
import type { MakeChange, MakeStatus } from "../../../../shared/ipc/make";
import { Btn, Segmented } from "../../../controls/Controls";
import type { SettingsAt } from "../../../hooks/input/useEditorModals";
import { chooseMaking, useMakeStatus } from "../../../hooks/make/setup";
import { PackRow } from "./PackRow";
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

const gb = (mib: number) => `${(mib / 1024).toFixed(1).replace(".0", "")} GB`;

export function MakingSettings({ open }: { open?: SettingsAt }) {
  const status = useMakeStatus();
  const [error, setError] = useState("");
  const at = useRef<HTMLElement>(null);
  const ready = !!status;
  useEffect(() => {
    if (open === "making" && ready) at.current?.scrollIntoView?.({ block: "start" });
  }, [open, ready]);
  if (!status) return null;

  const { pictures, models, voices, packs, keys, folder, card } = status;
  const tried = (work: Promise<unknown>) => {
    setError("");
    work.catch((e) => setError(String(e)));
  };
  const choose = (change: MakeChange) => tried(chooseMaking(change));
  const pick = async () => {
    const to = await ask({ directory: true, title: "Choose where to keep it" }).catch(() => null);
    if (typeof to === "string") choose({ folder: to });
  };
  const service = (of: keyof typeof ABOUT) => <ServiceKey of={of} say={ABOUT[of]} keys={keys} />;
  const pack = (key: "pictures" | "models") => (
    <PackRow pack={packs.find((p) => p.key === key)!} tried={tried} />
  );
  const here = [pictures, models, voices].includes("here");
  return (
    <section className="e-group e-ai" ref={at}>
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
            Free, and nothing leaves this computer. It fetches FLUX.2 klein and two helpers once and wants a
            graphics card.
          </p>
          {pack("pictures")}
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
            An experiment. It fetches TRELLIS.2 once, wants a strong graphics card, and takes some minutes for
            each model. A part of it, DINOv3, comes under the licence of Meta.
          </p>
          {pack("models")}
        </>
      )}
      {models === "tripo" && service("tripo")}
      <VoiceFields status={status} first={open === "voices"} choose={choose} tried={tried} />
      {(pictures === "here" || models === "here") && card && (
        <p>
          {`Your graphics card has ${gb(card.free)} of ${gb(card.all)} free. TCursor takes only what is free, always leaves some for your other programs, and paints smaller when it gets tight.`}
        </p>
      )}
      {here && (
        <div className="e-ai-row">
          <span className="e-ai-path" title={folder}>
            {folder}
          </span>
          {packs.every((p) => !p.begun && !p.busy) && (
            <Btn kind="soft" onClick={() => void pick()}>
              Change
            </Btn>
          )}
        </div>
      )}
      {error && (
        <p className="e-err" role="alert">
          {error}
        </p>
      )}
    </section>
  );
}

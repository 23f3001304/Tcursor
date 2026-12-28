import { useEffect, useRef, useState, type ReactNode } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import type { MakeChange, MakeService, MakeStatus } from "../../../../shared/ipc/make";
import { Btn, Segmented } from "../../../controls/Controls";
import { chooseMaking, setMakingKey, useMakeStatus } from "../../../hooks/make/setup";
import { KeyField } from "../ai/KeyField";
import { PackRow } from "./PackRow";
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
const ABOUT: Record<MakeService, { name: string; say: string }> = {
  google: {
    name: "Google",
    say: "Make a key at aistudio.google.com and paste it here. Google charges your account a few cents for each picture, and gets your words and the pictures it should look like.",
  },
  openai: {
    name: "OpenAI",
    say: "Make a key at platform.openai.com and paste it here. OpenAI charges your account a few cents for each picture, and gets your words and the pictures it should look like.",
  },
  tripo: {
    name: "Tripo",
    say: "Make a key at platform.tripo3d.ai and paste it here. Tripo charges your account about 40 cents for each model, and gets the picture it is made from.",
  },
};

export function MakingSettings({ first }: { first?: boolean }) {
  const status = useMakeStatus();
  const [error, setError] = useState("");
  const at = useRef<HTMLElement>(null);
  const ready = !!status;
  useEffect(() => {
    if (first && ready) at.current?.scrollIntoView?.({ block: "start" });
  }, [first, ready]);
  if (!status) return null;

  const { pictures, models, packs, keys, folder } = status;
  const tried = (work: Promise<unknown>) => {
    setError("");
    work.catch((e) => setError(String(e)));
  };
  const choose = (change: MakeChange) => tried(chooseMaking(change));
  const pick = async () => {
    const to = await open({ directory: true, title: "Choose where to keep it" }).catch(() => null);
    if (typeof to === "string") choose({ folder: to });
  };
  const service = (of: MakeService): ReactNode => (
    <>
      <p>{ABOUT[of].say}</p>
      <KeyField
        key={of}
        stored={keys.includes(of)}
        label={`Key from your ${ABOUT[of].name} account`}
        keep={(key) => setMakingKey(of, key)}
      />
    </>
  );
  const pack = (key: "pictures" | "models") => (
    <PackRow pack={packs.find((p) => p.key === key)!} tried={tried} />
  );
  const here = pictures === "here" || models === "here";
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

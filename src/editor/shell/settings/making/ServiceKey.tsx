import type { MakeService } from "../../../../shared/ipc/make";
import { setMakingKey } from "../../../hooks/make/setup";
import { KeyField } from "../ai/KeyField";

const NAMES: Record<MakeService, string> = {
  google: "Google",
  openai: "OpenAI",
  tripo: "Tripo",
  elevenlabs: "ElevenLabs",
};

// What a service takes and gets, and the key for it. One key is enough for everything the service makes.
export function ServiceKey({ of, say, keys }: { of: MakeService; say: string; keys: MakeService[] }) {
  return (
    <>
      <p>{say}</p>
      <KeyField
        key={of}
        stored={keys.includes(of)}
        label={`Key from your ${NAMES[of]} account`}
        keep={(key) => setMakingKey(of, key)}
      />
    </>
  );
}

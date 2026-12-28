import { useState } from "react";
import { Btn } from "../../../controls/Controls";

// The key goes from this field to Windows and never comes back here.
export function KeyField({
  stored,
  label,
  keep,
}: {
  stored: boolean;
  label: string;
  keep: (key: string) => Promise<unknown>;
}) {
  const [text, setText] = useState("");
  const [error, setError] = useState("");
  const save = async (key: string) => {
    setError("");
    try {
      await keep(key);
      setText("");
    } catch (e) {
      setError(String(e));
    }
  };
  return (
    <>
      {stored ? (
        <div className="e-ai-row">
          <span>Your key is saved in Windows</span>
          <Btn kind="soft" onClick={() => void save("")}>
            Remove
          </Btn>
        </div>
      ) : (
        <form
          className="e-ai-key"
          onSubmit={(e) => {
            e.preventDefault();
            if (text.trim()) void save(text.trim());
          }}
        >
          <input
            className="e-input"
            type="password"
            aria-label={label}
            placeholder="Paste your key"
            autoComplete="off"
            spellCheck={false}
            value={text}
            onChange={(e) => setText(e.target.value)}
          />
          <Btn kind="soft" disabled={!text.trim()} onClick={() => void save(text.trim())}>
            Save
          </Btn>
        </form>
      )}
      {error && <p className="e-err">{error}</p>}
    </>
  );
}

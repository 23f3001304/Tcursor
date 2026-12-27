import { useEffect, useState } from "react";
import { Btn } from "../../controls/Controls";
import "./ai.css";

const SAID_MS = 1600;

// A text to take somewhere else. It can be picked by hand too, should the clipboard say no.
export function CopyText({ text, label }: { text: string; label: string }) {
  const [done, setDone] = useState(false);
  useEffect(() => {
    if (!done) return;
    const t = setTimeout(() => setDone(false), SAID_MS);
    return () => clearTimeout(t);
  }, [done]);
  return (
    <div className="e-copy">
      <textarea
        className="e-input"
        aria-label={label}
        readOnly
        rows={3}
        value={text}
        onFocus={(e) => e.target.select()}
      />
      <Btn
        kind="soft"
        onClick={() =>
          void navigator.clipboard.writeText(text).then(
            () => setDone(true),
            () => {},
          )
        }
      >
        {done ? "Copied" : "Copy"}
      </Btn>
    </div>
  );
}

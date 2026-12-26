import { useEffect, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { IconMinus, IconSquare, IconSquares, IconX } from "@tabler/icons-react";
import { toggleFull, watchWindow } from "../window/editorWindow";

export function WindowButtons() {
  const win = getCurrentWindow();
  const [full, setFull] = useState(false);
  useEffect(() => watchWindow(setFull), []);
  const size = full ? "Make the window smaller" : "Fill the screen";
  return (
    <span className="e-win">
      <button type="button" aria-label="Minimise" title="Minimise" onClick={() => void win.minimize()}>
        <IconMinus size={16} />
      </button>
      <button type="button" aria-label={size} title={size} onClick={() => void toggleFull().catch(() => {})}>
        {full ? <IconSquares size={14} /> : <IconSquare size={13} />}
      </button>
      <button
        type="button"
        className="close"
        aria-label="Close"
        title="Close"
        onClick={() => void win.close()}
      >
        <IconX size={16} />
      </button>
    </span>
  );
}

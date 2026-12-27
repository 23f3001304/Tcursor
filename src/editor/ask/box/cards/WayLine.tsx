import { Btn } from "../../../controls/Controls";
import { useAiStatus, wayName } from "../../../director/way/aiWay";

// The foot of the list: which AI answers, and the way to change it.
export function WayLine({ onOpen }: { onOpen: () => void }) {
  const status = useAiStatus();
  if (!status) return null;
  const fresh = status.way === "key" && !status.key;
  return (
    <footer onPointerDown={(e) => e.preventDefault()}>
      <span>{wayName(status)}</span>
      <Btn onClick={onOpen}>{fresh ? "Set it up" : "Change"}</Btn>
    </footer>
  );
}

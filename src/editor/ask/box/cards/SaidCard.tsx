import { IconX } from "@tabler/icons-react";
import { Btn } from "../../../controls/Controls";

// What came of a request, when that is not a plan: a few words, or what went wrong.
export function SaidCard({
  said: [title, more],
  onSettings,
  onClose,
}: {
  said: [title: string, more: string];
  onSettings?: () => void;
  onClose: () => void;
}) {
  return (
    <div role="status">
      <span>
        <b>{title}</b>
        {more && <small>{more}</small>}
      </span>
      {onSettings && <Btn onClick={onSettings}>Settings</Btn>}
      <Btn label="Close" icon={<IconX size={16} />} onClick={onClose} />
    </div>
  );
}

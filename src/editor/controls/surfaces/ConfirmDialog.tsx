import { useEffect, useState } from "react";
import { Sheet } from "../../shell/dialogs/Sheet";
import { Btn, SwitchRow } from "../Controls";

export function ConfirmDialog({
  open,
  title,
  body,
  confirmLabel,
  danger,
  dontAskLabel,
  onConfirm,
  onCancel,
}: {
  open: boolean;
  title: string;
  body: string;
  confirmLabel: string;
  danger?: boolean;
  dontAskLabel?: string;
  onConfirm: (dontAsk: boolean) => void;
  onCancel: () => void;
}) {
  const [dontAsk, setDontAsk] = useState(false);
  useEffect(() => {
    if (open) setDontAsk(false);
  }, [open]);
  const confirm = () => onConfirm(dontAsk);
  return (
    <Sheet open={open} title={title} size="ask" onClose={onCancel} onEnter={confirm}>
      <p>{body}</p>
      {dontAskLabel && <SwitchRow label={dontAskLabel} on={dontAsk} onChange={setDontAsk} />}
      <div className="e-dlg-acts" data-start>
        <Btn kind="soft" onClick={onCancel}>
          Cancel
        </Btn>
        <Btn kind={danger ? "red" : "solid"} onClick={confirm}>
          {confirmLabel}
        </Btn>
      </div>
    </Sheet>
  );
}

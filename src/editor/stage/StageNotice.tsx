import { IconAlertTriangle } from "@tabler/icons-react";
import { Btn } from "../controls/Controls";

export interface Notice {
  title: string;
  text: string;
  onRetry: () => void;
  button?: string;
}

export function StageNotice({ title, text, onRetry, button = "Try again" }: Notice) {
  return (
    <div className="e-media-err" role="alert">
      <IconAlertTriangle size={22} />
      <p className="e-media-err-title">{title}</p>
      <p className="e-media-err-reason">{text}</p>
      <Btn kind="soft" onClick={onRetry}>
        {button}
      </Btn>
    </div>
  );
}

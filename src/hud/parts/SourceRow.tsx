import { useCallback, useRef, useState, type ReactNode } from "react";
import { IconChevronDown, IconChevronRight } from "@tabler/icons-react";
import { Switch } from "../../editor/controls/Controls";
import { ChoiceMenu, type Choice } from "./ChoiceMenu";

export interface RowMenu {
  options: Choice[];
  value: string | null;
  onPick: (id: string) => void;
}

export function SourceRow({
  hue,
  icon,
  name,
  note,
  menu,
  onOpen,
  on,
  onSwitch,
}: {
  hue: "blue" | "green" | "cyan" | "amber";
  icon: ReactNode;
  name: string;
  note: string;
  menu?: RowMenu;
  onOpen?: () => void;
  on?: boolean;
  onSwitch?: (on: boolean) => void;
}) {
  const row = useRef<HTMLDivElement>(null);
  const [open, setOpen] = useState(false);
  const shut = useCallback(() => setOpen(false), []);
  const Way = onOpen ? IconChevronRight : IconChevronDown;
  const words = (
    <>
      <span className={`h-tile ${hue}${on === false ? " off" : ""}`}>{icon}</span>
      <span className="h-words">
        <b>{name}</b>
        <small>
          <span>{note}</span>
          {menu && <Way size={13} stroke={2.2} aria-hidden />}
        </small>
      </span>
      {onOpen && <Way className="h-way" size={16} stroke={2} aria-hidden />}
    </>
  );
  return (
    <div className="h-row" ref={row}>
      {menu || onOpen ? (
        <button
          type="button"
          className="h-main"
          title={note}
          aria-haspopup={menu ? "listbox" : undefined}
          aria-expanded={menu ? open : undefined}
          onClick={() => (onOpen ? onOpen() : setOpen(!open))}
        >
          {words}
        </button>
      ) : (
        <div className="h-main">{words}</div>
      )}
      {onSwitch && <Switch on={on ?? false} onChange={onSwitch} ariaLabel={name} />}
      {menu && open && row.current && (
        <ChoiceMenu anchor={row.current} label={name} {...menu} onClose={shut} />
      )}
    </div>
  );
}

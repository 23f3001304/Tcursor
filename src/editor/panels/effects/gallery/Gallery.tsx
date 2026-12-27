import type { ReactNode } from "react";
import type { Carry } from "../../../timeline/add/useCarry";
import type { Thing } from "../../../timeline/model/things";

export interface Card {
  key: string;
  name: string;
  title: string;
  art: ReactNode;
  run: () => void;
  sub?: string;
  on?: boolean;
  thing?: Thing;
}

export const Gallery = ({
  label,
  cards,
  carry,
  small = false,
}: {
  label: string;
  cards: readonly Card[];
  carry: Carry;
  small?: boolean;
}) => (
  <div className={`e-cards e-gallery${small ? "" : " two"}`} role="group" aria-label={label}>
    {cards.map((c) => (
      <button
        key={c.key}
        type="button"
        title={c.title}
        aria-pressed={c.on}
        onClick={(e) => e.detail < 2 && c.run()}
        {...(c.thing && carry.bind(c.thing))}
      >
        <span className="e-card-art">
          {c.art}
          {c.on && <b />}
        </span>
        <span className="e-card-name">{c.name}</span>
        {c.sub && <small>{c.sub}</small>}
      </button>
    ))}
  </div>
);

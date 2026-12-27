import type { ReactNode } from "react";
import { Item } from "../../../controls/Controls";
import { shelfName, type ShelfKey } from "./shelves";

export const Shelf = ({ of, count, children }: { of: ShelfKey; count?: number; children: ReactNode }) => (
  <section className="e-shelf" data-shelf={of} aria-label={shelfName(of)}>
    <Item>
      <h3>
        {shelfName(of)}
        {count !== undefined && <small>{count}</small>}
      </h3>
      {children}
    </Item>
  </section>
);

import type { ReactNode } from "react";
import { Item } from "../../../controls/Controls";

export const Shelf = ({
  of,
  name,
  count,
  children,
}: {
  of: string;
  name: string;
  count?: number;
  children: ReactNode;
}) => (
  <section className="e-shelf" data-shelf={of} aria-label={name}>
    <Item>
      <h3>
        {name}
        {count !== undefined && <small>{count}</small>}
      </h3>
      {children}
    </Item>
  </section>
);

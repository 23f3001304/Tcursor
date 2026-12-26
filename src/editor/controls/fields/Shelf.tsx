import { useId, useState, type ReactNode } from "react";
import { motion, useReducedMotion } from "motion/react";
import { IconChevronDown } from "@tabler/icons-react";
import { NONE, QUICK } from "../springs";
import { Cards, type CardOption } from "./Cards";

export interface ShelfOption extends CardOption<string> {
  group?: string;
}

export function firstFew(options: ShelfOption[], value: string | null, count: number): ShelfOption[] {
  const few = options.slice(0, count);
  const picked = options.find((o) => o.value === value);
  if (!picked || few.includes(picked) || !few.length) return few;
  return [...few.slice(0, -1), picked];
}

export function groupsOf(options: ShelfOption[]): { name: string; options: ShelfOption[] }[] {
  const out: { name: string; options: ShelfOption[] }[] = [];
  for (const o of options) {
    const had = out.find((g) => g.name === (o.group ?? ""));
    if (had) had.options.push(o);
    else out.push({ name: o.group ?? "", options: [o] });
  }
  return out;
}

export function Shelf({
  label,
  many,
  options,
  value,
  onChange,
  count,
  cols = 3,
  bare = false,
  tail,
}: {
  label: string;
  many: string;
  options: ShelfOption[];
  value: string | null;
  onChange: (v: string) => void;
  count: number;
  cols?: number;
  bare?: boolean;
  tail?: ReactNode;
}) {
  const ring = useId();
  const still = useReducedMotion();
  const [all, setAll] = useState(false);
  const extra = options.length > count;
  const common = { value, onChange, cols, bare, ring };
  const groups = groupsOf(options);
  return (
    <div className="e-shelf">
      {all && groups.length > 1 ? (
        groups.map((g, i) => (
          <div className="e-shelf" key={g.name}>
            <span className="e-shelf-name">{g.name}</span>
            <Cards
              {...common}
              label={`${label}: ${g.name}`}
              options={g.options}
              tail={i === groups.length - 1 ? tail : undefined}
            />
          </div>
        ))
      ) : (
        <Cards
          {...common}
          label={label}
          options={all ? options : firstFew(options, value, count)}
          tail={tail}
        />
      )}
      {extra && (
        <button type="button" className="e-shelf-all" aria-expanded={all} onClick={() => setAll(!all)}>
          {all ? "Show fewer" : `All ${options.length} ${many}`}
          <motion.span
            className="e-more-chev"
            initial={false}
            animate={{ rotate: all ? 180 : 0 }}
            transition={still ? NONE : QUICK}
          >
            <IconChevronDown size={13} stroke={2.2} />
          </motion.span>
        </button>
      )}
    </div>
  );
}

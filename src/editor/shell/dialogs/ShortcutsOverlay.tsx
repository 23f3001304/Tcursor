import { Sheet } from "./Sheet";
import { SHORTCUTS } from "./shortcuts";

export function ShortcutsOverlay({ open, onClose }: { open: boolean; onClose: () => void }) {
  return (
    <Sheet open={open} title="Keyboard shortcuts" size="wide" closeKey="?" onClose={onClose}>
      <div className="e-dlg-body e-scroll">
        <div className="e-keys">
          {SHORTCUTS.map((group) => (
            <section key={group.name}>
              <h3>{group.name}</h3>
              <dl>
                {group.rows.map((row) => (
                  <div key={row.does}>
                    <dt>{row.does}</dt>
                    <dd>
                      {row.keys.map((k) => (
                        <kbd key={k}>{k}</kbd>
                      ))}
                      {row.and && <span>{row.and}</span>}
                    </dd>
                  </div>
                ))}
              </dl>
            </section>
          ))}
        </div>
      </div>
    </Sheet>
  );
}

// Collects the Tabler icons into one packed list for the engine: a name, a tab, and its outlines.
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { gzipSync } from "node:zlib";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";

const root = join(dirname(fileURLToPath(import.meta.url)), "../..");
const from = join(root, "node_modules/@tabler/icons-react/dist/esm/icons");
const to = join(root, "src-tauri/src/edit/art/ready/icons/icons.gz");

const lines = [];
for (const file of readdirSync(from).filter((f) => f.endsWith(".mjs"))) {
  const text = readFileSync(join(from, file), "utf8");
  const made = text.match(/createReactComponent\("(\w+)", "([^"]+)"/);
  const node = text.match(/const __iconNode = (\[.*\]);/);
  if (!made || !node) continue;
  const parts = Function(`return ${node[1]}`)();
  if (parts.some(([kind, set]) => kind !== "path" || !set.d)) throw new Error(`${file} has more than paths`);
  const filled = made[1] === "filled";
  const name = filled && !made[2].endsWith("-filled") ? `${made[2]}-filled` : made[2];
  lines.push(`${name}\t${parts.map(([, set]) => set.d).join("|")}`);
}
lines.sort();
writeFileSync(to, gzipSync(lines.join("\n"), { level: 9 }));
console.log(lines.length, "icons");

// Makes installers of a stand-in product, "TCursorTrial", out of the installer script of the last
// real build. src-tauri/src/trial.rs installs, updates and removes that one for real, so the whole
// flow is tried on a computer without touching the TCursor on it.
//   node setup/trial/make.mjs <folder for the results> [our uninstaller, built for the trial]
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { randomBytes } from "node:crypto";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const repo = resolve(here, "../..");
const out = resolve(process.argv[2]);
const remover = process.argv[3] && resolve(process.argv[3]);
const target = JSON.parse(
  execFileSync("cargo", ["metadata", "--format-version", "1", "--no-deps", "--offline"], {
    cwd: join(repo, "src-tauri"),
    env: { ...process.env, CARGO_TARGET_DIR: undefined },
    maxBuffer: 1 << 28,
  }),
).target_directory;
const from = join(target, "release/nsis/x64");
const makensis = join(process.env.LOCALAPPDATA, "tauri/NSIS/makensis.exe");
const csc = join(process.env.SystemRoot, "Microsoft.NET/Framework64/v4.0.30319/csc.exe");

const NAMES = {
  PRODUCTNAME: "TCursorTrial",
  MAINBINARYNAME: "tcursor-trial",
  BUNDLEID: "com.coehe.tcursor.trial",
};
// The setup compares with its own version, so the one in the middle always has that.
const OURS = readFileSync(join(here, "../src-tauri/Cargo.toml"), "utf8").match(/^version = "(.+)"/m)[1];
const FILES = {
  old: ["resources\\ffmpeg.exe", "assets\\cursorpacks\\old\\arrow.png"],
  ours: ["resources\\ffmpeg.exe", "assets\\cursorpacks\\new\\arrow.png"],
  newer: ["resources\\ffmpeg.exe", "assets\\cursorpacks\\newer\\arrow.png"],
};

mkdirSync(out, { recursive: true });
const exe = join(out, "tcursor-trial.exe");
execFileSync(csc, ["/nologo", "/target:winexe", `/out:${exe}`, join(here, "dummy.cs")], { stdio: "inherit" });
const blob = join(out, "blob.bin");
if (!existsSync(blob)) writeFileSync(blob, randomBytes(6 << 20));

const script = readFileSync(join(from, "installer.nsi"), "utf8").replace(/^\ufeff/, "").replace(/\r\n/g, "\n");
// A build with our hooks includes them under the names of the real app. The trial brings its own.
const ofHooks = /^\s*!include ".*[\\/]hooks\.nsh"\s*$/;
const ofResources = /^\s*(File \/a "\/oname=|CreateDirectory "\$INSTDIR\\|Delete "\$INSTDIR\\(assets|resources)\\|RMDir \/REBOOTOK "\$INSTDIR\\)/;

function put(text, find, by) {
  if (!text.includes(find)) throw new Error(`the installer script has no ${find}`);
  return text.replace(find, () => by);
}

function make(which, version, { hooks }) {
  const name = `trial-${which}.exe`;
  const files = FILES[which];
  const dirs = [...new Set(files.flatMap((f) => f.split("\\").slice(0, -1).map((_, i, all) => all.slice(0, i + 1).join("\\"))))];
  const defines = {
    ...NAMES,
    VERSION: version,
    VERSIONWITHBUILD: `${version}.0`,
    MAINBINARYSRCPATH: exe,
    OUTFILE: join(out, name),
    ESTIMATEDSIZE: String(6 << 10),
  };
  let text = script.split("\n").filter((line) => !ofResources.test(line) && !ofHooks.test(line)).join("\n");
  for (const [key, value] of Object.entries(defines)) {
    text = text.replace(new RegExp(`^!define ${key} ".*"$`, "m"), () => `!define ${key} "${value}"`);
  }
  text = put(text, "  ; Copy resources\n", `  ; Copy resources\n${dirs.map((d) => `CreateDirectory "$INSTDIR\\${d}"\n`).join("")}${files.map((f) => `File "/oname=${f}" "${blob}"\n`).join("")}`);
  text = put(text, "  ; Delete resources\n", `  ; Delete resources\n${files.map((f) => `Delete "$INSTDIR\\${f}"\n`).join("")}`);
  text = put(text, '  RMDir "$INSTDIR"\n', `${[...dirs].reverse().map((d) => `RMDir "$INSTDIR\\${d}"\n`).join("")}  RMDir "$INSTDIR"\n`);
  text = text.replaceAll('"tcursor" "TCursor Project"', '"tcursortrial" "TCursorTrial Project"');
  if (hooks) {
    const include = `!define PROJECT_EXT "tcursortrial"\n!define REMOVER_EXE "${remover ?? join(out, "no such file")}"\n!include "${join(repo, "src-tauri/installer/hooks.nsh")}"\n`;
    text = put(text, "Var PassiveMode\n", `${include}Var PassiveMode\n`);
  }
  // The last line of defence for the TCursor that is really installed here.
  const real = text.split("\n").filter((l) => /tcursor-scaffold|"TCursor"|\\TCursor[\\"]/.test(l));
  if (real.length) throw new Error(`still names the real app:\n${real.join("\n")}`);
  const hooked = text.split("\n").filter((l) => l.includes("hooks.nsh")).length;
  if (hooked !== (hooks ? 1 : 0)) throw new Error(`the hooks are in ${name} ${hooked} times`);
  const mine = join(out, name.replace(".exe", ".nsi"));
  writeFileSync(mine, "\ufeff" + text.replaceAll('"utils.nsh"', `"${join(from, "utils.nsh")}"`).replaceAll('"FileAssociation.nsh"', `"${join(from, "FileAssociation.nsh")}"`));
  execFileSync(makensis, ["-V2", "-INPUTCHARSET", "UTF8", mine], { stdio: "inherit" });
  console.log(`made ${name}`);
}

make("old", "0.1.0", { hooks: false });
make("ours", OURS, { hooks: true });
make("newer", "999.0.0", { hooks: true });

// Compiles the Rust code to WebAssembly in `pkg`. Tools are only installed inside of this folder.
import { execFileSync } from "node:child_process";
import { existsSync, rmSync } from "node:fs";
import { homedir } from "node:os";

const VERSION = "0.2.131"; // the same as in Cargo.toml
const tool = `.tools/bin/wasm-bindgen${process.platform === "win32" ? ".exe" : ""}`;
const run = (program, ...args) => execFileSync(program, args, { stdio: "inherit", cwd: import.meta.dirname });
const installed = () => execFileSync(tool, ["--version"], { cwd: import.meta.dirname, encoding: "utf8" });

if (!existsSync(new URL(tool, import.meta.url)) || !installed().includes(VERSION)) {
  run("cargo", "install", "wasm-bindgen-cli", "--version", VERSION, "--locked", "--root", ".tools", "--force");
}
// Panic messages contain source paths. This keeps the name of the user out of the published file.
process.env.RUSTFLAGS = `${process.env.RUSTFLAGS ?? ""} --remap-path-prefix=${homedir()}=~`.trim();
run("cargo", "build", "--release", "--target", "wasm32-unknown-unknown");
rmSync(new URL("pkg", import.meta.url), { recursive: true, force: true });
run(
  tool, "target/wasm32-unknown-unknown/release/fortnite_replay.wasm",
  "--target", "web", "--out-dir", "pkg", "--experimental-reset-state-function",
);

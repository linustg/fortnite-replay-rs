// Builds the demo as a single HTML file that also works without a server: `npm run build`.
// The JavaScript package has to be built before, see ../bindings/js/README.md.
import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { build } from "esbuild";

const here = (path) => new URL(path, import.meta.url);
const wasm = await readFile(here("../bindings/js/pkg/fortnite_replay_bg.wasm"));

const bundle = async (entry, plugin) => {
  const { outputFiles } = await build({
    entryPoints: [here(entry).pathname], bundle: true, minify: true, write: false, format: "iife", target: "es2022",
    // Only used for the WebAssembly file, which is part of the bundle.
    define: { "import.meta.url": '""' }, plugins: [plugin],
  });
  return outputFiles[0].text;
};

const worker = await bundle("src/worker.js", {
  name: "wasm",
  setup(build) {
    build.onLoad({ filter: /bindings.js.index\.js$/ }, async ({ path }) => {
      const code = await readFile(path, "utf8");
      const file = 'new URL("./pkg/fortnite_replay_bg.wasm", import.meta.url)';
      if (!code.includes(file)) throw new Error("the package loads its WebAssembly file in a different way now");
      return { contents: code.replace(file, `new URL("data:application/wasm;base64,${wasm.toString("base64")}")`) };
    });
  },
});
const script = (await bundle("src/main.js", {
  name: "worker",
  setup(build) {
    build.onResolve({ filter: /^worker-code$/ }, () => ({ path: "worker-code", namespace: "worker" }));
    build.onLoad({ filter: /.*/, namespace: "worker" }, () => ({ contents: worker, loader: "text" }));
  },
})).replaceAll("</script", "<\\/script");
const style = await readFile(here("src/style.css"), "utf8");

// The browser itself makes sure that the page cannot send anything.
const hash = (text) => `'sha256-${createHash("sha256").update(text).digest("base64")}'`;
const policy = [
  "default-src 'none'", `script-src ${hash(script)} 'wasm-unsafe-eval' blob:`, "worker-src blob:",
  `style-src ${hash(style)}`, "img-src data:", "connect-src data:", "form-action 'none'", "base-uri 'none'",
].join("; ");

const parts = { CSP: policy, STYLE: style, SCRIPT: script };
const page = (await readFile(here("src/index.html"), "utf8")).replace(/(?<=content="|<style>|<script>)(CSP|STYLE|SCRIPT)(?=[<"])/g, (name) => parts[name]);
await mkdir(here("dist"), { recursive: true });
await writeFile(here("dist/index.html"), page);
console.log(`dist/index.html, ${(page.length / 1e6).toFixed(1)} MB`);

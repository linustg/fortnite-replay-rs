# Demo

A page that opens a `.replay` file in the browser and shows the players, the kill feed and a map with a timeline. The file stays on the device: a content security policy in the page blocks all requests.

Build the [JavaScript package](../bindings/js/README.md) first, then run this here:

```bash
npm install
npm run build
```

This makes `dist/index.html`, a single file that also works when opened directly.

| File | Content |
| --- | --- |
| `src/worker.js`, `src/summarize.js` | Decode the replay in the background and keep what the page needs |
| `src/map.js` | The map |
| `src/main.js` | Everything else on the page |
| `example.json` | A real match with made-up names and without ids, from `make_example.mjs` |

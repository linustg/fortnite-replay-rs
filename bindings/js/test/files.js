// The replays for the tests.
import assert from "node:assert/strict";
import { mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

export const root = fileURLToPath(new URL("../../..", import.meta.url));
export const samples = readdirSync(join(root, "tests/replays"))
  .filter((name) => name.endsWith(".replay"))
  .map((name) => ({ name, path: join(root, "tests/replays", name) }));
assert.ok(samples.length, "the sample replays are missing, run tests/replays/download.py");

/** Creates copies of the samples with random damage, until the end of the test. */
export function damagedFiles(t) {
  const dir = mkdtempSync(join(tmpdir(), "fortnite-replay-"));
  t.after(() => rmSync(dir, { recursive: true }));
  let seed = 1;
  const random = (max) => {
    seed = (Math.imul(seed, 1103515245) + 12345) >>> 0;
    return Math.floor((seed / 2 ** 32) * max);
  };
  return samples.flatMap(({ name, path }) =>
    Array.from({ length: 8 }, (_, round) => {
      const data = readFileSync(path);
      // The first rounds only hit the header, where the lengths and versions are.
      const end = round < 3 ? 2000 : data.length;
      for (let i = 0; i < [1, 3, 10, 100][round % 4]; i++) data[random(end)] = random(256);
      const file = { name: `${name}-${round}`, path: join(dir, `${round}-${name}`) };
      writeFileSync(file.path, data.subarray(0, data.length - random(data.length / 4)));
      return file;
    }),
  );
}

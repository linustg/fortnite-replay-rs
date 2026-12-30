// Compares the results with what the Rust library itself reads from the same files.
// Needs cargo, for the program in `bindings/dump` that prints the Rust results.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { Replay, ReplayError } from "fortnite-replay";
import { damagedFiles, root, samples } from "./files.js";

const TICKS = new Set(["ticks", "timestamp_ticks"]);

function rustResults(files) {
  const manifest = join(root, "bindings/dump/Cargo.toml");
  const args = ["run", "--release", "--quiet", "--manifest-path", manifest, "--", ...files.map((f) => f.path)];
  const output = execFileSync("cargo", args, { encoding: "utf8", maxBuffer: 2 ** 30 });
  // Ticks are too large for a number, so they are taken from the source text.
  const reviver = (key, value, { source }) => (TICKS.has(key) && value !== null ? BigInt(source) : value);
  return output.split("\n").filter(Boolean).map((line) => JSON.parse(line, reviver));
}

/** Brings a result into the shape of the JSON from Rust. */
function asRust(value) {
  if (typeof value === "number") return Number.isFinite(value) ? value : null; // JSON has no NaN or infinity
  if (value === null || typeof value !== "object") return value;
  if (value instanceof Uint8Array) return [...value];
  if (Array.isArray(value)) return value.map(asRust);
  if (value.type === "Bot") return "Bot";
  if (value.type === "Player" || value.type === "NamedBot") return { [value.type]: value.value };
  const fields = Object.entries(value).map(([key, v]) => [key.replace(/[A-Z]/g, (c) => `_${c.toLowerCase()}`), asRust(v)]);
  const { type, ...result } = Object.fromEntries(fields);
  if (type) result.data = { [type]: type === "Timecode" ? { ticks: value.data } : result.data };
  return result;
}

async function jsResult(path) {
  let replay;
  try {
    replay = await Replay.parse(readFileSync(path));
  } catch (error) {
    assert.ok(error instanceof ReplayError, error);
    return { error: error.message };
  }
  const { timestamp_unix, ...info } = asRust(replay.info);
  const { game_version, ...header } = asRust(replay.header);
  const result = { info, header, events: asRust(replay.events), is_truncated: replay.isTruncated, timestamp_unix, game_version };
  result.match_data = asRust(replay.matchData());
  return result;
}

function assertSame(name, js, rust) {
  assert.deepEqual(Object.keys(js).sort(), Object.keys(rust).sort(), name);
  for (const key in rust) assert.deepEqual(js[key], rust[key], `${name}: ${key}`);
}

test("samples match Rust", async () => {
  const expected = rustResults(samples);
  for (const [i, { name, path }] of samples.entries()) {
    assert.ok(!expected[i].error, name);
    assertSame(name, await jsResult(path), expected[i]);
  }
});

test("damaged files match Rust", async (t) => {
  const files = damagedFiles(t);
  const expected = rustResults(files);
  let failedChunks = 0;
  for (const [i, { name, path }] of files.entries()) {
    const js = await jsResult(path);
    // WebAssembly has 32 bits, so absurd lengths fail earlier and with a different message.
    if (js.error === "malformed data: length overflow" && expected[i].error) expected[i].error = js.error;
    assertSame(name, js, expected[i]);
    failedChunks += js.match_data?.stats.failed_chunks ?? 0;
  }
  assert.ok(failedChunks > 0, "nothing was damaged enough to test this");
});

test("errors are normal exceptions", async () => {
  for (const data of [new Uint8Array(), new Uint8Array(1), new TextEncoder().encode("not a replay".repeat(100))]) {
    await assert.rejects(Replay.parse(data), (e) => e instanceof ReplayError && e instanceof Error && e.message !== "");
  }
  await assert.rejects(Replay.parse("match.replay"), TypeError);
  assert.throws(() => new Replay(), TypeError);
});

test("inputs are copied", async () => {
  const data = new Uint8Array(readFileSync(samples[0].path));
  const expected = await Replay.parse(data);
  const changed = data.slice();
  const [replay, fromBuffer] = await Promise.all([Replay.parse(changed), Replay.parse(changed.buffer), changed.fill(0)]);
  assert.deepEqual(fromBuffer.info, expected.info);
  assert.deepEqual(replay.matchData(), expected.matchData());
});

test("ticks keep all digits", async () => {
  const { info } = await Replay.parse(readFileSync(join(root, "tests/replays/22.00.replay")));
  assert.equal(info.timestampTicks, 637998315874180000n);
});

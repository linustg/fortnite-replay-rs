// Tests `Replay.play`. The updates are compared with what the shared Rust code returns.
import assert from "node:assert/strict";
import { spawn, spawnSync } from "node:child_process";
import { once } from "node:events";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { createInterface } from "node:readline";
import { test } from "node:test";
import * as library from "fortnite-replay";
import {
  ActorOpened, ExternalData, FunctionCall, Inventory, ObjectUpdate, PlayerPawn, PlayerState, Replay, ReplayError,
  UnknownCall, UnknownObject, Weapon,
} from "fortnite-replay";
import * as classes from "fortnite-replay/classes";
import { damagedFiles, root, samples } from "./files.js";

const sample = (name) => Replay.parse(readFileSync(join(root, `tests/replays/${name}.replay`)));

const camelCase = (name) => name.replace(/_([a-z])/g, (_, c) => c.toUpperCase());

/** Brings a value from Rust into the shape that it has here. */
function convertValue(value) {
  if (Array.isArray(value)) {
    // An element of an array: `[id, fields, unknown]`
    if (value.length === 3 && typeof value[1] === "object" && !Array.isArray(value[1])) {
      return { id: value[0], ...convertFields(value[1], camelCase), unknown: value[2] };
    }
    return value.map(convertValue);
  }
  if (value === null || typeof value !== "object") return value;
  if (value.id === 0 && "name" in value) return null;
  return convertFields(value, camelCase);
}

function convertFields(fields, rename) {
  return Object.fromEntries(Object.entries(fields).map(([name, value]) => [rename(name), convertValue(value)]));
}

function convertUpdate([kind, time, actor, className, functionName, fields, unknown]) {
  const update = { kind, time, actor, ...convertFields(fields, kind in classes ? (name) => name : camelCase) };
  if (className !== null) update.className = className;
  if (functionName !== null) update.functionName = functionName;
  if (!["ActorOpened", "ActorClosed", "ExternalData"].includes(kind)) update.unknown = unknown;
  return update;
}

/** Like `assert.deepEqual`, which is too slow for millions of values. */
function same(a, b) {
  if (a === b) return true;
  if (typeof a === "number") return !Number.isFinite(a) && b === null; // JSON has no NaN or infinity
  if (a === null || b === null || typeof a !== "object" || typeof b !== "object") return false;
  if (Array.isArray(a) || a instanceof Uint8Array) return a.length === b.length && a.every((v, i) => same(v, b[i]));
  const keys = Object.keys(a);
  return keys.length === Object.keys(b).length && keys.every((key) => Object.hasOwn(b, key) && same(a[key], b[key]));
}

async function compareWithRust(files) {
  const rust = startRust(files);
  try {
    return await compareWith(rust, files);
  } finally {
    rust.kill(); // if a check failed, it still waits for someone to read the output
  }
}

function startRust(files) {
  const manifest = join(root, "bindings/dump/Cargo.toml");
  const args = ["run", "--release", "--quiet", "--manifest-path", manifest, "--", "--play", ...files.map((f) => f.path)];
  return spawn("cargo", args, { stdio: ["ignore", "pipe", "inherit"] });
}

async function compareWith(rust, files) {
  const closed = once(rust, "close");
  const lines = createInterface({ input: rust.stdout, crlfDelay: Infinity })[Symbol.asyncIterator]();
  const nextLine = async () => JSON.parse((await lines.next()).value);
  let [playbacks, count, failedChunks] = [0, 0, 0];
  for (const { name, path } of files) {
    let playback;
    try {
      playback = (await Replay.parse(readFileSync(path))).play();
    } catch (error) {
      assert.ok(error instanceof ReplayError, error);
      assert.ok((await nextLine()).error, name);
      continue;
    }
    for (const update of playback) {
      const expected = convertUpdate(await nextLine());
      if (!same(update, expected)) assert.deepEqual(update, expected, name);
      count++;
    }
    const { stats } = await nextLine();
    assert.deepEqual(playback.stats, convertFields(stats, camelCase), name);
    failedChunks += stats.failed_chunks;
    playbacks++;
  }
  assert.ok((await lines.next()).done);
  assert.deepEqual(await closed, [0, null]);
  return { playbacks, count, failedChunks };
}

test("samples match Rust", async () => {
  const { count, failedChunks } = await compareWithRust(samples);
  assert.ok(count > 500_000);
  assert.equal(failedChunks, 0);
});

test("damaged files match Rust", async (t) => {
  // Every playback has one instance. After a crash of the decompressor it needs another one.
  const { Instance } = WebAssembly;
  let instances = 0;
  WebAssembly.Instance = new Proxy(Instance, {
    construct(target, args) {
      instances++;
      return new target(...args);
    },
  });
  t.after(() => (WebAssembly.Instance = Instance));
  const { playbacks, failedChunks } = await compareWithRust(damagedFiles(t));
  assert.ok(failedChunks > 0, "nothing was damaged enough to test this");
  assert.ok(instances > playbacks, "nothing crashed, so this did not test the recovery");
});

test("generated files are up to date", () => {
  const manifest = join(root, "bindings/generate/Cargo.toml");
  const { status, stderr } = spawnSync("cargo", ["run", "--quiet", "--manifest-path", manifest, "--", "--check"]);
  assert.equal(status, 0, String(stderr));
});

test("filters", async () => {
  const replay = await sample("22.00");
  const everything = [...replay.play()];
  const isCall = (u) => "functionName" in u;
  const isObject = (u) => "unknown" in u && !isCall(u);
  for (const [types, fits] of [
    [[Inventory], (u) => u.kind === "Inventory"],
    [[PlayerState, Weapon], (u) => u.kind === "PlayerState" || u.kind === "Weapon"],
    [[FunctionCall], isCall],
    [[ObjectUpdate], isObject],
    [[classes.FortHealthSet], (u) => u.kind === "FortHealthSet"],
  ]) {
    const updates = [...replay.play(...types)];
    assert.ok(updates.length);
    assert.deepEqual(updates, everything.filter(fits));
  }
});

test("wrong types", async () => {
  const replay = await sample("22.00");
  for (const wrong of ["Inventory", undefined, null, {}, Replay]) {
    assert.throws(() => replay.play(Inventory, wrong), { name: "TypeError", message: /expected types such as/ });
  }
  assert.throws(() => new (replay.play().constructor)(), TypeError);
});

test("reads only as far as needed", async () => {
  const replay = await sample("22.00");
  const playback = replay.play(PlayerPawn);
  assert.equal(playback.stats.frames, 0);
  const first = playback.next().value;
  const { frames } = playback.stats;
  assert.ok(frames > 0 && frames < 100);
  // This works while the playback is not finished, and does not disturb it.
  const { stats } = replay.matchData();
  assert.deepEqual(replay.play(PlayerPawn).next().value, first);
  assert.equal(playback.stats.frames, frames);
  for (const update of playback) assert.equal(update.kind, "PlayerPawn");
  assert.deepEqual(playback.stats, stats);
  assert.deepEqual(playback.next(), { done: true, value: undefined });
});

test("loops can end early", async () => {
  const replay = await sample("22.00");
  let playback = replay.play(PlayerState);
  for (const update of playback) if (update) break;
  assert.ok(playback.next().done);
  playback = replay.play(PlayerState);
  assert.throws(() => {
    for (const update of playback) throw new RangeError(update.kind);
  }, RangeError);
  assert.ok(playback.next().done);
});

test("not sent is different from nothing", async () => {
  const pawns = [...(await sample("22.00")).play(PlayerPawn)];
  assert.ok(pawns.some((p) => p.currentWeapon === null));
  assert.ok(pawns.some((p) => !("currentWeapon" in p)));
  assert.ok(pawns.some((p) => p.currentWeapon?.id > 0));
});

test("unknown things are available", async () => {
  const unknown = [...(await sample("43.11-a")).play(UnknownObject, UnknownCall)];
  assert.ok(unknown.some((u) => u.kind === "UnknownObject" && u.className.startsWith("/")));
  assert.ok(unknown.some((u) => u.kind === "UnknownCall" && u.functionName));
  const values = unknown.flatMap((u) => Object.values(u.unknown));
  assert.ok(values.length && values.every((v) => v instanceof Uint8Array));
  assert.ok((await sample("6.01")).play(ExternalData).next().value.data instanceof Uint8Array);
});

test("inventory", async () => {
  // Follows what the inventories contain, as in the README.
  const inventories = new Map();
  const names = new Set();
  for (const update of (await sample("9.41")).play(Inventory)) {
    const items = inventories.get(update.actor) ?? new Map();
    inventories.set(update.actor, items);
    for (const item of update.items ?? []) {
      items.set(item.id, item);
      names.add(item.definition?.name);
    }
    for (const id of update.removedItems ?? []) assert.ok(items.delete(id));
  }
  assert.ok(names.has("WoodItemData"));
  assert.ok([...inventories.values()].some((items) => items.size));
});

test("actors connect the updates", async () => {
  const replay = await sample("22.00");
  const players = replay.matchData().players.map((p) => p.accountId).filter(Boolean);
  const opened = new Map();
  const states = new Map();
  for (const update of replay.play(ActorOpened, PlayerState)) {
    if (update.kind === "ActorOpened") opened.set(update.actor, update.className);
    else if (update.uniqueId) states.set(update.actor, update.uniqueId);
  }
  assert.ok(players.length);
  assert.deepEqual(new Set(players).difference?.(new Set(states.values())) ?? new Set(), new Set());
  for (const actor of states.keys()) assert.equal(opened.get(actor), "/Script/FortniteGame.FortPlayerStateAthena");
});

test("all types are exported", () => {
  const exported = [library, classes].flatMap((m) => Object.entries(m)).filter(([, v]) => Array.isArray(v.ids));
  assert.ok(exported.length > 200);
  for (const [name, type] of exported) assert.equal(type.kind, name);
});

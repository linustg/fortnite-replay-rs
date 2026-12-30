import { Crash, ReplayError } from "./errors.js";
import init, { __wbg_reset_state as newInstance, find_crash, match_data, parse } from "./pkg/fortnite_replay.js";
import { Playback, typeIds } from "./play.js";

export { ReplayError };
export {
  ActorClosed, ActorOpened, ExternalData, FunctionCall, ObjectUpdate, UnknownCall, UnknownObject,
} from "./play.js";
export * from "./updates.js";

let loading;

/** Loads the WebAssembly module once and returns it. If that fails, the next call tries again. */
function load() {
  loading ??= compile().catch((error) => {
    loading = undefined;
    throw error;
  });
  return loading;
}

async function compile() {
  const module = await WebAssembly.compile(await source());
  await init({ module_or_path: module });
  return module;
}

async function source() {
  const url = new URL("./pkg/fortnite_replay_bg.wasm", import.meta.url);
  // Node.js cannot fetch files. Importing `node:fs` would confuse bundlers for the browser.
  const fs = url.protocol === "file:" ? globalThis.process?.getBuiltinModule?.("node:fs/promises") : undefined;
  if (fs) return fs.readFile(url);
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot load ${url}: ${response.status}`);
  return response.arrayBuffer();
}

/**
 * Runs a function and then replaces the WebAssembly instance, which takes well below a millisecond.
 *
 * The decompressor can crash on damaged data. In WebAssembly that cannot be caught inside of the
 * instance and leaves it unusable. A new instance also gives back the memory that was used.
 */
function run(call, ...args) {
  try {
    return call(...args);
  } catch (error) {
    // Errors of the library arrive as strings. Everything else is a crash.
    if (typeof error === "string") throw new ReplayError(error);
    throw new Crash(error);
  } finally {
    newInstance();
  }
}

/**
 * Decodes the network stream. Data chunks that crash the decompressor are skipped and counted in
 * `stats.failedChunks`, as in Rust.
 */
function decode(data) {
  try {
    return run(match_data, data);
  } catch (error) {
    if (!(error instanceof Crash)) throw error;
    return run(match_data, withoutCrashes(data, error));
  }
}

/** Returns a copy in which the chunks that crash have an impossible length, so that they are not read. */
function withoutCrashes(original, crash) {
  const data = original.slice();
  const progress = new Uint32Array(2);
  for (let first = 0; ; first = progress[0] + 1) {
    progress.fill(0);
    try {
      run(find_crash, data, first, progress);
      return data;
    } catch (error) {
      const lengthOffset = progress[1];
      if (lengthOffset === 0) throw crash;
      data.fill(0xff, lengthOffset, lengthOffset + 4);
    }
  }
}

function toBytes(data) {
  // Copied, so that changes to the original do not matter.
  if (data instanceof ArrayBuffer) return new Uint8Array(data.slice(0));
  if (ArrayBuffer.isView(data)) return new Uint8Array(data.buffer, data.byteOffset, data.byteLength).slice();
  throw new TypeError("expected the content of a replay as an ArrayBuffer or Uint8Array");
}

function toPositions(numbers) {
  const positions = new Array(numbers.length / 10);
  for (let i = 0, n = 0; i < positions.length; i++, n += 10) {
    positions[i] = {
      time: numbers[n],
      location: { x: numbers[n + 1], y: numbers[n + 2], z: numbers[n + 3] },
      rotation: { pitch: numbers[n + 4], yaw: numbers[n + 5], roll: numbers[n + 6] },
      velocity: { x: numbers[n + 7], y: numbers[n + 8], z: numbers[n + 9] },
    };
  }
  return positions;
}

export class Replay {
  #data;
  #module;

  constructor(token, module, data, result) {
    if (token !== load) throw new TypeError("use Replay.parse");
    this.#module = module;
    this.#data = data;
    this.info = result.info;
    this.header = result.header;
    this.events = result.events;
    this.isTruncated = result.isTruncated;
  }

  static async parse(data) {
    const bytes = toBytes(data);
    const module = await load();
    return new Replay(load, module, bytes, run(parse, bytes));
  }

  matchData() {
    const data = decode(this.#data);
    for (const player of data.players) player.positions = toPositions(player.positions);
    return data;
  }

  play(...types) {
    return new Playback(typeIds, this.#module, this.#data, typeIds(types), withoutCrashes);
  }
}

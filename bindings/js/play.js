// Reads the batches of updates that `src/play.rs` writes.
import "./classes.js";
import { Crash } from "./errors.js";
import { UpdateType, structs, types } from "./types.js";
import "./updates.js";

export { ActorClosed, ActorOpened, ExternalData, FunctionCall, ObjectUpdate, UnknownCall, UnknownObject } from "./types.js";

const NONE = 0xffffffff;
const decoder = new TextDecoder("utf-8", { ignoreBOM: true });

/** Checks the arguments of `play`. Without any, the result is `undefined`, which means all types. */
export function typeIds(wanted) {
  if (!wanted.length) return undefined;
  const ids = new Set();
  for (const type of wanted) {
    if (!(type instanceof UpdateType)) {
      throw new TypeError("expected types such as Inventory, which this package exports");
    }
    for (const id of type.ids) ids.add(id);
  }
  return ids;
}

/** An instance of the WebAssembly module that goes through one replay. */
class Source {
  #exports;
  #view;
  #bytes;
  #at = 0;
  #texts = [];
  stats;

  constructor(module, data, ids) {
    const imports = {};
    for (const { module: name, name: key } of WebAssembly.Module.imports(module)) {
      (imports[name] ??= {})[key] = () => {
        throw new Error(`${key} is not available here`);
      };
    }
    this.#exports = new WebAssembly.Instance(module, imports).exports;
    const start = this.#exports.play_data(data.length) >>> 0;
    new Uint8Array(this.#exports.memory.buffer).set(data, start);
    ids?.forEach((id) => this.#exports.play_want(id));
    if (!this.#exports.play_start(!ids)) throw new Error("the replay was readable before");
  }

  /** Returns the next updates. There are none only at the end of the replay. */
  read() {
    this.#at = this.#exports.play_next() >>> 0;
    const { buffer } = this.#exports.memory;
    if (this.#view?.buffer !== buffer) {
      this.#view = new DataView(buffer);
      this.#bytes = new Uint8Array(buffer);
    }
    const [
      frames, packets, bunches, updates, properties, functionCalls, failedChunks, failedPackets, failedBunches,
      orphanedBunches, unknownObjects,
    ] = this.#list(11, this.#f64);
    this.stats = {
      frames, packets, bunches, updates, properties, functionCalls, failedChunks, failedPackets, failedBunches,
      orphanedBunches, unknownObjects,
    };
    for (let i = this.#u32(); i > 0; i--) this.#texts.push(this.#string());
    return this.#list(this.#u32(), this.#update);
  }

  #list(length, read) {
    const list = new Array(length);
    for (let i = 0; i < length; i++) list[i] = read.call(this);
    return list;
  }

  #u8() {
    return this.#bytes[this.#at++];
  }

  #u16() {
    this.#at += 2;
    return this.#view.getUint16(this.#at - 2, true);
  }

  #u32() {
    this.#at += 4;
    return this.#view.getUint32(this.#at - 4, true);
  }

  #i32() {
    this.#at += 4;
    return this.#view.getInt32(this.#at - 4, true);
  }

  #f64() {
    this.#at += 8;
    return this.#view.getFloat64(this.#at - 8, true);
  }

  #slice() {
    const length = this.#u32();
    this.#at += length;
    return this.#bytes.slice(this.#at - length, this.#at);
  }

  #string() {
    return decoder.decode(this.#slice());
  }

  #text() {
    return this.#texts[this.#u32()];
  }

  #vector() {
    return { x: this.#f64(), y: this.#f64(), z: this.#f64() };
  }

  #rotator() {
    return { pitch: this.#f64(), yaw: this.#f64(), roll: this.#f64() };
  }

  #update() {
    const id = this.#u16();
    const type = types[id];
    const update = { kind: type.kind, time: this.#f64(), actor: this.#u32() };
    const className = this.#u32();
    if (className !== NONE) update.className = this.#texts[className];
    const functionName = this.#u32();
    if (functionName !== NONE) update.functionName = this.#texts[functionName];
    // The first types have no unknown fields.
    return this.#fields(update, type.fields, id > 2);
  }

  #fields(object, names, withUnknown) {
    for (let i = this.#u32(); i > 0; i--) object[names[this.#u16()]] = this.#value();
    const unknown = {};
    for (let i = this.#u32(); i > 0; i--) {
      const name = this.#text();
      // The name comes from the file, so it can be anything.
      if (name === "__proto__") {
        Object.defineProperty(unknown, name, { value: this.#slice(), enumerable: true, configurable: true, writable: true });
      } else {
        unknown[name] = this.#slice();
      }
    }
    if (withUnknown) object.unknown = unknown;
    return object;
  }

  #value() {
    const tag = this.#u8();
    switch (tag) {
      case 0:
        return this.#u8() !== 0;
      case 1:
        return this.#f64();
      case 2:
        return this.#string();
      case 3:
        return this.#text();
      case 4: {
        const id = this.#u32();
        const name = this.#texts[this.#u32()] ?? null;
        return id === 0 ? null : { id, name };
      }
      case 5:
        return this.#vector();
      case 6:
        return this.#rotator();
      case 7:
        return {
          location: this.#vector(),
          rotation: this.#rotator(),
          velocity: this.#vector(),
          angularVelocity: this.#u8() ? this.#vector() : null,
          acceleration: this.#u8() ? this.#vector() : null,
        };
      case 8:
        return this.#list(this.#u32(), this.#text);
      case 9: {
        const names = structs[this.#u16()];
        return this.#list(this.#u32(), () => this.#fields({ id: this.#i32() }, names, true));
      }
      case 10:
        return this.#list(this.#u32(), this.#i32);
      case 11:
        return this.#slice();
      default:
        throw new Error(`play.js and play.rs do not fit together: ${tag}`);
    }
  }
}

/** An iterator over the updates of a replay. */
export class Playback {
  #open;
  #repair;
  /** Missing at the end, and after `return`. */
  #source;
  #batch = [];
  /** Index of the next update in the batch. */
  #next = 0;
  /** Number of updates in the batches before. */
  #before = 0;
  #stats = {
    frames: 0, packets: 0, bunches: 0, updates: 0, properties: 0, functionCalls: 0, failedChunks: 0, failedPackets: 0,
    failedBunches: 0, orphanedBunches: 0, unknownObjects: 0,
  };

  /** `repair` gets the data and an error, and returns a copy without the parts that cause crashes. */
  constructor(token, module, data, ids, repair) {
    if (token !== typeIds) throw new TypeError("use Replay.play");
    this.#open = (content) => new Source(module, content, ids);
    this.#repair = (crash) => repair(data, crash);
    this.#source = this.#open(data);
  }

  get stats() {
    return { ...this.#stats };
  }

  [Symbol.iterator]() {
    return this;
  }

  next() {
    if (this.#next === this.#batch.length) this.#refill();
    if (this.#next === this.#batch.length) return { done: true, value: undefined };
    const value = this.#batch[this.#next];
    this.#batch[this.#next++] = undefined; // not needed any more
    return { done: false, value };
  }

  /** Called by loops that end early. */
  return(value) {
    this.#source = undefined;
    this.#batch = [];
    this.#next = 0;
    return { done: true, value };
  }

  #refill() {
    this.#before += this.#batch.length;
    this.#batch = [];
    this.#next = 0;
    let source = this.#source;
    if (!source) return;
    this.#source = undefined; // so that it ends here if there is an error
    let batch;
    try {
      batch = source.read();
    } catch (error) {
      [source, batch] = this.#recover(new Crash(error));
    }
    this.#stats = source.stats;
    this.#batch = batch;
    if (batch.length) this.#source = source;
  }

  /**
   * The decompressor can crash on damaged data, which leaves the instance unusable. This starts
   * again without the data chunks that crash, and goes on after the updates that were returned.
   */
  #recover(crash) {
    const source = this.#open(this.#repair(crash));
    let skip = this.#before;
    for (;;) {
      let batch;
      try {
        batch = source.read();
      } catch {
        throw crash;
      }
      if (!batch.length || batch.length > skip) return [source, batch.slice(skip)];
      skip -= batch.length;
    }
  }
}

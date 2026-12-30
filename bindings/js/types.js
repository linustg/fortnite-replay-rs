// The types of updates. Rust sends their number, and the numbers of their fields.

/** @type {UpdateType[]} The index is the number of the type in Rust. */
export const types = [];
/** The field names of the elements of arrays. */
export const structs = [];

/** What `play` takes. This stands for one type of update, or for all of a group. */
export class UpdateType {
  constructor(kind, ids, fields) {
    this.kind = kind;
    this.ids = ids;
    this.fields = fields;
    Object.freeze(this);
  }
}

const groups = { object: [], call: [], other: [] };

export function defineType(id, kind, group, fields) {
  const type = new UpdateType(kind, Object.freeze([id]), Object.freeze(fields));
  types[id] = type;
  groups[group].push(id);
  return type;
}

export function defineStruct(index, fields) {
  structs[index] = fields;
}

export const ActorOpened = defineType(0, "ActorOpened", "other", ["archetype", "location", "rotation"]);
export const ActorClosed = defineType(1, "ActorClosed", "other", ["reason"]);
export const ExternalData = defineType(2, "ExternalData", "other", ["data"]);
export const UnknownObject = defineType(3, "UnknownObject", "object", []);
export const UnknownCall = defineType(4, "UnknownCall", "call", []);

// These get longer while the other modules add their types.
export const ObjectUpdate = new UpdateType("ObjectUpdate", groups.object, []);
export const FunctionCall = new UpdateType("FunctionCall", groups.call, []);

import type { FortniteUpdate } from "./classes.js";
import type { Rotator, Stats, Vector } from "./index.js";
import type { CleanUpdate } from "./updates.js";

declare const result: unique symbol;

/** Stands for a type of update in `Replay.play`. */
export interface UpdateType<T> {
  /** The `kind` of the updates, or the name of the group. */
  readonly kind: string;
  /** Only for the compiler. */
  readonly [result]: T;
}

/**
 * Iterates over the updates of a replay, once. It reads the replay bit by bit, so stopping early
 * saves time.
 */
export interface Playback<T> extends IterableIterator<T, undefined, undefined> {
  /** Counts of what was read so far. At the end this shows whether anything had to be skipped. */
  readonly stats: Stats;
  return(): IteratorReturnResult<undefined>;
}

/** Any update. `kind` says which. */
export type AnyUpdate =
  | ActorOpened
  | ActorClosed
  | ExternalData
  | UnknownObject
  | UnknownCall
  | CleanUpdate
  | FortniteUpdate;

/** A reference to another object. Fields with one are `null` if the server sent that there is none. */
export interface ObjectRef {
  /** Network id. If the object is an actor, its updates have this id as `actor`. */
  id: number;
  /** Known for parts of the game, such as items, but usually not for objects that were created in the match. */
  name: string | null;
}

export interface Movement {
  location: Vector;
  rotation: Rotator;
  /** Centimetres per second. */
  velocity: Vector;
  angularVelocity: Vector | null;
  acceleration: Vector | null;
}

/** An element of an array. */
export interface ArrayItem {
  id: number;
  /** Like in `ObjectUpdate`. */
  unknown: Record<string, Uint8Array>;
}

/** What all updates have. */
export interface UpdateBase<Kind extends string = string> {
  kind: Kind;
  /** Seconds since the start of the recording. */
  time: number;
  /** Network id of the object in the world that this is about. */
  actor: number;
}

/** Properties of an object changed. Fields that were not sent are missing. */
export interface ObjectUpdateBase<Kind extends string = string> extends UpdateBase<Kind> {
  /** Path of the class. This can be a component of the actor, for example an ability system. */
  className: string;
  /**
   * What was sent but has no field here, with the name from Fortnite and the undecoded value.
   *
   * Values start at the first bit. The unused bits of the last byte are zero.
   */
  unknown: Record<string, Uint8Array>;
}

/** The server called a function. Arguments with their default value are not sent, so they are missing. */
export interface FunctionCallBase<Kind extends string = string> extends UpdateBase<Kind> {
  /** Path of the class that has the function. */
  className: string;
  functionName: string;
  /** Arguments that have no field here, like in `ObjectUpdate`. */
  unknown: Record<string, Uint8Array>;
}

/** An update of any object. */
export type ObjectUpdate = Exclude<Extract<AnyUpdate, ObjectUpdateBase>, FunctionCallBase>;
export const ObjectUpdate: UpdateType<ObjectUpdate>;

/** Any function call. */
export type FunctionCall = Extract<AnyUpdate, FunctionCallBase>;
export const FunctionCall: UpdateType<FunctionCall>;

/** An object of any other class. `className` tells which. */
export interface UnknownObject extends ObjectUpdateBase<"UnknownObject"> {}
export const UnknownObject: UpdateType<UnknownObject>;

/** A call of any other function. `functionName` tells which. */
export interface UnknownCall extends FunctionCallBase<"UnknownCall"> {}
export const UnknownCall: UpdateType<UnknownCall>;

/** An actor appeared, either because it was created or because it came close enough to be recorded. */
export interface ActorOpened extends UpdateBase<"ActorOpened"> {
  /** Path of the class, or of the object itself if it is a part of the map. */
  className: string;
  /** The template that the actor was created from. `null` for parts of the map. */
  archetype: ObjectRef | null;
  location?: Vector;
  rotation?: Rotator;
}
export const ActorOpened: UpdateType<ActorOpened>;

/** An actor is gone, or there are no more updates for now. Its id can come back in the second case. */
export interface ActorClosed extends UpdateBase<"ActorClosed"> {
  /** Like in `ActorOpened`. */
  className: string;
  /** After `Dormancy` and `Relevancy` the actor still exists. */
  reason: "Destroyed" | "Dormancy" | "LevelUnloaded" | "Relevancy" | "TearOff" | "Unknown";
}
export const ActorClosed: UpdateType<ActorClosed>;

/** Extra data for an actor. Fortnite has the names of players there, and the movement before version 6.00. */
export interface ExternalData extends UpdateBase<"ExternalData"> {
  data: Uint8Array;
}
export const ExternalData: UpdateType<ExternalData>;

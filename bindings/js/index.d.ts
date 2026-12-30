import type { AnyUpdate, Playback, UpdateType } from "./play.js";

export * from "./play.js";
export * from "./updates.js";

/** The file is not a replay, or it is damaged. */
export class ReplayError extends Error {
  name: "ReplayError";
}

/** A parsed replay. Distances are in centimetres, as in the game. */
export class Replay {
  private constructor();

  /**
   * Reads the header and events, which is fast. The data is copied.
   *
   * @throws {ReplayError} if the data is not a readable replay.
   */
  static parse(data: ArrayBuffer | ArrayBufferView): Promise<Replay>;

  readonly info: ReplayInfo;
  readonly header: Header;
  readonly events: Event[];
  /** True if the file ends in the middle of a chunk. Everything before that was still parsed. */
  readonly isTruncated: boolean;

  /**
   * Decodes the network stream: players, positions, kill feed, damage and storm.
   *
   * This blocks, and every call decodes the stream again, so keep the result. Damaged parts of the
   * stream are skipped and counted in `stats`.
   */
  matchData(): MatchData;

  /**
   * Goes through the network stream and returns every update of the given types, in order. Without
   * types it returns all updates. `FunctionCall` and `ObjectUpdate` stand for all calls and all
   * updates of objects. `fortnite-replay/classes` has more types.
   *
   * The replay is read while iterating. Every call starts from the beginning.
   */
  play(): Playback<AnyUpdate>;
  play<T extends readonly UpdateType<AnyUpdate>[]>(
    ...types: T
  ): Playback<T[number] extends UpdateType<infer U> ? U : never>;
}

export interface Vector {
  x: number;
  y: number;
  z: number;
}

/** Rotation in degrees. */
export interface Rotator {
  pitch: number;
  yaw: number;
  roll: number;
}

export interface Quat {
  x: number;
  y: number;
  z: number;
  w: number;
}

export interface Transform {
  rotation: Quat;
  translation: Vector;
  scale: Vector;
}

export interface CustomVersion {
  guid: Uint8Array;
  version: number;
}

/** The unencrypted block at the start of the file. */
export interface ReplayInfo {
  fileVersion: number;
  customVersions: CustomVersion[];
  /** Match length. Server replays that were never finalised contain a placeholder. */
  lengthMs: number;
  networkVersion: number;
  changelist: number;
  friendlyName: string;
  /** True if the recording was still running when the file was written. */
  isLive: boolean;
  /** Recording time as raw .NET-style ticks (100 ns since 0001-01-01), local time. */
  timestampTicks: bigint | null;
  /** Recording time as seconds relative to the Unix epoch, ignoring the time zone. */
  timestampUnix: number | null;
  isCompressed: boolean;
  isEncrypted: boolean;
}

export interface RecordingMetadata {
  minRecordHz: number;
  maxRecordHz: number;
  frameLimitMs: number;
  checkpointLimitMs: number;
  platform: string;
  buildConfig: number;
  buildTarget: number;
}

/** Which build recorded the replay, and how. */
export interface Header {
  networkVersion: number;
  customVersions: CustomVersion[];
  networkChecksum: number;
  engineNetworkVersion: number;
  gameNetworkProtocolVersion: number;
  guid: Uint8Array | null;
  engineMajor: number;
  engineMinor: number;
  enginePatch: number;
  changelist: number;
  /** Build branch, such as `++Fortnite+Release-33.11`. */
  branch: string;
  /** Fortnite version from the branch name, such as `[33, 11]`. */
  gameVersion: [major: number, minor: number] | null;
  packageVersions: [ue4: number, ue5: number, licensee: number] | null;
  /** Levels and the time in milliseconds at which each became active. */
  levels: [name: string, timeMs: number][];
  flags: number;
  gameSpecificData: string[];
  recording: RecordingMetadata | null;
  /** Bytes after the last known field. Not zero if a newer version added something. */
  unreadBytes: number;
}

/** A timestamped event, stored outside of the network stream. `type` says what `data` contains. */
export type Event = EventBase & EventData;

export interface EventBase {
  id: string;
  group: string;
  metadata: string;
  startMs: number;
  endMs: number;
  version: number | null;
}

export type EventData =
  | { type: "Elimination"; data: Elimination }
  | { type: "MatchStats"; data: MatchStats }
  | { type: "TeamStats"; data: TeamStats }
  /** The storm moved on to a new safe zone. */
  | { type: "ZoneUpdate"; data: ZoneUpdate }
  /** Periodic position samples of characters, mostly found in server replays. */
  | { type: "CharacterSamples"; data: CharacterSamples[] }
  /** Positions of notable actors at the start of the match. */
  | { type: "ActorPositions"; data: Vector[] }
  | { type: "PlayerStateEncryptionKey"; data: Uint8Array }
  /** Wall clock time at the start of the replay, in ticks of 100 ns since 0001-01-01. */
  | { type: "Timecode"; data: bigint }
  /** Any other event, decrypted. */
  | { type: "Unknown"; data: Uint8Array };

export interface Elimination {
  eliminated: Participant;
  eliminator: Participant;
  /** Raw weapon category. The meaning of the values has changed between game versions. */
  gunType: number;
  /** True if the player was only knocked down. */
  knocked: boolean;
}

export interface Participant {
  id: PlayerId;
  /** Only recorded in some versions. */
  transform: Transform | null;
}

export type PlayerId =
  /** An account id in newer replays, a display name in old ones. */
  | { type: "Player"; value: string }
  | { type: "NamedBot"; value: string }
  | { type: "Bot"; value: null };

export interface MatchStats {
  /** Hit accuracy from 0 to 1. */
  accuracy: number;
  assists: number;
  eliminations: number;
  weaponDamage: number;
  otherDamage: number;
  revives: number;
  damageTaken: number;
  damageToStructures: number;
  materialsGathered: number;
  materialsUsed: number;
  /** Distance travelled in centimetres. */
  totalTraveled: number;
}

export interface TeamStats {
  position: number;
  totalPlayers: number;
}

export interface ZoneUpdate {
  center: Vector;
  radius: number;
}

export interface CharacterSamples {
  playerId: string;
  samples: CharacterSample[];
}

export interface CharacterSample {
  position: Vector;
  /** Raw movement state. The individual values are not documented anywhere. */
  movement: number;
  /** Seconds since the start of the replay. */
  timeS: number;
}

export interface MatchData {
  sessionId: string | null;
  teamSize: number | null;
  players: Player[];
  /** Index into `players` of the player who recorded the replay. */
  recordedBy: number | null;
  killFeed: KillFeedEntry[];
  damage: Damage[];
  safeZones: SafeZone[];
  /** How much of the network stream could be read. */
  stats: Stats;
  /**
   * Fields without the expected type, as `class.field`. If this is not empty, the format has
   * probably changed in a newer version.
   */
  unreadable: string[];
}

export interface Player {
  netGuid: number;
  /** Epic account id. Missing for bots and in some anonymised replays. */
  accountId: string | null;
  botId: string | null;
  name: string | null;
  isBot: boolean;
  /** Platform code such as `WIN` or `PSN`. */
  platform: string | null;
  level: number | null;
  team: number | null;
  placement: number | null;
  kills: number;
  teamKills: number;
  /** Object name of the character (skin) definition. */
  character: string | null;
  positions: Position[];
}

export interface Position {
  /** Seconds since the start of the recording. */
  time: number;
  location: Vector;
  rotation: Rotator;
  /** Centimetres per second. */
  velocity: Vector;
}

export interface KillFeedEntry {
  /** Seconds since the start of the recording. */
  time: number;
  /** `Revived` means brought back from being downed or eliminated. */
  kind: "Downed" | "Eliminated" | "Revived";
  /** Index into `MatchData.players`. */
  player: number;
  /** Index of the player responsible, if any. Can be the player themself. */
  by: number | null;
  /** Raw `EDeathCause`. The meaning of the values has changed between game versions. */
  cause: number | null;
  distance: number | null;
  location: Vector | null;
  /** Gameplay tags describing the weapon and circumstances. */
  tags: string[];
}

/** A hit by a player. */
export interface Damage {
  time: number;
  /** Index into `MatchData.players`. */
  by: number;
  /** Index of the player who was hit. `null` for structures and other objects. */
  target: number | null;
  location: Vector;
  amount: number;
  isFatal: boolean;
  isCritical: boolean;
  /** True if the damage went to the shield. */
  isShield: boolean;
}

/** The state of the storm at some point. */
export interface SafeZone {
  time: number;
  /** Current radius. */
  radius: number;
  nextRadius: number;
  nextCenter: Vector;
  /** Game time at which the zone starts to shrink. Not relative to the recording. */
  shrinkStart: number;
  shrinkEnd: number;
}

/** Counts of what was processed and what had to be skipped. */
export interface Stats {
  frames: number;
  packets: number;
  bunches: number;
  updates: number;
  properties: number;
  functionCalls: number;
  failedChunks: number;
  failedPackets: number;
  failedBunches: number;
  orphanedBunches: number;
  unknownObjects: number;
}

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

  /** The block at the start of the file. */
  readonly info: ReplayInfo;
  /** Which build recorded the replay, and how. */
  readonly header: Header;
  /** Events from outside of the network stream, in file order. */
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

/** A position, direction or velocity. */
export interface Vector {
  x: number;
  y: number;
  z: number;
}

/** Rotation in degrees. */
export interface Rotator {
  /** Up and down. */
  pitch: number;
  /** Around the vertical axis. */
  yaw: number;
  /** Tilt to the side. */
  roll: number;
}

/** A rotation as a quaternion. */
export interface Quat {
  x: number;
  y: number;
  z: number;
  w: number;
}

/** Where an object is, how it is rotated and its size. */
export interface Transform {
  /** Rotation of the object. */
  rotation: Quat;
  /** Position of the object. */
  translation: Vector;
  /** Size of the object, as a factor per axis. */
  scale: Vector;
}

/** Which version of a named subsystem wrote the file. */
export interface CustomVersion {
  /** Identifies the subsystem. */
  guid: Uint8Array;
  /** Its version. */
  version: number;
}

/** The unencrypted block at the start of the file. */
export interface ReplayInfo {
  /** Version of the outer file format. */
  fileVersion: number;
  /** Versions of single subsystems. Empty in files from before they were added. */
  customVersions: CustomVersion[];
  /** Match length. Server replays that were never finalised contain a placeholder. */
  lengthMs: number;
  /** Version of the format of the network stream. */
  networkVersion: number;
  /** Number of the source revision that the game was built from. */
  changelist: number;
  /** Name of the replay. */
  friendlyName: string;
  /** True if the recording was still running when the file was written. */
  isLive: boolean;
  /** Recording time as raw .NET-style ticks (100 ns since 0001-01-01), local time. */
  timestampTicks: bigint | null;
  /** Recording time as seconds relative to the Unix epoch, ignoring the time zone. */
  timestampUnix: number | null;
  /** True if the network stream is compressed. */
  isCompressed: boolean;
  /** True if the events and the network stream are encrypted. They are decrypted automatically. */
  isEncrypted: boolean;
}

/** Settings with which the replay was recorded. */
export interface RecordingMetadata {
  /** Lowest number of recorded frames per second. */
  minRecordHz: number;
  /** Highest number of recorded frames per second. */
  maxRecordHz: number;
  /** Time limit for recording a frame, in milliseconds. -1 in some replays. */
  frameLimitMs: number;
  /** Time limit per frame for recording a checkpoint, in milliseconds. -1 in some replays. */
  checkpointLimitMs: number;
  /** Platform that recorded the replay. */
  platform: string;
  /** Raw value of the engine's build configuration. */
  buildConfig: number;
  /** Raw value of the engine's build target type. */
  buildTarget: number;
}

/** Which build recorded the replay, and how. */
export interface Header {
  /** Version of the format of the network stream. */
  networkVersion: number;
  /** Versions of single subsystems. Empty in replays from before they were added. */
  customVersions: CustomVersion[];
  /** Checksum with which the engine compares network versions. */
  networkChecksum: number;
  /** Version of the engine's network protocol. Most layouts in the network stream depend on it. */
  engineNetworkVersion: number;
  /** Version of the game's own network protocol. 0 in all replays seen so far. */
  gameNetworkProtocolVersion: number;
  /** Id of the replay. Missing in old versions. */
  guid: Uint8Array | null;
  /** Major version of the Unreal Engine. 0 in old versions, which do not record it. */
  engineMajor: number;
  /** Minor version of the Unreal Engine. */
  engineMinor: number;
  /** Patch version of the Unreal Engine. */
  enginePatch: number;
  /** Number of the source revision that the game was built from. */
  changelist: number;
  /** Build branch, such as `++Fortnite+Release-33.11`. */
  branch: string;
  /** Fortnite version from the branch name, such as `[33, 11]`. */
  gameVersion: [major: number, minor: number] | null;
  /** Object versions. */
  packageVersions: [ue4: number, ue5: number, licensee: number] | null;
  /** Levels and the time in milliseconds at which each became active. */
  levels: [name: string, timeMs: number][];
  /** Bits that say how the replay was recorded. */
  flags: number;
  /** Text that the game added to the header. */
  gameSpecificData: string[];
  /** Settings of the recording. Missing in old versions. */
  recording: RecordingMetadata | null;
  /** Bytes after the last known field. Not zero if a newer version added something. */
  unreadBytes: number;
}

/** A timestamped event, stored outside of the network stream. `type` says what `data` contains. */
export type Event = EventBase & EventData;

/** What all events have. */
export interface EventBase {
  /** Name of the event. Unique within the replay. */
  id: string;
  /** Kind of the event, such as `playerElim`. */
  group: string;
  /** More about the kind of the event, such as `AthenaMatchStats`. Depends on the group. */
  metadata: string;
  /** Start in milliseconds since the start of the recording. */
  startMs: number;
  /** End in milliseconds since the start of the recording. */
  endMs: number;
  /**
   * The first number of the payload, which is the version of its layout in all known events
   * except `PlayerStateEncryptionKey`.
   */
  version: number | null;
}

/** The kind of an event, with its content. */
export type EventData =
  /** A player was knocked down or eliminated. */
  | { type: "Elimination"; data: Elimination }
  /** What the recording player did in the match. */
  | { type: "MatchStats"; data: MatchStats }
  /** How the team of the recording player finished. */
  | { type: "TeamStats"; data: TeamStats }
  /** The storm moved on to a new safe zone. */
  | { type: "ZoneUpdate"; data: ZoneUpdate }
  /** Periodic position samples of characters, mostly found in server replays. */
  | { type: "CharacterSamples"; data: CharacterSamples[] }
  /** Positions of notable actors at the start of the match. */
  | { type: "ActorPositions"; data: Vector[] }
  /** Key for the parts of the network stream that stay encrypted until the replay is finished. */
  | { type: "PlayerStateEncryptionKey"; data: Uint8Array }
  /** Wall clock time at the start of the replay, in ticks of 100 ns since 0001-01-01. */
  | { type: "Timecode"; data: bigint }
  /** Any other event, decrypted. */
  | { type: "Unknown"; data: Uint8Array };

/** A player was knocked down or eliminated. */
export interface Elimination {
  /** The player who was hit. */
  eliminated: Participant;
  /** The player who did it. */
  eliminator: Participant;
  /** Raw weapon category. The meaning of the values has changed between game versions. */
  gunType: number;
  /** True if the player was only knocked down. */
  knocked: boolean;
}

/** A player in an elimination. */
export interface Participant {
  /** Who it was. */
  id: PlayerId;
  /** Only recorded in some versions. */
  transform: Transform | null;
}

/** Identifies a player in an event. */
export type PlayerId =
  /** An account id in newer replays, a display name in old ones. */
  | { type: "Player"; value: string }
  /** A bot with a name. */
  | { type: "NamedBot"; value: string }
  /** A bot without a name. */
  | { type: "Bot"; value: null };

/** What the recording player did in the match. */
export interface MatchStats {
  /** Hit accuracy from 0 to 1. */
  accuracy: number;
  /** Number of assists. */
  assists: number;
  /** Number of eliminated players. */
  eliminations: number;
  /** Damage with weapons. */
  weaponDamage: number;
  /** Damage by other means. */
  otherDamage: number;
  /** Number of revived teammates. */
  revives: number;
  /** Damage that the player took. */
  damageTaken: number;
  /** Damage to structures. */
  damageToStructures: number;
  /** Amount of gathered building materials. */
  materialsGathered: number;
  /** Amount of used building materials. */
  materialsUsed: number;
  /** Distance travelled in centimetres. */
  totalTraveled: number;
}

/** How the team of the recording player finished. */
export interface TeamStats {
  /** Placement of the team. */
  position: number;
  /** Number of players in the match. */
  totalPlayers: number;
}

/** A new safe zone. */
export interface ZoneUpdate {
  /** Center of the zone. */
  center: Vector;
  /** Radius in centimetres. */
  radius: number;
}

/** Where a player was over time. */
export interface CharacterSamples {
  /** Id of the player. */
  playerId: string;
  /** The positions, in order of time. */
  samples: CharacterSample[];
}

/** Where a player was at one moment. */
export interface CharacterSample {
  /** Position of the player. */
  position: Vector;
  /** Raw movement state. The individual values are not documented anywhere. */
  movement: number;
  /** Seconds since the start of the replay. */
  timeS: number;
}

/**
 * What happened in the match, as far as the recording player received it. Far away players are
 * missing most of their positions, for example.
 */
export interface MatchData {
  /** Id of the match on the servers of the game. */
  sessionId: string | null;
  /**
   * Team size that the server reports. Missing in most versions, and not always what the
   * teams really have.
   */
  teamSize: number | null;
  /** All players, without spectators. */
  players: Player[];
  /** Index into `players` of the player who recorded the replay. */
  recordedBy: number | null;
  /** Who was knocked down, eliminated and revived, in order. */
  killFeed: KillFeedEntry[];
  /** Hits by players, in order. */
  damage: Damage[];
  /** The state of the storm after every change. */
  safeZones: SafeZone[];
  /** How much of the network stream could be read. */
  stats: Stats;
  /**
   * Fields without the expected type, as `class.field`. If this is not empty, the format has
   * probably changed in a newer version.
   */
  unreadable: string[];
}

/** A player or bot in the match. */
export interface Player {
  /** Network id of the player state actor. */
  netGuid: number;
  /** Epic account id. Missing for bots and in some anonymised replays. */
  accountId: string | null;
  /** Unique id that the match assigned to a bot. */
  botId: string | null;
  /** Display name. */
  name: string | null;
  /** True if this is a bot. */
  isBot: boolean;
  /** Platform code such as `WIN` or `PSN`. */
  platform: string | null;
  /** Season level. */
  level: number | null;
  /** Index of the team. In some replays, many bots share one index. */
  team: number | null;
  /** Final placement. Missing if the replay does not have it. */
  placement: number | null;
  /** Number of eliminations by the player. */
  kills: number;
  /** Number of eliminations by the whole team. Not always set in old versions. */
  teamKills: number;
  /** Object name of the character (skin) definition. */
  character: string | null;
  /** Where the player was, in order of time. */
  positions: Position[];
}

/** Where a player was at one moment. */
export interface Position {
  /** Seconds since the start of the recording. */
  time: number;
  /** Position in the world. */
  location: Vector;
  /** Direction in which the character faces. */
  rotation: Rotator;
  /** Centimetres per second. */
  velocity: Vector;
}

/** A player was knocked down, eliminated or revived. */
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
  /** Distance to the player responsible, in centimetres. */
  distance: number | null;
  /** Where it happened. */
  location: Vector | null;
  /** Gameplay tags describing the weapon and circumstances. */
  tags: string[];
}

/** A hit by a player. */
export interface Damage {
  /** Seconds since the start of the recording. */
  time: number;
  /** Index into `MatchData.players`. */
  by: number;
  /** Index of the player who was hit. `null` for structures and other objects. */
  target: number | null;
  /** Where the hit was. */
  location: Vector;
  /** Amount of damage. */
  amount: number;
  /** True if the game marked the hit as fatal. */
  isFatal: boolean;
  /** True if it was a critical hit. */
  isCritical: boolean;
  /** True if the damage went to the shield. */
  isShield: boolean;
}

/** The state of the storm at some point. */
export interface SafeZone {
  /** Seconds since the start of the recording. */
  time: number;
  /** Current radius. */
  radius: number;
  /** Radius of the next zone in centimetres. */
  nextRadius: number;
  /** Center of the next zone. */
  nextCenter: Vector;
  /** Game time at which the zone starts to shrink. Not relative to the recording. */
  shrinkStart: number;
  /** Game time at which the zone stops shrinking. Not relative to the recording. */
  shrinkEnd: number;
}

/** Counts of what was processed and what had to be skipped. */
export interface Stats {
  /** Frames of the recording. */
  frames: number;
  /** Network packets. */
  packets: number;
  /** Bunches, which are the parts of packets that belong to one actor. */
  bunches: number;
  /** Updates of objects. */
  updates: number;
  /** Properties in all updates and function calls. */
  properties: number;
  /** Function calls by the server. */
  functionCalls: number;
  /** Data chunks that failed to decode or contained an invalid frame. */
  failedChunks: number;
  /** Packets that could not be read to the end. */
  failedPackets: number;
  /** Bunches whose content did not parse. */
  failedBunches: number;
  /** Continuations of bunches whose beginning is missing. */
  orphanedBunches: number;
  /** Content of objects without known fields. Normal for some classes. */
  unknownObjects: number;
}

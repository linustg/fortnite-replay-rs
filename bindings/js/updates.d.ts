// Generated from bindings/play/schema.toml by bindings/generate. Do not edit.
import type { Rotator, Vector } from "./index.js";
import type { ArrayItem, FunctionCallBase, Movement, ObjectRef, ObjectUpdateBase, UpdateType } from "./play.js";

/** An item in an `Inventory`. `id` stays the same while the item is in there. */
export interface InventoryItem extends ArrayItem {
  /** Name of the item, such as `WID_Assault_AutoHigh_Athena_SR_Ore_T03`. */
  definition?: ObjectRef | null;
  count?: number;
  loadedAmmo?: number;
  /** For weapons that do not use shared ammunition. */
  reserveAmmo?: number;
  level?: number;
  durability?: number;
  orderIndex?: number;
  /** Newer versions only. -1 if the item is not in a slot. */
  slotNumber?: number;
  parentInventory?: ObjectRef | null;
  wasGifted?: boolean;
}

/** The part of a player that everyone knows: identity, team, kills and how they died. */
export interface PlayerState extends ObjectUpdateBase<"PlayerState"> {
  /** Epic account id. Empty for bots. */
  uniqueId?: string;
  botId?: string;
  platformId?: string;
  partyOwnerId?: string;
  /** Readable for bots, scrambled for players. The match data has the names of all. */
  playerName?: string;
  /** Number of the player on the server. */
  playerId?: number;
  isBot?: boolean;
  isSpectator?: boolean;
  /** Code such as `WIN` or `PSN`. */
  platform?: string;
  /** Level of the account in the season. */
  level?: number;
  /** Level as displayed to others. */
  seasonLevel?: number;
  team?: ObjectRef | null;
  teamIndex?: number;
  squadId?: number;
  kills?: number;
  teamKills?: number;
  place?: number;
  /** Knocked down but not out. */
  isDowned?: boolean;
  /** Player state of whoever eliminated or downed the player. */
  finisherOrDowner?: ObjectRef | null;
  /** Raw `EDeathCause`. The meaning of the values has changed between game versions. */
  deathCause?: number;
  deathDistance?: number;
  deathLocation?: Vector;
  deathTags?: string[];
  /** Definition of the skin. */
  heroType?: ObjectRef | null;
  rebootCount?: number;
  rebootAvailable?: boolean;
  /** Still in the battle bus. */
  inAircraft?: boolean;
  thankedBusDriver?: boolean;
  hasFinishedLoading?: boolean;
  hasStartedPlaying?: boolean;
  isDisconnected?: boolean;
  isStreamerMode?: boolean;
  isAnonymousMode?: boolean;
  worldLocation?: Vector;
}
export const PlayerState: UpdateType<PlayerState>;

/** The body of a player in the world. */
export interface PlayerPawn extends ObjectUpdateBase<"PlayerPawn"> {
  /** The `PlayerState` whose `actor` has this id belongs to the same player. */
  playerState?: ObjectRef | null;
  movement?: Movement;
  viewRotation?: Rotator;
  /** The `Weapon` in the hands. */
  currentWeapon?: ObjectRef | null;
  controller?: ObjectRef | null;
  /** Definition of the skin. */
  character?: ObjectRef | null;
  backpack?: ObjectRef | null;
  pickaxe?: ObjectRef | null;
  glider?: ObjectRef | null;
  contrail?: ObjectRef | null;
  musicPack?: ObjectRef | null;
  loadingScreen?: ObjectRef | null;
  lastEmote?: ObjectRef | null;
  bannerIcon?: string;
  bannerColor?: string;
  isCrouched?: boolean;
  isJumping?: boolean;
  isSprinting?: boolean;
  isSliding?: boolean;
  /** Aiming down sights. */
  isTargeting?: boolean;
  isEmoting?: boolean;
  isSkydiving?: boolean;
  isParachuteOpen?: boolean;
  /** Knocked down but not out. */
  isDowned?: boolean;
  isDying?: boolean;
  inSafeZone?: boolean;
  inStorm?: boolean;
  isWeaponHolstered?: boolean;
  deathTags?: string[];
  spawnTime?: number;
  lastTransformTime?: number;
}
export const PlayerPawn: UpdateType<PlayerPawn>;

/** What a player carries. Contains only the changes since the update before. */
export interface Inventory extends ObjectUpdateBase<"Inventory"> {
  /** The player controller, or in newer versions the player state or another object. */
  owner?: ObjectRef | null;
  /** The `PlayerPawn` with this inventory. */
  pawn?: ObjectRef | null;
  /** New and changed items. */
  items?: InventoryItem[];
  /** The `id` of every removed item. */
  removedItems?: number[];
}
export const Inventory: UpdateType<Inventory>;

/** An item that lies on the ground, or that flies there or to a player. */
export interface Pickup extends ObjectUpdateBase<"Pickup"> {
  /** Name of the item. */
  definition?: ObjectRef | null;
  count?: number;
  loadedAmmo?: number;
  level?: number;
  durability?: number;
  movement?: Movement;
  finalLocation?: Vector;
  initialLocation?: Vector;
  restLocation?: Vector;
  /** The `PlayerPawn` that picks it up. */
  target?: ObjectRef | null;
  itemOwner?: ObjectRef | null;
  droppedBy?: ObjectRef | null;
  /** Another `Pickup` that this one is added to. */
  combineTarget?: ObjectRef | null;
  flyTime?: number;
  isPickedUp?: boolean;
  isFromContainer?: boolean;
  tossState?: number;
}
export const Pickup: UpdateType<Pickup>;

/** A vehicle that players can drive. */
export interface Vehicle extends ObjectUpdateBase<"Vehicle"> {
  movement?: Movement;
  maxFuel?: number;
  fuelPerSecondDriving?: number;
  fuelPerSecondBoosting?: number;
}
export const Vehicle: UpdateType<Vehicle>;

/** A wall, floor, stair or roof that a player built. `class_name` tells the material and shape. */
export interface BuildingPiece extends ObjectUpdateBase<"BuildingPiece"> {
  health?: number;
  maxHealth?: number;
  teamIndex?: number;
  editingPlayer?: ObjectRef | null;
  isPlayerPlaced?: boolean;
  isInitiallyBuilding?: boolean;
  isUnderConstruction?: boolean;
  isDestroyed?: boolean;
  isInstantDeath?: boolean;
  isDoorOpen?: boolean;
  isMirrored?: boolean;
}
export const BuildingPiece: UpdateType<BuildingPiece>;

/** A chest, ammo box or safe. */
export interface Container extends ObjectUpdateBase<"Container"> {
  isSearched?: boolean;
  /** The `PlayerPawn` that opens it. */
  searchingPawn?: ObjectRef | null;
  lootTier?: number;
  isDestroyed?: boolean;
}
export const Container: UpdateType<Container>;

/** A supply drop or llama. */
export interface SupplyDrop extends ObjectUpdateBase<"SupplyDrop"> {
  landingLocation?: Vector;
  finalLocation?: Vector;
  isOpened?: boolean;
  isLooted?: boolean;
  isBalloonPopped?: boolean;
  isDestroyed?: boolean;
}
export const SupplyDrop: UpdateType<SupplyDrop>;

/** The battle bus. Times are in seconds of the server, which are not relative to the recording. */
export interface BattleBus extends ObjectUpdateBase<"BattleBus"> {
  startLocation?: Vector;
  startRotation?: Rotator;
  /** Centimetres per second. */
  speed?: number;
  startTime?: number;
  endTime?: number;
  dropStartTime?: number;
  dropEndTime?: number;
  serverTime?: number;
}
export const BattleBus: UpdateType<BattleBus>;

/** The state of the match. */
export interface GameState extends ObjectUpdateBase<"GameState"> {
  sessionId?: string;
  matchState?: string;
  phase?: number;
  safeZonePhase?: number;
  playersLeft?: number;
  teamsLeft?: number;
  botsLeft?: number;
  teamSize?: number;
  teamCount?: number;
  winningTeam?: number;
  winningPlayer?: ObjectRef | null;
  /** The `PlayerState` of the player who recorded the replay. */
  recorder?: ObjectRef | null;
  /** The `Storm`. */
  storm?: ObjectRef | null;
  aircraftStartTime?: number;
  safeZonesStartTime?: number;
  endGameStartTime?: number;
  /** Seconds on the clock of the server. */
  serverTime?: number;
}
export const GameState: UpdateType<GameState>;

/** The storm. Times are in seconds of the server, which are not relative to the recording. */
export interface Storm extends ObjectUpdateBase<"Storm"> {
  radius?: number;
  damage?: number;
  phase?: number;
  phaseCount?: number;
  previousRadius?: number;
  previousCenter?: Vector;
  lastRadius?: number;
  lastCenter?: Vector;
  nextRadius?: number;
  nextCenter?: Vector;
  nextNextRadius?: number;
  nextNextCenter?: Vector;
  shrinkStartTime?: number;
  shrinkEndTime?: number;
}
export const Storm: UpdateType<Storm>;

/** A rocket, grenade, thrown item or similar. Most bullets are not sent as objects. */
export interface Projectile extends ObjectUpdateBase<"Projectile"> {
  movement?: Movement;
  owner?: ObjectRef | null;
  /** The `PlayerPawn` that fired it. */
  instigator?: ObjectRef | null;
  teamIndex?: number;
  gravityScale?: number;
  maxSpeed?: number;
  hitLocation?: Vector;
  hasExploded?: boolean;
  isBeingKilled?: boolean;
}
export const Projectile: UpdateType<Projectile>;

/** A weapon or another item in the hands of a player, such as a pickaxe or bandages. */
export interface Weapon extends ObjectUpdateBase<"Weapon"> {
  /** Name of the item, such as `WID_Assault_AutoHigh_Athena_SR_Ore_T03`. */
  definition?: ObjectRef | null;
  /** The `PlayerPawn` that has it. */
  owner?: ObjectRef | null;
  instigator?: ObjectRef | null;
  level?: number;
  /** Loaded ammunition. */
  ammo?: number;
  /** For weapons that do not use shared ammunition. */
  reserveAmmo?: number;
  /** In seconds of the server. */
  lastFireTime?: number;
  isEquipping?: boolean;
  isReloading?: boolean;
  isCharging?: boolean;
  isHidden?: boolean;
}
export const Weapon: UpdateType<Weapon>;

/** Someone was hit. `actor` is the `PlayerPawn` that caused the damage. */
export interface DamageCue extends FunctionCallBase<"DamageCue"> {
  /** The `PlayerPawn` or object that was hit. */
  hitActor?: ObjectRef | null;
  /** A building or object that was hit as well. */
  otherHitActor?: ObjectRef | null;
  /** The `Weapon`. */
  weapon?: ObjectRef | null;
  location?: Vector;
  damage?: number;
  bone?: string;
  isFatal?: boolean;
  isCritical?: boolean;
  /** The damage went to the shield. */
  isShield?: boolean;
  isShieldDestroyed?: boolean;
  isShieldApplied?: boolean;
  isBallistic?: boolean;
  isBeam?: boolean;
  /** Aimed down sights. */
  isTargeting?: boolean;
  /** That building or object was destroyed. */
  isOtherFatal?: boolean;
  isOtherCritical?: boolean;
}
export const DamageCue: UpdateType<DamageCue>;

/** An effect on an actor, such as the sound and look of healing. `function_name` tells whether it starts, runs or happens once. */
export interface GameplayCue extends FunctionCallBase<"GameplayCue"> {
  cue?: string;
  /** Definition of the gameplay effect that caused it. */
  effect?: ObjectRef | null;
  level?: number;
  abilityLevel?: number;
  sourceTags?: string[];
  targetTags?: string[];
}
export const GameplayCue: UpdateType<GameplayCue>;

/** A `Weapon` is reloaded. */
export interface WeaponReload extends FunctionCallBase<"WeaponReload"> {
  /** Seconds. */
  reloadTime?: number;
  reloadType?: number;
}
export const WeaponReload: UpdateType<WeaponReload>;

/** Any type in this file. */
export type CleanUpdate =
  | PlayerState
  | PlayerPawn
  | Inventory
  | Pickup
  | Vehicle
  | BuildingPiece
  | Container
  | SupplyDrop
  | BattleBus
  | GameState
  | Storm
  | Projectile
  | Weapon
  | DamageCue
  | GameplayCue
  | WeaponReload;

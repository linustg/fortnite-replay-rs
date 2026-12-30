// Generated from bindings/play/schema.toml by bindings/generate. Do not edit.
import type { Rotator, Vector } from "./index.js";
import type { FunctionCallBase, ObjectRef, ObjectUpdateBase, UpdateType } from "./play.js";

export interface AbilitySystemComponent extends ObjectUpdateBase<"AbilitySystemComponent"> {
  AvatarActor?: ObjectRef | null;
  OwnerActor?: ObjectRef | null;
}
export const AbilitySystemComponent: UpdateType<AbilitySystemComponent>;

export interface AbilityTask_ApplyRootMotionConstantForce extends ObjectUpdateBase<"AbilityTask_ApplyRootMotionConstantForce"> {
  Duration?: number;
  Strength?: number;
  duration?: number;
  ForceName?: string;
  WorldDirection?: Vector;
}
export const AbilityTask_ApplyRootMotionConstantForce: UpdateType<AbilityTask_ApplyRootMotionConstantForce>;

export interface AbilityTask_ApplyRootMotionMoveToForce extends ObjectUpdateBase<"AbilityTask_ApplyRootMotionMoveToForce"> {
  duration?: number;
  ForceName?: string;
  PathOffsetCurve?: ObjectRef | null;
  FinishSetVelocity?: Vector;
  StartLocation?: Vector;
  TargetLocation?: Vector;
}
export const AbilityTask_ApplyRootMotionMoveToForce: UpdateType<AbilityTask_ApplyRootMotionMoveToForce>;

export interface BuildingFoundation3x3 extends ObjectUpdateBase<"BuildingFoundation3x3"> {
  bFoundationEnabled?: boolean;
  ReplicatedMIC?: ObjectRef | null;
  Translation?: Vector;
}
export const BuildingFoundation3x3: UpdateType<BuildingFoundation3x3>;

export interface BuildingFoundation5x5 extends ObjectUpdateBase<"BuildingFoundation5x5"> {
  bFoundationEnabled?: boolean;
  Translation?: Vector;
}
export const BuildingFoundation5x5: UpdateType<BuildingFoundation5x5>;

export interface ElectroBatAttributeSet extends ObjectUpdateBase<"ElectroBatAttributeSet"> {
  BaseValue?: number;
  CurrentValue?: number;
  UnclampedBaseValue?: number;
  UnclampedCurrentValue?: number;
}
export const ElectroBatAttributeSet: UpdateType<ElectroBatAttributeSet>;

export interface EspressoGameplayAttributeSet extends ObjectUpdateBase<"EspressoGameplayAttributeSet"> {
  BaseValue?: number;
  CurrentValue?: number;
  UnclampedBaseValue?: number;
  UnclampedCurrentValue?: number;
}
export const EspressoGameplayAttributeSet: UpdateType<EspressoGameplayAttributeSet>;

export interface ExtractionAttributeSet extends ObjectUpdateBase<"ExtractionAttributeSet"> {
  BaseValue?: number;
  CurrentValue?: number;
  UnclampedBaseValue?: number;
  UnclampedCurrentValue?: number;
}
export const ExtractionAttributeSet: UpdateType<ExtractionAttributeSet>;

export interface FortBroadcastRemoteClientInfo extends ObjectUpdateBase<"FortBroadcastRemoteClientInfo"> {
  bRemoteCanDBNORevive?: boolean;
  bRemoteIsFullScreenMapActive?: boolean;
  bRemoteIsInteracting?: boolean;
  bRemoteIsInventoryActive?: boolean;
  RemoteRespawnTime?: number;
  HitCount?: number;
  RemoteBuildingClockwiseRotationCounter?: number;
  Owner?: ObjectRef | null;
  ParentObject?: ObjectRef | null;
  RemoteBuildableClass?: ObjectRef | null;
  RemoteEditActor?: ObjectRef | null;
}
export const FortBroadcastRemoteClientInfo: UpdateType<FortBroadcastRemoteClientInfo>;

export interface FortBroadcastSpectatorInfo extends ObjectUpdateBase<"FortBroadcastSpectatorInfo"> {
  TotalNumPlayers?: number;
  TotalNumTeams?: number;
}
export const FortBroadcastSpectatorInfo: UpdateType<FortBroadcastSpectatorInfo>;

export interface FortBuildingActorSet extends ObjectUpdateBase<"FortBuildingActorSet"> {
  bIsClamped?: boolean;
  Maximum?: number;
}
export const FortBuildingActorSet: UpdateType<FortBuildingActorSet>;

export interface FortCurieComponent extends ObjectUpdateBase<"FortCurieComponent"> {
  LastFireFXRelatedStateTime?: number;
}
export const FortCurieComponent: UpdateType<FortCurieComponent>;

export interface FortCurieGrassFireReplicator extends ObjectUpdateBase<"FortCurieGrassFireReplicator"> {
  GrassGridCellSize?: Vector;
  GrassGridOrigin?: Vector;
}
export const FortCurieGrassFireReplicator: UpdateType<FortCurieGrassFireReplicator>;

export interface FortHealthSet extends ObjectUpdateBase<"FortHealthSet"> {
  bIsBaseClamped?: boolean;
  bIsClamped?: boolean;
  bIsCurrentClamped?: boolean;
}
export const FortHealthSet: UpdateType<FortHealthSet>;

export interface FortHotfixBlockingVolume extends ObjectUpdateBase<"FortHotfixBlockingVolume"> {
  ReplicatedExtent?: Vector;
}
export const FortHotfixBlockingVolume: UpdateType<FortHotfixBlockingVolume>;

export interface FortItemWrapOverrideComponent extends ObjectUpdateBase<"FortItemWrapOverrideComponent"> {
  bReplicates?: boolean;
}
export const FortItemWrapOverrideComponent: UpdateType<FortItemWrapOverrideComponent>;

export interface FortMiniMapComponent_AutoPump extends ObjectUpdateBase<"FortMiniMapComponent_AutoPump"> {
  bIsActive?: boolean;
  CachedMapViewableDistance?: number;
  CachedMiniMapViewableDistance?: number;
}
export const FortMiniMapComponent_AutoPump: UpdateType<FortMiniMapComponent_AutoPump>;

export interface FortPawnComponent_AIPatrol extends ObjectUpdateBase<"FortPawnComponent_AIPatrol"> {
  bIsPatrolling?: boolean;
}
export const FortPawnComponent_AIPatrol: UpdateType<FortPawnComponent_AIPatrol>;

export interface FortPlayerPetRepState extends ObjectUpdateBase<"FortPlayerPetRepState"> {
  GameTimeEnd?: number;
  AttachComponent?: ObjectRef | null;
  AttachParent?: ObjectRef | null;
  LookAtTarget?: ObjectRef | null;
  Owner?: ObjectRef | null;
  PetItemDef?: ObjectRef | null;
  Stimuli?: ObjectRef | null;
}
export const FortPlayerPetRepState: UpdateType<FortPlayerPetRepState>;

export interface FortPlayspace extends ObjectUpdateBase<"FortPlayspace"> {
  bIsInitialized?: boolean;
  MatchStartTime?: number;
}
export const FortPlayspace: UpdateType<FortPlayspace>;

export interface FortPoiManager extends ObjectUpdateBase<"FortPoiManager"> {
  GridCountX?: number;
  GridCountY?: number;
  PoiTagContainerTableSize?: number;
}
export const FortPoiManager: UpdateType<FortPoiManager>;

export interface FortRootItemizationInventory extends ObjectUpdateBase<"FortRootItemizationInventory"> {
  InventoryReplicator?: ObjectRef | null;
  Owner?: ObjectRef | null;
  ReplayPawn?: ObjectRef | null;
}
export const FortRootItemizationInventory: UpdateType<FortRootItemizationInventory>;

export interface FortSafeZoneIndicatorFuture extends ObjectUpdateBase<"FortSafeZoneIndicatorFuture"> {
  NextNextRadius?: number;
}
export const FortSafeZoneIndicatorFuture: UpdateType<FortSafeZoneIndicatorFuture>;

export interface FortVehicleAimingWeaponComp extends ObjectUpdateBase<"FortVehicleAimingWeaponComp"> {
  bWeaponEquipped?: boolean;
}
export const FortVehicleAimingWeaponComp: UpdateType<FortVehicleAimingWeaponComp>;

export interface FortWorldSettings extends ObjectUpdateBase<"FortWorldSettings"> {
  TimeDilation?: number;
  WorldGravityZ?: number;
}
export const FortWorldSettings: UpdateType<FortWorldSettings>;

export interface InventoryReplicator extends ObjectUpdateBase<"InventoryReplicator"> {
  Owner?: ObjectRef | null;
  RootInventory?: ObjectRef | null;
}
export const InventoryReplicator: UpdateType<InventoryReplicator>;

export interface PlayspaceManagerComponent extends ObjectUpdateBase<"PlayspaceManagerComponent"> {
  bIsActive?: boolean;
  RootPlayspace?: ObjectRef | null;
}
export const PlayspaceManagerComponent: UpdateType<PlayspaceManagerComponent>;

export interface WorldPartitionDestructibleHLODComponent extends ObjectUpdateBase<"WorldPartitionDestructibleHLODComponent"> {
  bVisible?: boolean;
  RelativeLocation?: Vector;
}
export const WorldPartitionDestructibleHLODComponent: UpdateType<WorldPartitionDestructibleHLODComponent>;

export interface Athena_GamePhaseLogic_C extends ObjectUpdateBase<"Athena_GamePhaseLogic_C"> {
  bAircraftIsLocked?: boolean;
  AircraftStartTime?: number;
  SafeZonesStartTime?: number;
  ThresholdCeiling?: number;
  ThresholdFloor?: number;
  WarmupCountdownEndTime?: number;
  WarmupCountdownStartTime?: number;
  SafeZoneIndicator?: ObjectRef | null;
}
export const Athena_GamePhaseLogic_C: UpdateType<Athena_GamePhaseLogic_C>;

export interface B_Athena_BuriedChest_Chest_C extends ObjectUpdateBase<"B_Athena_BuriedChest_Chest_C"> {
  bAlreadySearched?: boolean;
  bCanBeDamaged?: boolean;
  bDestroyOnPlayerBuildingPlacement?: boolean;
  ReplicatedLootTier?: number;
  SearchAnimationCount?: number;
  TimesDug?: number;
  SearchingPawn?: ObjectRef | null;
  ChestCurrentRot?: Rotator;
  ChestCurrentLoc?: Vector;
}
export const B_Athena_BuriedChest_Chest_C: UpdateType<B_Athena_BuriedChest_Chest_C>;

export interface B_Athena_FloppingRabbit_Wire_C extends ObjectUpdateBase<"B_Athena_FloppingRabbit_Wire_C"> {
  Instigator?: ObjectRef | null;
  Owner?: ObjectRef | null;
  PlayerPawn?: ObjectRef | null;
  Projectile?: ObjectRef | null;
  Weapon?: ObjectRef | null;
}
export const B_Athena_FloppingRabbit_Wire_C: UpdateType<B_Athena_FloppingRabbit_Wire_C>;

export interface B_Athena_Glider_Generic_Build_A_Brella_C extends ObjectUpdateBase<"B_Athena_Glider_Generic_Build_A_Brella_C"> {
  AttachSocket?: string;
  AttachComponent?: ObjectRef | null;
  ParachuteItemDef?: ObjectRef | null;
}
export const B_Athena_Glider_Generic_Build_A_Brella_C: UpdateType<B_Athena_Glider_Generic_Build_A_Brella_C>;

export interface B_Athena_Glider_Generic_C extends ObjectUpdateBase<"B_Athena_Glider_Generic_C"> {
  bHidden?: boolean;
  AttachSocket?: string;
  AttachComponent?: ObjectRef | null;
  AttachParent?: ObjectRef | null;
  ParachuteItemDef?: ObjectRef | null;
  PlayerPawn?: ObjectRef | null;
}
export const B_Athena_Glider_Generic_C: UpdateType<B_Athena_Glider_Generic_C>;

export interface B_Athena_Glider_Generic_Embers_C extends ObjectUpdateBase<"B_Athena_Glider_Generic_Embers_C"> {
  AttachSocket?: string;
  AttachComponent?: ObjectRef | null;
  ParachuteItemDef?: ObjectRef | null;
}
export const B_Athena_Glider_Generic_Embers_C: UpdateType<B_Athena_Glider_Generic_Embers_C>;

export interface B_Athena_Glider_Generic_Legacy_C extends ObjectUpdateBase<"B_Athena_Glider_Generic_Legacy_C"> {
  AttachSocket?: string;
  AttachComponent?: ObjectRef | null;
  ParachuteItemDef?: ObjectRef | null;
}
export const B_Athena_Glider_Generic_Legacy_C: UpdateType<B_Athena_Glider_Generic_Legacy_C>;

export interface B_Athena_Glider_Generic_Legacy_Umbrella_S11_C extends ObjectUpdateBase<"B_Athena_Glider_Generic_Legacy_Umbrella_S11_C"> {
  AttachSocket?: string;
  AttachComponent?: ObjectRef | null;
  ParachuteItemDef?: ObjectRef | null;
}
export const B_Athena_Glider_Generic_Legacy_Umbrella_S11_C: UpdateType<B_Athena_Glider_Generic_Legacy_Umbrella_S11_C>;

export interface B_Athena_Glider_Generic_Legacy_Umbrella_Storm_C extends ObjectUpdateBase<"B_Athena_Glider_Generic_Legacy_Umbrella_Storm_C"> {
  AttachSocket?: string;
  AttachComponent?: ObjectRef | null;
  ParachuteItemDef?: ObjectRef | null;
}
export const B_Athena_Glider_Generic_Legacy_Umbrella_Storm_C: UpdateType<B_Athena_Glider_Generic_Legacy_Umbrella_Storm_C>;

export interface B_Athena_Glider_Generic_Mainframe_C extends ObjectUpdateBase<"B_Athena_Glider_Generic_Mainframe_C"> {
  AttachSocket?: string;
  AttachComponent?: ObjectRef | null;
  ParachuteItemDef?: ObjectRef | null;
}
export const B_Athena_Glider_Generic_Mainframe_C: UpdateType<B_Athena_Glider_Generic_Mainframe_C>;

export interface B_Athena_Glider_Generic_Umbrella_C extends ObjectUpdateBase<"B_Athena_Glider_Generic_Umbrella_C"> {
  AttachSocket?: string;
  AttachComponent?: ObjectRef | null;
  AttachParent?: ObjectRef | null;
  ParachuteItemDef?: ObjectRef | null;
  PlayerPawn?: ObjectRef | null;
}
export const B_Athena_Glider_Generic_Umbrella_C: UpdateType<B_Athena_Glider_Generic_Umbrella_C>;

export interface B_Athena_Glider_TowerSentinel_Female_C extends ObjectUpdateBase<"B_Athena_Glider_TowerSentinel_Female_C"> {
  AttachSocket?: string;
  AttachComponent?: ObjectRef | null;
  ParachuteItemDef?: ObjectRef | null;
}
export const B_Athena_Glider_TowerSentinel_Female_C: UpdateType<B_Athena_Glider_TowerSentinel_Female_C>;

export interface B_Athena_HappyGhost_Wire_C extends ObjectUpdateBase<"B_Athena_HappyGhost_Wire_C"> {
  Instigator?: ObjectRef | null;
  Owner?: ObjectRef | null;
  PlayerPawn?: ObjectRef | null;
  Projectile?: ObjectRef | null;
  Weapon?: ObjectRef | null;
  HitNormal?: Vector;
}
export const B_Athena_HappyGhost_Wire_C: UpdateType<B_Athena_HappyGhost_Wire_C>;

export interface B_Athena_Zipline_Ascender_C extends ObjectUpdateBase<"B_Athena_Zipline_Ascender_C"> {
  bDestroyed?: boolean;
  bInstantDeath?: boolean;
  PawnUsingHandle?: ObjectRef | null;
}
export const B_Athena_Zipline_Ascender_C: UpdateType<B_Athena_Zipline_Ascender_C>;

export interface B_Athena_Zipline_Ascender_Variant_Child_C extends ObjectUpdateBase<"B_Athena_Zipline_Ascender_Variant_Child_C"> {
  bDestroyed?: boolean;
  bInitialized?: boolean;
  bInstantDeath?: boolean;
  PawnUsingHandle?: ObjectRef | null;
  EndPosition?: Vector;
  InitialSplineEndLocation?: Vector;
  StartPosition?: Vector;
  TargetSplineEndLocation?: Vector;
}
export const B_Athena_Zipline_Ascender_Variant_Child_C: UpdateType<B_Athena_Zipline_Ascender_Variant_Child_C>;

export interface B_EmptyBaseGlider_C extends ObjectUpdateBase<"B_EmptyBaseGlider_C"> {
  AttachSocket?: string;
  AttachComponent?: ObjectRef | null;
  AttachParent?: ObjectRef | null;
  ParachuteItemDef?: ObjectRef | null;
  PlayerPawn?: ObjectRef | null;
}
export const B_EmptyBaseGlider_C: UpdateType<B_EmptyBaseGlider_C>;

export interface B_Glider_Assassin_C extends ObjectUpdateBase<"B_Glider_Assassin_C"> {
  AttachSocket?: string;
  AttachComponent?: ObjectRef | null;
  AttachParent?: ObjectRef | null;
  ParachuteItemDef?: ObjectRef | null;
  PlayerPawn?: ObjectRef | null;
}
export const B_Glider_Assassin_C: UpdateType<B_Glider_Assassin_C>;

export interface B_Glider_Reaper_C extends ObjectUpdateBase<"B_Glider_Reaper_C"> {
  AttachSocket?: string;
  AttachComponent?: ObjectRef | null;
  ParachuteItemDef?: ObjectRef | null;
}
export const B_Glider_Reaper_C: UpdateType<B_Glider_Reaper_C>;

export interface B_GrappleKnife_Rope_C extends ObjectUpdateBase<"B_GrappleKnife_Rope_C"> {
  Instigator?: ObjectRef | null;
  Owner?: ObjectRef | null;
  PlayerPawn?: ObjectRef | null;
  Projectile?: ObjectRef | null;
  Weapon?: ObjectRef | null;
}
export const B_GrappleKnife_Rope_C: UpdateType<B_GrappleKnife_Rope_C>;

export interface B_HidingProp_WilliePete_C extends ObjectUpdateBase<"B_HidingProp_WilliePete_C"> {
  bSetSpawnedWaterBody?: boolean;
  Health?: number;
  MaxHealth?: number;
  AdjustedLocation?: Vector;
}
export const B_HidingProp_WilliePete_C: UpdateType<B_HidingProp_WilliePete_C>;

export interface B_HookshotPickupComponent_C extends ObjectUpdateBase<"B_HookshotPickupComponent_C"> {
  bPickupBounced?: boolean;
}
export const B_HookshotPickupComponent_C: UpdateType<B_HookshotPickupComponent_C>;

export interface B_MusicPartyRadio_C extends ObjectUpdateBase<"B_MusicPartyRadio_C"> {
  MediaStartTimeFromInit?: number;
}
export const B_MusicPartyRadio_C: UpdateType<B_MusicPartyRadio_C>;

export interface B_PoolDust_ControllerComponent_C extends ObjectUpdateBase<"B_PoolDust_ControllerComponent_C"> {
  bIsSteeringAllowed?: boolean;
}
export const B_PoolDust_ControllerComponent_C: UpdateType<B_PoolDust_ControllerComponent_C>;

export interface B_PoolDust_GameStateComponent_C extends ObjectUpdateBase<"B_PoolDust_GameStateComponent_C"> {
  bPoolDustEnabledThisMatch?: boolean;
}
export const B_PoolDust_GameStateComponent_C: UpdateType<B_PoolDust_GameStateComponent_C>;

export interface B_Toy_Snowball_C extends ObjectUpdateBase<"B_Toy_Snowball_C"> {
  bApplyingBackspin?: boolean;
  bApplyingLift?: boolean;
  bDestroyed?: boolean;
  bPlayerPlaced?: boolean;
  OwnerPersistentID?: number;
  AttachSocket?: string;
  Owner?: ObjectRef | null;
}
export const B_Toy_Snowball_C: UpdateType<B_Toy_Snowball_C>;

export interface B_Toy_Tomato_Standard_C extends ObjectUpdateBase<"B_Toy_Tomato_Standard_C"> {
  bApplyingBackspin?: boolean;
  bApplyingLift?: boolean;
  bDestroyed?: boolean;
  bPlayerPlaced?: boolean;
  OwnerPersistentID?: number;
  AttachSocket?: string;
  AttachComponent?: ObjectRef | null;
  AttachParent?: ObjectRef | null;
  Owner?: ObjectRef | null;
}
export const B_Toy_Tomato_Standard_C: UpdateType<B_Toy_Tomato_Standard_C>;

export interface B_ToyFootball_Base_C extends ObjectUpdateBase<"B_ToyFootball_Base_C"> {
  bApplyingBackspin?: boolean;
  bApplyingLift?: boolean;
  bDestroyed?: boolean;
  bPlayerPlaced?: boolean;
  OwnerPersistentID?: number;
  AttachSocket?: string;
  Owner?: ObjectRef | null;
}
export const B_ToyFootball_Base_C: UpdateType<B_ToyFootball_Base_C>;

export interface B_TreelightChain_Hookshot_Rope_v2_C extends ObjectUpdateBase<"B_TreelightChain_Hookshot_Rope_v2_C"> {
  bReelIn?: boolean;
  Instigator?: ObjectRef | null;
  Owner?: ObjectRef | null;
  Projectile?: ObjectRef | null;
  Weapon?: ObjectRef | null;
}
export const B_TreelightChain_Hookshot_Rope_v2_C: UpdateType<B_TreelightChain_Hookshot_Rope_v2_C>;

export interface B_ZiplineDeployer_Rope_C extends ObjectUpdateBase<"B_ZiplineDeployer_Rope_C"> {
  Instigator?: ObjectRef | null;
  Owner?: ObjectRef | null;
  PlayerPawn?: ObjectRef | null;
  Projectile?: ObjectRef | null;
  Weapon?: ObjectRef | null;
}
export const B_ZiplineDeployer_Rope_C: UpdateType<B_ZiplineDeployer_Rope_C>;

export interface Barrel_FishingRod_Container_Athena_C extends ObjectUpdateBase<"Barrel_FishingRod_Container_Athena_C"> {
  bAlreadySearched?: boolean;
  bDestroyed?: boolean;
  bInstantDeath?: boolean;
  SearchAnimationCount?: number;
  SearchingPawn?: ObjectRef | null;
  MaxHealth?: number;
}
export const Barrel_FishingRod_Container_Athena_C: UpdateType<Barrel_FishingRod_Container_Athena_C>;

export interface BGA_Athena_FlopperSpawn_World_C extends ObjectUpdateBase<"BGA_Athena_FlopperSpawn_World_C"> {
  bDestroyed?: boolean;
  bHidden?: boolean;
  bInstantDeath?: boolean;
  Owner?: ObjectRef | null;
  ReplicatedAbilitySystemComponent?: ObjectRef | null;
  ReplicatedBuildingAttributeSet?: ObjectRef | null;
}
export const BGA_Athena_FlopperSpawn_World_C: UpdateType<BGA_Athena_FlopperSpawn_World_C>;

export interface BGA_Athena_SCMachine_Pickup_C extends ObjectUpdateBase<"BGA_Athena_SCMachine_Pickup_C"> {
  IsPendingKill?: boolean;
  SpawnSoundPlayed?: boolean;
  bDestroyed?: boolean;
  bHidden?: boolean;
  bInstantDeath?: boolean;
  ChipExpirationServerStartTime?: number;
  UnHide?: number;
  Owner?: ObjectRef | null;
  PlayerState?: ObjectRef | null;
}
export const BGA_Athena_SCMachine_Pickup_C: UpdateType<BGA_Athena_SCMachine_Pickup_C>;

export interface BGA_Athena_ShieldGenerator_NonPhysics_C extends ObjectUpdateBase<"BGA_Athena_ShieldGenerator_NonPhysics_C"> {
  bDestroyed?: boolean;
  bHidden?: boolean;
  bInstantDeath?: boolean;
  bResumeSimulation?: boolean;
  SetFXMode?: number;
  AttachComponent?: ObjectRef | null;
  AttachParent?: ObjectRef | null;
  Instigator?: ObjectRef | null;
  Owner?: ObjectRef | null;
  RotationOffset?: Rotator;
  GravHitNormal?: Vector;
  StopSimServerLocation?: Vector;
}
export const BGA_Athena_ShieldGenerator_NonPhysics_C: UpdateType<BGA_Athena_ShieldGenerator_NonPhysics_C>;

export interface BGA_Athena_SilverBlazerCore_Mini_C extends ObjectUpdateBase<"BGA_Athena_SilverBlazerCore_Mini_C"> {
  bAttached?: boolean;
  bDestroyed?: boolean;
  bHidden?: boolean;
  bInstantDeath?: boolean;
  AttachComponent?: ObjectRef | null;
  AttachParent?: ObjectRef | null;
  Instigator?: ObjectRef | null;
  Owner?: ObjectRef | null;
  SpawnedBGA?: ObjectRef | null;
  RotationOffset?: Rotator;
}
export const BGA_Athena_SilverBlazerCore_Mini_C: UpdateType<BGA_Athena_SilverBlazerCore_Mini_C>;

export interface BGA_CaveEmoteDoor_C extends ObjectUpdateBase<"BGA_CaveEmoteDoor_C"> {
  IsInsideTriggerAndEmoting?: boolean;
  bIsValid?: boolean;
}
export const BGA_CaveEmoteDoor_C: UpdateType<BGA_CaveEmoteDoor_C>;

export interface BGA_ChomperHead_C extends ObjectUpdateBase<"BGA_ChomperHead_C"> {
  IsMouthOpen?: boolean;
  HeadClosedRelativeRotation?: Rotator;
  HeadOpenRelativeRotation?: Rotator;
  JawClosedRelativeRotation?: Rotator;
  JawOpenRelativeRotation?: Rotator;
}
export const BGA_ChomperHead_C: UpdateType<BGA_ChomperHead_C>;

export interface BGA_ChomperOpenButton_C extends ObjectUpdateBase<"BGA_ChomperOpenButton_C"> {
  ButtonIsPressed?: boolean;
}
export const BGA_ChomperOpenButton_C: UpdateType<BGA_ChomperOpenButton_C>;

export interface BGA_CurlingManager_C extends ObjectUpdateBase<"BGA_CurlingManager_C"> {
  GameIsActive?: boolean;
  bIsInvulnerable?: boolean;
  CurrentTurn?: number;
  NumOfTotalRoundsPermitted?: number;
  NumTurnsPerTeamPerRound?: number;
  TotalTurnsPerGame?: number;
}
export const BGA_CurlingManager_C: UpdateType<BGA_CurlingManager_C>;

export interface BGA_DanceHologram_C extends ObjectUpdateBase<"BGA_DanceHologram_C"> {
  ButtonIsPressed?: boolean;
}
export const BGA_DanceHologram_C: UpdateType<BGA_DanceHologram_C>;

export interface BGA_DuckFloaty_NoPhysics_Pirate_C extends ObjectUpdateBase<"BGA_DuckFloaty_NoPhysics_Pirate_C"> {
  bIsInvulnerable?: boolean;
  DuckTeamIndex?: number;
}
export const BGA_DuckFloaty_NoPhysics_Pirate_C: UpdateType<BGA_DuckFloaty_NoPhysics_Pirate_C>;

export interface BGA_DuckRaceManager_C extends ObjectUpdateBase<"BGA_DuckRaceManager_C"> {
  bIsInvulnerable?: boolean;
  NumOfCrateGroupsToSpawn?: number;
  OwningWaterBodySpline?: ObjectRef | null;
}
export const BGA_DuckRaceManager_C: UpdateType<BGA_DuckRaceManager_C>;

export interface BGA_DudeBro_Mini_C extends ObjectUpdateBase<"BGA_DudeBro_Mini_C"> {
  IsActive?: boolean;
}
export const BGA_DudeBro_Mini_C: UpdateType<BGA_DudeBro_Mini_C>;

export interface BGA_EmoteShieldRegenTrigger_C extends ObjectUpdateBase<"BGA_EmoteShieldRegenTrigger_C"> {
  PartyHasStrated?: boolean;
  bIsInvulnerable?: boolean;
}
export const BGA_EmoteShieldRegenTrigger_C: UpdateType<BGA_EmoteShieldRegenTrigger_C>;

export interface BGA_ExplosivesDetonator_C extends ObjectUpdateBase<"BGA_ExplosivesDetonator_C"> {
  AllExplosiveArmed?: boolean;
  bIsInvulnerable?: boolean;
  CurrentNumExplosivesArmed?: number;
  TotalNumExplosivesToArm?: number;
  HandleEndRelativePosition?: Vector;
  HandleStartRelativePosition?: Vector;
}
export const BGA_ExplosivesDetonator_C: UpdateType<BGA_ExplosivesDetonator_C>;

export interface BGA_ExplosivesLocation_C extends ObjectUpdateBase<"BGA_ExplosivesLocation_C"> {
  IsPlaced?: boolean;
  bIsInvulnerable?: boolean;
}
export const BGA_ExplosivesLocation_C: UpdateType<BGA_ExplosivesLocation_C>;

export interface BGA_FireBeacon_C extends ObjectUpdateBase<"BGA_FireBeacon_C"> {
  FireActive?: boolean;
  CurrentNumFiresStarted?: number;
  LootTierToFire?: string;
  FireScaleMax?: Vector;
  Impulse?: Vector;
}
export const BGA_FireBeacon_C: UpdateType<BGA_FireBeacon_C>;

export interface BGA_FizzyCloud_C extends ObjectUpdateBase<"BGA_FizzyCloud_C"> {
  bDestroyed?: boolean;
  bInstantDeath?: boolean;
  bResumeSimulation?: boolean;
  SetFXMode?: number;
  Instigator?: ObjectRef | null;
  Owner?: ObjectRef | null;
  GravHitNormal?: Vector;
  StopSimServerLocation?: Vector;
}
export const BGA_FizzyCloud_C: UpdateType<BGA_FizzyCloud_C>;

export interface BGA_HornButton_C extends ObjectUpdateBase<"BGA_HornButton_C"> {
  AttachmentActor?: ObjectRef | null;
}
export const BGA_HornButton_C: UpdateType<BGA_HornButton_C>;

export interface BGA_MedCloud_Pocket_C extends ObjectUpdateBase<"BGA_MedCloud_Pocket_C"> {
  bDestroyed?: boolean;
  bInstantDeath?: boolean;
  bResumeSimulation?: boolean;
  SetFXMode?: number;
  AttachComponent?: ObjectRef | null;
  AttachParent?: ObjectRef | null;
  Instigator?: ObjectRef | null;
  Owner?: ObjectRef | null;
  RotationOffset?: Rotator;
  GravHitNormal?: Vector;
  StopSimServerLocation?: Vector;
}
export const BGA_MedCloud_Pocket_C: UpdateType<BGA_MedCloud_Pocket_C>;

export interface BGA_Moonflax_HealingCactus_C extends ObjectUpdateBase<"BGA_Moonflax_HealingCactus_C"> {
  bWaitingToRegrow?: boolean;
  Owner?: ObjectRef | null;
}
export const BGA_Moonflax_HealingCactus_C: UpdateType<BGA_Moonflax_HealingCactus_C>;

export interface BGA_PartySwitch_C extends ObjectUpdateBase<"BGA_PartySwitch_C"> {
  ButtonIsPressed?: boolean;
  bIsInvulnerable?: boolean;
}
export const BGA_PartySwitch_C: UpdateType<BGA_PartySwitch_C>;

export interface BGA_PersonalBubble_Core_C extends ObjectUpdateBase<"BGA_PersonalBubble_Core_C"> {
  bAttached?: boolean;
  bDestroyed?: boolean;
  bHidden?: boolean;
  bInstantDeath?: boolean;
  AttachSocket?: string;
  AttachComponent?: ObjectRef | null;
  AttachParent?: ObjectRef | null;
  Instigator?: ObjectRef | null;
  Owner?: ObjectRef | null;
  SpawnedBGA?: ObjectRef | null;
}
export const BGA_PersonalBubble_Core_C: UpdateType<BGA_PersonalBubble_Core_C>;

export interface BGA_QuarryStoneCollapse_C extends ObjectUpdateBase<"BGA_QuarryStoneCollapse_C"> {
  IsFallingState?: boolean;
  FinishedDelay?: number;
}
export const BGA_QuarryStoneCollapse_C: UpdateType<BGA_QuarryStoneCollapse_C>;

export interface BGA_SmokeCloud_C extends ObjectUpdateBase<"BGA_SmokeCloud_C"> {
  bDestroyed?: boolean;
  bInstantDeath?: boolean;
  bResumeSimulation?: boolean;
  SetFXMode?: number;
  AttachComponent?: ObjectRef | null;
  AttachParent?: ObjectRef | null;
  Instigator?: ObjectRef | null;
  Owner?: ObjectRef | null;
  RotationOffset?: Rotator;
  GravHitNormal?: Vector;
  StopSimServerLocation?: Vector;
}
export const BGA_SmokeCloud_C: UpdateType<BGA_SmokeCloud_C>;

export interface BGA_SuitcaseOfdisappointment_C extends ObjectUpdateBase<"BGA_SuitcaseOfdisappointment_C"> {
  OpenTimeSeconds?: number;
}
export const BGA_SuitcaseOfdisappointment_C: UpdateType<BGA_SuitcaseOfdisappointment_C>;

export interface BGA_TargetLandingSite_C extends ObjectUpdateBase<"BGA_TargetLandingSite_C"> {
  bIsInvulnerable?: boolean;
  TargetManagerRef?: ObjectRef | null;
}
export const BGA_TargetLandingSite_C: UpdateType<BGA_TargetLandingSite_C>;

export interface BGA_TargetLaunchSite_C extends ObjectUpdateBase<"BGA_TargetLaunchSite_C"> {
  bIsInvulnerable?: boolean;
  LauchpadActor?: ObjectRef | null;
  TargetManagerRef?: ObjectRef | null;
}
export const BGA_TargetLaunchSite_C: UpdateType<BGA_TargetLaunchSite_C>;

export interface BGA_ValetMod_OffRoadTire_Pickup_C extends ObjectUpdateBase<"BGA_ValetMod_OffRoadTire_Pickup_C"> {
  bDestroyed?: boolean;
  bHidden?: boolean;
  bInstantDeath?: boolean;
  RepStartMoving?: number;
  JumpCollisionLocation?: Vector;
}
export const BGA_ValetMod_OffRoadTire_Pickup_C: UpdateType<BGA_ValetMod_OffRoadTire_Pickup_C>;

export interface BlastBerryManagerGSC_C extends ObjectUpdateBase<"BlastBerryManagerGSC_C"> {
  ServerTimeForRespawnsDisabled?: number;
}
export const BlastBerryManagerGSC_C: UpdateType<BlastBerryManagerGSC_C>;

export interface BP_ApolloSnowSetup_C extends ObjectUpdateBase<"BP_ApolloSnowSetup_C"> {
  CurrentSnowAltitude?: number;
  SnowFalling?: number;
}
export const BP_ApolloSnowSetup_C: UpdateType<BP_ApolloSnowSetup_C>;

export interface BP_Athena_Environmental_ZipLine_C extends ObjectUpdateBase<"BP_Athena_Environmental_ZipLine_C"> {
  bInitialized?: boolean;
  EndPosition?: Vector;
  StartPosition?: Vector;
}
export const BP_Athena_Environmental_ZipLine_C: UpdateType<BP_Athena_Environmental_ZipLine_C>;

export interface BP_Athena_Environmental_ZipLine_Spline_C extends ObjectUpdateBase<"BP_Athena_Environmental_ZipLine_Spline_C"> {
  bInitialized?: boolean;
  EndPosition?: Vector;
  StartPosition?: Vector;
}
export const BP_Athena_Environmental_ZipLine_Spline_C: UpdateType<BP_Athena_Environmental_ZipLine_Spline_C>;

export interface BP_Athena_Environmental_ZipLine_Spline_Continuous_C extends ObjectUpdateBase<"BP_Athena_Environmental_ZipLine_Spline_Continuous_C"> {
  bInitialized?: boolean;
  EndPosition?: Vector;
  StartPosition?: Vector;
}
export const BP_Athena_Environmental_ZipLine_Spline_Continuous_C: UpdateType<BP_Athena_Environmental_ZipLine_Spline_Continuous_C>;

export interface BP_Athena_Event_Components_C extends ObjectUpdateBase<"BP_Athena_Event_Components_C"> {
  CometPosition?: number;
  SpawnLocation?: number;
}
export const BP_Athena_Event_Components_C: UpdateType<BP_Athena_Event_Components_C>;

export interface BP_Athena_ZipLineDeployer_Spline_C extends ObjectUpdateBase<"BP_Athena_ZipLineDeployer_Spline_C"> {
  bDestroyed?: boolean;
  bHidden?: boolean;
  bInitialized?: boolean;
  bInstantDeath?: boolean;
  Instigator?: ObjectRef | null;
  PoleA?: ObjectRef | null;
  PoleB?: ObjectRef | null;
  EndPosition?: Vector;
  PoleASocketLocation?: Vector;
  PoleBSocketLocation?: Vector;
  StartPosition?: Vector;
}
export const BP_Athena_ZipLineDeployer_Spline_C: UpdateType<BP_Athena_ZipLineDeployer_Spline_C>;

export interface BP_AuraBRActorComp_C extends ObjectUpdateBase<"BP_AuraBRActorComp_C"> {
  IsAuraActive?: boolean;
}
export const BP_AuraBRActorComp_C: UpdateType<BP_AuraBRActorComp_C>;

export interface BP_BGA_Outdoor_Campfire_A_C extends ObjectUpdateBase<"BP_BGA_Outdoor_Campfire_A_C"> {
  bBeenUsedNative?: boolean;
  bDestroyed?: boolean;
  bHasBeenLitNative?: boolean;
  bStokedNative?: boolean;
  LitRepBoolNative?: number;
  InteractingPawnNative?: ObjectRef | null;
}
export const BP_BGA_Outdoor_Campfire_A_C: UpdateType<BP_BGA_Outdoor_Campfire_A_C>;

export interface BP_Blockout_Doorway_A_A_A_C extends ObjectUpdateBase<"BP_Blockout_Doorway_A_A_A_C"> {
  bDestroyed?: boolean;
  bDoorCollisionDisabled?: boolean;
  bDoorOpen?: boolean;
  bFastOpenCloseRequested?: boolean;
  bMirrored?: boolean;
  DoorMesh?: ObjectRef | null;
  DoubleDoorMesh?: ObjectRef | null;
  Health?: number;
  MaxHealth?: number;
}
export const BP_Blockout_Doorway_A_A_A_C: UpdateType<BP_Blockout_Doorway_A_A_A_C>;

export interface BP_Blockout_DoubleDoor_A_A_A_C extends ObjectUpdateBase<"BP_Blockout_DoubleDoor_A_A_A_C"> {
  DoorMesh?: ObjectRef | null;
  DoubleDoorMesh?: ObjectRef | null;
  Health?: number;
  MaxHealth?: number;
}
export const BP_Blockout_DoubleDoor_A_A_A_C: UpdateType<BP_Blockout_DoubleDoor_A_A_A_C>;

export interface BP_Blockout_DoubleDoor_A_A_C extends ObjectUpdateBase<"BP_Blockout_DoubleDoor_A_A_C"> {
  bDoorCollisionDisabled?: boolean;
  bDoorOpen?: boolean;
  bFastOpenCloseRequested?: boolean;
  bMirrored?: boolean;
  DoorMesh?: ObjectRef | null;
  DoubleDoorMesh?: ObjectRef | null;
  Health?: number;
  MaxHealth?: number;
}
export const BP_Blockout_DoubleDoor_A_A_C: UpdateType<BP_Blockout_DoubleDoor_A_A_C>;

export interface BP_BR_SplineMesh_2025_C extends ObjectUpdateBase<"BP_BR_SplineMesh_2025_C"> {
  bDestroyed?: boolean;
  bInstantDeath?: boolean;
  bNoCollision?: boolean;
  StaticMesh?: ObjectRef | null;
}
export const BP_BR_SplineMesh_2025_C: UpdateType<BP_BR_SplineMesh_2025_C>;

export interface BP_BrickBunker_RampOpen_C extends ObjectUpdateBase<"BP_BrickBunker_RampOpen_C"> {
  bDestroyed?: boolean;
  bInstantDeath?: boolean;
  bPlayerPlaced?: boolean;
  bPlayerPlacedForDestruction?: boolean;
  ProxyGameplayCueDamageMagnitude?: number;
  Health?: number;
  MaxHealth?: number;
}
export const BP_BrickBunker_RampOpen_C: UpdateType<BP_BrickBunker_RampOpen_C>;

export interface BP_BrPlayerCompanion_C extends ObjectUpdateBase<"BP_BrPlayerCompanion_C"> {
  bHasInteractionRotationOverride?: boolean;
  bIsRelativeToLeader?: boolean;
  bIsRunning?: boolean;
  bServerIsStopping?: boolean;
  Cooldown?: number;
  ReactionTimestamp?: number;
  AbilitySystemComponent?: ObjectRef | null;
  Instigator?: ObjectRef | null;
  InteractionRotationOverride?: Rotator;
  DestinationOrOffset?: Vector;
}
export const BP_BrPlayerCompanion_C: UpdateType<BP_BrPlayerCompanion_C>;

export interface BP_BrPlayerCompanionComponent_C extends ObjectUpdateBase<"BP_BrPlayerCompanionComponent_C"> {
  bIsRunning?: boolean;
  PlayerCompanion?: ObjectRef | null;
}
export const BP_BrPlayerCompanionComponent_C: UpdateType<BP_BrPlayerCompanionComponent_C>;

export interface BP_BurdDecoy_C extends ObjectUpdateBase<"BP_BurdDecoy_C"> {
  bHidden?: boolean;
  bIsHiddenDecoy?: boolean;
}
export const BP_BurdDecoy_C: UpdateType<BP_BurdDecoy_C>;

export interface BP_ExtractionBackpack_Sprite_C extends ObjectUpdateBase<"BP_ExtractionBackpack_Sprite_C"> {
  bIsMaxLevel?: boolean;
  AttachSocket?: string;
  AttachParent?: ObjectRef | null;
  ExtractableItemDefinition?: ObjectRef | null;
  Instigator?: ObjectRef | null;
  Owner?: ObjectRef | null;
  OwningPawn?: ObjectRef | null;
}
export const BP_ExtractionBackpack_Sprite_C: UpdateType<BP_ExtractionBackpack_Sprite_C>;

export interface BP_FerrisWheel_Zipline_Loop_C extends ObjectUpdateBase<"BP_FerrisWheel_Zipline_Loop_C"> {
  bInitialized?: boolean;
  EndPosition?: Vector;
  StartPosition?: Vector;
}
export const BP_FerrisWheel_Zipline_Loop_C: UpdateType<BP_FerrisWheel_Zipline_Loop_C>;

export interface BP_FortBRVKPlayspace_C extends ObjectUpdateBase<"BP_FortBRVKPlayspace_C"> {
  bIsInitialized?: boolean;
  MatchStartTime?: number;
}
export const BP_FortBRVKPlayspace_C: UpdateType<BP_FortBRVKPlayspace_C>;

export interface BP_FortPawnComponent_ZiplineDeployer_C extends ObjectUpdateBase<"BP_FortPawnComponent_ZiplineDeployer_C"> {
  CurrentHeightAboveWorld?: number;
}
export const BP_FortPawnComponent_ZiplineDeployer_C: UpdateType<BP_FortPawnComponent_ZiplineDeployer_C>;

export interface BP_FortUserOptionsComponent_Sidekicks_C extends ObjectUpdateBase<"BP_FortUserOptionsComponent_Sidekicks_C"> {
  BaseObject?: ObjectRef | null;
}
export const BP_FortUserOptionsComponent_Sidekicks_C: UpdateType<BP_FortUserOptionsComponent_Sidekicks_C>;

export interface BP_FrogsPuzzleDoor_Pirate_C extends ObjectUpdateBase<"BP_FrogsPuzzleDoor_Pirate_C"> {
  EndLoc?: Vector;
  StartLoc?: Vector;
}
export const BP_FrogsPuzzleDoor_Pirate_C: UpdateType<BP_FrogsPuzzleDoor_Pirate_C>;

export interface BP_FrogsPuzzleTurner_Pirate_C extends ObjectUpdateBase<"BP_FrogsPuzzleTurner_Pirate_C"> {
  NextRelativeRotation?: Rotator;
}
export const BP_FrogsPuzzleTurner_Pirate_C: UpdateType<BP_FrogsPuzzleTurner_Pirate_C>;

export interface BP_Generic_Game_Countdown_C extends ObjectUpdateBase<"BP_Generic_Game_Countdown_C"> {
  Stage?: number;
}
export const BP_Generic_Game_Countdown_C: UpdateType<BP_Generic_Game_Countdown_C>;

export interface BP_Hermes_Geyser_C extends ObjectUpdateBase<"BP_Hermes_Geyser_C"> {
  IsDisabled?: boolean;
}
export const BP_Hermes_Geyser_C: UpdateType<BP_Hermes_Geyser_C>;

export interface BP_IslandScripting_C extends ObjectUpdateBase<"BP_IslandScripting_C"> {
  CachedTime?: number;
  IslandPosition?: Vector;
}
export const BP_IslandScripting_C: UpdateType<BP_IslandScripting_C>;

export interface BP_LightCone_01_CH5S3_Animated_C extends ObjectUpdateBase<"BP_LightCone_01_CH5S3_Animated_C"> {
  StaticMesh?: ObjectRef | null;
}
export const BP_LightCone_01_CH5S3_Animated_C: UpdateType<BP_LightCone_01_CH5S3_Animated_C>;

export interface BP_LightCone_01_CH7S1_C extends ObjectUpdateBase<"BP_LightCone_01_CH7S1_C"> {
  bDestroyed?: boolean;
  bInstantDeath?: boolean;
  StaticMesh?: ObjectRef | null;
}
export const BP_LightCone_01_CH7S1_C: UpdateType<BP_LightCone_01_CH7S1_C>;

export interface BP_LightCone_01_CH7S1_Proto_C extends ObjectUpdateBase<"BP_LightCone_01_CH7S1_Proto_C"> {
  StaticMesh?: ObjectRef | null;
}
export const BP_LightCone_01_CH7S1_Proto_C: UpdateType<BP_LightCone_01_CH7S1_Proto_C>;

export interface BP_Museum_Wall_DoubleDoorway_A_A_C extends ObjectUpdateBase<"BP_Museum_Wall_DoubleDoorway_A_A_C"> {
  bDoorCollisionDisabled?: boolean;
  bDoorOpen?: boolean;
  bFastOpenCloseRequested?: boolean;
  DoorMesh?: ObjectRef | null;
  DoubleDoorMesh?: ObjectRef | null;
  Health?: number;
  MaxHealth?: number;
}
export const BP_Museum_Wall_DoubleDoorway_A_A_C: UpdateType<BP_Museum_Wall_DoubleDoorway_A_A_C>;

export interface BP_OutageFog_TeamMatchupsManager_C extends ObjectUpdateBase<"BP_OutageFog_TeamMatchupsManager_C"> {
  bRivalriesClosed?: boolean;
  FactionsDisabledOpposingSideRowName?: string;
  FactionsDisabledOwnSideRowName?: string;
  Table?: ObjectRef | null;
}
export const BP_OutageFog_TeamMatchupsManager_C: UpdateType<BP_OutageFog_TeamMatchupsManager_C>;

export interface BP_Prj_PurpleDrool_M_Boss_C extends ObjectUpdateBase<"BP_Prj_PurpleDrool_M_Boss_C"> {
  bHasExploded?: boolean;
  GravityScale?: number;
}
export const BP_Prj_PurpleDrool_M_Boss_C: UpdateType<BP_Prj_PurpleDrool_M_Boss_C>;

export interface BP_Proj_FlipperBalm_QuickJab_Fist_C extends ObjectUpdateBase<"BP_Proj_FlipperBalm_QuickJab_Fist_C"> {
  ReplicatedMaxSpeed?: number;
  ResumeSimulationCount?: number;
  Instigator?: ObjectRef | null;
  Owner?: ObjectRef | null;
}
export const BP_Proj_FlipperBalm_QuickJab_Fist_C: UpdateType<BP_Proj_FlipperBalm_QuickJab_Fist_C>;

export interface BP_ReplayPC_Athena_C extends ObjectUpdateBase<"BP_ReplayPC_Athena_C"> {
  bTrapsInNoBuild?: boolean;
  PlayerState?: ObjectRef | null;
  WorldInventory?: ObjectRef | null;
}
export const BP_ReplayPC_Athena_C: UpdateType<BP_ReplayPC_Athena_C>;

export interface BP_ScoutDrone_Spectate_C extends ObjectUpdateBase<"BP_ScoutDrone_Spectate_C"> {
  bIsSpeedBoosting?: boolean;
  bProxyIsCharacterMovementActive?: boolean;
  ReplayLastTransformUpdateTimeStamp?: number;
  Controller?: ObjectRef | null;
  ControllingPlayerState?: ObjectRef | null;
  Instigator?: ObjectRef | null;
  Owner?: ObjectRef | null;
}
export const BP_ScoutDrone_Spectate_C: UpdateType<BP_ScoutDrone_Spectate_C>;

export interface BP_SlabScripting_C extends ObjectUpdateBase<"BP_SlabScripting_C"> {
  SlabPOIChanged?: number;
}
export const BP_SlabScripting_C: UpdateType<BP_SlabScripting_C>;

export interface BP_StationProp_UpgradeBench_C extends ObjectUpdateBase<"BP_StationProp_UpgradeBench_C"> {
  bIsInitiallyBuilding?: boolean;
  Health?: number;
  MaxHealth?: number;
}
export const BP_StationProp_UpgradeBench_C: UpdateType<BP_StationProp_UpgradeBench_C>;

export interface BP_StationProp_VendingMachine_E_Assault_C extends ObjectUpdateBase<"BP_StationProp_VendingMachine_E_Assault_C"> {
  bIsInitiallyBuilding?: boolean;
  bReplicateMovement?: boolean;
  Health?: number;
  MaxHealth?: number;
}
export const BP_StationProp_VendingMachine_E_Assault_C: UpdateType<BP_StationProp_VendingMachine_E_Assault_C>;

export interface BP_StationProp_VendingMachine_E_Mending_C extends ObjectUpdateBase<"BP_StationProp_VendingMachine_E_Mending_C"> {
  bIsInitiallyBuilding?: boolean;
  bReplicateMovement?: boolean;
  Health?: number;
  MaxHealth?: number;
}
export const BP_StationProp_VendingMachine_E_Mending_C: UpdateType<BP_StationProp_VendingMachine_E_Mending_C>;

export interface BP_StationProp_VendingMachine_E_Shotgun_C extends ObjectUpdateBase<"BP_StationProp_VendingMachine_E_Shotgun_C"> {
  bIsInitiallyBuilding?: boolean;
  bReplicateMovement?: boolean;
  Health?: number;
  MaxHealth?: number;
}
export const BP_StationProp_VendingMachine_E_Shotgun_C: UpdateType<BP_StationProp_VendingMachine_E_Shotgun_C>;

export interface BP_StationProp_VendingMachine_E_SMG_C extends ObjectUpdateBase<"BP_StationProp_VendingMachine_E_SMG_C"> {
  bIsInitiallyBuilding?: boolean;
  bReplicateMovement?: boolean;
  Health?: number;
  MaxHealth?: number;
}
export const BP_StationProp_VendingMachine_E_SMG_C: UpdateType<BP_StationProp_VendingMachine_E_SMG_C>;

export interface BP_SuingClock_TargetedBeamComponent_C extends ObjectUpdateBase<"BP_SuingClock_TargetedBeamComponent_C"> {
  bIsActive?: boolean;
  bMadeImpact?: boolean;
  BeamLevel?: number;
  BeamEndpoint?: Vector;
  BeamStartpoint?: Vector;
  BeamTargetingEndpoint?: Vector;
  BeamTargetingStartpoint?: Vector;
  HitNormal?: Vector;
}
export const BP_SuingClock_TargetedBeamComponent_C: UpdateType<BP_SuingClock_TargetedBeamComponent_C>;

export interface BP_SuingClock_TargetedWideAngleBeamComponent_C extends ObjectUpdateBase<"BP_SuingClock_TargetedWideAngleBeamComponent_C"> {
  bIsActive?: boolean;
  bMadeImpact?: boolean;
  BeamLevel?: number;
  BeamRotation?: Rotator;
  BeamEndpoint?: Vector;
  BeamStartpoint?: Vector;
  BeamTargetingEndpoint?: Vector;
  BeamTargetingStartpoint?: Vector;
  HitNormal?: Vector;
}
export const BP_SuingClock_TargetedWideAngleBeamComponent_C: UpdateType<BP_SuingClock_TargetedWideAngleBeamComponent_C>;

export interface BP_TheBlockMutator_C extends ObjectUpdateBase<"BP_TheBlockMutator_C"> {
  bContentIsReadyOrFailed?: boolean;
}
export const BP_TheBlockMutator_C: UpdateType<BP_TheBlockMutator_C>;

export interface BP_Toilet_BurdVault_C extends ObjectUpdateBase<"BP_Toilet_BurdVault_C"> {
  bHasBeenFlushed?: boolean;
  bHasBeenLooted?: boolean;
}
export const BP_Toilet_BurdVault_C: UpdateType<BP_Toilet_BurdVault_C>;

export interface BP_TuxedoRope_CircusTent_Small_Roof_OuterCrn_A_A_C extends ObjectUpdateBase<"BP_TuxedoRope_CircusTent_Small_Roof_OuterCrn_A_A_C"> {
  bDestroyed?: boolean;
  bInstantDeath?: boolean;
  ProxyGameplayCueDamageMagnitude?: number;
  EditingPlayer?: ObjectRef | null;
  TextureData?: ObjectRef | null;
  Health?: number;
  MaxHealth?: number;
}
export const BP_TuxedoRope_CircusTent_Small_Roof_OuterCrn_A_A_C: UpdateType<BP_TuxedoRope_CircusTent_Small_Roof_OuterCrn_A_A_C>;

export interface BP_UserOptionComponent_Music_C extends ObjectUpdateBase<"BP_UserOptionComponent_Music_C"> {
  BaseObject?: ObjectRef | null;
}
export const BP_UserOptionComponent_Music_C: UpdateType<BP_UserOptionComponent_Music_C>;

export interface BP_UserOptionComponent_TemporaryTeams_C extends ObjectUpdateBase<"BP_UserOptionComponent_TemporaryTeams_C"> {
  BaseObject?: ObjectRef | null;
}
export const BP_UserOptionComponent_TemporaryTeams_C: UpdateType<BP_UserOptionComponent_TemporaryTeams_C>;

export interface BP_UserOptionComponent_VoiceChat_C extends ObjectUpdateBase<"BP_UserOptionComponent_VoiceChat_C"> {
  BaseObject?: ObjectRef | null;
}
export const BP_UserOptionComponent_VoiceChat_C: UpdateType<BP_UserOptionComponent_VoiceChat_C>;

export interface BP_Warehouse_DoubleDoor_A_A_C extends ObjectUpdateBase<"BP_Warehouse_DoubleDoor_A_A_C"> {
  bDoorCollisionDisabled?: boolean;
  bDoorOpen?: boolean;
  bFastOpenCloseRequested?: boolean;
  DoorMesh?: ObjectRef | null;
  DoubleDoorMesh?: ObjectRef | null;
}
export const BP_Warehouse_DoubleDoor_A_A_C: UpdateType<BP_Warehouse_DoubleDoor_A_A_C>;

export interface BP_ZiplineDeployer_Drone_Pole_C extends ObjectUpdateBase<"BP_ZiplineDeployer_Drone_Pole_C"> {
  bDestroyed?: boolean;
  bInstantDeath?: boolean;
  OtherPole?: ObjectRef | null;
  Owner?: ObjectRef | null;
  RegisteredProjectile?: ObjectRef | null;
  ReplicatedAbilitySystemComponent?: ObjectRef | null;
  ReplicatedBuildingAttributeSet?: ObjectRef | null;
  Zipline?: ObjectRef | null;
  OriginalSpawnLocation?: Vector;
}
export const BP_ZiplineDeployer_Drone_Pole_C: UpdateType<BP_ZiplineDeployer_Drone_Pole_C>;

export interface C_Athena_FortPawnComponent_Phasing_C extends ObjectUpdateBase<"C_Athena_FortPawnComponent_Phasing_C"> {
  TargetedBuilding?: ObjectRef | null;
}
export const C_Athena_FortPawnComponent_Phasing_C: UpdateType<C_Athena_FortPawnComponent_Phasing_C>;

export interface C_RiftedWeapons_XPComponent_C extends ObjectUpdateBase<"C_RiftedWeapons_XPComponent_C"> {
  ItemXPChangeAmount?: number;
  ItemXPPercentage?: number;
  ItemXPValue?: number;
  PendingPowerUpItemIndex?: number;
  SelectedItemIndex?: number;
}
export const C_RiftedWeapons_XPComponent_C: UpdateType<C_RiftedWeapons_XPComponent_C>;

export interface C_UpgradedWeapons_XPComponent_C extends ObjectUpdateBase<"C_UpgradedWeapons_XPComponent_C"> {
  ItemXPChangeAmount?: number;
  ItemXPPercentage?: number;
  ItemXPValue?: number;
}
export const C_UpgradedWeapons_XPComponent_C: UpdateType<C_UpgradedWeapons_XPComponent_C>;

export interface CBGA_Athena_Fireflies_C extends ObjectUpdateBase<"CBGA_Athena_Fireflies_C"> {
  IsEvening?: boolean;
}
export const CBGA_Athena_Fireflies_C: UpdateType<CBGA_Athena_Fireflies_C>;

export interface CBGA_HealthSmall_C extends ObjectUpdateBase<"CBGA_HealthSmall_C"> {
  ReplicatedAbilitySystemComponent?: ObjectRef | null;
  ReplicatedBuildingAttributeSet?: ObjectRef | null;
}
export const CBGA_HealthSmall_C: UpdateType<CBGA_HealthSmall_C>;

export interface CBGA_ShieldsSmall_C extends ObjectUpdateBase<"CBGA_ShieldsSmall_C"> {
  ReplicatedAbilitySystemComponent?: ObjectRef | null;
  ReplicatedBuildingAttributeSet?: ObjectRef | null;
}
export const CBGA_ShieldsSmall_C: UpdateType<CBGA_ShieldsSmall_C>;

export interface CBGA_SpookyMist_C extends ObjectUpdateBase<"CBGA_SpookyMist_C"> {
  ReplicatedAbilitySystemComponent?: ObjectRef | null;
  ReplicatedBuildingAttributeSet?: ObjectRef | null;
}
export const CBGA_SpookyMist_C: UpdateType<CBGA_SpookyMist_C>;

export interface CherrySmoke_DualRevolvers_PawnComponent_C extends ObjectUpdateBase<"CherrySmoke_DualRevolvers_PawnComponent_C"> {
  AirDodgeActive?: boolean;
  bIsActive?: boolean;
}
export const CherrySmoke_DualRevolvers_PawnComponent_C: UpdateType<CherrySmoke_DualRevolvers_PawnComponent_C>;

export interface Comp_KeysAndLocks_DisplayCase_MiniMap_C extends ObjectUpdateBase<"Comp_KeysAndLocks_DisplayCase_MiniMap_C"> {
  bIsActive?: boolean;
  CachedMiniMapViewableDistance?: number;
}
export const Comp_KeysAndLocks_DisplayCase_MiniMap_C: UpdateType<Comp_KeysAndLocks_DisplayCase_MiniMap_C>;

export interface DSA_BR_Ch7S1_C extends ObjectUpdateBase<"DSA_BR_Ch7S1_C"> {
  Owner?: ObjectRef | null;
  SequencePlayer?: ObjectRef | null;
}
export const DSA_BR_Ch7S1_C: UpdateType<DSA_BR_Ch7S1_C>;

export interface DSA_BR_Ch8S1_C extends ObjectUpdateBase<"DSA_BR_Ch8S1_C"> {
  Owner?: ObjectRef | null;
  SequencePlayer?: ObjectRef | null;
}
export const DSA_BR_Ch8S1_C: UpdateType<DSA_BR_Ch8S1_C>;

export interface DSA_BR_Delilah_C extends ObjectUpdateBase<"DSA_BR_Delilah_C"> {
  Owner?: ObjectRef | null;
  SequencePlayer?: ObjectRef | null;
}
export const DSA_BR_Delilah_C: UpdateType<DSA_BR_Delilah_C>;

export interface FeedbackAnnouncerAthena_C extends ObjectUpdateBase<"FeedbackAnnouncerAthena_C"> {
  ReplayLastTransformUpdateTimeStamp?: number;
  Instigator?: ObjectRef | null;
}
export const FeedbackAnnouncerAthena_C: UpdateType<FeedbackAnnouncerAthena_C>;

export interface Floor_Player_Launch_Pad_Child_RF_C extends ObjectUpdateBase<"Floor_Player_Launch_Pad_Child_RF_C"> {
  bCanBeDamaged?: boolean;
  LaunchServerTime?: number;
  AttachedTo?: ObjectRef | null;
  LaunchedPawn?: ObjectRef | null;
}
export const Floor_Player_Launch_Pad_Child_RF_C: UpdateType<Floor_Player_Launch_Pad_Child_RF_C>;

export interface Floor_Player_Launch_Pad_Parent_C extends ObjectUpdateBase<"Floor_Player_Launch_Pad_Parent_C"> {
  LaunchServerTime?: number;
  AttachedTo?: ObjectRef | null;
}
export const Floor_Player_Launch_Pad_Parent_C: UpdateType<Floor_Player_Launch_Pad_Parent_C>;

export interface FoodBox_Produce_Athena_C extends ObjectUpdateBase<"FoodBox_Produce_Athena_C"> {
  bAlreadySearched?: boolean;
  bDestroyed?: boolean;
  bInstantDeath?: boolean;
  SearchAnimationCount?: number;
  SearchingPawn?: ObjectRef | null;
  MaxHealth?: number;
}
export const FoodBox_Produce_Athena_C: UpdateType<FoodBox_Produce_Athena_C>;

export interface FortAthenaMutator_FinalCountdown_C extends ObjectUpdateBase<"FortAthenaMutator_FinalCountdown_C"> {
  bEnabled?: boolean;
  CountdownStartThreshold?: number;
  MultiplePlayersEliminatedDetectionCount?: number;
  WarnCountdownStartingSoonThreshold?: number;
  WarnMultiplePlayersEliminatedThreshold?: number;
  Owner?: ObjectRef | null;
}
export const FortAthenaMutator_FinalCountdown_C: UpdateType<FortAthenaMutator_FinalCountdown_C>;

export interface FortWeaponComponent_DualMag_C extends ObjectUpdateBase<"FortWeaponComponent_DualMag_C"> {
  IsNextReloadFast?: boolean;
}
export const FortWeaponComponent_DualMag_C: UpdateType<FortWeaponComponent_DualMag_C>;

export interface FortWeaponComponent_TargetModeSelector_Base_C extends ObjectUpdateBase<"FortWeaponComponent_TargetModeSelector_Base_C"> {
  TargetMode?: number;
}
export const FortWeaponComponent_TargetModeSelector_Base_C: UpdateType<FortWeaponComponent_TargetModeSelector_Base_C>;

export interface FortWeaponComponent_UnequippedReload_C extends ObjectUpdateBase<"FortWeaponComponent_UnequippedReload_C"> {
  ReloadDuration?: number;
}
export const FortWeaponComponent_UnequippedReload_C: UpdateType<FortWeaponComponent_UnequippedReload_C>;

export interface GA_WM_Optic_ToggleThermal_C extends ObjectUpdateBase<"GA_WM_Optic_ToggleThermal_C"> {
  bIsTargeting?: boolean;
  CurrentThermalWeapon?: ObjectRef | null;
}
export const GA_WM_Optic_ToggleThermal_C: UpdateType<GA_WM_Optic_ToggleThermal_C>;

export interface GiftBox_Ceiling_Holiday_C extends ObjectUpdateBase<"GiftBox_Ceiling_Holiday_C"> {
  bDestroyed?: boolean;
  bPlayerPlaced?: boolean;
  bPlayerPlacedForDestruction?: boolean;
  Health?: number;
  MaxHealth?: number;
}
export const GiftBox_Ceiling_Holiday_C: UpdateType<GiftBox_Ceiling_Holiday_C>;

export interface GiftBox_Floor_Holiday_C extends ObjectUpdateBase<"GiftBox_Floor_Holiday_C"> {
  bDestroyed?: boolean;
  bPlayerPlaced?: boolean;
  bPlayerPlacedForDestruction?: boolean;
  Health?: number;
  MaxHealth?: number;
}
export const GiftBox_Floor_Holiday_C: UpdateType<GiftBox_Floor_Holiday_C>;

export interface GiftBox_Wall_Holiday_C extends ObjectUpdateBase<"GiftBox_Wall_Holiday_C"> {
  bDestroyed?: boolean;
  bPlayerPlaced?: boolean;
  bPlayerPlacedForDestruction?: boolean;
  Health?: number;
  MaxHealth?: number;
}
export const GiftBox_Wall_Holiday_C: UpdateType<GiftBox_Wall_Holiday_C>;

export interface Halloween_Witch_C extends ObjectUpdateBase<"Halloween_Witch_C"> {
  IsActive?: boolean;
}
export const Halloween_Witch_C: UpdateType<Halloween_Witch_C>;

export interface Hedge_Low_Rectangle_C extends ObjectUpdateBase<"Hedge_Low_Rectangle_C"> {
  AbilitySystemComponent?: ObjectRef | null;
  BuildingAttributeSet?: ObjectRef | null;
}
export const Hedge_Low_Rectangle_C: UpdateType<Hedge_Low_Rectangle_C>;

export interface LagerManager_C extends ObjectUpdateBase<"LagerManager_C"> {
  LivingWorldManager?: ObjectRef | null;
}
export const LagerManager_C: UpdateType<LagerManager_C>;

export interface LF_1x1_Foundation_C extends ObjectUpdateBase<"LF_1x1_Foundation_C"> {
  bFoundationEnabled?: boolean;
}
export const LF_1x1_Foundation_C: UpdateType<LF_1x1_Foundation_C>;

export interface LF_3x3_Parent_C extends ObjectUpdateBase<"LF_3x3_Parent_C"> {
  bFoundationEnabled?: boolean;
}
export const LF_3x3_Parent_C: UpdateType<LF_3x3_Parent_C>;

export interface LF_5x5_Parent_C extends ObjectUpdateBase<"LF_5x5_Parent_C"> {
  bServerStreamedInLevel?: boolean;
  Rotation?: Rotator;
  Translation?: Vector;
}
export const LF_5x5_Parent_C: UpdateType<LF_5x5_Parent_C>;

export interface LF_5x7_Parent_C extends ObjectUpdateBase<"LF_5x7_Parent_C"> {
  bServerStreamedInLevel?: boolean;
}
export const LF_5x7_Parent_C: UpdateType<LF_5x7_Parent_C>;

export interface LF_5x9_Parent_C extends ObjectUpdateBase<"LF_5x9_Parent_C"> {
  bFoundationEnabled?: boolean;
  bServerStreamedInLevel?: boolean;
  Translation?: Vector;
}
export const LF_5x9_Parent_C: UpdateType<LF_5x9_Parent_C>;

export interface LF_7x12_Parent_C extends ObjectUpdateBase<"LF_7x12_Parent_C"> {
  bFoundationEnabled?: boolean;
  LevelToStream?: string;
  Translation?: Vector;
}
export const LF_7x12_Parent_C: UpdateType<LF_7x12_Parent_C>;

export interface LF_Athena_POI_15x15_C extends ObjectUpdateBase<"LF_Athena_POI_15x15_C"> {
  bFoundationEnabled?: boolean;
  Translation?: Vector;
}
export const LF_Athena_POI_15x15_C: UpdateType<LF_Athena_POI_15x15_C>;

export interface LF_Athena_POI_25x25_C extends ObjectUpdateBase<"LF_Athena_POI_25x25_C"> {
  bFoundationEnabled?: boolean;
  Translation?: Vector;
}
export const LF_Athena_POI_25x25_C: UpdateType<LF_Athena_POI_25x25_C>;

export interface LF_Athena_POI_50x50_C extends ObjectUpdateBase<"LF_Athena_POI_50x50_C"> {
  bFoundationEnabled?: boolean;
  Translation?: Vector;
}
export const LF_Athena_POI_50x50_C: UpdateType<LF_Athena_POI_50x50_C>;

export interface LF_Athena_POI_7x12_StoneCluster_C extends ObjectUpdateBase<"LF_Athena_POI_7x12_StoneCluster_C"> {
  bFoundationEnabled?: boolean;
  LevelToStream?: string;
  Translation?: Vector;
}
export const LF_Athena_POI_7x12_StoneCluster_C: UpdateType<LF_Athena_POI_7x12_StoneCluster_C>;

export interface LF_Athena_POI_80x80_C extends ObjectUpdateBase<"LF_Athena_POI_80x80_C"> {
  bFoundationEnabled?: boolean;
  Translation?: Vector;
}
export const LF_Athena_POI_80x80_C: UpdateType<LF_Athena_POI_80x80_C>;

export interface LWP_RE_HotRanchBoss_C extends ObjectUpdateBase<"LWP_RE_HotRanchBoss_C"> {
  bShouldLevelBeVisible?: boolean;
}
export const LWP_RE_HotRanchBoss_C: UpdateType<LWP_RE_HotRanchBoss_C>;

export interface MultiInteractActorComponent_C extends ObjectUpdateBase<"MultiInteractActorComponent_C"> {
  bIsActive?: boolean;
  CachedInterpSpeed?: number;
  ServerWorldTime?: number;
  Time?: number;
  Value?: number;
  Name?: string;
  RowName?: string;
}
export const MultiInteractActorComponent_C: UpdateType<MultiInteractActorComponent_C>;

export interface NPC_VoiceComponent_C extends ObjectUpdateBase<"NPC_VoiceComponent_C"> {
  VoiceSoundBank?: ObjectRef | null;
}
export const NPC_VoiceComponent_C: UpdateType<NPC_VoiceComponent_C>;

export interface NPCConversationComponent_C extends ObjectUpdateBase<"NPCConversationComponent_C"> {
  bCanStartConversation?: boolean;
  bConversationModeActive?: boolean;
  ConversationsActive?: number;
  CharacterData?: ObjectRef | null;
  ConversationInteractionBoxExtent?: Vector;
}
export const NPCConversationComponent_C: UpdateType<NPCConversationComponent_C>;

export interface NPCConversationComponent_Hireable_C extends ObjectUpdateBase<"NPCConversationComponent_Hireable_C"> {
  bCanStartConversation?: boolean;
  bConversationModeActive?: boolean;
  ConversationsActive?: number;
  CharacterData?: ObjectRef | null;
  ConversationInteractionBoxExtent?: Vector;
}
export const NPCConversationComponent_Hireable_C: UpdateType<NPCConversationComponent_Hireable_C>;

export interface NPCLoopStateComponent_C extends ObjectUpdateBase<"NPCLoopStateComponent_C"> {
  bSpawnOutsideTheLoop?: boolean;
}
export const NPCLoopStateComponent_C: UpdateType<NPCLoopStateComponent_C>;

export interface PersistentFX_DefaultMeshActor_C extends ObjectUpdateBase<"PersistentFX_DefaultMeshActor_C"> {
  StaticMeshToLoad?: ObjectRef | null;
}
export const PersistentFX_DefaultMeshActor_C: UpdateType<PersistentFX_DefaultMeshActor_C>;

export interface PlayerClamberingComponent_C extends ObjectUpdateBase<"PlayerClamberingComponent_C"> {
  bIsActive?: boolean;
  TargetActor?: ObjectRef | null;
  TargetActorComponent?: ObjectRef | null;
}
export const PlayerClamberingComponent_C: UpdateType<PlayerClamberingComponent_C>;

export interface PlayerDynamicCapsuleComponent_C extends ObjectUpdateBase<"PlayerDynamicCapsuleComponent_C"> {
  bIsActive?: boolean;
  CapsuleHalfHeight?: number;
  CapsuleRadius?: number;
}
export const PlayerDynamicCapsuleComponent_C: UpdateType<PlayerDynamicCapsuleComponent_C>;

export interface PlayerHurdleComponent_C extends ObjectUpdateBase<"PlayerHurdleComponent_C"> {
  bValid?: boolean;
}
export const PlayerHurdleComponent_C: UpdateType<PlayerHurdleComponent_C>;

export interface Prop_Athena_BuriedChest_Dirt_C extends ObjectUpdateBase<"Prop_Athena_BuriedChest_Dirt_C"> {
  NumTimesHit?: number;
  Health?: number;
  MaxHealth?: number;
  Scale3D?: Vector;
}
export const Prop_Athena_BuriedChest_Dirt_C: UpdateType<Prop_Athena_BuriedChest_Dirt_C>;

export interface Prop_Athena_BuriedChest_Prepper_Dirt_C extends ObjectUpdateBase<"Prop_Athena_BuriedChest_Prepper_Dirt_C"> {
  ChestRotNormal?: Vector;
}
export const Prop_Athena_BuriedChest_Prepper_Dirt_C: UpdateType<Prop_Athena_BuriedChest_Prepper_Dirt_C>;

export interface Prop_Athena_BuriedChest_Sand_C extends ObjectUpdateBase<"Prop_Athena_BuriedChest_Sand_C"> {
  NumTimesHit?: number;
  ChestActor?: ObjectRef | null;
  ChestActorPure?: ObjectRef | null;
  ChestObject?: ObjectRef | null;
  ChestObjectPure?: ObjectRef | null;
  Health?: number;
  MaxHealth?: number;
  ChestRotNormal?: Vector;
  Rotation?: Vector;
  Scale3D?: Vector;
}
export const Prop_Athena_BuriedChest_Sand_C: UpdateType<Prop_Athena_BuriedChest_Sand_C>;

export interface Prop_Fellable_Boulder_Granite_C extends ObjectUpdateBase<"Prop_Fellable_Boulder_Granite_C"> {
  bDestroyed?: boolean;
  Health?: number;
  MaxHealth?: number;
  FallVector_FX?: Vector;
}
export const Prop_Fellable_Boulder_Granite_C: UpdateType<Prop_Fellable_Boulder_Granite_C>;

export interface Prop_S16_QuestInteractable_TimeTrials_C extends ObjectUpdateBase<"Prop_S16_QuestInteractable_TimeTrials_C"> {
  bHidden?: boolean;
  CP8Location?: Vector;
}
export const Prop_S16_QuestInteractable_TimeTrials_C: UpdateType<Prop_S16_QuestInteractable_TimeTrials_C>;

export interface PurpleDrool_PushCannon_C extends ObjectUpdateBase<"PurpleDrool_PushCannon_C"> {
  bMoveStickAcceleratesVehicles?: boolean;
  bPlayerTorquingRepped?: boolean;
  bServerIsInUndergroundVolume?: boolean;
  bSupportCosmeticWrap?: boolean;
  Instigator?: ObjectRef | null;
  Owner?: ObjectRef | null;
}
export const PurpleDrool_PushCannon_C: UpdateType<PurpleDrool_PushCannon_C>;

export interface QuestGlyph_StormCenter_C extends ObjectUpdateBase<"QuestGlyph_StormCenter_C"> {
  ServerCurrentLocation?: Vector;
}
export const QuestGlyph_StormCenter_C: UpdateType<QuestGlyph_StormCenter_C>;

export interface Rural_House_Wall_9_C extends ObjectUpdateBase<"Rural_House_Wall_9_C"> {
  bDoorCollisionDisabled?: boolean;
  bDoorOpen?: boolean;
  DoorDesiredRotOffset?: Rotator;
}
export const Rural_House_Wall_9_C: UpdateType<Rural_House_Wall_9_C>;

export interface SM_FORT_Floors_Generic_BasicTile_C extends ObjectUpdateBase<"SM_FORT_Floors_Generic_BasicTile_C"> {
  bAttachmentPlacementBlockedFront?: boolean;
  bInstantDeath?: boolean;
  ProxyGameplayCueDamageMagnitude?: number;
  AbilitySystemComponent?: ObjectRef | null;
  BuildingAttributeSet?: ObjectRef | null;
  ReplicatedMIC?: ObjectRef | null;
}
export const SM_FORT_Floors_Generic_BasicTile_C: UpdateType<SM_FORT_Floors_Generic_BasicTile_C>;

export interface SR_Core_C extends ObjectUpdateBase<"SR_Core_C"> {
  MediaStartTimeFromInit?: number;
  DefaultPlayingIndex?: number;
}
export const SR_Core_C: UpdateType<SR_Core_C>;

export interface SR_Valet_C extends ObjectUpdateBase<"SR_Valet_C"> {
  bAutostartOnEntry?: boolean;
  MediaStartTimeFromInit?: number;
  DefaultPlayingIndex?: number;
}
export const SR_Valet_C: UpdateType<SR_Valet_C>;

export interface TacticalSprintEnergyComponent_C extends ObjectUpdateBase<"TacticalSprintEnergyComponent_C"> {
  bAttributesInitialized?: boolean;
}
export const TacticalSprintEnergyComponent_C: UpdateType<TacticalSprintEnergyComponent_C>;

export interface TacticalSprintEnergyComponent_DBNO_C extends ObjectUpdateBase<"TacticalSprintEnergyComponent_DBNO_C"> {
  bAttributesInitialized?: boolean;
}
export const TacticalSprintEnergyComponent_DBNO_C: UpdateType<TacticalSprintEnergyComponent_DBNO_C>;

export interface TestPlayerDefinitionComponent_C extends ObjectUpdateBase<"TestPlayerDefinitionComponent_C"> {
  BaseObject?: ObjectRef | null;
}
export const TestPlayerDefinitionComponent_C: UpdateType<TestPlayerDefinitionComponent_C>;

export interface TODM_A_Child_Athena_Optimize_C extends ObjectUpdateBase<"TODM_A_Child_Athena_Optimize_C"> {
  bHeightFogEnabled?: boolean;
  bTimeStarted?: boolean;
  TimeOfDay?: number;
  TimeOfDayReplicated?: number;
  TimeOfDaySpeed?: number;
  Owner?: ObjectRef | null;
}
export const TODM_A_Child_Athena_Optimize_C: UpdateType<TODM_A_Child_Athena_Optimize_C>;

export interface TODM_BR_Artemis_C extends ObjectUpdateBase<"TODM_BR_Artemis_C"> {
  bHeightFogEnabled?: boolean;
  bTimeStarted?: boolean;
  TimeOfDay?: number;
  TimeOfDayReplicated?: number;
  TimeOfDaySpeed?: number;
  Owner?: ObjectRef | null;
  WeatherComponent?: ObjectRef | null;
}
export const TODM_BR_Artemis_C: UpdateType<TODM_BR_Artemis_C>;

export interface TODM_BR_C extends ObjectUpdateBase<"TODM_BR_C"> {
  bHeightFogEnabled?: boolean;
  bTimeStarted?: boolean;
  TimeOfDay?: number;
  TimeOfDayReplicated?: number;
  TimeOfDaySpeed?: number;
  Owner?: ObjectRef | null;
}
export const TODM_BR_C: UpdateType<TODM_BR_C>;

export interface TODM_BR_s14_C extends ObjectUpdateBase<"TODM_BR_s14_C"> {
  bHeightFogEnabled?: boolean;
  bTimeStarted?: boolean;
  TimeOfDay?: number;
  TimeOfDayReplicated?: number;
  TimeOfDaySpeed?: number;
  Owner?: ObjectRef | null;
}
export const TODM_BR_s14_C: UpdateType<TODM_BR_s14_C>;

export interface TODM_BR_S8_C extends ObjectUpdateBase<"TODM_BR_S8_C"> {
  bHeightFogEnabled?: boolean;
  bTimeStarted?: boolean;
  TimeOfDay?: number;
  TimeOfDayReplicated?: number;
  TimeOfDaySpeed?: number;
  Owner?: ObjectRef | null;
}
export const TODM_BR_S8_C: UpdateType<TODM_BR_S8_C>;

export interface TODM_BR_S8_Child_C extends ObjectUpdateBase<"TODM_BR_S8_Child_C"> {
  bHeightFogEnabled?: boolean;
  bTimeStarted?: boolean;
  TimeOfDay?: number;
  TimeOfDayReplicated?: number;
  TimeOfDaySpeed?: number;
  Owner?: ObjectRef | null;
}
export const TODM_BR_S8_Child_C: UpdateType<TODM_BR_S8_Child_C>;

export interface ToyOptionsComponent_C extends ObjectUpdateBase<"ToyOptionsComponent_C"> {
  BaseObject?: ObjectRef | null;
}
export const ToyOptionsComponent_C: UpdateType<ToyOptionsComponent_C>;

export interface Trap_LaunchPadThrown_C extends ObjectUpdateBase<"Trap_LaunchPadThrown_C"> {
  bPlayerPlaced?: boolean;
  AttachedTo?: ObjectRef | null;
}
export const Trap_LaunchPadThrown_C: UpdateType<Trap_LaunchPadThrown_C>;

export interface WoodMines_FrameX_C extends ObjectUpdateBase<"WoodMines_FrameX_C"> {
  AbilitySystemComponent?: ObjectRef | null;
  BuildingAttributeSet?: ObjectRef | null;
  Health?: number;
  MaxHealth?: number;
}
export const WoodMines_FrameX_C: UpdateType<WoodMines_FrameX_C>;

export interface ClientKillFeedMessage extends FunctionCallBase<"ClientKillFeedMessage"> {
  bAdded?: boolean;
  FortPSA?: ObjectRef | null;
}
export const ClientKillFeedMessage: UpdateType<ClientKillFeedMessage>;

export interface ClientRemotePlayerDamagedResourceBuilding extends FunctionCallBase<"ClientRemotePlayerDamagedResourceBuilding"> {
  bDestroyed?: boolean;
  bJustHitWeakspot?: boolean;
  PotentialResourceCount?: number;
  BuildingSMActor?: ObjectRef | null;
}
export const ClientRemotePlayerDamagedResourceBuilding: UpdateType<ClientRemotePlayerDamagedResourceBuilding>;

export interface MulticastClientFireExplosionGameplayCues extends FunctionCallBase<"MulticastClientFireExplosionGameplayCues"> {
  PawnInstigator?: ObjectRef | null;
  InstigatorExplosionLocation?: Vector;
  InstigatorExplosionNormal?: Vector;
  LocalSpaceImpactLocation?: Vector;
  LocalSpaceImpactNormal?: Vector;
}
export const MulticastClientFireExplosionGameplayCues: UpdateType<MulticastClientFireExplosionGameplayCues>;

export interface MulticastLinkAnimLayer extends FunctionCallBase<"MulticastLinkAnimLayer"> {
  AnimLayer?: ObjectRef | null;
}
export const MulticastLinkAnimLayer: UpdateType<MulticastLinkAnimLayer>;

export interface MulticastLWProjectile_EndActiveAbility extends FunctionCallBase<"MulticastLWProjectile_EndActiveAbility"> {
  FiringTimestamp?: number;
}
export const MulticastLWProjectile_EndActiveAbility: UpdateType<MulticastLWProjectile_EndActiveAbility>;

export interface MulticastPlayerRebooted extends FunctionCallBase<"MulticastPlayerRebooted"> {
  RebootedPlayerState?: ObjectRef | null;
}
export const MulticastPlayerRebooted: UpdateType<MulticastPlayerRebooted>;

export interface MulticastProjectileRequestUnreliable extends FunctionCallBase<"MulticastProjectileRequestUnreliable"> {
  GravityScale?: number;
  HitscanDistance?: number;
  Lifetime?: number;
  Speed?: number;
  Timestamp?: number;
}
export const MulticastProjectileRequestUnreliable: UpdateType<MulticastProjectileRequestUnreliable>;

export interface MulticastSetWeaponVisibility extends FunctionCallBase<"MulticastSetWeaponVisibility"> {
  bIsVisible?: boolean;
  Weapon?: ObjectRef | null;
}
export const MulticastSetWeaponVisibility: UpdateType<MulticastSetWeaponVisibility>;

export interface MulticastUnlinkAnimLayer extends FunctionCallBase<"MulticastUnlinkAnimLayer"> {
  AnimLayer?: ObjectRef | null;
}
export const MulticastUnlinkAnimLayer: UpdateType<MulticastUnlinkAnimLayer>;

export interface MulticastVehicleInputStateUnreliable extends FunctionCallBase<"MulticastVehicleInputStateUnreliable"> {
  RightAlpha?: number;
  TurnDelta?: number;
}
export const MulticastVehicleInputStateUnreliable: UpdateType<MulticastVehicleInputStateUnreliable>;

export interface OnDataLayerRuntimeStateChanged extends FunctionCallBase<"OnDataLayerRuntimeStateChanged"> {
  InDataLayer?: ObjectRef | null;
}
export const OnDataLayerRuntimeStateChanged: UpdateType<OnDataLayerRuntimeStateChanged>;

export interface AttachNonFishingPickups extends FunctionCallBase<"AttachNonFishingPickups"> {
  InputPin?: ObjectRef | null;
}
export const AttachNonFishingPickups: UpdateType<AttachNonFishingPickups>;

export interface BounceMulticast extends FunctionCallBase<"BounceMulticast"> {
  Actor?: ObjectRef | null;
  position?: Vector;
}
export const BounceMulticast: UpdateType<BounceMulticast>;

export interface CE_PlayWind extends FunctionCallBase<"CE_PlayWind"> {
  Actor?: ObjectRef | null;
}
export const CE_PlayWind: UpdateType<CE_PlayWind>;

export interface ChangeBeaconState extends FunctionCallBase<"ChangeBeaconState"> {
  Active?: boolean;
}
export const ChangeBeaconState: UpdateType<ChangeBeaconState>;

export interface ClientMoveChestLoc extends FunctionCallBase<"ClientMoveChestLoc"> {
  ChestLoc?: Vector;
}
export const ClientMoveChestLoc: UpdateType<ClientMoveChestLoc>;

export interface ClientMoveChestRot extends FunctionCallBase<"ClientMoveChestRot"> {
  ChestRot?: Rotator;
}
export const ClientMoveChestRot: UpdateType<ClientMoveChestRot>;

export interface Destroyed extends FunctionCallBase<"Destroyed"> {
  DamageCauser?: ObjectRef | null;
  DamagedActor?: ObjectRef | null;
  FHitComponent?: ObjectRef | null;
  HitLocation?: Vector;
}
export const Destroyed: UpdateType<Destroyed>;

export interface FireEffect extends FunctionCallBase<"FireEffect"> {
  HitLocation?: Vector;
}
export const FireEffect: UpdateType<FireEffect>;

export interface IgnorePawnCollision extends FunctionCallBase<"IgnorePawnCollision"> {
  Target?: ObjectRef | null;
}
export const IgnorePawnCollision: UpdateType<IgnorePawnCollision>;

export interface LaunchPlayersOffTop extends FunctionCallBase<"LaunchPlayersOffTop"> {
  PlayerPawn?: ObjectRef | null;
}
export const LaunchPlayersOffTop: UpdateType<LaunchPlayersOffTop>;

export interface LocalGlyphChange extends FunctionCallBase<"LocalGlyphChange"> {
  bUnlockGlyph?: boolean;
}
export const LocalGlyphChange: UpdateType<LocalGlyphChange>;

export interface MakeWobbleEffect extends FunctionCallBase<"MakeWobbleEffect"> {
  Center?: Vector;
}
export const MakeWobbleEffect: UpdateType<MakeWobbleEffect>;

export interface MaterialWobble extends FunctionCallBase<"MaterialWobble"> {
  Player?: ObjectRef | null;
  player?: ObjectRef | null;
}
export const MaterialWobble: UpdateType<MaterialWobble>;

export interface MulktiCast_ActivateNSForHangtime extends FunctionCallBase<"MulktiCast_ActivateNSForHangtime"> {
  Activate?: boolean;
}
export const MulktiCast_ActivateNSForHangtime: UpdateType<MulktiCast_ActivateNSForHangtime>;

export interface Multicast_HandleBinding extends FunctionCallBase<"Multicast_HandleBinding"> {
  Actor?: ObjectRef | null;
  HitComp?: ObjectRef | null;
}
export const Multicast_HandleBinding: UpdateType<Multicast_HandleBinding>;

export interface MulticastCountdownEventTriggered extends FunctionCallBase<"MulticastCountdownEventTriggered"> {
  PlayersLeft?: number;
  Location?: Vector;
}
export const MulticastCountdownEventTriggered: UpdateType<MulticastCountdownEventTriggered>;

export interface OnPowerUpReady extends FunctionCallBase<"OnPowerUpReady"> {
  CurrentItemIndex?: number;
  PendingItemIndex?: number;
}
export const OnPowerUpReady: UpdateType<OnPowerUpReady>;

export interface PawnLaunchedCosmetics extends FunctionCallBase<"PawnLaunchedCosmetics"> {
  FiredPlayer?: ObjectRef | null;
}
export const PawnLaunchedCosmetics: UpdateType<PawnLaunchedCosmetics>;

export interface PlayTeleportFX extends FunctionCallBase<"PlayTeleportFX"> {
  PlayerLocation?: Vector;
}
export const PlayTeleportFX: UpdateType<PlayTeleportFX>;

export interface ReplicateKick extends FunctionCallBase<"ReplicateKick"> {
  HitLocation?: Vector;
}
export const ReplicateKick: UpdateType<ReplicateKick>;

export interface RunIn extends FunctionCallBase<"RunIn"> {
  Actor?: ObjectRef | null;
}
export const RunIn: UpdateType<RunIn>;

export interface RunOut extends FunctionCallBase<"RunOut"> {
  Actor?: ObjectRef | null;
}
export const RunOut: UpdateType<RunOut>;

export interface SetLastRoundActive extends FunctionCallBase<"SetLastRoundActive"> {
  SetActive?: boolean;
}
export const SetLastRoundActive: UpdateType<SetLastRoundActive>;

export interface ToggleAmbientFX extends FunctionCallBase<"ToggleAmbientFX"> {
  Active?: boolean;
}
export const ToggleAmbientFX: UpdateType<ToggleAmbientFX>;

export interface ToggleIdleFX extends FunctionCallBase<"ToggleIdleFX"> {
  Activate?: boolean;
}
export const ToggleIdleFX: UpdateType<ToggleIdleFX>;

export interface ToggleLandFX extends FunctionCallBase<"ToggleLandFX"> {
  NewHidden?: boolean;
}
export const ToggleLandFX: UpdateType<ToggleLandFX>;

export interface TriggerDigFX extends FunctionCallBase<"TriggerDigFX"> {
  Location?: Vector;
}
export const TriggerDigFX: UpdateType<TriggerDigFX>;

/** Any type in this file. */
export type FortniteUpdate =
  | AbilitySystemComponent
  | AbilityTask_ApplyRootMotionConstantForce
  | AbilityTask_ApplyRootMotionMoveToForce
  | BuildingFoundation3x3
  | BuildingFoundation5x5
  | ElectroBatAttributeSet
  | EspressoGameplayAttributeSet
  | ExtractionAttributeSet
  | FortBroadcastRemoteClientInfo
  | FortBroadcastSpectatorInfo
  | FortBuildingActorSet
  | FortCurieComponent
  | FortCurieGrassFireReplicator
  | FortHealthSet
  | FortHotfixBlockingVolume
  | FortItemWrapOverrideComponent
  | FortMiniMapComponent_AutoPump
  | FortPawnComponent_AIPatrol
  | FortPlayerPetRepState
  | FortPlayspace
  | FortPoiManager
  | FortRootItemizationInventory
  | FortSafeZoneIndicatorFuture
  | FortVehicleAimingWeaponComp
  | FortWorldSettings
  | InventoryReplicator
  | PlayspaceManagerComponent
  | WorldPartitionDestructibleHLODComponent
  | Athena_GamePhaseLogic_C
  | B_Athena_BuriedChest_Chest_C
  | B_Athena_FloppingRabbit_Wire_C
  | B_Athena_Glider_Generic_Build_A_Brella_C
  | B_Athena_Glider_Generic_C
  | B_Athena_Glider_Generic_Embers_C
  | B_Athena_Glider_Generic_Legacy_C
  | B_Athena_Glider_Generic_Legacy_Umbrella_S11_C
  | B_Athena_Glider_Generic_Legacy_Umbrella_Storm_C
  | B_Athena_Glider_Generic_Mainframe_C
  | B_Athena_Glider_Generic_Umbrella_C
  | B_Athena_Glider_TowerSentinel_Female_C
  | B_Athena_HappyGhost_Wire_C
  | B_Athena_Zipline_Ascender_C
  | B_Athena_Zipline_Ascender_Variant_Child_C
  | B_EmptyBaseGlider_C
  | B_Glider_Assassin_C
  | B_Glider_Reaper_C
  | B_GrappleKnife_Rope_C
  | B_HidingProp_WilliePete_C
  | B_HookshotPickupComponent_C
  | B_MusicPartyRadio_C
  | B_PoolDust_ControllerComponent_C
  | B_PoolDust_GameStateComponent_C
  | B_Toy_Snowball_C
  | B_Toy_Tomato_Standard_C
  | B_ToyFootball_Base_C
  | B_TreelightChain_Hookshot_Rope_v2_C
  | B_ZiplineDeployer_Rope_C
  | Barrel_FishingRod_Container_Athena_C
  | BGA_Athena_FlopperSpawn_World_C
  | BGA_Athena_SCMachine_Pickup_C
  | BGA_Athena_ShieldGenerator_NonPhysics_C
  | BGA_Athena_SilverBlazerCore_Mini_C
  | BGA_CaveEmoteDoor_C
  | BGA_ChomperHead_C
  | BGA_ChomperOpenButton_C
  | BGA_CurlingManager_C
  | BGA_DanceHologram_C
  | BGA_DuckFloaty_NoPhysics_Pirate_C
  | BGA_DuckRaceManager_C
  | BGA_DudeBro_Mini_C
  | BGA_EmoteShieldRegenTrigger_C
  | BGA_ExplosivesDetonator_C
  | BGA_ExplosivesLocation_C
  | BGA_FireBeacon_C
  | BGA_FizzyCloud_C
  | BGA_HornButton_C
  | BGA_MedCloud_Pocket_C
  | BGA_Moonflax_HealingCactus_C
  | BGA_PartySwitch_C
  | BGA_PersonalBubble_Core_C
  | BGA_QuarryStoneCollapse_C
  | BGA_SmokeCloud_C
  | BGA_SuitcaseOfdisappointment_C
  | BGA_TargetLandingSite_C
  | BGA_TargetLaunchSite_C
  | BGA_ValetMod_OffRoadTire_Pickup_C
  | BlastBerryManagerGSC_C
  | BP_ApolloSnowSetup_C
  | BP_Athena_Environmental_ZipLine_C
  | BP_Athena_Environmental_ZipLine_Spline_C
  | BP_Athena_Environmental_ZipLine_Spline_Continuous_C
  | BP_Athena_Event_Components_C
  | BP_Athena_ZipLineDeployer_Spline_C
  | BP_AuraBRActorComp_C
  | BP_BGA_Outdoor_Campfire_A_C
  | BP_Blockout_Doorway_A_A_A_C
  | BP_Blockout_DoubleDoor_A_A_A_C
  | BP_Blockout_DoubleDoor_A_A_C
  | BP_BR_SplineMesh_2025_C
  | BP_BrickBunker_RampOpen_C
  | BP_BrPlayerCompanion_C
  | BP_BrPlayerCompanionComponent_C
  | BP_BurdDecoy_C
  | BP_ExtractionBackpack_Sprite_C
  | BP_FerrisWheel_Zipline_Loop_C
  | BP_FortBRVKPlayspace_C
  | BP_FortPawnComponent_ZiplineDeployer_C
  | BP_FortUserOptionsComponent_Sidekicks_C
  | BP_FrogsPuzzleDoor_Pirate_C
  | BP_FrogsPuzzleTurner_Pirate_C
  | BP_Generic_Game_Countdown_C
  | BP_Hermes_Geyser_C
  | BP_IslandScripting_C
  | BP_LightCone_01_CH5S3_Animated_C
  | BP_LightCone_01_CH7S1_C
  | BP_LightCone_01_CH7S1_Proto_C
  | BP_Museum_Wall_DoubleDoorway_A_A_C
  | BP_OutageFog_TeamMatchupsManager_C
  | BP_Prj_PurpleDrool_M_Boss_C
  | BP_Proj_FlipperBalm_QuickJab_Fist_C
  | BP_ReplayPC_Athena_C
  | BP_ScoutDrone_Spectate_C
  | BP_SlabScripting_C
  | BP_StationProp_UpgradeBench_C
  | BP_StationProp_VendingMachine_E_Assault_C
  | BP_StationProp_VendingMachine_E_Mending_C
  | BP_StationProp_VendingMachine_E_Shotgun_C
  | BP_StationProp_VendingMachine_E_SMG_C
  | BP_SuingClock_TargetedBeamComponent_C
  | BP_SuingClock_TargetedWideAngleBeamComponent_C
  | BP_TheBlockMutator_C
  | BP_Toilet_BurdVault_C
  | BP_TuxedoRope_CircusTent_Small_Roof_OuterCrn_A_A_C
  | BP_UserOptionComponent_Music_C
  | BP_UserOptionComponent_TemporaryTeams_C
  | BP_UserOptionComponent_VoiceChat_C
  | BP_Warehouse_DoubleDoor_A_A_C
  | BP_ZiplineDeployer_Drone_Pole_C
  | C_Athena_FortPawnComponent_Phasing_C
  | C_RiftedWeapons_XPComponent_C
  | C_UpgradedWeapons_XPComponent_C
  | CBGA_Athena_Fireflies_C
  | CBGA_HealthSmall_C
  | CBGA_ShieldsSmall_C
  | CBGA_SpookyMist_C
  | CherrySmoke_DualRevolvers_PawnComponent_C
  | Comp_KeysAndLocks_DisplayCase_MiniMap_C
  | DSA_BR_Ch7S1_C
  | DSA_BR_Ch8S1_C
  | DSA_BR_Delilah_C
  | FeedbackAnnouncerAthena_C
  | Floor_Player_Launch_Pad_Child_RF_C
  | Floor_Player_Launch_Pad_Parent_C
  | FoodBox_Produce_Athena_C
  | FortAthenaMutator_FinalCountdown_C
  | FortWeaponComponent_DualMag_C
  | FortWeaponComponent_TargetModeSelector_Base_C
  | FortWeaponComponent_UnequippedReload_C
  | GA_WM_Optic_ToggleThermal_C
  | GiftBox_Ceiling_Holiday_C
  | GiftBox_Floor_Holiday_C
  | GiftBox_Wall_Holiday_C
  | Halloween_Witch_C
  | Hedge_Low_Rectangle_C
  | LagerManager_C
  | LF_1x1_Foundation_C
  | LF_3x3_Parent_C
  | LF_5x5_Parent_C
  | LF_5x7_Parent_C
  | LF_5x9_Parent_C
  | LF_7x12_Parent_C
  | LF_Athena_POI_15x15_C
  | LF_Athena_POI_25x25_C
  | LF_Athena_POI_50x50_C
  | LF_Athena_POI_7x12_StoneCluster_C
  | LF_Athena_POI_80x80_C
  | LWP_RE_HotRanchBoss_C
  | MultiInteractActorComponent_C
  | NPC_VoiceComponent_C
  | NPCConversationComponent_C
  | NPCConversationComponent_Hireable_C
  | NPCLoopStateComponent_C
  | PersistentFX_DefaultMeshActor_C
  | PlayerClamberingComponent_C
  | PlayerDynamicCapsuleComponent_C
  | PlayerHurdleComponent_C
  | Prop_Athena_BuriedChest_Dirt_C
  | Prop_Athena_BuriedChest_Prepper_Dirt_C
  | Prop_Athena_BuriedChest_Sand_C
  | Prop_Fellable_Boulder_Granite_C
  | Prop_S16_QuestInteractable_TimeTrials_C
  | PurpleDrool_PushCannon_C
  | QuestGlyph_StormCenter_C
  | Rural_House_Wall_9_C
  | SM_FORT_Floors_Generic_BasicTile_C
  | SR_Core_C
  | SR_Valet_C
  | TacticalSprintEnergyComponent_C
  | TacticalSprintEnergyComponent_DBNO_C
  | TestPlayerDefinitionComponent_C
  | TODM_A_Child_Athena_Optimize_C
  | TODM_BR_Artemis_C
  | TODM_BR_C
  | TODM_BR_s14_C
  | TODM_BR_S8_C
  | TODM_BR_S8_Child_C
  | ToyOptionsComponent_C
  | Trap_LaunchPadThrown_C
  | WoodMines_FrameX_C
  | ClientKillFeedMessage
  | ClientRemotePlayerDamagedResourceBuilding
  | MulticastClientFireExplosionGameplayCues
  | MulticastLinkAnimLayer
  | MulticastLWProjectile_EndActiveAbility
  | MulticastPlayerRebooted
  | MulticastProjectileRequestUnreliable
  | MulticastSetWeaponVisibility
  | MulticastUnlinkAnimLayer
  | MulticastVehicleInputStateUnreliable
  | OnDataLayerRuntimeStateChanged
  | AttachNonFishingPickups
  | BounceMulticast
  | CE_PlayWind
  | ChangeBeaconState
  | ClientMoveChestLoc
  | ClientMoveChestRot
  | Destroyed
  | FireEffect
  | IgnorePawnCollision
  | LaunchPlayersOffTop
  | LocalGlyphChange
  | MakeWobbleEffect
  | MaterialWobble
  | MulktiCast_ActivateNSForHangtime
  | Multicast_HandleBinding
  | MulticastCountdownEventTriggered
  | OnPowerUpReady
  | PawnLaunchedCosmetics
  | PlayTeleportFX
  | ReplicateKick
  | RunIn
  | RunOut
  | SetLastRoundActive
  | ToggleAmbientFX
  | ToggleIdleFX
  | ToggleLandFX
  | TriggerDigFX;

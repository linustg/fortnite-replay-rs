# Generated from bindings/play/schema.toml by bindings/generate. Do not edit.
"""More types for ``Replay.play``, with the names that Fortnite has for them."""

from __future__ import annotations

from ._play import FunctionCall, ObjectRef, ObjectUpdate
from ._types import Rotator, Vector

__all__ = [
    "AbilitySystemComponent",
    "AbilityTask_ApplyRootMotionConstantForce",
    "AbilityTask_ApplyRootMotionMoveToForce",
    "BuildingFoundation3x3",
    "BuildingFoundation5x5",
    "ElectroBatAttributeSet",
    "EspressoGameplayAttributeSet",
    "ExtractionAttributeSet",
    "FortBroadcastRemoteClientInfo",
    "FortBroadcastSpectatorInfo",
    "FortBuildingActorSet",
    "FortCurieComponent",
    "FortCurieGrassFireReplicator",
    "FortHealthSet",
    "FortHotfixBlockingVolume",
    "FortItemWrapOverrideComponent",
    "FortMiniMapComponent_AutoPump",
    "FortPawnComponent_AIPatrol",
    "FortPlayerPetRepState",
    "FortPlayspace",
    "FortPoiManager",
    "FortRootItemizationInventory",
    "FortSafeZoneIndicatorFuture",
    "FortVehicleAimingWeaponComp",
    "FortWorldSettings",
    "InventoryReplicator",
    "PlayspaceManagerComponent",
    "WorldPartitionDestructibleHLODComponent",
    "Athena_GamePhaseLogic_C",
    "B_Athena_BuriedChest_Chest_C",
    "B_Athena_FloppingRabbit_Wire_C",
    "B_Athena_Glider_Generic_Build_A_Brella_C",
    "B_Athena_Glider_Generic_C",
    "B_Athena_Glider_Generic_Embers_C",
    "B_Athena_Glider_Generic_Legacy_C",
    "B_Athena_Glider_Generic_Legacy_Umbrella_S11_C",
    "B_Athena_Glider_Generic_Legacy_Umbrella_Storm_C",
    "B_Athena_Glider_Generic_Mainframe_C",
    "B_Athena_Glider_Generic_Umbrella_C",
    "B_Athena_Glider_TowerSentinel_Female_C",
    "B_Athena_HappyGhost_Wire_C",
    "B_Athena_Zipline_Ascender_C",
    "B_Athena_Zipline_Ascender_Variant_Child_C",
    "B_EmptyBaseGlider_C",
    "B_Glider_Assassin_C",
    "B_Glider_Reaper_C",
    "B_GrappleKnife_Rope_C",
    "B_HidingProp_WilliePete_C",
    "B_HookshotPickupComponent_C",
    "B_MusicPartyRadio_C",
    "B_PoolDust_ControllerComponent_C",
    "B_PoolDust_GameStateComponent_C",
    "B_Toy_Snowball_C",
    "B_Toy_Tomato_Standard_C",
    "B_ToyFootball_Base_C",
    "B_TreelightChain_Hookshot_Rope_v2_C",
    "B_ZiplineDeployer_Rope_C",
    "Barrel_FishingRod_Container_Athena_C",
    "BGA_Athena_FlopperSpawn_World_C",
    "BGA_Athena_SCMachine_Pickup_C",
    "BGA_Athena_ShieldGenerator_NonPhysics_C",
    "BGA_Athena_SilverBlazerCore_Mini_C",
    "BGA_CaveEmoteDoor_C",
    "BGA_ChomperHead_C",
    "BGA_ChomperOpenButton_C",
    "BGA_CurlingManager_C",
    "BGA_DanceHologram_C",
    "BGA_DuckFloaty_NoPhysics_Pirate_C",
    "BGA_DuckRaceManager_C",
    "BGA_DudeBro_Mini_C",
    "BGA_EmoteShieldRegenTrigger_C",
    "BGA_ExplosivesDetonator_C",
    "BGA_ExplosivesLocation_C",
    "BGA_FireBeacon_C",
    "BGA_FizzyCloud_C",
    "BGA_HornButton_C",
    "BGA_MedCloud_Pocket_C",
    "BGA_Moonflax_HealingCactus_C",
    "BGA_PartySwitch_C",
    "BGA_PersonalBubble_Core_C",
    "BGA_QuarryStoneCollapse_C",
    "BGA_SmokeCloud_C",
    "BGA_SuitcaseOfdisappointment_C",
    "BGA_TargetLandingSite_C",
    "BGA_TargetLaunchSite_C",
    "BGA_ValetMod_OffRoadTire_Pickup_C",
    "BlastBerryManagerGSC_C",
    "BP_ApolloSnowSetup_C",
    "BP_Athena_Environmental_ZipLine_C",
    "BP_Athena_Environmental_ZipLine_Spline_C",
    "BP_Athena_Environmental_ZipLine_Spline_Continuous_C",
    "BP_Athena_Event_Components_C",
    "BP_Athena_ZipLineDeployer_Spline_C",
    "BP_AuraBRActorComp_C",
    "BP_BGA_Outdoor_Campfire_A_C",
    "BP_Blockout_Doorway_A_A_A_C",
    "BP_Blockout_DoubleDoor_A_A_A_C",
    "BP_Blockout_DoubleDoor_A_A_C",
    "BP_BR_SplineMesh_2025_C",
    "BP_BrickBunker_RampOpen_C",
    "BP_BrPlayerCompanion_C",
    "BP_BrPlayerCompanionComponent_C",
    "BP_BurdDecoy_C",
    "BP_ExtractionBackpack_Sprite_C",
    "BP_FerrisWheel_Zipline_Loop_C",
    "BP_FortBRVKPlayspace_C",
    "BP_FortPawnComponent_ZiplineDeployer_C",
    "BP_FortUserOptionsComponent_Sidekicks_C",
    "BP_FrogsPuzzleDoor_Pirate_C",
    "BP_FrogsPuzzleTurner_Pirate_C",
    "BP_Generic_Game_Countdown_C",
    "BP_Hermes_Geyser_C",
    "BP_IslandScripting_C",
    "BP_LightCone_01_CH5S3_Animated_C",
    "BP_LightCone_01_CH7S1_C",
    "BP_LightCone_01_CH7S1_Proto_C",
    "BP_Museum_Wall_DoubleDoorway_A_A_C",
    "BP_OutageFog_TeamMatchupsManager_C",
    "BP_Prj_PurpleDrool_M_Boss_C",
    "BP_Proj_FlipperBalm_QuickJab_Fist_C",
    "BP_ReplayPC_Athena_C",
    "BP_ScoutDrone_Spectate_C",
    "BP_SlabScripting_C",
    "BP_StationProp_UpgradeBench_C",
    "BP_StationProp_VendingMachine_E_Assault_C",
    "BP_StationProp_VendingMachine_E_Mending_C",
    "BP_StationProp_VendingMachine_E_Shotgun_C",
    "BP_StationProp_VendingMachine_E_SMG_C",
    "BP_SuingClock_TargetedBeamComponent_C",
    "BP_SuingClock_TargetedWideAngleBeamComponent_C",
    "BP_TheBlockMutator_C",
    "BP_Toilet_BurdVault_C",
    "BP_TuxedoRope_CircusTent_Small_Roof_OuterCrn_A_A_C",
    "BP_UserOptionComponent_Music_C",
    "BP_UserOptionComponent_TemporaryTeams_C",
    "BP_UserOptionComponent_VoiceChat_C",
    "BP_Warehouse_DoubleDoor_A_A_C",
    "BP_ZiplineDeployer_Drone_Pole_C",
    "C_Athena_FortPawnComponent_Phasing_C",
    "C_RiftedWeapons_XPComponent_C",
    "C_UpgradedWeapons_XPComponent_C",
    "CBGA_Athena_Fireflies_C",
    "CBGA_HealthSmall_C",
    "CBGA_ShieldsSmall_C",
    "CBGA_SpookyMist_C",
    "CherrySmoke_DualRevolvers_PawnComponent_C",
    "Comp_KeysAndLocks_DisplayCase_MiniMap_C",
    "DSA_BR_Ch7S1_C",
    "DSA_BR_Ch8S1_C",
    "DSA_BR_Delilah_C",
    "FeedbackAnnouncerAthena_C",
    "Floor_Player_Launch_Pad_Child_RF_C",
    "Floor_Player_Launch_Pad_Parent_C",
    "FoodBox_Produce_Athena_C",
    "FortAthenaMutator_FinalCountdown_C",
    "FortWeaponComponent_DualMag_C",
    "FortWeaponComponent_TargetModeSelector_Base_C",
    "FortWeaponComponent_UnequippedReload_C",
    "GA_WM_Optic_ToggleThermal_C",
    "GiftBox_Ceiling_Holiday_C",
    "GiftBox_Floor_Holiday_C",
    "GiftBox_Wall_Holiday_C",
    "Halloween_Witch_C",
    "Hedge_Low_Rectangle_C",
    "LagerManager_C",
    "LF_1x1_Foundation_C",
    "LF_3x3_Parent_C",
    "LF_5x5_Parent_C",
    "LF_5x7_Parent_C",
    "LF_5x9_Parent_C",
    "LF_7x12_Parent_C",
    "LF_Athena_POI_15x15_C",
    "LF_Athena_POI_25x25_C",
    "LF_Athena_POI_50x50_C",
    "LF_Athena_POI_7x12_StoneCluster_C",
    "LF_Athena_POI_80x80_C",
    "LWP_RE_HotRanchBoss_C",
    "MultiInteractActorComponent_C",
    "NPC_VoiceComponent_C",
    "NPCConversationComponent_C",
    "NPCConversationComponent_Hireable_C",
    "NPCLoopStateComponent_C",
    "PersistentFX_DefaultMeshActor_C",
    "PlayerClamberingComponent_C",
    "PlayerDynamicCapsuleComponent_C",
    "PlayerHurdleComponent_C",
    "Prop_Athena_BuriedChest_Dirt_C",
    "Prop_Athena_BuriedChest_Prepper_Dirt_C",
    "Prop_Athena_BuriedChest_Sand_C",
    "Prop_Fellable_Boulder_Granite_C",
    "Prop_S16_QuestInteractable_TimeTrials_C",
    "PurpleDrool_PushCannon_C",
    "QuestGlyph_StormCenter_C",
    "Rural_House_Wall_9_C",
    "SM_FORT_Floors_Generic_BasicTile_C",
    "SR_Core_C",
    "SR_Valet_C",
    "TacticalSprintEnergyComponent_C",
    "TacticalSprintEnergyComponent_DBNO_C",
    "TestPlayerDefinitionComponent_C",
    "TODM_A_Child_Athena_Optimize_C",
    "TODM_BR_Artemis_C",
    "TODM_BR_C",
    "TODM_BR_s14_C",
    "TODM_BR_S8_C",
    "TODM_BR_S8_Child_C",
    "ToyOptionsComponent_C",
    "Trap_LaunchPadThrown_C",
    "WoodMines_FrameX_C",
    "ClientKillFeedMessage",
    "ClientRemotePlayerDamagedResourceBuilding",
    "MulticastClientFireExplosionGameplayCues",
    "MulticastLinkAnimLayer",
    "MulticastLWProjectile_EndActiveAbility",
    "MulticastPlayerRebooted",
    "MulticastProjectileRequestUnreliable",
    "MulticastSetWeaponVisibility",
    "MulticastUnlinkAnimLayer",
    "MulticastVehicleInputStateUnreliable",
    "OnDataLayerRuntimeStateChanged",
    "AttachNonFishingPickups",
    "BounceMulticast",
    "CE_PlayWind",
    "ChangeBeaconState",
    "ClientMoveChestLoc",
    "ClientMoveChestRot",
    "Destroyed",
    "FireEffect",
    "IgnorePawnCollision",
    "LaunchPlayersOffTop",
    "LocalGlyphChange",
    "MakeWobbleEffect",
    "MaterialWobble",
    "MulktiCast_ActivateNSForHangtime",
    "Multicast_HandleBinding",
    "MulticastCountdownEventTriggered",
    "OnPowerUpReady",
    "PawnLaunchedCosmetics",
    "PlayTeleportFX",
    "ReplicateKick",
    "RunIn",
    "RunOut",
    "SetLastRoundActive",
    "ToggleAmbientFX",
    "ToggleIdleFX",
    "ToggleLandFX",
    "TriggerDigFX",
]


class AbilitySystemComponent(ObjectUpdate):
    AvatarActor: ObjectRef | None = None
    OwnerActor: ObjectRef | None = None


class AbilityTask_ApplyRootMotionConstantForce(ObjectUpdate):
    Duration: float | None = None
    Strength: float | None = None
    duration: float | None = None
    ForceName: str | None = None
    WorldDirection: Vector | None = None


class AbilityTask_ApplyRootMotionMoveToForce(ObjectUpdate):
    duration: float | None = None
    ForceName: str | None = None
    PathOffsetCurve: ObjectRef | None = None
    FinishSetVelocity: Vector | None = None
    StartLocation: Vector | None = None
    TargetLocation: Vector | None = None


class BuildingFoundation3x3(ObjectUpdate):
    bFoundationEnabled: bool | None = None
    ReplicatedMIC: ObjectRef | None = None
    Translation: Vector | None = None


class BuildingFoundation5x5(ObjectUpdate):
    bFoundationEnabled: bool | None = None
    Translation: Vector | None = None


class ElectroBatAttributeSet(ObjectUpdate):
    BaseValue: float | None = None
    CurrentValue: float | None = None
    UnclampedBaseValue: float | None = None
    UnclampedCurrentValue: float | None = None


class EspressoGameplayAttributeSet(ObjectUpdate):
    BaseValue: float | None = None
    CurrentValue: float | None = None
    UnclampedBaseValue: float | None = None
    UnclampedCurrentValue: float | None = None


class ExtractionAttributeSet(ObjectUpdate):
    BaseValue: float | None = None
    CurrentValue: float | None = None
    UnclampedBaseValue: float | None = None
    UnclampedCurrentValue: float | None = None


class FortBroadcastRemoteClientInfo(ObjectUpdate):
    bRemoteCanDBNORevive: bool | None = None
    bRemoteIsFullScreenMapActive: bool | None = None
    bRemoteIsInteracting: bool | None = None
    bRemoteIsInventoryActive: bool | None = None
    RemoteRespawnTime: float | None = None
    HitCount: int | None = None
    RemoteBuildingClockwiseRotationCounter: int | None = None
    Owner: ObjectRef | None = None
    ParentObject: ObjectRef | None = None
    RemoteBuildableClass: ObjectRef | None = None
    RemoteEditActor: ObjectRef | None = None


class FortBroadcastSpectatorInfo(ObjectUpdate):
    TotalNumPlayers: int | None = None
    TotalNumTeams: int | None = None


class FortBuildingActorSet(ObjectUpdate):
    bIsClamped: bool | None = None
    Maximum: float | None = None


class FortCurieComponent(ObjectUpdate):
    LastFireFXRelatedStateTime: float | None = None


class FortCurieGrassFireReplicator(ObjectUpdate):
    GrassGridCellSize: Vector | None = None
    GrassGridOrigin: Vector | None = None


class FortHealthSet(ObjectUpdate):
    bIsBaseClamped: bool | None = None
    bIsClamped: bool | None = None
    bIsCurrentClamped: bool | None = None


class FortHotfixBlockingVolume(ObjectUpdate):
    ReplicatedExtent: Vector | None = None


class FortItemWrapOverrideComponent(ObjectUpdate):
    bReplicates: bool | None = None


class FortMiniMapComponent_AutoPump(ObjectUpdate):
    bIsActive: bool | None = None
    CachedMapViewableDistance: float | None = None
    CachedMiniMapViewableDistance: float | None = None


class FortPawnComponent_AIPatrol(ObjectUpdate):
    bIsPatrolling: bool | None = None


class FortPlayerPetRepState(ObjectUpdate):
    GameTimeEnd: float | None = None
    AttachComponent: ObjectRef | None = None
    AttachParent: ObjectRef | None = None
    LookAtTarget: ObjectRef | None = None
    Owner: ObjectRef | None = None
    PetItemDef: ObjectRef | None = None
    Stimuli: ObjectRef | None = None


class FortPlayspace(ObjectUpdate):
    bIsInitialized: bool | None = None
    MatchStartTime: float | None = None


class FortPoiManager(ObjectUpdate):
    GridCountX: int | None = None
    GridCountY: int | None = None
    PoiTagContainerTableSize: int | None = None


class FortRootItemizationInventory(ObjectUpdate):
    InventoryReplicator: ObjectRef | None = None
    Owner: ObjectRef | None = None
    ReplayPawn: ObjectRef | None = None


class FortSafeZoneIndicatorFuture(ObjectUpdate):
    NextNextRadius: float | None = None


class FortVehicleAimingWeaponComp(ObjectUpdate):
    bWeaponEquipped: bool | None = None


class FortWorldSettings(ObjectUpdate):
    TimeDilation: float | None = None
    WorldGravityZ: float | None = None


class InventoryReplicator(ObjectUpdate):
    Owner: ObjectRef | None = None
    RootInventory: ObjectRef | None = None


class PlayspaceManagerComponent(ObjectUpdate):
    bIsActive: bool | None = None
    RootPlayspace: ObjectRef | None = None


class WorldPartitionDestructibleHLODComponent(ObjectUpdate):
    bVisible: bool | None = None
    RelativeLocation: Vector | None = None


class Athena_GamePhaseLogic_C(ObjectUpdate):
    bAircraftIsLocked: bool | None = None
    AircraftStartTime: float | None = None
    SafeZonesStartTime: float | None = None
    ThresholdCeiling: float | None = None
    ThresholdFloor: float | None = None
    WarmupCountdownEndTime: float | None = None
    WarmupCountdownStartTime: float | None = None
    SafeZoneIndicator: ObjectRef | None = None


class B_Athena_BuriedChest_Chest_C(ObjectUpdate):
    bAlreadySearched: bool | None = None
    bCanBeDamaged: bool | None = None
    bDestroyOnPlayerBuildingPlacement: bool | None = None
    ReplicatedLootTier: int | None = None
    SearchAnimationCount: int | None = None
    TimesDug: int | None = None
    SearchingPawn: ObjectRef | None = None
    ChestCurrentRot: Rotator | None = None
    ChestCurrentLoc: Vector | None = None


class B_Athena_FloppingRabbit_Wire_C(ObjectUpdate):
    Instigator: ObjectRef | None = None
    Owner: ObjectRef | None = None
    PlayerPawn: ObjectRef | None = None
    Projectile: ObjectRef | None = None
    Weapon: ObjectRef | None = None


class B_Athena_Glider_Generic_Build_A_Brella_C(ObjectUpdate):
    AttachSocket: str | None = None
    AttachComponent: ObjectRef | None = None
    ParachuteItemDef: ObjectRef | None = None


class B_Athena_Glider_Generic_C(ObjectUpdate):
    bHidden: bool | None = None
    AttachSocket: str | None = None
    AttachComponent: ObjectRef | None = None
    AttachParent: ObjectRef | None = None
    ParachuteItemDef: ObjectRef | None = None
    PlayerPawn: ObjectRef | None = None


class B_Athena_Glider_Generic_Embers_C(ObjectUpdate):
    AttachSocket: str | None = None
    AttachComponent: ObjectRef | None = None
    ParachuteItemDef: ObjectRef | None = None


class B_Athena_Glider_Generic_Legacy_C(ObjectUpdate):
    AttachSocket: str | None = None
    AttachComponent: ObjectRef | None = None
    ParachuteItemDef: ObjectRef | None = None


class B_Athena_Glider_Generic_Legacy_Umbrella_S11_C(ObjectUpdate):
    AttachSocket: str | None = None
    AttachComponent: ObjectRef | None = None
    ParachuteItemDef: ObjectRef | None = None


class B_Athena_Glider_Generic_Legacy_Umbrella_Storm_C(ObjectUpdate):
    AttachSocket: str | None = None
    AttachComponent: ObjectRef | None = None
    ParachuteItemDef: ObjectRef | None = None


class B_Athena_Glider_Generic_Mainframe_C(ObjectUpdate):
    AttachSocket: str | None = None
    AttachComponent: ObjectRef | None = None
    ParachuteItemDef: ObjectRef | None = None


class B_Athena_Glider_Generic_Umbrella_C(ObjectUpdate):
    AttachSocket: str | None = None
    AttachComponent: ObjectRef | None = None
    AttachParent: ObjectRef | None = None
    ParachuteItemDef: ObjectRef | None = None
    PlayerPawn: ObjectRef | None = None


class B_Athena_Glider_TowerSentinel_Female_C(ObjectUpdate):
    AttachSocket: str | None = None
    AttachComponent: ObjectRef | None = None
    ParachuteItemDef: ObjectRef | None = None


class B_Athena_HappyGhost_Wire_C(ObjectUpdate):
    Instigator: ObjectRef | None = None
    Owner: ObjectRef | None = None
    PlayerPawn: ObjectRef | None = None
    Projectile: ObjectRef | None = None
    Weapon: ObjectRef | None = None
    HitNormal: Vector | None = None


class B_Athena_Zipline_Ascender_C(ObjectUpdate):
    bDestroyed: bool | None = None
    bInstantDeath: bool | None = None
    PawnUsingHandle: ObjectRef | None = None


class B_Athena_Zipline_Ascender_Variant_Child_C(ObjectUpdate):
    bDestroyed: bool | None = None
    bInitialized: bool | None = None
    bInstantDeath: bool | None = None
    PawnUsingHandle: ObjectRef | None = None
    EndPosition: Vector | None = None
    InitialSplineEndLocation: Vector | None = None
    StartPosition: Vector | None = None
    TargetSplineEndLocation: Vector | None = None


class B_EmptyBaseGlider_C(ObjectUpdate):
    AttachSocket: str | None = None
    AttachComponent: ObjectRef | None = None
    AttachParent: ObjectRef | None = None
    ParachuteItemDef: ObjectRef | None = None
    PlayerPawn: ObjectRef | None = None


class B_Glider_Assassin_C(ObjectUpdate):
    AttachSocket: str | None = None
    AttachComponent: ObjectRef | None = None
    AttachParent: ObjectRef | None = None
    ParachuteItemDef: ObjectRef | None = None
    PlayerPawn: ObjectRef | None = None


class B_Glider_Reaper_C(ObjectUpdate):
    AttachSocket: str | None = None
    AttachComponent: ObjectRef | None = None
    ParachuteItemDef: ObjectRef | None = None


class B_GrappleKnife_Rope_C(ObjectUpdate):
    Instigator: ObjectRef | None = None
    Owner: ObjectRef | None = None
    PlayerPawn: ObjectRef | None = None
    Projectile: ObjectRef | None = None
    Weapon: ObjectRef | None = None


class B_HidingProp_WilliePete_C(ObjectUpdate):
    bSetSpawnedWaterBody: bool | None = None
    Health: int | None = None
    MaxHealth: int | None = None
    AdjustedLocation: Vector | None = None


class B_HookshotPickupComponent_C(ObjectUpdate):
    bPickupBounced: bool | None = None


class B_MusicPartyRadio_C(ObjectUpdate):
    MediaStartTimeFromInit: float | None = None


class B_PoolDust_ControllerComponent_C(ObjectUpdate):
    bIsSteeringAllowed: bool | None = None


class B_PoolDust_GameStateComponent_C(ObjectUpdate):
    bPoolDustEnabledThisMatch: bool | None = None


class B_Toy_Snowball_C(ObjectUpdate):
    bApplyingBackspin: bool | None = None
    bApplyingLift: bool | None = None
    bDestroyed: bool | None = None
    bPlayerPlaced: bool | None = None
    OwnerPersistentID: int | None = None
    AttachSocket: str | None = None
    Owner: ObjectRef | None = None


class B_Toy_Tomato_Standard_C(ObjectUpdate):
    bApplyingBackspin: bool | None = None
    bApplyingLift: bool | None = None
    bDestroyed: bool | None = None
    bPlayerPlaced: bool | None = None
    OwnerPersistentID: int | None = None
    AttachSocket: str | None = None
    AttachComponent: ObjectRef | None = None
    AttachParent: ObjectRef | None = None
    Owner: ObjectRef | None = None


class B_ToyFootball_Base_C(ObjectUpdate):
    bApplyingBackspin: bool | None = None
    bApplyingLift: bool | None = None
    bDestroyed: bool | None = None
    bPlayerPlaced: bool | None = None
    OwnerPersistentID: int | None = None
    AttachSocket: str | None = None
    Owner: ObjectRef | None = None


class B_TreelightChain_Hookshot_Rope_v2_C(ObjectUpdate):
    bReelIn: bool | None = None
    Instigator: ObjectRef | None = None
    Owner: ObjectRef | None = None
    Projectile: ObjectRef | None = None
    Weapon: ObjectRef | None = None


class B_ZiplineDeployer_Rope_C(ObjectUpdate):
    Instigator: ObjectRef | None = None
    Owner: ObjectRef | None = None
    PlayerPawn: ObjectRef | None = None
    Projectile: ObjectRef | None = None
    Weapon: ObjectRef | None = None


class Barrel_FishingRod_Container_Athena_C(ObjectUpdate):
    bAlreadySearched: bool | None = None
    bDestroyed: bool | None = None
    bInstantDeath: bool | None = None
    SearchAnimationCount: int | None = None
    SearchingPawn: ObjectRef | None = None
    MaxHealth: int | None = None


class BGA_Athena_FlopperSpawn_World_C(ObjectUpdate):
    bDestroyed: bool | None = None
    bHidden: bool | None = None
    bInstantDeath: bool | None = None
    Owner: ObjectRef | None = None
    ReplicatedAbilitySystemComponent: ObjectRef | None = None
    ReplicatedBuildingAttributeSet: ObjectRef | None = None


class BGA_Athena_SCMachine_Pickup_C(ObjectUpdate):
    IsPendingKill: bool | None = None
    SpawnSoundPlayed: bool | None = None
    bDestroyed: bool | None = None
    bHidden: bool | None = None
    bInstantDeath: bool | None = None
    ChipExpirationServerStartTime: float | None = None
    UnHide: int | None = None
    Owner: ObjectRef | None = None
    PlayerState: ObjectRef | None = None


class BGA_Athena_ShieldGenerator_NonPhysics_C(ObjectUpdate):
    bDestroyed: bool | None = None
    bHidden: bool | None = None
    bInstantDeath: bool | None = None
    bResumeSimulation: bool | None = None
    SetFXMode: int | None = None
    AttachComponent: ObjectRef | None = None
    AttachParent: ObjectRef | None = None
    Instigator: ObjectRef | None = None
    Owner: ObjectRef | None = None
    RotationOffset: Rotator | None = None
    GravHitNormal: Vector | None = None
    StopSimServerLocation: Vector | None = None


class BGA_Athena_SilverBlazerCore_Mini_C(ObjectUpdate):
    bAttached: bool | None = None
    bDestroyed: bool | None = None
    bHidden: bool | None = None
    bInstantDeath: bool | None = None
    AttachComponent: ObjectRef | None = None
    AttachParent: ObjectRef | None = None
    Instigator: ObjectRef | None = None
    Owner: ObjectRef | None = None
    SpawnedBGA: ObjectRef | None = None
    RotationOffset: Rotator | None = None


class BGA_CaveEmoteDoor_C(ObjectUpdate):
    IsInsideTriggerAndEmoting: bool | None = None
    bIsValid: bool | None = None


class BGA_ChomperHead_C(ObjectUpdate):
    IsMouthOpen: bool | None = None
    HeadClosedRelativeRotation: Rotator | None = None
    HeadOpenRelativeRotation: Rotator | None = None
    JawClosedRelativeRotation: Rotator | None = None
    JawOpenRelativeRotation: Rotator | None = None


class BGA_ChomperOpenButton_C(ObjectUpdate):
    ButtonIsPressed: bool | None = None


class BGA_CurlingManager_C(ObjectUpdate):
    GameIsActive: bool | None = None
    bIsInvulnerable: bool | None = None
    CurrentTurn: int | None = None
    NumOfTotalRoundsPermitted: int | None = None
    NumTurnsPerTeamPerRound: int | None = None
    TotalTurnsPerGame: int | None = None


class BGA_DanceHologram_C(ObjectUpdate):
    ButtonIsPressed: bool | None = None


class BGA_DuckFloaty_NoPhysics_Pirate_C(ObjectUpdate):
    bIsInvulnerable: bool | None = None
    DuckTeamIndex: int | None = None


class BGA_DuckRaceManager_C(ObjectUpdate):
    bIsInvulnerable: bool | None = None
    NumOfCrateGroupsToSpawn: int | None = None
    OwningWaterBodySpline: ObjectRef | None = None


class BGA_DudeBro_Mini_C(ObjectUpdate):
    IsActive: bool | None = None


class BGA_EmoteShieldRegenTrigger_C(ObjectUpdate):
    PartyHasStrated: bool | None = None
    bIsInvulnerable: bool | None = None


class BGA_ExplosivesDetonator_C(ObjectUpdate):
    AllExplosiveArmed: bool | None = None
    bIsInvulnerable: bool | None = None
    CurrentNumExplosivesArmed: int | None = None
    TotalNumExplosivesToArm: int | None = None
    HandleEndRelativePosition: Vector | None = None
    HandleStartRelativePosition: Vector | None = None


class BGA_ExplosivesLocation_C(ObjectUpdate):
    IsPlaced: bool | None = None
    bIsInvulnerable: bool | None = None


class BGA_FireBeacon_C(ObjectUpdate):
    FireActive: bool | None = None
    CurrentNumFiresStarted: int | None = None
    LootTierToFire: str | None = None
    FireScaleMax: Vector | None = None
    Impulse: Vector | None = None


class BGA_FizzyCloud_C(ObjectUpdate):
    bDestroyed: bool | None = None
    bInstantDeath: bool | None = None
    bResumeSimulation: bool | None = None
    SetFXMode: int | None = None
    Instigator: ObjectRef | None = None
    Owner: ObjectRef | None = None
    GravHitNormal: Vector | None = None
    StopSimServerLocation: Vector | None = None


class BGA_HornButton_C(ObjectUpdate):
    AttachmentActor: ObjectRef | None = None


class BGA_MedCloud_Pocket_C(ObjectUpdate):
    bDestroyed: bool | None = None
    bInstantDeath: bool | None = None
    bResumeSimulation: bool | None = None
    SetFXMode: int | None = None
    AttachComponent: ObjectRef | None = None
    AttachParent: ObjectRef | None = None
    Instigator: ObjectRef | None = None
    Owner: ObjectRef | None = None
    RotationOffset: Rotator | None = None
    GravHitNormal: Vector | None = None
    StopSimServerLocation: Vector | None = None


class BGA_Moonflax_HealingCactus_C(ObjectUpdate):
    bWaitingToRegrow: bool | None = None
    Owner: ObjectRef | None = None


class BGA_PartySwitch_C(ObjectUpdate):
    ButtonIsPressed: bool | None = None
    bIsInvulnerable: bool | None = None


class BGA_PersonalBubble_Core_C(ObjectUpdate):
    bAttached: bool | None = None
    bDestroyed: bool | None = None
    bHidden: bool | None = None
    bInstantDeath: bool | None = None
    AttachSocket: str | None = None
    AttachComponent: ObjectRef | None = None
    AttachParent: ObjectRef | None = None
    Instigator: ObjectRef | None = None
    Owner: ObjectRef | None = None
    SpawnedBGA: ObjectRef | None = None


class BGA_QuarryStoneCollapse_C(ObjectUpdate):
    IsFallingState: bool | None = None
    FinishedDelay: float | None = None


class BGA_SmokeCloud_C(ObjectUpdate):
    bDestroyed: bool | None = None
    bInstantDeath: bool | None = None
    bResumeSimulation: bool | None = None
    SetFXMode: int | None = None
    AttachComponent: ObjectRef | None = None
    AttachParent: ObjectRef | None = None
    Instigator: ObjectRef | None = None
    Owner: ObjectRef | None = None
    RotationOffset: Rotator | None = None
    GravHitNormal: Vector | None = None
    StopSimServerLocation: Vector | None = None


class BGA_SuitcaseOfdisappointment_C(ObjectUpdate):
    OpenTimeSeconds: float | None = None


class BGA_TargetLandingSite_C(ObjectUpdate):
    bIsInvulnerable: bool | None = None
    TargetManagerRef: ObjectRef | None = None


class BGA_TargetLaunchSite_C(ObjectUpdate):
    bIsInvulnerable: bool | None = None
    LauchpadActor: ObjectRef | None = None
    TargetManagerRef: ObjectRef | None = None


class BGA_ValetMod_OffRoadTire_Pickup_C(ObjectUpdate):
    bDestroyed: bool | None = None
    bHidden: bool | None = None
    bInstantDeath: bool | None = None
    RepStartMoving: int | None = None
    JumpCollisionLocation: Vector | None = None


class BlastBerryManagerGSC_C(ObjectUpdate):
    ServerTimeForRespawnsDisabled: float | None = None


class BP_ApolloSnowSetup_C(ObjectUpdate):
    CurrentSnowAltitude: float | None = None
    SnowFalling: float | None = None


class BP_Athena_Environmental_ZipLine_C(ObjectUpdate):
    bInitialized: bool | None = None
    EndPosition: Vector | None = None
    StartPosition: Vector | None = None


class BP_Athena_Environmental_ZipLine_Spline_C(ObjectUpdate):
    bInitialized: bool | None = None
    EndPosition: Vector | None = None
    StartPosition: Vector | None = None


class BP_Athena_Environmental_ZipLine_Spline_Continuous_C(ObjectUpdate):
    bInitialized: bool | None = None
    EndPosition: Vector | None = None
    StartPosition: Vector | None = None


class BP_Athena_Event_Components_C(ObjectUpdate):
    CometPosition: float | None = None
    SpawnLocation: int | None = None


class BP_Athena_ZipLineDeployer_Spline_C(ObjectUpdate):
    bDestroyed: bool | None = None
    bHidden: bool | None = None
    bInitialized: bool | None = None
    bInstantDeath: bool | None = None
    Instigator: ObjectRef | None = None
    PoleA: ObjectRef | None = None
    PoleB: ObjectRef | None = None
    EndPosition: Vector | None = None
    PoleASocketLocation: Vector | None = None
    PoleBSocketLocation: Vector | None = None
    StartPosition: Vector | None = None


class BP_AuraBRActorComp_C(ObjectUpdate):
    IsAuraActive: bool | None = None


class BP_BGA_Outdoor_Campfire_A_C(ObjectUpdate):
    bBeenUsedNative: bool | None = None
    bDestroyed: bool | None = None
    bHasBeenLitNative: bool | None = None
    bStokedNative: bool | None = None
    LitRepBoolNative: int | None = None
    InteractingPawnNative: ObjectRef | None = None


class BP_Blockout_Doorway_A_A_A_C(ObjectUpdate):
    bDestroyed: bool | None = None
    bDoorCollisionDisabled: bool | None = None
    bDoorOpen: bool | None = None
    bFastOpenCloseRequested: bool | None = None
    bMirrored: bool | None = None
    DoorMesh: ObjectRef | None = None
    DoubleDoorMesh: ObjectRef | None = None
    Health: int | None = None
    MaxHealth: int | None = None


class BP_Blockout_DoubleDoor_A_A_A_C(ObjectUpdate):
    DoorMesh: ObjectRef | None = None
    DoubleDoorMesh: ObjectRef | None = None
    Health: int | None = None
    MaxHealth: int | None = None


class BP_Blockout_DoubleDoor_A_A_C(ObjectUpdate):
    bDoorCollisionDisabled: bool | None = None
    bDoorOpen: bool | None = None
    bFastOpenCloseRequested: bool | None = None
    bMirrored: bool | None = None
    DoorMesh: ObjectRef | None = None
    DoubleDoorMesh: ObjectRef | None = None
    Health: int | None = None
    MaxHealth: int | None = None


class BP_BR_SplineMesh_2025_C(ObjectUpdate):
    bDestroyed: bool | None = None
    bInstantDeath: bool | None = None
    bNoCollision: bool | None = None
    StaticMesh: ObjectRef | None = None


class BP_BrickBunker_RampOpen_C(ObjectUpdate):
    bDestroyed: bool | None = None
    bInstantDeath: bool | None = None
    bPlayerPlaced: bool | None = None
    bPlayerPlacedForDestruction: bool | None = None
    ProxyGameplayCueDamageMagnitude: int | None = None
    Health: int | None = None
    MaxHealth: int | None = None


class BP_BrPlayerCompanion_C(ObjectUpdate):
    bHasInteractionRotationOverride: bool | None = None
    bIsRelativeToLeader: bool | None = None
    bIsRunning: bool | None = None
    bServerIsStopping: bool | None = None
    Cooldown: float | None = None
    ReactionTimestamp: float | None = None
    AbilitySystemComponent: ObjectRef | None = None
    Instigator: ObjectRef | None = None
    InteractionRotationOverride: Rotator | None = None
    DestinationOrOffset: Vector | None = None


class BP_BrPlayerCompanionComponent_C(ObjectUpdate):
    bIsRunning: bool | None = None
    PlayerCompanion: ObjectRef | None = None


class BP_BurdDecoy_C(ObjectUpdate):
    bHidden: bool | None = None
    bIsHiddenDecoy: bool | None = None


class BP_ExtractionBackpack_Sprite_C(ObjectUpdate):
    bIsMaxLevel: bool | None = None
    AttachSocket: str | None = None
    AttachParent: ObjectRef | None = None
    ExtractableItemDefinition: ObjectRef | None = None
    Instigator: ObjectRef | None = None
    Owner: ObjectRef | None = None
    OwningPawn: ObjectRef | None = None


class BP_FerrisWheel_Zipline_Loop_C(ObjectUpdate):
    bInitialized: bool | None = None
    EndPosition: Vector | None = None
    StartPosition: Vector | None = None


class BP_FortBRVKPlayspace_C(ObjectUpdate):
    bIsInitialized: bool | None = None
    MatchStartTime: float | None = None


class BP_FortPawnComponent_ZiplineDeployer_C(ObjectUpdate):
    CurrentHeightAboveWorld: float | None = None


class BP_FortUserOptionsComponent_Sidekicks_C(ObjectUpdate):
    BaseObject: ObjectRef | None = None


class BP_FrogsPuzzleDoor_Pirate_C(ObjectUpdate):
    EndLoc: Vector | None = None
    StartLoc: Vector | None = None


class BP_FrogsPuzzleTurner_Pirate_C(ObjectUpdate):
    NextRelativeRotation: Rotator | None = None


class BP_Generic_Game_Countdown_C(ObjectUpdate):
    Stage: int | None = None


class BP_Hermes_Geyser_C(ObjectUpdate):
    IsDisabled: bool | None = None


class BP_IslandScripting_C(ObjectUpdate):
    CachedTime: float | None = None
    IslandPosition: Vector | None = None


class BP_LightCone_01_CH5S3_Animated_C(ObjectUpdate):
    StaticMesh: ObjectRef | None = None


class BP_LightCone_01_CH7S1_C(ObjectUpdate):
    bDestroyed: bool | None = None
    bInstantDeath: bool | None = None
    StaticMesh: ObjectRef | None = None


class BP_LightCone_01_CH7S1_Proto_C(ObjectUpdate):
    StaticMesh: ObjectRef | None = None


class BP_Museum_Wall_DoubleDoorway_A_A_C(ObjectUpdate):
    bDoorCollisionDisabled: bool | None = None
    bDoorOpen: bool | None = None
    bFastOpenCloseRequested: bool | None = None
    DoorMesh: ObjectRef | None = None
    DoubleDoorMesh: ObjectRef | None = None
    Health: int | None = None
    MaxHealth: int | None = None


class BP_OutageFog_TeamMatchupsManager_C(ObjectUpdate):
    bRivalriesClosed: bool | None = None
    FactionsDisabledOpposingSideRowName: str | None = None
    FactionsDisabledOwnSideRowName: str | None = None
    Table: ObjectRef | None = None


class BP_Prj_PurpleDrool_M_Boss_C(ObjectUpdate):
    bHasExploded: bool | None = None
    GravityScale: float | None = None


class BP_Proj_FlipperBalm_QuickJab_Fist_C(ObjectUpdate):
    ReplicatedMaxSpeed: float | None = None
    ResumeSimulationCount: int | None = None
    Instigator: ObjectRef | None = None
    Owner: ObjectRef | None = None


class BP_ReplayPC_Athena_C(ObjectUpdate):
    bTrapsInNoBuild: bool | None = None
    PlayerState: ObjectRef | None = None
    WorldInventory: ObjectRef | None = None


class BP_ScoutDrone_Spectate_C(ObjectUpdate):
    bIsSpeedBoosting: bool | None = None
    bProxyIsCharacterMovementActive: bool | None = None
    ReplayLastTransformUpdateTimeStamp: float | None = None
    Controller: ObjectRef | None = None
    ControllingPlayerState: ObjectRef | None = None
    Instigator: ObjectRef | None = None
    Owner: ObjectRef | None = None


class BP_SlabScripting_C(ObjectUpdate):
    SlabPOIChanged: int | None = None


class BP_StationProp_UpgradeBench_C(ObjectUpdate):
    bIsInitiallyBuilding: bool | None = None
    Health: int | None = None
    MaxHealth: int | None = None


class BP_StationProp_VendingMachine_E_Assault_C(ObjectUpdate):
    bIsInitiallyBuilding: bool | None = None
    bReplicateMovement: bool | None = None
    Health: int | None = None
    MaxHealth: int | None = None


class BP_StationProp_VendingMachine_E_Mending_C(ObjectUpdate):
    bIsInitiallyBuilding: bool | None = None
    bReplicateMovement: bool | None = None
    Health: int | None = None
    MaxHealth: int | None = None


class BP_StationProp_VendingMachine_E_Shotgun_C(ObjectUpdate):
    bIsInitiallyBuilding: bool | None = None
    bReplicateMovement: bool | None = None
    Health: int | None = None
    MaxHealth: int | None = None


class BP_StationProp_VendingMachine_E_SMG_C(ObjectUpdate):
    bIsInitiallyBuilding: bool | None = None
    bReplicateMovement: bool | None = None
    Health: int | None = None
    MaxHealth: int | None = None


class BP_SuingClock_TargetedBeamComponent_C(ObjectUpdate):
    bIsActive: bool | None = None
    bMadeImpact: bool | None = None
    BeamLevel: int | None = None
    BeamEndpoint: Vector | None = None
    BeamStartpoint: Vector | None = None
    BeamTargetingEndpoint: Vector | None = None
    BeamTargetingStartpoint: Vector | None = None
    HitNormal: Vector | None = None


class BP_SuingClock_TargetedWideAngleBeamComponent_C(ObjectUpdate):
    bIsActive: bool | None = None
    bMadeImpact: bool | None = None
    BeamLevel: int | None = None
    BeamRotation: Rotator | None = None
    BeamEndpoint: Vector | None = None
    BeamStartpoint: Vector | None = None
    BeamTargetingEndpoint: Vector | None = None
    BeamTargetingStartpoint: Vector | None = None
    HitNormal: Vector | None = None


class BP_TheBlockMutator_C(ObjectUpdate):
    bContentIsReadyOrFailed: bool | None = None


class BP_Toilet_BurdVault_C(ObjectUpdate):
    bHasBeenFlushed: bool | None = None
    bHasBeenLooted: bool | None = None


class BP_TuxedoRope_CircusTent_Small_Roof_OuterCrn_A_A_C(ObjectUpdate):
    bDestroyed: bool | None = None
    bInstantDeath: bool | None = None
    ProxyGameplayCueDamageMagnitude: int | None = None
    EditingPlayer: ObjectRef | None = None
    TextureData: ObjectRef | None = None
    Health: int | None = None
    MaxHealth: int | None = None


class BP_UserOptionComponent_Music_C(ObjectUpdate):
    BaseObject: ObjectRef | None = None


class BP_UserOptionComponent_TemporaryTeams_C(ObjectUpdate):
    BaseObject: ObjectRef | None = None


class BP_UserOptionComponent_VoiceChat_C(ObjectUpdate):
    BaseObject: ObjectRef | None = None


class BP_Warehouse_DoubleDoor_A_A_C(ObjectUpdate):
    bDoorCollisionDisabled: bool | None = None
    bDoorOpen: bool | None = None
    bFastOpenCloseRequested: bool | None = None
    DoorMesh: ObjectRef | None = None
    DoubleDoorMesh: ObjectRef | None = None


class BP_ZiplineDeployer_Drone_Pole_C(ObjectUpdate):
    bDestroyed: bool | None = None
    bInstantDeath: bool | None = None
    OtherPole: ObjectRef | None = None
    Owner: ObjectRef | None = None
    RegisteredProjectile: ObjectRef | None = None
    ReplicatedAbilitySystemComponent: ObjectRef | None = None
    ReplicatedBuildingAttributeSet: ObjectRef | None = None
    Zipline: ObjectRef | None = None
    OriginalSpawnLocation: Vector | None = None


class C_Athena_FortPawnComponent_Phasing_C(ObjectUpdate):
    TargetedBuilding: ObjectRef | None = None


class C_RiftedWeapons_XPComponent_C(ObjectUpdate):
    ItemXPChangeAmount: float | None = None
    ItemXPPercentage: float | None = None
    ItemXPValue: float | None = None
    PendingPowerUpItemIndex: int | None = None
    SelectedItemIndex: int | None = None


class C_UpgradedWeapons_XPComponent_C(ObjectUpdate):
    ItemXPChangeAmount: float | None = None
    ItemXPPercentage: float | None = None
    ItemXPValue: float | None = None


class CBGA_Athena_Fireflies_C(ObjectUpdate):
    IsEvening: bool | None = None


class CBGA_HealthSmall_C(ObjectUpdate):
    ReplicatedAbilitySystemComponent: ObjectRef | None = None
    ReplicatedBuildingAttributeSet: ObjectRef | None = None


class CBGA_ShieldsSmall_C(ObjectUpdate):
    ReplicatedAbilitySystemComponent: ObjectRef | None = None
    ReplicatedBuildingAttributeSet: ObjectRef | None = None


class CBGA_SpookyMist_C(ObjectUpdate):
    ReplicatedAbilitySystemComponent: ObjectRef | None = None
    ReplicatedBuildingAttributeSet: ObjectRef | None = None


class CherrySmoke_DualRevolvers_PawnComponent_C(ObjectUpdate):
    AirDodgeActive: bool | None = None
    bIsActive: bool | None = None


class Comp_KeysAndLocks_DisplayCase_MiniMap_C(ObjectUpdate):
    bIsActive: bool | None = None
    CachedMiniMapViewableDistance: float | None = None


class DSA_BR_Ch7S1_C(ObjectUpdate):
    Owner: ObjectRef | None = None
    SequencePlayer: ObjectRef | None = None


class DSA_BR_Ch8S1_C(ObjectUpdate):
    Owner: ObjectRef | None = None
    SequencePlayer: ObjectRef | None = None


class DSA_BR_Delilah_C(ObjectUpdate):
    Owner: ObjectRef | None = None
    SequencePlayer: ObjectRef | None = None


class FeedbackAnnouncerAthena_C(ObjectUpdate):
    ReplayLastTransformUpdateTimeStamp: float | None = None
    Instigator: ObjectRef | None = None


class Floor_Player_Launch_Pad_Child_RF_C(ObjectUpdate):
    bCanBeDamaged: bool | None = None
    LaunchServerTime: float | None = None
    AttachedTo: ObjectRef | None = None
    LaunchedPawn: ObjectRef | None = None


class Floor_Player_Launch_Pad_Parent_C(ObjectUpdate):
    LaunchServerTime: float | None = None
    AttachedTo: ObjectRef | None = None


class FoodBox_Produce_Athena_C(ObjectUpdate):
    bAlreadySearched: bool | None = None
    bDestroyed: bool | None = None
    bInstantDeath: bool | None = None
    SearchAnimationCount: int | None = None
    SearchingPawn: ObjectRef | None = None
    MaxHealth: int | None = None


class FortAthenaMutator_FinalCountdown_C(ObjectUpdate):
    bEnabled: bool | None = None
    CountdownStartThreshold: int | None = None
    MultiplePlayersEliminatedDetectionCount: int | None = None
    WarnCountdownStartingSoonThreshold: int | None = None
    WarnMultiplePlayersEliminatedThreshold: int | None = None
    Owner: ObjectRef | None = None


class FortWeaponComponent_DualMag_C(ObjectUpdate):
    IsNextReloadFast: bool | None = None


class FortWeaponComponent_TargetModeSelector_Base_C(ObjectUpdate):
    TargetMode: int | None = None


class FortWeaponComponent_UnequippedReload_C(ObjectUpdate):
    ReloadDuration: float | None = None


class GA_WM_Optic_ToggleThermal_C(ObjectUpdate):
    bIsTargeting: bool | None = None
    CurrentThermalWeapon: ObjectRef | None = None


class GiftBox_Ceiling_Holiday_C(ObjectUpdate):
    bDestroyed: bool | None = None
    bPlayerPlaced: bool | None = None
    bPlayerPlacedForDestruction: bool | None = None
    Health: int | None = None
    MaxHealth: int | None = None


class GiftBox_Floor_Holiday_C(ObjectUpdate):
    bDestroyed: bool | None = None
    bPlayerPlaced: bool | None = None
    bPlayerPlacedForDestruction: bool | None = None
    Health: int | None = None
    MaxHealth: int | None = None


class GiftBox_Wall_Holiday_C(ObjectUpdate):
    bDestroyed: bool | None = None
    bPlayerPlaced: bool | None = None
    bPlayerPlacedForDestruction: bool | None = None
    Health: int | None = None
    MaxHealth: int | None = None


class Halloween_Witch_C(ObjectUpdate):
    IsActive: bool | None = None


class Hedge_Low_Rectangle_C(ObjectUpdate):
    AbilitySystemComponent: ObjectRef | None = None
    BuildingAttributeSet: ObjectRef | None = None


class LagerManager_C(ObjectUpdate):
    LivingWorldManager: ObjectRef | None = None


class LF_1x1_Foundation_C(ObjectUpdate):
    bFoundationEnabled: bool | None = None


class LF_3x3_Parent_C(ObjectUpdate):
    bFoundationEnabled: bool | None = None


class LF_5x5_Parent_C(ObjectUpdate):
    bServerStreamedInLevel: bool | None = None
    Rotation: Rotator | None = None
    Translation: Vector | None = None


class LF_5x7_Parent_C(ObjectUpdate):
    bServerStreamedInLevel: bool | None = None


class LF_5x9_Parent_C(ObjectUpdate):
    bFoundationEnabled: bool | None = None
    bServerStreamedInLevel: bool | None = None
    Translation: Vector | None = None


class LF_7x12_Parent_C(ObjectUpdate):
    bFoundationEnabled: bool | None = None
    LevelToStream: str | None = None
    Translation: Vector | None = None


class LF_Athena_POI_15x15_C(ObjectUpdate):
    bFoundationEnabled: bool | None = None
    Translation: Vector | None = None


class LF_Athena_POI_25x25_C(ObjectUpdate):
    bFoundationEnabled: bool | None = None
    Translation: Vector | None = None


class LF_Athena_POI_50x50_C(ObjectUpdate):
    bFoundationEnabled: bool | None = None
    Translation: Vector | None = None


class LF_Athena_POI_7x12_StoneCluster_C(ObjectUpdate):
    bFoundationEnabled: bool | None = None
    LevelToStream: str | None = None
    Translation: Vector | None = None


class LF_Athena_POI_80x80_C(ObjectUpdate):
    bFoundationEnabled: bool | None = None
    Translation: Vector | None = None


class LWP_RE_HotRanchBoss_C(ObjectUpdate):
    bShouldLevelBeVisible: bool | None = None


class MultiInteractActorComponent_C(ObjectUpdate):
    bIsActive: bool | None = None
    CachedInterpSpeed: float | None = None
    ServerWorldTime: float | None = None
    Time: float | None = None
    Value: float | None = None
    Name: str | None = None
    RowName: str | None = None


class NPC_VoiceComponent_C(ObjectUpdate):
    VoiceSoundBank: ObjectRef | None = None


class NPCConversationComponent_C(ObjectUpdate):
    bCanStartConversation: bool | None = None
    bConversationModeActive: bool | None = None
    ConversationsActive: int | None = None
    CharacterData: ObjectRef | None = None
    ConversationInteractionBoxExtent: Vector | None = None


class NPCConversationComponent_Hireable_C(ObjectUpdate):
    bCanStartConversation: bool | None = None
    bConversationModeActive: bool | None = None
    ConversationsActive: int | None = None
    CharacterData: ObjectRef | None = None
    ConversationInteractionBoxExtent: Vector | None = None


class NPCLoopStateComponent_C(ObjectUpdate):
    bSpawnOutsideTheLoop: bool | None = None


class PersistentFX_DefaultMeshActor_C(ObjectUpdate):
    StaticMeshToLoad: ObjectRef | None = None


class PlayerClamberingComponent_C(ObjectUpdate):
    bIsActive: bool | None = None
    TargetActor: ObjectRef | None = None
    TargetActorComponent: ObjectRef | None = None


class PlayerDynamicCapsuleComponent_C(ObjectUpdate):
    bIsActive: bool | None = None
    CapsuleHalfHeight: float | None = None
    CapsuleRadius: float | None = None


class PlayerHurdleComponent_C(ObjectUpdate):
    bValid: bool | None = None


class Prop_Athena_BuriedChest_Dirt_C(ObjectUpdate):
    NumTimesHit: int | None = None
    Health: int | None = None
    MaxHealth: int | None = None
    Scale3D: Vector | None = None


class Prop_Athena_BuriedChest_Prepper_Dirt_C(ObjectUpdate):
    ChestRotNormal: Vector | None = None


class Prop_Athena_BuriedChest_Sand_C(ObjectUpdate):
    NumTimesHit: int | None = None
    ChestActor: ObjectRef | None = None
    ChestActorPure: ObjectRef | None = None
    ChestObject: ObjectRef | None = None
    ChestObjectPure: ObjectRef | None = None
    Health: int | None = None
    MaxHealth: int | None = None
    ChestRotNormal: Vector | None = None
    Rotation: Vector | None = None
    Scale3D: Vector | None = None


class Prop_Fellable_Boulder_Granite_C(ObjectUpdate):
    bDestroyed: bool | None = None
    Health: int | None = None
    MaxHealth: int | None = None
    FallVector_FX: Vector | None = None


class Prop_S16_QuestInteractable_TimeTrials_C(ObjectUpdate):
    bHidden: bool | None = None
    CP8Location: Vector | None = None


class PurpleDrool_PushCannon_C(ObjectUpdate):
    bMoveStickAcceleratesVehicles: bool | None = None
    bPlayerTorquingRepped: bool | None = None
    bServerIsInUndergroundVolume: bool | None = None
    bSupportCosmeticWrap: bool | None = None
    Instigator: ObjectRef | None = None
    Owner: ObjectRef | None = None


class QuestGlyph_StormCenter_C(ObjectUpdate):
    ServerCurrentLocation: Vector | None = None


class Rural_House_Wall_9_C(ObjectUpdate):
    bDoorCollisionDisabled: bool | None = None
    bDoorOpen: bool | None = None
    DoorDesiredRotOffset: Rotator | None = None


class SM_FORT_Floors_Generic_BasicTile_C(ObjectUpdate):
    bAttachmentPlacementBlockedFront: bool | None = None
    bInstantDeath: bool | None = None
    ProxyGameplayCueDamageMagnitude: int | None = None
    AbilitySystemComponent: ObjectRef | None = None
    BuildingAttributeSet: ObjectRef | None = None
    ReplicatedMIC: ObjectRef | None = None


class SR_Core_C(ObjectUpdate):
    MediaStartTimeFromInit: float | None = None
    DefaultPlayingIndex: int | None = None


class SR_Valet_C(ObjectUpdate):
    bAutostartOnEntry: bool | None = None
    MediaStartTimeFromInit: float | None = None
    DefaultPlayingIndex: int | None = None


class TacticalSprintEnergyComponent_C(ObjectUpdate):
    bAttributesInitialized: bool | None = None


class TacticalSprintEnergyComponent_DBNO_C(ObjectUpdate):
    bAttributesInitialized: bool | None = None


class TestPlayerDefinitionComponent_C(ObjectUpdate):
    BaseObject: ObjectRef | None = None


class TODM_A_Child_Athena_Optimize_C(ObjectUpdate):
    bHeightFogEnabled: bool | None = None
    bTimeStarted: bool | None = None
    TimeOfDay: float | None = None
    TimeOfDayReplicated: float | None = None
    TimeOfDaySpeed: float | None = None
    Owner: ObjectRef | None = None


class TODM_BR_Artemis_C(ObjectUpdate):
    bHeightFogEnabled: bool | None = None
    bTimeStarted: bool | None = None
    TimeOfDay: float | None = None
    TimeOfDayReplicated: float | None = None
    TimeOfDaySpeed: float | None = None
    Owner: ObjectRef | None = None
    WeatherComponent: ObjectRef | None = None


class TODM_BR_C(ObjectUpdate):
    bHeightFogEnabled: bool | None = None
    bTimeStarted: bool | None = None
    TimeOfDay: float | None = None
    TimeOfDayReplicated: float | None = None
    TimeOfDaySpeed: float | None = None
    Owner: ObjectRef | None = None


class TODM_BR_s14_C(ObjectUpdate):
    bHeightFogEnabled: bool | None = None
    bTimeStarted: bool | None = None
    TimeOfDay: float | None = None
    TimeOfDayReplicated: float | None = None
    TimeOfDaySpeed: float | None = None
    Owner: ObjectRef | None = None


class TODM_BR_S8_C(ObjectUpdate):
    bHeightFogEnabled: bool | None = None
    bTimeStarted: bool | None = None
    TimeOfDay: float | None = None
    TimeOfDayReplicated: float | None = None
    TimeOfDaySpeed: float | None = None
    Owner: ObjectRef | None = None


class TODM_BR_S8_Child_C(ObjectUpdate):
    bHeightFogEnabled: bool | None = None
    bTimeStarted: bool | None = None
    TimeOfDay: float | None = None
    TimeOfDayReplicated: float | None = None
    TimeOfDaySpeed: float | None = None
    Owner: ObjectRef | None = None


class ToyOptionsComponent_C(ObjectUpdate):
    BaseObject: ObjectRef | None = None


class Trap_LaunchPadThrown_C(ObjectUpdate):
    bPlayerPlaced: bool | None = None
    AttachedTo: ObjectRef | None = None


class WoodMines_FrameX_C(ObjectUpdate):
    AbilitySystemComponent: ObjectRef | None = None
    BuildingAttributeSet: ObjectRef | None = None
    Health: int | None = None
    MaxHealth: int | None = None


class ClientKillFeedMessage(FunctionCall):
    bAdded: bool | None = None
    FortPSA: ObjectRef | None = None


class ClientRemotePlayerDamagedResourceBuilding(FunctionCall):
    bDestroyed: bool | None = None
    bJustHitWeakspot: bool | None = None
    PotentialResourceCount: int | None = None
    BuildingSMActor: ObjectRef | None = None


class MulticastClientFireExplosionGameplayCues(FunctionCall):
    PawnInstigator: ObjectRef | None = None
    InstigatorExplosionLocation: Vector | None = None
    InstigatorExplosionNormal: Vector | None = None
    LocalSpaceImpactLocation: Vector | None = None
    LocalSpaceImpactNormal: Vector | None = None


class MulticastLinkAnimLayer(FunctionCall):
    AnimLayer: ObjectRef | None = None


class MulticastLWProjectile_EndActiveAbility(FunctionCall):
    FiringTimestamp: float | None = None


class MulticastPlayerRebooted(FunctionCall):
    RebootedPlayerState: ObjectRef | None = None


class MulticastProjectileRequestUnreliable(FunctionCall):
    GravityScale: float | None = None
    HitscanDistance: float | None = None
    Lifetime: float | None = None
    Speed: float | None = None
    Timestamp: float | None = None


class MulticastSetWeaponVisibility(FunctionCall):
    bIsVisible: bool | None = None
    Weapon: ObjectRef | None = None


class MulticastUnlinkAnimLayer(FunctionCall):
    AnimLayer: ObjectRef | None = None


class MulticastVehicleInputStateUnreliable(FunctionCall):
    RightAlpha: float | None = None
    TurnDelta: float | None = None


class OnDataLayerRuntimeStateChanged(FunctionCall):
    InDataLayer: ObjectRef | None = None


class AttachNonFishingPickups(FunctionCall):
    InputPin: ObjectRef | None = None


class BounceMulticast(FunctionCall):
    Actor: ObjectRef | None = None
    position: Vector | None = None


class CE_PlayWind(FunctionCall):
    Actor: ObjectRef | None = None


class ChangeBeaconState(FunctionCall):
    Active: bool | None = None


class ClientMoveChestLoc(FunctionCall):
    ChestLoc: Vector | None = None


class ClientMoveChestRot(FunctionCall):
    ChestRot: Rotator | None = None


class Destroyed(FunctionCall):
    DamageCauser: ObjectRef | None = None
    DamagedActor: ObjectRef | None = None
    FHitComponent: ObjectRef | None = None
    HitLocation: Vector | None = None


class FireEffect(FunctionCall):
    HitLocation: Vector | None = None


class IgnorePawnCollision(FunctionCall):
    Target: ObjectRef | None = None


class LaunchPlayersOffTop(FunctionCall):
    PlayerPawn: ObjectRef | None = None


class LocalGlyphChange(FunctionCall):
    bUnlockGlyph: bool | None = None


class MakeWobbleEffect(FunctionCall):
    Center: Vector | None = None


class MaterialWobble(FunctionCall):
    Player: ObjectRef | None = None
    player: ObjectRef | None = None


class MulktiCast_ActivateNSForHangtime(FunctionCall):
    Activate: bool | None = None


class Multicast_HandleBinding(FunctionCall):
    Actor: ObjectRef | None = None
    HitComp: ObjectRef | None = None


class MulticastCountdownEventTriggered(FunctionCall):
    PlayersLeft: int | None = None
    Location: Vector | None = None


class OnPowerUpReady(FunctionCall):
    CurrentItemIndex: int | None = None
    PendingItemIndex: int | None = None


class PawnLaunchedCosmetics(FunctionCall):
    FiredPlayer: ObjectRef | None = None


class PlayTeleportFX(FunctionCall):
    PlayerLocation: Vector | None = None


class ReplicateKick(FunctionCall):
    HitLocation: Vector | None = None


class RunIn(FunctionCall):
    Actor: ObjectRef | None = None


class RunOut(FunctionCall):
    Actor: ObjectRef | None = None


class SetLastRoundActive(FunctionCall):
    SetActive: bool | None = None


class ToggleAmbientFX(FunctionCall):
    Active: bool | None = None


class ToggleIdleFX(FunctionCall):
    Activate: bool | None = None


class ToggleLandFX(FunctionCall):
    NewHidden: bool | None = None


class TriggerDigFX(FunctionCall):
    Location: Vector | None = None

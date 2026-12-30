# Generated from bindings/play/schema.toml by bindings/generate. Do not edit.
"""The most useful updates, with clean names."""

from __future__ import annotations

from ._play import ArrayItem, FunctionCall, Movement, ObjectRef, ObjectUpdate
from ._types import Rotator, Vector

__all__ = [
    "InventoryItem",
    "PlayerState",
    "PlayerPawn",
    "Inventory",
    "Pickup",
    "Vehicle",
    "BuildingPiece",
    "Container",
    "SupplyDrop",
    "BattleBus",
    "GameState",
    "Storm",
    "Projectile",
    "Weapon",
    "DamageCue",
    "GameplayCue",
    "WeaponReload",
]


class InventoryItem(ArrayItem):
    """An item in an ``Inventory``. ``id`` stays the same while the item is in there."""

    definition: ObjectRef | None = None
    """Name of the item, such as ``WID_Assault_AutoHigh_Athena_SR_Ore_T03``."""
    count: int | None = None
    loaded_ammo: int | None = None
    reserve_ammo: int | None = None
    """For weapons that do not use shared ammunition."""
    level: int | None = None
    durability: float | None = None
    order_index: int | None = None
    slot_number: int | None = None
    """Newer versions only. -1 if the item is not in a slot."""
    parent_inventory: ObjectRef | None = None
    was_gifted: bool | None = None


class PlayerState(ObjectUpdate):
    """The part of a player that everyone knows: identity, team, kills and how they died."""

    unique_id: str | None = None
    """Epic account id. Empty for bots."""
    bot_id: str | None = None
    platform_id: str | None = None
    party_owner_id: str | None = None
    player_name: str | None = None
    """Readable for bots, scrambled for players. The match data has the names of all."""
    player_id: int | None = None
    """Number of the player on the server."""
    is_bot: bool | None = None
    is_spectator: bool | None = None
    platform: str | None = None
    """Code such as ``WIN`` or ``PSN``."""
    level: int | None = None
    """Level of the account in the season."""
    season_level: int | None = None
    """Level as displayed to others."""
    team: ObjectRef | None = None
    team_index: int | None = None
    squad_id: int | None = None
    kills: int | None = None
    team_kills: int | None = None
    place: int | None = None
    is_downed: bool | None = None
    """Knocked down but not out."""
    finisher_or_downer: ObjectRef | None = None
    """Player state of whoever eliminated or downed the player."""
    death_cause: int | None = None
    """Raw ``EDeathCause``. The meaning of the values has changed between game versions."""
    death_distance: float | None = None
    death_location: Vector | None = None
    death_tags: list[str] | None = None
    hero_type: ObjectRef | None = None
    """Definition of the skin."""
    reboot_count: int | None = None
    reboot_available: bool | None = None
    in_aircraft: bool | None = None
    """Still in the battle bus."""
    thanked_bus_driver: bool | None = None
    has_finished_loading: bool | None = None
    has_started_playing: bool | None = None
    is_disconnected: bool | None = None
    is_streamer_mode: bool | None = None
    is_anonymous_mode: bool | None = None
    world_location: Vector | None = None


class PlayerPawn(ObjectUpdate):
    """The body of a player in the world."""

    player_state: ObjectRef | None = None
    """The ``PlayerState`` whose ``actor`` has this id belongs to the same player."""
    movement: Movement | None = None
    view_rotation: Rotator | None = None
    current_weapon: ObjectRef | None = None
    """The ``Weapon`` in the hands."""
    controller: ObjectRef | None = None
    character: ObjectRef | None = None
    """Definition of the skin."""
    backpack: ObjectRef | None = None
    pickaxe: ObjectRef | None = None
    glider: ObjectRef | None = None
    contrail: ObjectRef | None = None
    music_pack: ObjectRef | None = None
    loading_screen: ObjectRef | None = None
    last_emote: ObjectRef | None = None
    banner_icon: str | None = None
    banner_color: str | None = None
    is_crouched: bool | None = None
    is_jumping: bool | None = None
    is_sprinting: bool | None = None
    is_sliding: bool | None = None
    is_targeting: bool | None = None
    """Aiming down sights."""
    is_emoting: bool | None = None
    is_skydiving: bool | None = None
    is_parachute_open: bool | None = None
    is_downed: bool | None = None
    """Knocked down but not out."""
    is_dying: bool | None = None
    in_safe_zone: bool | None = None
    in_storm: bool | None = None
    is_weapon_holstered: bool | None = None
    death_tags: list[str] | None = None
    spawn_time: float | None = None
    last_transform_time: float | None = None


class Inventory(ObjectUpdate):
    """What a player carries. Contains only the changes since the update before."""

    owner: ObjectRef | None = None
    """The player controller, or in newer versions the player state or another object."""
    pawn: ObjectRef | None = None
    """The ``PlayerPawn`` with this inventory."""
    items: list[InventoryItem] | None = None
    """New and changed items."""
    removed_items: list[int] | None = None
    """The ``id`` of every removed item."""


class Pickup(ObjectUpdate):
    """An item that lies on the ground, or that flies there or to a player."""

    definition: ObjectRef | None = None
    """Name of the item."""
    count: int | None = None
    loaded_ammo: int | None = None
    level: int | None = None
    durability: float | None = None
    movement: Movement | None = None
    final_location: Vector | None = None
    initial_location: Vector | None = None
    rest_location: Vector | None = None
    target: ObjectRef | None = None
    """The ``PlayerPawn`` that picks it up."""
    item_owner: ObjectRef | None = None
    dropped_by: ObjectRef | None = None
    combine_target: ObjectRef | None = None
    """Another ``Pickup`` that this one is added to."""
    fly_time: float | None = None
    is_picked_up: bool | None = None
    is_from_container: bool | None = None
    toss_state: int | None = None


class Vehicle(ObjectUpdate):
    """A vehicle that players can drive."""

    movement: Movement | None = None
    max_fuel: float | None = None
    fuel_per_second_driving: float | None = None
    fuel_per_second_boosting: float | None = None


class BuildingPiece(ObjectUpdate):
    """A wall, floor, stair or roof that a player built. ``class_name`` tells the material and shape."""

    health: int | None = None
    max_health: int | None = None
    team_index: int | None = None
    editing_player: ObjectRef | None = None
    is_player_placed: bool | None = None
    is_initially_building: bool | None = None
    is_under_construction: bool | None = None
    is_destroyed: bool | None = None
    is_instant_death: bool | None = None
    is_door_open: bool | None = None
    is_mirrored: bool | None = None


class Container(ObjectUpdate):
    """A chest, ammo box or safe."""

    is_searched: bool | None = None
    searching_pawn: ObjectRef | None = None
    """The ``PlayerPawn`` that opens it."""
    loot_tier: int | None = None
    is_destroyed: bool | None = None


class SupplyDrop(ObjectUpdate):
    """A supply drop or llama."""

    landing_location: Vector | None = None
    final_location: Vector | None = None
    is_opened: bool | None = None
    is_looted: bool | None = None
    is_balloon_popped: bool | None = None
    is_destroyed: bool | None = None


class BattleBus(ObjectUpdate):
    """The battle bus. Times are in seconds of the server, which are not relative to the recording."""

    start_location: Vector | None = None
    start_rotation: Rotator | None = None
    speed: float | None = None
    """Centimetres per second."""
    start_time: float | None = None
    end_time: float | None = None
    drop_start_time: float | None = None
    drop_end_time: float | None = None
    server_time: float | None = None


class GameState(ObjectUpdate):
    """The state of the match."""

    session_id: str | None = None
    match_state: str | None = None
    phase: int | None = None
    safe_zone_phase: int | None = None
    players_left: int | None = None
    teams_left: int | None = None
    bots_left: int | None = None
    team_size: int | None = None
    team_count: int | None = None
    winning_team: int | None = None
    winning_player: ObjectRef | None = None
    recorder: ObjectRef | None = None
    """The ``PlayerState`` of the player who recorded the replay."""
    storm: ObjectRef | None = None
    """The ``Storm``."""
    aircraft_start_time: float | None = None
    safe_zones_start_time: float | None = None
    end_game_start_time: float | None = None
    server_time: float | None = None
    """Seconds on the clock of the server."""


class Storm(ObjectUpdate):
    """The storm. Times are in seconds of the server, which are not relative to the recording."""

    radius: float | None = None
    damage: float | None = None
    phase: int | None = None
    phase_count: int | None = None
    previous_radius: float | None = None
    previous_center: Vector | None = None
    last_radius: float | None = None
    last_center: Vector | None = None
    next_radius: float | None = None
    next_center: Vector | None = None
    next_next_radius: float | None = None
    next_next_center: Vector | None = None
    shrink_start_time: float | None = None
    shrink_end_time: float | None = None


class Projectile(ObjectUpdate):
    """A rocket, grenade, thrown item or similar. Most bullets are not sent as objects."""

    movement: Movement | None = None
    owner: ObjectRef | None = None
    instigator: ObjectRef | None = None
    """The ``PlayerPawn`` that fired it."""
    team_index: int | None = None
    gravity_scale: float | None = None
    max_speed: float | None = None
    hit_location: Vector | None = None
    has_exploded: bool | None = None
    is_being_killed: bool | None = None


class Weapon(ObjectUpdate):
    """A weapon or another item in the hands of a player, such as a pickaxe or bandages."""

    definition: ObjectRef | None = None
    """Name of the item, such as ``WID_Assault_AutoHigh_Athena_SR_Ore_T03``."""
    owner: ObjectRef | None = None
    """The ``PlayerPawn`` that has it."""
    instigator: ObjectRef | None = None
    level: int | None = None
    ammo: int | None = None
    """Loaded ammunition."""
    reserve_ammo: int | None = None
    """For weapons that do not use shared ammunition."""
    last_fire_time: float | None = None
    """In seconds of the server."""
    is_equipping: bool | None = None
    is_reloading: bool | None = None
    is_charging: bool | None = None
    is_hidden: bool | None = None


class DamageCue(FunctionCall):
    """Someone was hit. ``actor`` is the ``PlayerPawn`` that caused the damage."""

    hit_actor: ObjectRef | None = None
    """The ``PlayerPawn`` or object that was hit."""
    other_hit_actor: ObjectRef | None = None
    """A building or object that was hit as well."""
    weapon: ObjectRef | None = None
    """The ``Weapon``."""
    location: Vector | None = None
    damage: float | None = None
    bone: str | None = None
    is_fatal: bool | None = None
    is_critical: bool | None = None
    is_shield: bool | None = None
    """The damage went to the shield."""
    is_shield_destroyed: bool | None = None
    is_shield_applied: bool | None = None
    is_ballistic: bool | None = None
    is_beam: bool | None = None
    is_targeting: bool | None = None
    """Aimed down sights."""
    is_other_fatal: bool | None = None
    """That building or object was destroyed."""
    is_other_critical: bool | None = None


class GameplayCue(FunctionCall):
    """An effect on an actor, such as the sound and look of healing. ``function_name`` tells whether it starts, runs or happens once."""

    cue: str | None = None
    effect: ObjectRef | None = None
    """Definition of the gameplay effect that caused it."""
    level: float | None = None
    ability_level: float | None = None
    source_tags: list[str] | None = None
    target_tags: list[str] | None = None


class WeaponReload(FunctionCall):
    """A ``Weapon`` is reloaded."""

    reload_time: float | None = None
    """Seconds."""
    reload_type: int | None = None

"""The results. Distances are in centimetres, as in the game.

The Rust code creates these by position, and checks that the field names match.
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import Literal, Optional, Union


@dataclass(slots=True)
class Vector:
    x: float
    y: float
    z: float


@dataclass(slots=True)
class Rotator:
    """Rotation in degrees."""

    pitch: float
    yaw: float
    roll: float


@dataclass(slots=True)
class Quat:
    x: float
    y: float
    z: float
    w: float


@dataclass(slots=True)
class Transform:
    rotation: Quat
    translation: Vector
    scale: Vector


@dataclass(slots=True)
class CustomVersion:
    guid: bytes
    version: int


@dataclass(slots=True)
class ReplayInfo:
    """The unencrypted block at the start of the file."""

    file_version: int
    custom_versions: list[CustomVersion]
    length_ms: int
    """Match length. Server replays that were never finalised contain a placeholder."""
    network_version: int
    changelist: int
    friendly_name: str
    is_live: bool
    """True if the recording was still running when the file was written."""
    timestamp_ticks: Optional[int]
    """Recording time as raw .NET-style ticks (100 ns since 0001-01-01), local time."""
    timestamp_unix: Optional[int]
    """Recording time as seconds relative to the Unix epoch, ignoring the time zone."""
    is_compressed: bool
    is_encrypted: bool


@dataclass(slots=True)
class RecordingMetadata:
    min_record_hz: float
    max_record_hz: float
    frame_limit_ms: float
    checkpoint_limit_ms: float
    platform: str
    build_config: int
    build_target: int


@dataclass(slots=True)
class Header:
    """Which build recorded the replay, and how."""

    network_version: int
    custom_versions: list[CustomVersion]
    network_checksum: int
    engine_network_version: int
    game_network_protocol_version: int
    guid: Optional[bytes]
    engine_major: int
    engine_minor: int
    engine_patch: int
    changelist: int
    branch: str
    """Build branch, such as ``++Fortnite+Release-33.11``."""
    game_version: Optional[tuple[int, int]]
    """Fortnite version from the branch name, such as ``(33, 11)``."""
    package_versions: Optional[tuple[int, int, int]]
    """Object versions (UE4, UE5, licensee)."""
    levels: list[tuple[str, int]]
    """Levels and the time in milliseconds at which each became active."""
    flags: int
    game_specific_data: list[str]
    recording: Optional[RecordingMetadata]
    unread_bytes: int
    """Bytes after the last known field. Not zero if a newer version added something."""


@dataclass(slots=True)
class PlayerId:
    type: Literal["Player", "NamedBot", "Bot"]
    value: Optional[str]
    """For players an account id in newer replays and a display name in old ones. None for "Bot"."""


@dataclass(slots=True)
class Participant:
    id: PlayerId
    transform: Optional[Transform]
    """Only recorded in some versions."""


@dataclass(slots=True)
class Elimination:
    eliminated: Participant
    eliminator: Participant
    gun_type: int
    """Raw weapon category. The meaning of the values has changed between game versions."""
    knocked: bool
    """True if the player was only knocked down."""


@dataclass(slots=True)
class MatchStats:
    accuracy: float
    """Hit accuracy from 0 to 1."""
    assists: int
    eliminations: int
    weapon_damage: int
    other_damage: int
    revives: int
    damage_taken: int
    damage_to_structures: int
    materials_gathered: int
    materials_used: int
    total_traveled: int
    """Distance travelled in centimetres."""


@dataclass(slots=True)
class TeamStats:
    position: int
    total_players: int


@dataclass(slots=True)
class ZoneUpdate:
    """The storm moved on to a new safe zone."""

    center: Vector
    radius: float


@dataclass(slots=True)
class CharacterSample:
    position: Vector
    movement: int
    """Raw movement state. The individual values are not documented anywhere."""
    time_s: int
    """Seconds since the start of the replay."""


@dataclass(slots=True)
class CharacterSamples:
    player_id: str
    samples: list[CharacterSample]


@dataclass(slots=True)
class Event:
    """A timestamped event, stored outside of the network stream."""

    id: str
    group: str
    metadata: str
    start_ms: int
    end_ms: int
    version: Optional[int]
    type: Literal[
        "Elimination",
        "MatchStats",
        "TeamStats",
        "ZoneUpdate",
        "CharacterSamples",
        "ActorPositions",
        "PlayerStateEncryptionKey",
        "Timecode",
        "Unknown",
    ]
    """Says what ``data`` contains."""
    data: Union[
        Elimination, MatchStats, TeamStats, ZoneUpdate, list[CharacterSamples], list[Vector], bytes, int
    ]
    """The class named by ``type``, except for these:

    ``CharacterSamples`` and ``ActorPositions`` are lists, ``PlayerStateEncryptionKey`` is bytes,
    ``Timecode`` is a number of ticks of 100 ns since 0001-01-01, and ``Unknown`` is the raw payload.
    """


@dataclass(slots=True)
class Position:
    time: float
    """Seconds since the start of the recording."""
    location: Vector
    rotation: Rotator
    velocity: Vector
    """Centimetres per second."""


@dataclass(slots=True)
class Player:
    net_guid: int
    account_id: Optional[str]
    """Epic account id. Missing for bots and in some anonymised replays."""
    bot_id: Optional[str]
    name: Optional[str]
    is_bot: bool
    platform: Optional[str]
    """Platform code such as ``WIN`` or ``PSN``."""
    level: Optional[int]
    team: Optional[int]
    placement: Optional[int]
    kills: int
    team_kills: int
    character: Optional[str]
    """Object name of the character (skin) definition."""
    positions: list[Position]


@dataclass(slots=True)
class KillFeedEntry:
    time: float
    """Seconds since the start of the recording."""
    kind: Literal["Downed", "Eliminated", "Revived"]
    player: int
    """Index into ``MatchData.players``."""
    by: Optional[int]
    """Index of the player responsible, if any. Can be the player themself."""
    cause: Optional[int]
    """Raw ``EDeathCause``. The meaning of the values has changed between game versions."""
    distance: Optional[float]
    location: Optional[Vector]
    tags: list[str]
    """Gameplay tags describing the weapon and circumstances."""


@dataclass(slots=True)
class Damage:
    """A hit by a player."""

    time: float
    by: int
    """Index into ``MatchData.players``."""
    target: Optional[int]
    """Index of the player who was hit. None for structures and other objects."""
    location: Vector
    amount: float
    is_fatal: bool
    is_critical: bool
    is_shield: bool
    """True if the damage went to the shield."""


@dataclass(slots=True)
class SafeZone:
    """The state of the storm at some point."""

    time: float
    radius: float
    """Current radius."""
    next_radius: float
    next_center: Vector
    shrink_start: float
    """Game time at which the zone starts to shrink. Not relative to the recording."""
    shrink_end: float


@dataclass(slots=True)
class Stats:
    """Counts of what was processed and what had to be skipped."""

    frames: int
    packets: int
    bunches: int
    updates: int
    properties: int
    function_calls: int
    failed_chunks: int
    failed_packets: int
    failed_bunches: int
    orphaned_bunches: int
    unknown_objects: int


@dataclass(slots=True)
class MatchData:
    session_id: Optional[str]
    team_size: Optional[int]
    players: list[Player]
    recorded_by: Optional[int]
    """Index into ``players`` of the player who recorded the replay."""
    kill_feed: list[KillFeedEntry]
    damage: list[Damage]
    safe_zones: list[SafeZone]
    stats: Stats
    """How much of the network stream could be read."""
    unreadable: list[str]
    """Fields without the expected type, as ``class.field``. If this is not empty, the format has
    probably changed in a newer version."""

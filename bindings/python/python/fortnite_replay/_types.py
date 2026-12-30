"""The results. Distances are in centimetres, as in the game.

The Rust code creates these by position, and checks that the field names match.
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import Literal, Optional, Union


@dataclass(slots=True)
class Vector:
    """A position, direction or velocity."""

    x: float
    y: float
    z: float


@dataclass(slots=True)
class Rotator:
    """Rotation in degrees."""

    pitch: float
    """Up and down."""
    yaw: float
    """Around the vertical axis."""
    roll: float
    """Tilt to the side."""


@dataclass(slots=True)
class Quat:
    """A rotation as a quaternion."""

    x: float
    y: float
    z: float
    w: float


@dataclass(slots=True)
class Transform:
    """Where an object is, how it is rotated and its size."""

    rotation: Quat
    """Rotation of the object."""
    translation: Vector
    """Position of the object."""
    scale: Vector
    """Size of the object, as a factor per axis."""


@dataclass(slots=True)
class CustomVersion:
    """Which version of a named subsystem wrote the file."""

    guid: bytes
    """Identifies the subsystem."""
    version: int
    """Its version."""


@dataclass(slots=True)
class ReplayInfo:
    """The unencrypted block at the start of the file."""

    file_version: int
    """Version of the outer file format."""
    custom_versions: list[CustomVersion]
    """Versions of single subsystems. Empty in files from before they were added."""
    length_ms: int
    """Match length. Server replays that were never finalised contain a placeholder."""
    network_version: int
    """Version of the format of the network stream."""
    changelist: int
    """Number of the source revision that the game was built from."""
    friendly_name: str
    """Name of the replay."""
    is_live: bool
    """True if the recording was still running when the file was written."""
    timestamp_ticks: Optional[int]
    """Recording time as raw .NET-style ticks (100 ns since 0001-01-01), local time."""
    timestamp_unix: Optional[int]
    """Recording time as seconds relative to the Unix epoch, ignoring the time zone."""
    is_compressed: bool
    """True if the network stream is compressed."""
    is_encrypted: bool
    """True if the events and the network stream are encrypted. They are decrypted automatically."""


@dataclass(slots=True)
class RecordingMetadata:
    """Settings with which the replay was recorded."""

    min_record_hz: float
    """Lowest number of recorded frames per second."""
    max_record_hz: float
    """Highest number of recorded frames per second."""
    frame_limit_ms: float
    """Time limit for recording a frame, in milliseconds. -1 in some replays."""
    checkpoint_limit_ms: float
    """Time limit per frame for recording a checkpoint, in milliseconds. -1 in some replays."""
    platform: str
    """Platform that recorded the replay."""
    build_config: int
    """Raw value of the engine's build configuration."""
    build_target: int
    """Raw value of the engine's build target type."""


@dataclass(slots=True)
class Header:
    """Which build recorded the replay, and how."""

    network_version: int
    """Version of the format of the network stream."""
    custom_versions: list[CustomVersion]
    """Versions of single subsystems. Empty in replays from before they were added."""
    network_checksum: int
    """Checksum with which the engine compares network versions."""
    engine_network_version: int
    """Version of the engine's network protocol. Most layouts in the network stream depend on it."""
    game_network_protocol_version: int
    """Version of the game's own network protocol. 0 in all replays seen so far."""
    guid: Optional[bytes]
    """Id of the replay. Missing in old versions."""
    engine_major: int
    """Major version of the Unreal Engine. 0 in old versions, which do not record it."""
    engine_minor: int
    """Minor version of the Unreal Engine."""
    engine_patch: int
    """Patch version of the Unreal Engine."""
    changelist: int
    """Number of the source revision that the game was built from."""
    branch: str
    """Build branch, such as ``++Fortnite+Release-33.11``."""
    game_version: Optional[tuple[int, int]]
    """Fortnite version from the branch name, such as ``(33, 11)``."""
    package_versions: Optional[tuple[int, int, int]]
    """Object versions (UE4, UE5, licensee)."""
    levels: list[tuple[str, int]]
    """Levels and the time in milliseconds at which each became active."""
    flags: int
    """Bits that say how the replay was recorded."""
    game_specific_data: list[str]
    """Text that the game added to the header."""
    recording: Optional[RecordingMetadata]
    """Settings of the recording. Missing in old versions."""
    unread_bytes: int
    """Bytes after the last known field. Not zero if a newer version added something."""


@dataclass(slots=True)
class PlayerId:
    """Identifies a player in an event."""

    type: Literal["Player", "NamedBot", "Bot"]
    """Kind of the player."""
    value: Optional[str]
    """For players an account id in newer replays and a display name in old ones. None for "Bot"."""


@dataclass(slots=True)
class Participant:
    """A player in an elimination."""

    id: PlayerId
    """Who it was."""
    transform: Optional[Transform]
    """Only recorded in some versions."""


@dataclass(slots=True)
class Elimination:
    """A player was knocked down or eliminated."""

    eliminated: Participant
    """The player who was hit."""
    eliminator: Participant
    """The player who did it."""
    gun_type: int
    """Raw weapon category. The meaning of the values has changed between game versions."""
    knocked: bool
    """True if the player was only knocked down."""


@dataclass(slots=True)
class MatchStats:
    """What the recording player did in the match."""

    accuracy: float
    """Hit accuracy from 0 to 1."""
    assists: int
    """Number of assists."""
    eliminations: int
    """Number of eliminated players."""
    weapon_damage: int
    """Damage with weapons."""
    other_damage: int
    """Damage by other means."""
    revives: int
    """Number of revived teammates."""
    damage_taken: int
    """Damage that the player took."""
    damage_to_structures: int
    """Damage to structures."""
    materials_gathered: int
    """Amount of gathered building materials."""
    materials_used: int
    """Amount of used building materials."""
    total_traveled: int
    """Distance travelled in centimetres."""


@dataclass(slots=True)
class TeamStats:
    """How the team of the recording player finished."""

    position: int
    """Placement of the team."""
    total_players: int
    """Number of players in the match."""


@dataclass(slots=True)
class ZoneUpdate:
    """The storm moved on to a new safe zone."""

    center: Vector
    """Center of the zone."""
    radius: float
    """Radius in centimetres."""


@dataclass(slots=True)
class CharacterSample:
    """Where a player was at one moment."""

    position: Vector
    """Position of the player."""
    movement: int
    """Raw movement state. The individual values are not documented anywhere."""
    time_s: int
    """Seconds since the start of the replay."""


@dataclass(slots=True)
class CharacterSamples:
    """Where a player was over time."""

    player_id: str
    """Id of the player."""
    samples: list[CharacterSample]
    """The positions, in order of time."""


@dataclass(slots=True)
class Event:
    """A timestamped event, stored outside of the network stream."""

    id: str
    """Name of the event. Unique within the replay."""
    group: str
    """Kind of the event, such as ``playerElim``."""
    metadata: str
    """More about the kind of the event, such as ``AthenaMatchStats``. Depends on the group."""
    start_ms: int
    """Start in milliseconds since the start of the recording."""
    end_ms: int
    """End in milliseconds since the start of the recording."""
    version: Optional[int]
    """The first number of the payload, which is the version of its layout in all known events except
    ``PlayerStateEncryptionKey``."""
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
    """Where a player was at one moment."""

    time: float
    """Seconds since the start of the recording."""
    location: Vector
    """Position in the world."""
    rotation: Rotator
    """Direction in which the character faces."""
    velocity: Vector
    """Centimetres per second."""


@dataclass(slots=True)
class Player:
    """A player or bot in the match."""

    net_guid: int
    """Network id of the player state actor."""
    account_id: Optional[str]
    """Epic account id. Missing for bots and in some anonymised replays."""
    bot_id: Optional[str]
    """Unique id that the match assigned to a bot."""
    name: Optional[str]
    """Display name."""
    is_bot: bool
    """True if this is a bot."""
    platform: Optional[str]
    """Platform code such as ``WIN`` or ``PSN``."""
    level: Optional[int]
    """Season level."""
    team: Optional[int]
    """Index of the team. In some replays, many bots share one index."""
    placement: Optional[int]
    """Final placement. Missing if the replay does not have it."""
    kills: int
    """Number of eliminations by the player."""
    team_kills: int
    """Number of eliminations by the whole team. Not always set in old versions."""
    character: Optional[str]
    """Object name of the character (skin) definition."""
    positions: list[Position]
    """Where the player was, in order of time."""


@dataclass(slots=True)
class KillFeedEntry:
    """A player was knocked down, eliminated or revived."""

    time: float
    """Seconds since the start of the recording."""
    kind: Literal["Downed", "Eliminated", "Revived"]
    """What happened to the player."""
    player: int
    """Index into ``MatchData.players``."""
    by: Optional[int]
    """Index of the player responsible, if any. Can be the player themself."""
    cause: Optional[int]
    """Raw ``EDeathCause``. The meaning of the values has changed between game versions."""
    distance: Optional[float]
    """Distance to the player responsible, in centimetres."""
    location: Optional[Vector]
    """Where it happened."""
    tags: list[str]
    """Gameplay tags describing the weapon and circumstances."""


@dataclass(slots=True)
class Damage:
    """A hit by a player."""

    time: float
    """Seconds since the start of the recording."""
    by: int
    """Index into ``MatchData.players``."""
    target: Optional[int]
    """Index of the player who was hit. None for structures and other objects."""
    location: Vector
    """Where the hit was."""
    amount: float
    """Amount of damage."""
    is_fatal: bool
    """True if the game marked the hit as fatal."""
    is_critical: bool
    """True if it was a critical hit."""
    is_shield: bool
    """True if the damage went to the shield."""


@dataclass(slots=True)
class SafeZone:
    """The state of the storm at some point."""

    time: float
    """Seconds since the start of the recording."""
    radius: float
    """Current radius."""
    next_radius: float
    """Radius of the next zone in centimetres."""
    next_center: Vector
    """Center of the next zone."""
    shrink_start: float
    """Game time at which the zone starts to shrink. Not relative to the recording."""
    shrink_end: float
    """Game time at which the zone stops shrinking. Not relative to the recording."""


@dataclass(slots=True)
class Stats:
    """Counts of what was processed and what had to be skipped."""

    frames: int
    """Frames of the recording."""
    packets: int
    """Network packets."""
    bunches: int
    """Bunches, which are the parts of packets that belong to one actor."""
    updates: int
    """Updates of objects."""
    properties: int
    """Properties in all updates and function calls."""
    function_calls: int
    """Function calls by the server."""
    failed_chunks: int
    """Data chunks that failed to decode or contained an invalid frame."""
    failed_packets: int
    """Packets that could not be read to the end."""
    failed_bunches: int
    """Bunches whose content did not parse."""
    orphaned_bunches: int
    """Continuations of bunches whose beginning is missing."""
    unknown_objects: int
    """Content of objects without known fields. Normal for some classes."""


@dataclass(slots=True)
class MatchData:
    """What happened in the match, as far as the recording player received it. Far away players are
    missing most of their positions, for example."""

    session_id: Optional[str]
    """Id of the match on the servers of the game."""
    team_size: Optional[int]
    """Team size that the server reports. Missing in most versions, and not always what the teams really have."""
    players: list[Player]
    """All players, without spectators."""
    recorded_by: Optional[int]
    """Index into ``players`` of the player who recorded the replay."""
    kill_feed: list[KillFeedEntry]
    """Who was knocked down, eliminated and revived, in order."""
    damage: list[Damage]
    """Hits by players, in order."""
    safe_zones: list[SafeZone]
    """The state of the storm after every change."""
    stats: Stats
    """How much of the network stream could be read."""
    unreadable: list[str]
    """Fields without the expected type, as ``class.field``. If this is not empty, the format has
    probably changed in a newer version."""

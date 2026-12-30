//! Version numbers that gate the layout of various structures.
//!
//! They are plain `u32` constants rather than enums so that replays from future
//! game versions still parse.

/// Versions of the outer file format ([`ReplayInfo::file_version`](crate::ReplayInfo::file_version)).
pub mod file {
    /// The file says whether the network stream is compressed.
    pub const COMPRESSION: u32 = 2;
    /// The file has the time of the recording.
    pub const RECORDED_TIMESTAMP: u32 = 3;
    /// Data chunks have a start and end time.
    pub const STREAM_CHUNK_TIMES: u32 = 4;
    /// The content can be encrypted, and data chunks have their size in memory.
    pub const ENCRYPTION: u32 = 6;
    /// The file has [custom versions](crate::CustomVersion).
    pub const CUSTOM_VERSIONS: u32 = 7;
}

/// Versions of the demo stream ([`Header::network_version`](crate::Header::network_version)).
pub mod network {
    /// The header has the network versions of the engine and the game. Not checked, because older replays are not supported.
    pub const EXTRA_VERSION: u32 = 5;
    /// Frames have the index of the current level.
    pub const MULTIPLE_LEVELS: u32 = 6;
    /// The header has all levels with their times. The oldest supported version.
    pub const LEVEL_NAMES_AND_TIMES: u32 = 7;
    /// The header has [flags](super::header_flags).
    pub const HEADER_FLAGS: u32 = 9;
    /// Frames have exported names and ids.
    pub const LEVEL_STREAMING_FIXES: u32 = 10;
    /// The header has the full engine version and the branch.
    pub const SAVE_FULL_ENGINE_VERSION: u32 = 11;
    /// The header has an id for the replay.
    pub const HEADER_GUID: u32 = 12;
    /// The header has [settings of the recording](crate::RecordingMetadata).
    pub const SAVE_PACKAGE_VERSION_UE: u32 = 17;
    /// The header has the [package versions](crate::Header::package_versions).
    pub const RECORDING_METADATA: u32 = 18;
    /// The header has [custom versions](crate::CustomVersion).
    pub const USE_CUSTOM_VERSION: u32 = 19;
}

/// Versions of the engine's network protocol
/// ([`Header::engine_network_version`](crate::Header::engine_network_version)).
pub mod engine {
    /// The number of channels is no longer limited, so their index is a packed integer.
    pub const MAX_ACTOR_CHANNELS_CUSTOMIZATION: u32 = 3;
    /// New actors have a reference to their level.
    pub const NEW_ACTOR_OVERRIDE_LEVEL: u32 = 5;
    /// The type of a channel is a name instead of a number.
    pub const CHANNEL_NAMES: u32 = 6;
    /// Closed channels have a [reason](crate::net::CloseReason).
    pub const CHANNEL_CLOSE_REASON: u32 = 7;
    /// Packets no longer have a bit for acknowledgements.
    pub const ACKS_INCLUDED_IN_HEADER: u32 = 8;
    /// Exported fields no longer have the name of their type.
    pub const NETEXPORT_SERIALIZATION: u32 = 9;
    /// The names of exported fields can be numbers of built-in names.
    pub const NETEXPORT_SERIALIZE_FIX: u32 = 10;
    /// Fast arrays say whether their elements are delta structs.
    pub const FAST_ARRAY_DELTA_STRUCT: u32 = 11;
    /// The location of new actors can have full precision.
    pub const OPTIONALLY_QUANTIZE_SPAWN_INFO: u32 = 13;
    /// Groups for functions and custom properties have the full path of the class.
    pub const CLASSNETCACHE_FULLNAME: u32 = 15;
    /// New components can name the object that they belong to.
    pub const SUBOBJECT_OUTER_CHAIN: u32 = 18;
    /// Vectors have 64-bit components, with another layout when they are packed.
    pub const PACKED_VECTOR_LWC_SUPPORT: u32 = 23;
    /// Movement can have a frame number and a handle for physics.
    pub const REPMOVE_SERVERFRAME_AND_HANDLE: u32 = 25;
    /// History 21 plus view pitch; behaves like versions before 23 for vectors.
    pub const V21_AND_VIEWPITCH_ONLY: u32 = 26;
    /// Components can be deleted with a flag.
    pub const SUBOBJECT_DESTROY_FLAG: u32 = 30;
    /// Movement can have an acceleration.
    pub const REPMOVE_OPTIONAL_ACCELERATION: u32 = 35;
    /// Bunches and gameplay tags have extra bits for custom exports.
    pub const CUSTOM_EXPORTS: u32 = 36;
}

/// Bits of [`Header::flags`](crate::Header::flags).
pub mod header_flags {
    /// Recorded by a player, and not by the game server.
    pub const CLIENT_RECORDED: u32 = 1 << 0;
    /// Frames have extra data for streamed levels.
    pub const HAS_STREAMING_FIXES: u32 = 1 << 1;
    /// Checkpoints only contain the changes since the one before.
    pub const DELTA_CHECKPOINTS: u32 = 1 << 2;
    /// Frames can have extra data of the game.
    pub const GAME_SPECIFIC_FRAME_DATA: u32 = 1 << 3;
    /// Recorded through a replay connection. This crate does not need it.
    pub const REPLAY_CONNECTION: u32 = 1 << 4;
}

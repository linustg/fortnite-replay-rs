//! Version numbers that gate the layout of various structures.
//!
//! They are plain `u32` constants rather than enums so that replays from future
//! game versions still parse.

/// Versions of the outer file format ([`ReplayInfo::file_version`](crate::ReplayInfo::file_version)).
pub mod file {
    pub const COMPRESSION: u32 = 2;
    pub const RECORDED_TIMESTAMP: u32 = 3;
    pub const STREAM_CHUNK_TIMES: u32 = 4;
    pub const ENCRYPTION: u32 = 6;
    pub const CUSTOM_VERSIONS: u32 = 7;
}

/// Versions of the demo stream ([`Header::network_version`](crate::Header::network_version)).
pub mod network {
    pub const EXTRA_VERSION: u32 = 5;
    pub const MULTIPLE_LEVELS: u32 = 6;
    pub const LEVEL_NAMES_AND_TIMES: u32 = 7;
    pub const HEADER_FLAGS: u32 = 9;
    pub const LEVEL_STREAMING_FIXES: u32 = 10;
    pub const SAVE_FULL_ENGINE_VERSION: u32 = 11;
    pub const HEADER_GUID: u32 = 12;
    pub const SAVE_PACKAGE_VERSION_UE: u32 = 17;
    pub const RECORDING_METADATA: u32 = 18;
    pub const USE_CUSTOM_VERSION: u32 = 19;
}

/// Versions of the engine's network protocol
/// ([`Header::engine_network_version`](crate::Header::engine_network_version)).
pub mod engine {
    pub const MAX_ACTOR_CHANNELS_CUSTOMIZATION: u32 = 3;
    pub const NEW_ACTOR_OVERRIDE_LEVEL: u32 = 5;
    pub const CHANNEL_NAMES: u32 = 6;
    pub const CHANNEL_CLOSE_REASON: u32 = 7;
    pub const ACKS_INCLUDED_IN_HEADER: u32 = 8;
    pub const NETEXPORT_SERIALIZATION: u32 = 9;
    pub const NETEXPORT_SERIALIZE_FIX: u32 = 10;
    pub const FAST_ARRAY_DELTA_STRUCT: u32 = 11;
    pub const OPTIONALLY_QUANTIZE_SPAWN_INFO: u32 = 13;
    pub const CLASSNETCACHE_FULLNAME: u32 = 15;
    pub const SUBOBJECT_OUTER_CHAIN: u32 = 18;
    pub const PACKED_VECTOR_LWC_SUPPORT: u32 = 23;
    pub const REPMOVE_SERVERFRAME_AND_HANDLE: u32 = 25;
    /// History 21 plus view pitch; behaves like versions before 23 for vectors.
    pub const V21_AND_VIEWPITCH_ONLY: u32 = 26;
    pub const SUBOBJECT_DESTROY_FLAG: u32 = 30;
    pub const REPMOVE_OPTIONAL_ACCELERATION: u32 = 35;
    pub const CUSTOM_EXPORTS: u32 = 36;
}

/// Bits of [`Header::flags`](crate::Header::flags).
pub mod header_flags {
    pub const CLIENT_RECORDED: u32 = 1 << 0;
    pub const HAS_STREAMING_FIXES: u32 = 1 << 1;
    pub const DELTA_CHECKPOINTS: u32 = 1 << 2;
    pub const GAME_SPECIFIC_FRAME_DATA: u32 = 1 << 3;
    pub const REPLAY_CONNECTION: u32 = 1 << 4;
}

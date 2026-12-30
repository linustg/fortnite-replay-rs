//! The outer file: info block, chunk list, header, encryption and compression.

use std::borrow::Cow;

use crate::error::{Error, Result};
use crate::event::Event;
use crate::reader::BitReader;
use crate::version::{file, header_flags, network};

const FILE_MAGIC: u32 = 0x1CA2_E27F;
const NETWORK_MAGIC: u32 = 0x2CF5_A13D;

/// A custom version entry: which version of a named subsystem wrote the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct CustomVersion {
    /// Identifies the subsystem.
    pub guid: [u8; 16],
    /// Its version.
    pub version: u32,
}

/// The unencrypted block at the start of the file.
#[derive(Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct ReplayInfo {
    /// See [`crate::version::file`].
    pub file_version: u32,
    /// Versions of single subsystems. Empty in files from before they were added.
    pub custom_versions: Vec<CustomVersion>,
    /// Match length. Server replays that were never finalised contain a placeholder.
    pub length_ms: u32,
    /// See [`crate::version::network`].
    pub network_version: u32,
    /// Number of the source revision that the game was built from.
    pub changelist: u32,
    /// Name of the replay.
    pub friendly_name: String,
    /// True if the recording was still running when the file was written.
    pub is_live: bool,
    /// Recording time as raw .NET-style ticks (100 ns since 0001-01-01), local time.
    pub timestamp_ticks: Option<i64>,
    /// True if the network stream is compressed.
    pub is_compressed: bool,
    /// True if the events and the network stream are encrypted. They are decrypted automatically.
    pub is_encrypted: bool,
    /// Key for the content of the replay. Empty if there is none.
    #[cfg_attr(feature = "serde", serde(skip))]
    pub encryption_key: Vec<u8>,
}

// The key is left out so that it does not end up in logs.
impl std::fmt::Debug for ReplayInfo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReplayInfo")
            .field("file_version", &self.file_version)
            .field("length_ms", &self.length_ms)
            .field("network_version", &self.network_version)
            .field("changelist", &self.changelist)
            .field("friendly_name", &self.friendly_name)
            .field("is_live", &self.is_live)
            .field("timestamp_ticks", &self.timestamp_ticks)
            .field("is_compressed", &self.is_compressed)
            .field("is_encrypted", &self.is_encrypted)
            .finish_non_exhaustive()
    }
}

impl ReplayInfo {
    /// Recording time as seconds relative to the Unix epoch, ignoring the time zone.
    pub fn timestamp_unix(&self) -> Option<i64> {
        self.timestamp_ticks.map(|t| (t & 0x3FFF_FFFF_FFFF_FFFF) / 10_000_000 - 62_135_596_800)
    }
}

/// The header chunk: which build recorded the replay, and how.
#[derive(Debug, Clone, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Header {
    /// See [`crate::version::network`].
    pub network_version: u32,
    /// Versions of single subsystems. Empty in replays from before they were added.
    pub custom_versions: Vec<CustomVersion>,
    /// Checksum with which the engine compares network versions.
    pub network_checksum: u32,
    /// See [`crate::version::engine`]. Most layouts in the network stream depend on it.
    pub engine_network_version: u32,
    /// Version of the game's own network protocol. 0 in all replays seen so far.
    pub game_network_protocol_version: u32,
    /// Id of the replay. Missing in old versions.
    pub guid: Option<[u8; 16]>,
    /// Major version of the Unreal Engine. 0 in old versions, which do not record it.
    pub engine_major: u16,
    /// Minor version of the Unreal Engine.
    pub engine_minor: u16,
    /// Patch version of the Unreal Engine.
    pub engine_patch: u16,
    /// Number of the source revision that the game was built from.
    pub changelist: u32,
    /// Build branch, such as `++Fortnite+Release-33.11`.
    pub branch: String,
    /// Object versions `(UE4, UE5, licensee)`.
    pub package_versions: Option<(u32, u32, u32)>,
    /// Levels and the time in milliseconds at which each became active.
    pub levels: Vec<(String, u32)>,
    /// See [`crate::version::header_flags`].
    pub flags: u32,
    /// Text that the game added to the header.
    pub game_specific_data: Vec<String>,
    /// Settings of the recording. Missing in old versions.
    pub recording: Option<RecordingMetadata>,
    /// Bytes after the last known field. Not zero if a newer version added something.
    pub unread_bytes: usize,
}

/// Settings with which the replay was recorded.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct RecordingMetadata {
    /// Lowest number of recorded frames per second.
    pub min_record_hz: f32,
    /// Highest number of recorded frames per second.
    pub max_record_hz: f32,
    /// Time limit for recording a frame, in milliseconds. -1 in some replays.
    pub frame_limit_ms: f32,
    /// Time limit per frame for recording a checkpoint, in milliseconds. -1 in some replays.
    pub checkpoint_limit_ms: f32,
    /// Platform that recorded the replay.
    pub platform: String,
    /// Raw value of the engine's build configuration.
    pub build_config: u8,
    /// Raw value of the engine's build target type.
    pub build_target: u8,
}

impl Header {
    /// Fortnite version from the branch name, such as `(33, 11)`. `None` for unusual branches.
    pub fn game_version(&self) -> Option<(u32, u32)> {
        let version = self.branch.split("Release-").nth(1)?;
        let mut parts = version.split(['.', '-', '+']);
        let major = parts.next()?.parse().ok()?;
        Some((major, parts.next().and_then(|m| m.parse().ok()).unwrap_or(0)))
    }

    /// Checks one of the [`header_flags`](crate::version::header_flags).
    pub fn has_flag(&self, flag: u32) -> bool {
        self.flags & flag != 0
    }
}

/// What a [`Chunk`] contains.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub enum ChunkKind {
    /// The [`Header`].
    Header,
    /// A piece of the network stream, see [`DataChunk`].
    ReplayData,
    /// The state of the match at one moment, for fast-forwarding. Not decoded by this crate.
    Checkpoint,
    /// An [`Event`].
    Event,
    /// Anything else, with the number from the file.
    Unknown(u32),
}

/// A chunk of the file, still encrypted and compressed.
#[derive(Debug, Clone, Copy)]
pub struct Chunk<'a> {
    /// What the chunk contains.
    pub kind: ChunkKind,
    /// The content.
    pub data: &'a [u8],
}

/// A piece of the recorded network stream.
#[derive(Debug, Clone, Copy)]
pub struct DataChunk<'a> {
    /// Start in milliseconds since the start of the recording.
    pub start_ms: u32,
    /// End in milliseconds since the start of the recording.
    pub end_ms: u32,
    /// Encrypted and compressed payload. See [`Replay::decode_data`].
    pub payload: &'a [u8],
}

/// A parsed replay file, borrowing the bytes it was parsed from.
///
/// [`Replay::parse`] only reads the container and the events, which is fast. The
/// network stream is decoded on demand by [`Replay::play`] or [`Replay::match_data`].
#[derive(Debug, Clone)]
pub struct Replay<'a> {
    /// The block at the start of the file.
    pub info: ReplayInfo,
    /// Which build recorded the replay, and how.
    pub header: Header,
    /// Events from outside of the network stream, in file order.
    pub events: Vec<Event>,
    chunks: Vec<Chunk<'a>>,
    truncated: bool,
}

impl<'a> Replay<'a> {
    /// Reads the container, the header and the events. The network stream is not touched yet.
    ///
    /// Fails if the file is not a replay, or too old or damaged for that. A file that ends
    /// early is fine, see [`Replay::is_truncated`].
    pub fn parse(data: &'a [u8]) -> Result<Self> {
        let mut r = BitReader::new(data, 0);
        let info = read_info(&mut r)?;
        if info.is_encrypted && info.encryption_key.len() != 32 {
            return Err(Error::MissingEncryptionKey);
        }

        let mut chunks = Vec::new();
        let mut truncated = false;
        while !r.is_empty() {
            match read_chunk(&mut r) {
                Ok(chunk) => chunks.push(chunk),
                // A crash while recording cuts off the last chunk. Keep what is there.
                Err(_) => {
                    truncated = true;
                    break;
                }
            }
        }

        let header = chunks.iter().find(|c| c.kind == ChunkKind::Header).ok_or(Error::MissingHeader)?;
        let header = read_header(header.data)?;
        let mut replay = Self { info, header, events: Vec::new(), chunks, truncated };
        let events = replay.chunks.iter().filter(|c| c.kind == ChunkKind::Event);
        replay.events = events.map(|c| Event::parse(&replay, c.data)).collect::<Result<_>>()?;
        Ok(replay)
    }

    /// All chunks in file order.
    pub fn chunks(&self) -> &[Chunk<'a>] {
        &self.chunks
    }

    /// True if the file ends in the middle of a chunk. Everything before that was still parsed.
    pub fn is_truncated(&self) -> bool {
        self.truncated
    }

    /// The network stream chunks, in order.
    pub fn data_chunks(&self) -> impl Iterator<Item = Result<DataChunk<'a>>> + '_ {
        self.chunks.iter().filter(|c| c.kind == ChunkKind::ReplayData).map(|c| self.read_data_chunk(c.data))
    }

    pub(crate) fn read_data_chunk(&self, data: &'a [u8]) -> Result<DataChunk<'a>> {
        let mut r = BitReader::new(data, 0);
        let (mut start_ms, mut end_ms, mut len) = (0, self.info.length_ms, data.len());
        if self.info.file_version >= file::STREAM_CHUNK_TIMES {
            start_ms = r.u32()?;
            end_ms = r.u32()?;
            len = r.u32()? as usize;
        }
        if self.info.file_version >= file::ENCRYPTION {
            r.u32()?; // size in memory
        }
        Ok(DataChunk { start_ms, end_ms, payload: r.byte_slice(len)? })
    }

    /// Decrypts and decompresses the payload of a data chunk or checkpoint.
    pub fn decode_data<'b>(&self, payload: &'b [u8]) -> Result<Cow<'b, [u8]>> {
        let plain = self.decrypt(payload)?;
        if !self.info.is_compressed {
            return Ok(plain);
        }
        let mut r = BitReader::new(&plain, 0);
        let decompressed = r.u32()? as usize;
        let compressed = r.u32()? as usize;
        crate::codec::decompress(r.byte_slice(compressed)?, decompressed).map(Cow::Owned)
    }

    /// Decrypts a payload if the replay is encrypted.
    pub fn decrypt<'b>(&self, payload: &'b [u8]) -> Result<Cow<'b, [u8]>> {
        if self.info.is_encrypted {
            crate::codec::decrypt(payload, &self.info.encryption_key).map(Cow::Owned)
        } else {
            Ok(Cow::Borrowed(payload))
        }
    }
}

fn read_chunk<'a>(r: &mut BitReader<'a>) -> Result<Chunk<'a>> {
    let kind = match r.u32()? {
        0 => ChunkKind::Header,
        1 => ChunkKind::ReplayData,
        2 => ChunkKind::Checkpoint,
        3 => ChunkKind::Event,
        other => ChunkKind::Unknown(other),
    };
    let len = r.u32()? as usize;
    Ok(Chunk { kind, data: r.byte_slice(len)? })
}

fn read_custom_versions(r: &mut BitReader) -> Result<Vec<CustomVersion>> {
    let count = r.u32()?;
    (0..count).map(|_| Ok(CustomVersion { guid: read_guid(r)?, version: r.u32()? })).collect()
}

pub(crate) fn read_guid(r: &mut BitReader) -> Result<[u8; 16]> {
    let mut guid = [0; 16];
    guid.copy_from_slice(&r.bytes(16)?);
    Ok(guid)
}

fn read_info(r: &mut BitReader) -> Result<ReplayInfo> {
    let magic = r.u32()?;
    if magic != FILE_MAGIC {
        return Err(Error::NotAReplay(magic));
    }
    let file_version = r.u32()?;
    let custom_versions = if file_version >= file::CUSTOM_VERSIONS { read_custom_versions(r)? } else { Vec::new() };
    let mut info = ReplayInfo {
        file_version,
        custom_versions,
        length_ms: r.u32()?,
        network_version: r.u32()?,
        changelist: r.u32()?,
        // The name is padded with spaces so that it can be edited in place.
        friendly_name: r.string()?.trim_end().to_owned(),
        is_live: r.bool32()?,
        timestamp_ticks: None,
        is_compressed: false,
        is_encrypted: false,
        encryption_key: Vec::new(),
    };
    if file_version >= file::RECORDED_TIMESTAMP {
        info.timestamp_ticks = Some(r.i64()?);
    }
    if file_version >= file::COMPRESSION {
        info.is_compressed = r.bool32()?;
    }
    if file_version >= file::ENCRYPTION {
        info.is_encrypted = r.bool32()?;
        let len = r.u32()? as usize;
        info.encryption_key = r.bytes(len)?;
    }
    Ok(info)
}

fn read_header(data: &[u8]) -> Result<Header> {
    let r = &mut BitReader::new(data, 0);
    let magic = r.u32()?;
    if magic != NETWORK_MAGIC {
        return Err(Error::InvalidHeaderMagic(magic));
    }
    let version = r.u32()?;
    if version < network::LEVEL_NAMES_AND_TIMES {
        return Err(Error::UnsupportedVersion { what: "network", version });
    }
    let mut h = Header { network_version: version, ..Header::default() };
    if version >= network::USE_CUSTOM_VERSION {
        h.custom_versions = read_custom_versions(r)?;
    }
    h.network_checksum = r.u32()?;
    h.engine_network_version = r.u32()?;
    h.game_network_protocol_version = r.u32()?;
    if version >= network::HEADER_GUID {
        h.guid = Some(read_guid(r)?);
    }
    if version >= network::SAVE_FULL_ENGINE_VERSION {
        h.engine_major = r.u16()?;
        h.engine_minor = r.u16()?;
        h.engine_patch = r.u16()?;
        h.changelist = r.u32()?;
        h.branch = r.string()?;
    } else {
        h.changelist = r.u32()?;
    }
    if version >= network::RECORDING_METADATA {
        h.package_versions = Some((r.u32()?, r.u32()?, r.u32()?));
    }
    let levels = r.u32()?;
    h.levels = (0..levels).map(|_| Ok((r.string()?, r.u32()?))).collect::<Result<_>>()?;
    if version >= network::HEADER_FLAGS {
        h.flags = r.u32()?;
    }
    let count = r.u32()?;
    h.game_specific_data = (0..count).map(|_| r.string()).collect::<Result<_>>()?;
    if version >= network::SAVE_PACKAGE_VERSION_UE {
        h.recording = Some(RecordingMetadata {
            min_record_hz: r.f32()?,
            max_record_hz: r.f32()?,
            frame_limit_ms: r.f32()?,
            checkpoint_limit_ms: r.f32()?,
            platform: r.string()?,
            build_config: r.u8()?,
            build_target: r.u8()?,
        });
    }
    h.unread_bytes = r.remaining_bits() / 8;
    Ok(h)
}

impl Header {
    /// True if the recording client was a player, as opposed to the game server.
    pub fn is_client_recorded(&self) -> bool {
        self.has_flag(header_flags::CLIENT_RECORDED)
    }
}

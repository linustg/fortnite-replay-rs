//! JavaScript bindings. This creates plain objects; `index.js` is the public interface.

mod play;

use fortnite_replay as core;
use js_sys::{Array, BigInt, Float64Array, Object, Reflect, Uint8Array, Uint32Array};
use wasm_bindgen::prelude::*;

/// Converts a result of the Rust library to its JavaScript counterpart.
trait ToJs {
    fn to_js(&self) -> JsValue;
}

macro_rules! numbers {
    ($($type:ty),*) => {$(
        impl ToJs for $type {
            fn to_js(&self) -> JsValue {
                JsValue::from_f64(f64::from(*self))
            }
        }
    )*};
}
numbers!(u8, u16, u32, i32, f32, f64);

impl ToJs for usize {
    fn to_js(&self) -> JsValue {
        JsValue::from_f64(*self as f64)
    }
}

/// Only used for counters, which stay far below 2^53.
impl ToJs for u64 {
    fn to_js(&self) -> JsValue {
        JsValue::from_f64(*self as f64)
    }
}

/// Only used for ticks, which are above 2^53.
impl ToJs for i64 {
    fn to_js(&self) -> JsValue {
        BigInt::from(*self).into()
    }
}

impl ToJs for bool {
    fn to_js(&self) -> JsValue {
        JsValue::from_bool(*self)
    }
}

impl ToJs for str {
    fn to_js(&self) -> JsValue {
        JsValue::from_str(self)
    }
}

impl ToJs for String {
    fn to_js(&self) -> JsValue {
        self.as_str().to_js()
    }
}

impl<T: ToJs> ToJs for Option<T> {
    fn to_js(&self) -> JsValue {
        self.as_ref().map_or(JsValue::NULL, T::to_js)
    }
}

impl<T: ToJs> ToJs for Vec<T> {
    fn to_js(&self) -> JsValue {
        array(self)
    }
}

/// Ids and keys become a `Uint8Array`.
impl<const N: usize> ToJs for [u8; N] {
    fn to_js(&self) -> JsValue {
        Uint8Array::from(&self[..]).into()
    }
}

impl<A: ToJs, B: ToJs> ToJs for (A, B) {
    fn to_js(&self) -> JsValue {
        Array::of2(&self.0.to_js(), &self.1.to_js()).into()
    }
}

impl<A: ToJs, B: ToJs, C: ToJs> ToJs for (A, B, C) {
    fn to_js(&self) -> JsValue {
        Array::of3(&self.0.to_js(), &self.1.to_js(), &self.2.to_js()).into()
    }
}

fn array<'a, T: ToJs + 'a>(items: impl IntoIterator<Item = &'a T>) -> JsValue {
    items.into_iter().map(ToJs::to_js).collect::<Array>().into()
}

fn camel_case(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut upper = false;
    for c in name.chars() {
        match c {
            '_' => upper = true,
            c if upper => {
                out.push(c.to_ascii_uppercase());
                upper = false;
            }
            c => out.push(c),
        }
    }
    out
}

/// Creates an object with the fields in camel case.
macro_rules! object {
    ($($field:ident: $value:expr),* $(,)?) => {{
        thread_local! {
            static KEYS: Vec<JsValue> = [$(stringify!($field)),*].iter().map(|f| camel_case(f).to_js()).collect();
        }
        let object = Object::new();
        KEYS.with(|keys| {
            let mut keys = keys.iter();
            $(
                // Setting a property of a new plain object cannot fail.
                let _ = Reflect::set(&object, keys.next().unwrap_throw(), &$value);
            )*
        });
        JsValue::from(object)
    }};
}

/// Converts structs field by field. This stops compiling if the library adds or removes a field.
macro_rules! structs {
    ($($path:path { $($field:ident),* $(,)? })*) => {$(
        impl ToJs for $path {
            fn to_js(&self) -> JsValue {
                use $path as Source;
                let Source { $($field),* } = self;
                object! { $($field: $field.to_js()),* }
            }
        }
    )*};
}

structs! {
    core::Vector { x, y, z }
    core::Quat { x, y, z, w }
    core::Transform { rotation, translation, scale }
    core::CustomVersion { guid, version }
    core::RecordingMetadata {
        min_record_hz, max_record_hz, frame_limit_ms, checkpoint_limit_ms, platform, build_config, build_target,
    }
    core::Elimination { eliminated, eliminator, gun_type, knocked }
    core::Participant { id, transform }
    core::MatchStats {
        accuracy, assists, eliminations, weapon_damage, other_damage, revives, damage_taken, damage_to_structures,
        materials_gathered, materials_used, total_traveled,
    }
    core::TeamStats { position, total_players }
    core::ZoneUpdate { center, radius }
    core::CharacterSamples { player_id, samples }
    core::CharacterSample { position, movement, time_s }
    core::Player {
        net_guid, account_id, bot_id, name, is_bot, platform, level, team, placement, kills, team_kills, character,
        positions,
    }
    core::KillFeedEntry { time, kind, player, by, cause, distance, location, tags }
    core::Damage { time, by, target, location, amount, is_fatal, is_critical, is_shield }
    core::SafeZone { time, radius, next_radius, next_center, shrink_start, shrink_end }
    core::net::Stats {
        frames, packets, bunches, updates, properties, function_calls, failed_chunks, failed_packets, failed_bunches,
        orphaned_bunches, unknown_objects,
    }
}

/// There can be hundreds of thousands of positions, and every call to JavaScript costs time.
/// So they go over as one array of numbers, and `index.js` makes objects out of them.
impl ToJs for Vec<core::Position> {
    fn to_js(&self) -> JsValue {
        let mut numbers = Vec::with_capacity(self.len() * 10);
        for core::Position { time, location: l, rotation: r, velocity: v } in self {
            numbers.push(f64::from(*time));
            numbers.extend([l.x, l.y, l.z]);
            numbers.extend([r.pitch, r.yaw, r.roll].map(f64::from));
            numbers.extend([v.x, v.y, v.z]);
        }
        Float64Array::from(&numbers[..]).into()
    }
}

impl ToJs for core::ReplayInfo {
    fn to_js(&self) -> JsValue {
        // The key is left out, as in the `serde` output of the library, so that it does not end up in logs.
        let core::ReplayInfo {
            file_version,
            custom_versions,
            length_ms,
            network_version,
            changelist,
            friendly_name,
            is_live,
            timestamp_ticks,
            is_compressed,
            is_encrypted,
            encryption_key: _,
        } = self;
        object! {
            file_version: file_version.to_js(),
            custom_versions: custom_versions.to_js(),
            length_ms: length_ms.to_js(),
            network_version: network_version.to_js(),
            changelist: changelist.to_js(),
            friendly_name: friendly_name.to_js(),
            is_live: is_live.to_js(),
            timestamp_ticks: timestamp_ticks.to_js(),
            // Seconds always fit into a number.
            timestamp_unix: self.timestamp_unix().map(|t| t as f64).to_js(),
            is_compressed: is_compressed.to_js(),
            is_encrypted: is_encrypted.to_js(),
        }
    }
}

impl ToJs for core::Header {
    fn to_js(&self) -> JsValue {
        let core::Header {
            network_version,
            custom_versions,
            network_checksum,
            engine_network_version,
            game_network_protocol_version,
            guid,
            engine_major,
            engine_minor,
            engine_patch,
            changelist,
            branch,
            package_versions,
            levels,
            flags,
            game_specific_data,
            recording,
            unread_bytes,
        } = self;
        object! {
            network_version: network_version.to_js(),
            custom_versions: custom_versions.to_js(),
            network_checksum: network_checksum.to_js(),
            engine_network_version: engine_network_version.to_js(),
            game_network_protocol_version: game_network_protocol_version.to_js(),
            guid: guid.to_js(),
            engine_major: engine_major.to_js(),
            engine_minor: engine_minor.to_js(),
            engine_patch: engine_patch.to_js(),
            changelist: changelist.to_js(),
            branch: branch.to_js(),
            game_version: self.game_version().to_js(),
            package_versions: package_versions.to_js(),
            levels: levels.to_js(),
            flags: flags.to_js(),
            game_specific_data: game_specific_data.to_js(),
            recording: recording.to_js(),
            unread_bytes: unread_bytes.to_js(),
        }
    }
}

impl ToJs for core::Event {
    fn to_js(&self) -> JsValue {
        use core::EventData;
        let core::Event { id, group, metadata, start_ms, end_ms, version, data } = self;
        let (kind, data) = match data {
            EventData::Elimination(e) => ("Elimination", e.to_js()),
            EventData::MatchStats(s) => ("MatchStats", s.to_js()),
            EventData::TeamStats(s) => ("TeamStats", s.to_js()),
            EventData::ZoneUpdate(z) => ("ZoneUpdate", z.to_js()),
            EventData::CharacterSamples(s) => ("CharacterSamples", s.to_js()),
            EventData::ActorPositions(p) => ("ActorPositions", p.to_js()),
            EventData::PlayerStateEncryptionKey(key) => ("PlayerStateEncryptionKey", key.to_js()),
            EventData::Timecode { ticks } => ("Timecode", ticks.to_js()),
            EventData::Unknown(bytes) => ("Unknown", Uint8Array::from(&bytes[..]).into()),
            // The enum is non-exhaustive. A new variant has to be added above, and to `index.d.ts`.
            _ => ("Unsupported", JsValue::NULL),
        };
        object! {
            id: id.to_js(),
            group: group.to_js(),
            metadata: metadata.to_js(),
            start_ms: start_ms.to_js(),
            end_ms: end_ms.to_js(),
            version: version.to_js(),
            type: kind.to_js(),
            data: data,
        }
    }
}

impl ToJs for core::PlayerId {
    fn to_js(&self) -> JsValue {
        let (kind, value) = match self {
            Self::Player(id) => ("Player", id.to_js()),
            Self::NamedBot(name) => ("NamedBot", name.to_js()),
            Self::Bot => ("Bot", JsValue::NULL),
        };
        object! { type: kind.to_js(), value: value }
    }
}

impl ToJs for core::KillFeedKind {
    fn to_js(&self) -> JsValue {
        match self {
            Self::Downed => "Downed",
            Self::Eliminated => "Eliminated",
            Self::Revived => "Revived",
        }
        .to_js()
    }
}

impl ToJs for core::MatchData {
    fn to_js(&self) -> JsValue {
        let core::MatchData {
            session_id,
            team_size,
            players,
            recorded_by,
            kill_feed,
            damage,
            safe_zones,
            stats,
            unreadable,
        } = self;
        object! {
            session_id: session_id.to_js(),
            team_size: team_size.to_js(),
            players: players.to_js(),
            recorded_by: recorded_by.to_js(),
            kill_feed: kill_feed.to_js(),
            damage: damage.to_js(),
            safe_zones: safe_zones.to_js(),
            stats: stats.to_js(),
            unreadable: array(unreadable),
        }
    }
}

fn read(data: &[u8]) -> Result<core::Replay<'_>, JsValue> {
    core::Replay::parse(data).map_err(|e| e.to_string().to_js())
}

/// Returns `{ info, header, events, isTruncated }`, or throws the error message as a string.
#[wasm_bindgen]
pub fn parse(data: &[u8]) -> Result<JsValue, JsValue> {
    let replay = read(data)?;
    Ok(object! {
        info: replay.info.to_js(),
        header: replay.header.to_js(),
        events: replay.events.to_js(),
        is_truncated: replay.is_truncated().to_js(),
    })
}

/// Reads the container again, which is fast, so that nothing has to stay in the WebAssembly memory.
#[wasm_bindgen]
pub fn match_data(data: &[u8]) -> Result<JsValue, JsValue> {
    Ok(read(data)?.match_data().to_js())
}

/// Decompresses the data chunks beginning with number `first`, to find the one that crashes.
///
/// Before each chunk this stores its number and the offset of its length field in `progress`,
/// which JavaScript can still read after a crash. The offset is 0 if there is no such field.
#[wasm_bindgen]
pub fn find_crash(data: &[u8], first: u32, progress: &Uint32Array) -> Result<(), JsValue> {
    use core::version::file;
    let replay = read(data)?;
    // Only the payload can be located from outside. The length is in front of it.
    let distance = match replay.info.file_version {
        file::ENCRYPTION.. => 8,
        file::STREAM_CHUNK_TIMES.. => 4,
        _ => 0,
    };
    for (number, chunk) in (0u32..).zip(replay.data_chunks()).skip(first as usize) {
        let Ok(chunk) = chunk else { continue };
        let payload = chunk.payload.as_ptr() as usize - data.as_ptr() as usize;
        progress.set_index(0, number);
        progress.set_index(1, if distance == 0 { 0 } else { (payload - distance) as u32 });
        let _ = replay.decode_data(chunk.payload);
    }
    Ok(())
}

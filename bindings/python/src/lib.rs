//! Python bindings. The result types are dataclasses defined in `_types.py`; this creates them.

mod play;

use std::panic::{AssertUnwindSafe, catch_unwind};

use fortnite_replay as core;
use pyo3::IntoPyObjectExt;
use pyo3::create_exception;
use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::pybacked::PyBackedBytes;
use pyo3::sync::PyOnceLock;
use pyo3::types::{PyBytes, PyList, PyTuple, PyType};

create_exception!(fortnite_replay, ReplayError, PyValueError, "The file is not a replay, or it is damaged.");

type Object<'py> = Bound<'py, PyAny>;

/// Converts a result of the Rust library to its Python counterpart.
trait ToPython {
    fn to_python<'py>(&self, py: Python<'py>) -> PyResult<Object<'py>>;
}

macro_rules! primitives {
    ($($type:ty),*) => {$(
        impl ToPython for $type {
            fn to_python<'py>(&self, py: Python<'py>) -> PyResult<Object<'py>> {
                self.into_bound_py_any(py)
            }
        }
    )*};
}
primitives!(bool, u8, u16, u32, u64, usize, i32, i64, f32, f64, String);

impl<T: ToPython> ToPython for Option<T> {
    fn to_python<'py>(&self, py: Python<'py>) -> PyResult<Object<'py>> {
        self.as_ref().map_or_else(|| Ok(py.None().into_bound(py)), |value| value.to_python(py))
    }
}

impl<T: ToPython> ToPython for Vec<T> {
    fn to_python<'py>(&self, py: Python<'py>) -> PyResult<Object<'py>> {
        list(py, self)
    }
}

/// Ids and keys become `bytes`.
impl<const N: usize> ToPython for [u8; N] {
    fn to_python<'py>(&self, py: Python<'py>) -> PyResult<Object<'py>> {
        Ok(PyBytes::new(py, self).into_any())
    }
}

fn list<'py, 'a, T: ToPython + 'a>(py: Python<'py>, items: impl IntoIterator<Item = &'a T>) -> PyResult<Object<'py>> {
    let list = PyList::empty(py);
    for item in items {
        list.append(item.to_python(py)?)?;
    }
    Ok(list.into_any())
}

/// Finds a dataclass, and makes sure that it has the same fields in the same order.
fn dataclass(module: &Bound<'_, PyModule>, name: &str, fields: &[&str]) -> PyResult<Py<PyType>> {
    let class = module.getattr(name)?.cast_into::<PyType>()?;
    let expected: Vec<String> = class.getattr("__match_args__")?.extract()?;
    if expected != fields {
        return Err(PyTypeError::new_err(format!("{name} has the fields {expected:?}, but Rust has {fields:?}")));
    }
    Ok(class.unbind())
}

macro_rules! construct {
    ($py:ident, $class:ident { $($field:ident: $value:expr),* $(,)? }) => {{
        static CLASS: PyOnceLock<Py<PyType>> = PyOnceLock::new();
        let class = CLASS.get_or_try_init($py, || {
            dataclass(&$py.import("fortnite_replay._types")?, stringify!($class), &[$(stringify!($field)),*])
        })?;
        class.bind($py).call1(PyTuple::new($py, [$($value),*])?)
    }};
}

/// Converts structs field by field. This stops compiling if the library adds or removes a field.
macro_rules! structs {
    ($($(#[$doc:meta])* $path:path as $class:ident { $($field:ident),* $(,)? })*) => {$(
        $(#[$doc])*
        impl ToPython for $path {
            fn to_python<'py>(&self, py: Python<'py>) -> PyResult<Object<'py>> {
                use $path as Source;
                let Source { $($field),* } = self;
                construct!(py, $class { $($field: $field.to_python(py)?),* })
            }
        }
    )*};
}

structs! {
    core::Vector as Vector { x, y, z }
    core::Rotator as Rotator { pitch, yaw, roll }
    core::Quat as Quat { x, y, z, w }
    core::Transform as Transform { rotation, translation, scale }
    core::CustomVersion as CustomVersion { guid, version }
    core::RecordingMetadata as RecordingMetadata {
        min_record_hz, max_record_hz, frame_limit_ms, checkpoint_limit_ms, platform, build_config, build_target,
    }
    core::Elimination as Elimination { eliminated, eliminator, gun_type, knocked }
    core::Participant as Participant { id, transform }
    core::MatchStats as MatchStats {
        accuracy, assists, eliminations, weapon_damage, other_damage, revives, damage_taken, damage_to_structures,
        materials_gathered, materials_used, total_traveled,
    }
    core::TeamStats as TeamStats { position, total_players }
    core::ZoneUpdate as ZoneUpdate { center, radius }
    core::CharacterSamples as CharacterSamples { player_id, samples }
    core::CharacterSample as CharacterSample { position, movement, time_s }
    core::Player as Player {
        net_guid, account_id, bot_id, name, is_bot, platform, level, team, placement, kills, team_kills, character,
        positions,
    }
    core::Position as Position { time, location, rotation, velocity }
    core::KillFeedEntry as KillFeedEntry { time, kind, player, by, cause, distance, location, tags }
    core::Damage as Damage { time, by, target, location, amount, is_fatal, is_critical, is_shield }
    core::SafeZone as SafeZone { time, radius, next_radius, next_center, shrink_start, shrink_end }
    core::net::Stats as Stats {
        frames, packets, bunches, updates, properties, function_calls, failed_chunks, failed_packets, failed_bunches,
        orphaned_bunches, unknown_objects,
    }
}

impl ToPython for core::ReplayInfo {
    fn to_python<'py>(&self, py: Python<'py>) -> PyResult<Object<'py>> {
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
        construct!(
            py,
            ReplayInfo {
                file_version: file_version.to_python(py)?,
                custom_versions: custom_versions.to_python(py)?,
                length_ms: length_ms.to_python(py)?,
                network_version: network_version.to_python(py)?,
                changelist: changelist.to_python(py)?,
                friendly_name: friendly_name.to_python(py)?,
                is_live: is_live.to_python(py)?,
                timestamp_ticks: timestamp_ticks.to_python(py)?,
                timestamp_unix: self.timestamp_unix().to_python(py)?,
                is_compressed: is_compressed.to_python(py)?,
                is_encrypted: is_encrypted.to_python(py)?,
            }
        )
    }
}

impl ToPython for core::Header {
    fn to_python<'py>(&self, py: Python<'py>) -> PyResult<Object<'py>> {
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
        construct!(
            py,
            Header {
                network_version: network_version.to_python(py)?,
                custom_versions: custom_versions.to_python(py)?,
                network_checksum: network_checksum.to_python(py)?,
                engine_network_version: engine_network_version.to_python(py)?,
                game_network_protocol_version: game_network_protocol_version.to_python(py)?,
                guid: guid.to_python(py)?,
                engine_major: engine_major.to_python(py)?,
                engine_minor: engine_minor.to_python(py)?,
                engine_patch: engine_patch.to_python(py)?,
                changelist: changelist.to_python(py)?,
                branch: branch.to_python(py)?,
                game_version: self.game_version().into_bound_py_any(py)?,
                package_versions: package_versions.into_bound_py_any(py)?,
                levels: levels.into_bound_py_any(py)?,
                flags: flags.to_python(py)?,
                game_specific_data: game_specific_data.to_python(py)?,
                recording: recording.to_python(py)?,
                unread_bytes: unread_bytes.to_python(py)?,
            }
        )
    }
}

impl ToPython for core::Event {
    fn to_python<'py>(&self, py: Python<'py>) -> PyResult<Object<'py>> {
        use core::EventData;
        let core::Event { id, group, metadata, start_ms, end_ms, version, data } = self;
        let (kind, data) = match data {
            EventData::Elimination(e) => ("Elimination", e.to_python(py)?),
            EventData::MatchStats(s) => ("MatchStats", s.to_python(py)?),
            EventData::TeamStats(s) => ("TeamStats", s.to_python(py)?),
            EventData::ZoneUpdate(z) => ("ZoneUpdate", z.to_python(py)?),
            EventData::CharacterSamples(s) => ("CharacterSamples", s.to_python(py)?),
            EventData::ActorPositions(p) => ("ActorPositions", p.to_python(py)?),
            EventData::PlayerStateEncryptionKey(key) => ("PlayerStateEncryptionKey", key.to_python(py)?),
            EventData::Timecode { ticks } => ("Timecode", ticks.to_python(py)?),
            EventData::Unknown(bytes) => ("Unknown", PyBytes::new(py, bytes).into_any()),
            // The enum is non-exhaustive. A new variant has to be added above, and to `_types.py`.
            _ => ("Unsupported", py.None().into_bound(py)),
        };
        construct!(py, Event {
            id: id.to_python(py)?,
            group: group.to_python(py)?,
            metadata: metadata.to_python(py)?,
            start_ms: start_ms.to_python(py)?,
            end_ms: end_ms.to_python(py)?,
            version: version.to_python(py)?,
            type: kind.into_bound_py_any(py)?,
            data: data,
        })
    }
}

impl ToPython for core::PlayerId {
    fn to_python<'py>(&self, py: Python<'py>) -> PyResult<Object<'py>> {
        let (kind, value) = match self {
            Self::Player(id) => ("Player", Some(id)),
            Self::NamedBot(name) => ("NamedBot", Some(name)),
            Self::Bot => ("Bot", None),
        };
        construct!(py, PlayerId { type: kind.into_bound_py_any(py)?, value: value.into_bound_py_any(py)? })
    }
}

impl ToPython for core::KillFeedKind {
    fn to_python<'py>(&self, py: Python<'py>) -> PyResult<Object<'py>> {
        match self {
            Self::Downed => "Downed",
            Self::Eliminated => "Eliminated",
            Self::Revived => "Revived",
        }
        .into_bound_py_any(py)
    }
}

impl ToPython for core::MatchData {
    fn to_python<'py>(&self, py: Python<'py>) -> PyResult<Object<'py>> {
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
        construct!(
            py,
            MatchData {
                session_id: session_id.to_python(py)?,
                team_size: team_size.to_python(py)?,
                players: players.to_python(py)?,
                recorded_by: recorded_by.to_python(py)?,
                kill_feed: kill_feed.to_python(py)?,
                damage: damage.to_python(py)?,
                safe_zones: safe_zones.to_python(py)?,
                stats: stats.to_python(py)?,
                unreadable: list(py, unreadable)?,
            }
        )
    }
}

/// Runs a parser without holding the GIL. PyO3 would turn a panic into an exception that
/// `except Exception` does not catch, so this makes a normal one out of it.
fn run<T: Send>(py: Python<'_>, parse: impl FnOnce() -> core::Result<T> + Send) -> PyResult<T> {
    match py.detach(|| catch_unwind(AssertUnwindSafe(parse))) {
        Ok(result) => result.map_err(|e| ReplayError::new_err(e.to_string())),
        Err(_) => Err(ReplayError::new_err("the parser failed on damaged data")),
    }
}

/// Returns `(info, header, events, is_truncated)`.
#[pyfunction]
fn parse<'py>(py: Python<'py>, data: PyBackedBytes) -> PyResult<(Object<'py>, Object<'py>, Object<'py>, bool)> {
    let (info, header, events, truncated) = run(py, || {
        let replay = core::Replay::parse(&data)?;
        let truncated = replay.is_truncated();
        Ok((replay.info, replay.header, replay.events, truncated))
    })?;
    Ok((info.to_python(py)?, header.to_python(py)?, events.to_python(py)?, truncated))
}

/// Reads the container again, which is fast. A Rust `Replay` borrows its data, so it cannot be kept.
#[pyfunction]
fn match_data<'py>(py: Python<'py>, data: PyBackedBytes) -> PyResult<Object<'py>> {
    run(py, || Ok(core::Replay::parse(&data)?.match_data()))?.to_python(py)
}

#[pymodule]
fn _native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    // The library catches panics of the decompressor. Without this they would still print to stderr.
    // The hook only applies to the Rust code in this module.
    std::panic::set_hook(Box::new(|_| {}));
    m.add("ReplayError", m.py().get_type::<ReplayError>())?;
    m.add_function(wrap_pyfunction!(parse, m)?)?;
    m.add_function(wrap_pyfunction!(match_data, m)?)?;
    m.add_class::<play::Playback>()?;
    m.add_function(wrap_pyfunction!(play::play, m)?)?;
    m.add_function(wrap_pyfunction!(play::update_types, m)?)
}

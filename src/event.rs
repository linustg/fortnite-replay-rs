//! Event chunks: the pre-digested part of a replay (eliminations, match stats).

use crate::container::Replay;
use crate::error::{Error, Result};
use crate::reader::BitReader;
use crate::types::{Transform, Vector};
use crate::version::engine;

/// A timestamped event, stored outside of the network stream.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Event {
    /// Name of the event. Unique within the replay.
    pub id: String,
    /// Kind of the event, such as `playerElim`.
    pub group: String,
    /// More about the kind of the event, such as `AthenaMatchStats`. Depends on the group.
    pub metadata: String,
    /// Start in milliseconds since the start of the recording.
    pub start_ms: u32,
    /// End in milliseconds since the start of the recording.
    pub end_ms: u32,
    /// The first number of the payload, which is the version of its layout in all known events
    /// except `PlayerStateEncryptionKey`.
    pub version: Option<u32>,
    /// The content.
    pub data: EventData,
}

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[non_exhaustive]
/// The content of an [`Event`].
// Eliminations are the largest variant, but also the most common one.
#[allow(clippy::large_enum_variant)]
pub enum EventData {
    /// A player was knocked down or eliminated.
    Elimination(Elimination),
    /// What the recording player did in the match.
    MatchStats(MatchStats),
    /// How the team of the recording player finished.
    TeamStats(TeamStats),
    /// The storm moved on to a new safe zone.
    ZoneUpdate(ZoneUpdate),
    /// Periodic position samples of characters, mostly found in server replays.
    CharacterSamples(Vec<CharacterSamples>),
    /// Positions of notable actors at the start of the match. The file does not say what they are.
    ActorPositions(Vec<Vector>),
    /// Key for the parts of the network stream that stay encrypted until the replay is finished.
    PlayerStateEncryptionKey([u8; 32]),
    /// Wall clock time at the start of the replay, in ticks of 100 ns since 0001-01-01.
    Timecode {
        /// The number of ticks.
        ticks: i64,
    },
    /// Any other event, decrypted. Also used if a known event has an unexpected layout.
    Unknown(Vec<u8>),
}

/// A player was knocked down or eliminated.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Elimination {
    /// The player who was hit.
    pub eliminated: Participant,
    /// The player who did it.
    pub eliminator: Participant,
    /// Raw weapon category. The meaning of the values has changed between game versions.
    pub gun_type: u8,
    /// True if the player was only knocked down.
    pub knocked: bool,
}

/// A player in an elimination.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Participant {
    /// Who it was.
    pub id: PlayerId,
    /// Only recorded in some versions.
    pub transform: Option<Transform>,
}

/// Identifies a player in an event.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub enum PlayerId {
    /// An account id in newer replays, a display name in old ones.
    Player(String),
    /// A bot with a name.
    NamedBot(String),
    /// A bot without a name.
    Bot,
}

/// What the recording player did in the match.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct MatchStats {
    /// Hit accuracy from 0 to 1.
    pub accuracy: f32,
    /// Number of assists.
    pub assists: u32,
    /// Number of eliminated players.
    pub eliminations: u32,
    /// Damage with weapons.
    pub weapon_damage: u32,
    /// Damage by other means.
    pub other_damage: u32,
    /// Number of revived teammates.
    pub revives: u32,
    /// Damage that the player took.
    pub damage_taken: u32,
    /// Damage to structures.
    pub damage_to_structures: u32,
    /// Amount of gathered building materials.
    pub materials_gathered: u32,
    /// Amount of used building materials.
    pub materials_used: u32,
    /// Distance travelled in centimetres.
    pub total_traveled: u32,
}

/// How the team of the recording player finished.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct TeamStats {
    /// Placement of the team.
    pub position: u32,
    /// Number of players in the match.
    pub total_players: u32,
}

/// A new safe zone.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct ZoneUpdate {
    /// Center of the zone.
    pub center: Vector,
    /// Radius in centimetres.
    pub radius: f32,
}

/// Where a player was over time.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct CharacterSamples {
    /// Id of the player.
    pub player_id: String,
    /// The positions, in order of time.
    pub samples: Vec<CharacterSample>,
}

/// Where a player was at one moment.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct CharacterSample {
    /// Position of the player.
    pub position: Vector,
    /// Raw movement state. The individual values are not documented anywhere.
    pub movement: u8,
    /// Seconds since the start of the replay.
    pub time_s: u16,
}

impl Event {
    pub(crate) fn parse(replay: &Replay, data: &[u8]) -> Result<Self> {
        let r = &mut BitReader::new(data, 0);
        let (id, group, metadata) = (r.string()?, r.string()?, r.string()?);
        let (start_ms, end_ms, len) = (r.u32()?, r.u32()?, r.u32()? as usize);
        let payload = replay.decrypt(r.byte_slice(len)?)?;

        let r = BitReader::new(&payload, replay.header.engine_network_version);
        let version = r.clone().u32().ok().filter(|_| group != "PlayerStateEncryptionKey");
        let parsed = match (group.as_str(), metadata.as_str()) {
            ("playerElim", _) => read_elimination(r, replay.header.game_version()).map(EventData::Elimination),
            (_, "AthenaMatchStats") => read_match_stats(r).map(EventData::MatchStats),
            (_, "AthenaMatchTeamStats") => read_team_stats(r).map(EventData::TeamStats),
            ("ZoneUpdate", _) => read_zone_update(r).map(EventData::ZoneUpdate),
            ("ActorsPosition", _) => read_actor_positions(r).map(EventData::ActorPositions),
            // Newer versions store all characters in one event, older ones have a group per character.
            (g, _) if g.starts_with("CharacterSample") => read_character_samples(r.clone(), true)
                .or_else(|_| read_character_samples(r, false))
                .map(EventData::CharacterSamples),
            ("Timecode", _) => read_timecode(r),
            ("PlayerStateEncryptionKey", _) => <[u8; 32]>::try_from(&payload[..])
                .map(EventData::PlayerStateEncryptionKey)
                .map_err(|_| Error::Malformed("encryption key length")),
            _ => Err(Error::Malformed("unknown event")),
        };
        let data = parsed.unwrap_or_else(|_| EventData::Unknown(payload.into_owned()));
        Ok(Self { id, group, metadata, start_ms, end_ms, version, data })
    }
}

fn read_transform(r: &mut BitReader) -> Result<Transform> {
    Ok(Transform { rotation: r.quat()?, translation: r.vector()?, scale: r.vector()? })
}

fn read_participant(r: &mut BitReader, version: u32) -> Result<PlayerId> {
    if version < 5 {
        return Ok(PlayerId::Player(r.string()?));
    }
    match r.u8()? {
        0x03 => Ok(PlayerId::Bot),
        0x10 => Ok(PlayerId::NamedBot(r.string()?)),
        0x11 => {
            let len = r.u8()? as usize;
            Ok(PlayerId::Player(crate::hex(&r.bytes(len)?)))
        }
        _ => Err(Error::Malformed("unknown player type in elimination")),
    }
}

fn read_elimination(mut r: BitReader, game_version: Option<(u32, u32)>) -> Result<Elimination> {
    let r = &mut r;
    let version = r.u32()?;
    let (mut eliminated_at, mut eliminator_at) = (None, None);
    if version >= 3 {
        r.u8()?;
        if version >= 5 {
            eliminated_at = Some(read_transform(r)?);
        }
        eliminator_at = Some(read_transform(r)?);
    } else {
        match game_version {
            Some((4, 2)) => r.skip_bytes(36)?,
            _ => r.skip_bytes(8)?,
        }
    }
    let eliminated = Participant { id: read_participant(r, version)?, transform: eliminated_at };
    let eliminator = Participant { id: read_participant(r, version)?, transform: eliminator_at };
    let elimination = Elimination { eliminated, eliminator, gun_type: r.u8()?, knocked: r.bool32()? };
    if version >= 10 {
        r.u32()?; // always zero in the replays seen so far
    }
    // Later versions may append more fields, but known ones have to match exactly.
    if version <= 10 {
        expect_end(r)?;
    }
    Ok(elimination)
}

fn expect_end(r: &BitReader) -> Result<()> {
    if r.is_empty() { Ok(()) } else { Err(Error::Malformed("trailing data in event")) }
}

/// Quantized vector as written to a byte-aligned archive: the bit count and
/// each component are padded to whole bytes.
fn read_aligned_vector(r: &mut BitReader) -> Result<Vector> {
    let info = r.u32()?;
    let mut c = [0.0; 3];
    if r.engine_version() >= engine::PACKED_VECTOR_LWC_SUPPORT {
        let bits = info & 63;
        if bits == 0 || info > 127 {
            return Err(Error::Malformed("unsupported vector encoding"));
        }
        for v in &mut c {
            let raw = r.bits(bits.div_ceil(8) * 8)?;
            *v = (((raw << (64 - bits)) as i64) >> (64 - bits)) as f64;
        }
    } else {
        if info > 24 {
            return Err(Error::Malformed("unsupported vector encoding"));
        }
        for v in &mut c {
            *v = (r.u32()? as i64 - (1i64 << (info + 1))) as f64;
        }
    }
    Ok(Vector { x: c[0], y: c[1], z: c[2] })
}

fn read_zone_update(mut r: BitReader) -> Result<ZoneUpdate> {
    r.u32()?; // version
    let zone = ZoneUpdate { center: r.vector()?, radius: r.f32()? };
    expect_end(&r)?;
    Ok(zone)
}

fn read_actor_positions(mut r: BitReader) -> Result<Vec<Vector>> {
    r.u32()?; // version
    let count = r.u32()?;
    let positions = (0..count).map(|_| read_aligned_vector(&mut r)).collect::<Result<_>>()?;
    expect_end(&r)?;
    Ok(positions)
}

fn read_character_samples(mut r: BitReader, has_count: bool) -> Result<Vec<CharacterSamples>> {
    r.u32()?; // version
    let count = if has_count { r.u32()? } else { 1 };
    let mut characters = Vec::new();
    for _ in 0..count {
        let player_id = r.string()?;
        let samples = r.u32()?;
        let samples = (0..samples)
            .map(|_| {
                Ok(CharacterSample { position: read_aligned_vector(&mut r)?, movement: r.u8()?, time_s: r.u16()? })
            })
            .collect::<Result<_>>()?;
        characters.push(CharacterSamples { player_id, samples });
    }
    expect_end(&r)?;
    Ok(characters)
}

fn read_timecode(mut r: BitReader) -> Result<EventData> {
    r.u32()?; // version
    let ticks = r.i64()?;
    expect_end(&r)?;
    Ok(EventData::Timecode { ticks })
}

fn read_match_stats(mut r: BitReader) -> Result<MatchStats> {
    r.u32()?; // version
    Ok(MatchStats {
        accuracy: r.f32()?,
        assists: r.u32()?,
        eliminations: r.u32()?,
        weapon_damage: r.u32()?,
        other_damage: r.u32()?,
        revives: r.u32()?,
        damage_taken: r.u32()?,
        damage_to_structures: r.u32()?,
        materials_gathered: r.u32()?,
        materials_used: r.u32()?,
        total_traveled: r.u32()?,
    })
}

fn read_team_stats(mut r: BitReader) -> Result<TeamStats> {
    r.u32()?; // version
    Ok(TeamStats { position: r.u32()?, total_players: r.u32()? })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn elimination(version: u32, participants: &[u8]) -> Vec<u8> {
        let mut data = version.to_le_bytes().to_vec();
        data.push(4);
        for _ in 0..2 {
            for v in [0.0f32, 0.0, 0.0, 1.0, 10.0, 20.0, 30.0, 1.0, 1.0, 1.0] {
                data.extend(v.to_le_bytes());
            }
        }
        data.extend(participants);
        data.extend([5, 1, 0, 0, 0]);
        data
    }

    #[test]
    fn elimination_by_id() {
        let mut ids = vec![0x11, 0x10];
        ids.extend([0xab; 16]);
        ids.push(0x03);
        let data = elimination(9, &ids);
        let e = read_elimination(BitReader::new(&data, 16), Some((13, 40))).unwrap();
        assert_eq!(e.eliminated.id, PlayerId::Player("ab".repeat(16)));
        assert_eq!(e.eliminator.id, PlayerId::Bot);
        assert_eq!((e.gun_type, e.knocked), (5, true));
        assert_eq!(e.eliminated.transform.unwrap().translation, Vector { x: 10.0, y: 20.0, z: 30.0 });
    }

    #[test]
    fn unexpected_layouts_are_rejected() {
        let data = elimination(9, &[0x03, 0x03, 0xff]);
        assert!(read_elimination(BitReader::new(&data, 16), None).is_err());
        let data = elimination(9, &[0x42, 0x03]);
        assert!(read_elimination(BitReader::new(&data, 16), None).is_err());
    }
}

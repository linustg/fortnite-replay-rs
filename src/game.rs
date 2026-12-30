//! What happened in a match, reconstructed from the network stream.

use std::collections::{BTreeSet, HashMap};

use crate::container::Replay;
use crate::error::{Error, Result};
use crate::net::{Context, NetId, Property, RotatorQuantization, Stats, Update, Visitor};
use crate::reader::BitReader;
use crate::types::{Rotator, Vector};

/// Match data collected by [`Replay::match_data`].
///
/// Client replays only contain what the server sent to the recording player.
/// Far away players are missing most of their positions, for example.
#[derive(Debug, Clone, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct MatchData {
    /// Id of the match on the servers of the game.
    pub session_id: Option<String>,
    /// Team size that the server reports. Missing in most versions, and not always what the teams really have.
    pub team_size: Option<u32>,
    /// All players, without spectators.
    pub players: Vec<Player>,
    /// Index into `players` of the player who recorded the replay.
    pub recorded_by: Option<usize>,
    /// Who was knocked down, eliminated and revived, in order.
    pub kill_feed: Vec<KillFeedEntry>,
    /// Hits by players, in order.
    pub damage: Vec<Damage>,
    /// The state of the storm after every change.
    pub safe_zones: Vec<SafeZone>,
    /// How much of the network stream could be read.
    pub stats: Stats,
    /// Fields that exist but do not have the expected type, as `class.field`. Their values are
    /// missing above. If this is not empty, the format has probably changed in a newer version.
    pub unreadable: BTreeSet<String>,
}

/// A player or bot in the match.
#[derive(Debug, Clone, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Player {
    /// Network id of the player state actor.
    pub net_guid: u32,
    /// Epic account id. Missing for bots and in some anonymised replays.
    pub account_id: Option<String>,
    /// Unique id that the match assigned to a bot.
    pub bot_id: Option<String>,
    /// Display name.
    pub name: Option<String>,
    /// True if this is a bot.
    pub is_bot: bool,
    /// Platform code such as `WIN` or `PSN`.
    pub platform: Option<String>,
    /// Season level.
    pub level: Option<i32>,
    /// Index of the team. In some replays, many bots share one index.
    pub team: Option<u32>,
    /// Final placement. Missing if the replay does not have it.
    pub placement: Option<u32>,
    /// Number of eliminations by the player.
    pub kills: u32,
    /// Number of eliminations by the whole team. Not always set in old versions.
    pub team_kills: u32,
    /// Object name of the character (skin) definition.
    pub character: Option<String>,
    /// Where the player was, in order of time.
    pub positions: Vec<Position>,
}

/// Where a player was at one moment.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Position {
    /// Seconds since the start of the recording.
    pub time: f32,
    /// Position in the world.
    pub location: Vector,
    /// Direction in which the character faces.
    pub rotation: Rotator,
    /// Centimetres per second.
    pub velocity: Vector,
}

/// What happened in a [`KillFeedEntry`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub enum KillFeedKind {
    /// Knocked down, but not eliminated yet.
    Downed,
    /// Out of the match, unless a teammate brings the player back.
    Eliminated,
    /// Brought back by a teammate, either from being downed or from being eliminated.
    Revived,
}

/// A player was knocked down, eliminated or revived.
#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct KillFeedEntry {
    /// Seconds since the start of the recording.
    pub time: f32,
    /// What happened to the player.
    pub kind: KillFeedKind,
    /// Index into [`MatchData::players`].
    pub player: usize,
    /// Index of the player responsible, if any. Can be the player themself.
    pub by: Option<usize>,
    /// Raw `EDeathCause`. The meaning of the values has changed between game versions.
    pub cause: Option<u32>,
    /// Centimetres.
    pub distance: Option<f32>,
    /// Where it happened.
    pub location: Option<Vector>,
    /// Gameplay tags describing the weapon and circumstances.
    pub tags: Vec<String>,
}

/// A hit by a player.
#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Damage {
    /// Seconds since the start of the recording.
    pub time: f32,
    /// Index into [`MatchData::players`].
    pub by: usize,
    /// Index of the player who was hit. `None` for structures and other objects.
    pub target: Option<usize>,
    /// Where the hit was.
    pub location: Vector,
    /// Amount of damage.
    pub amount: f32,
    /// True if the game marked the hit as fatal.
    pub is_fatal: bool,
    /// True if it was a critical hit.
    pub is_critical: bool,
    /// True if the damage went to the shield.
    pub is_shield: bool,
}

/// The state of the storm at some point.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct SafeZone {
    /// Seconds since the start of the recording.
    pub time: f32,
    /// Current radius in centimetres.
    pub radius: f32,
    /// Radius of the next zone in centimetres.
    pub next_radius: f32,
    /// Center of the next zone.
    pub next_center: Vector,
    /// Game time at which the zone starts to shrink. Not relative to the recording.
    pub shrink_start: f32,
    /// Game time at which the zone stops shrinking. Not relative to the recording.
    pub shrink_end: f32,
}

impl Replay<'_> {
    /// Decodes the network stream and collects the commonly needed parts of it.
    ///
    /// For anything not covered by [`MatchData`], implement a [`Visitor`] and use [`Replay::play`].
    pub fn match_data(&self) -> MatchData {
        let mut builder = Builder::default();
        let stats = self.play(&mut builder);
        builder.finish(stats)
    }
}

#[derive(Default)]
struct Builder {
    session_id: Option<String>,
    team_size: Option<u32>,
    recorder: Option<u32>,
    /// By network id of the player state.
    players: HashMap<u32, PlayerState>,
    /// From pawns to the player state that controls them.
    pawns: HashMap<u32, u32>,
    names: HashMap<u32, String>,
    /// These refer to players by network id until the end.
    kill_feed: Vec<(KillFeedEntry, u32, u32)>,
    /// Damage with the pawns of source and target.
    damage: Vec<(Damage, u32, u32)>,
    zone: SafeZone,
    safe_zones: Vec<SafeZone>,
    unreadable: BTreeSet<String>,
    /// Objects with external data that is neither a name nor a movement sample.
    unknown_external: BTreeSet<u32>,
}

#[derive(Default)]
struct PlayerState {
    order: usize,
    player: Player,
    spectator: bool,
    downed: bool,
    reboots: u32,
    /// Only changes are replicated, so these carry over from being downed to being eliminated.
    downed_by: u32,
    cause: Option<u32>,
}

/// Stores a successfully read value, and leaves the target alone otherwise.
fn set<T>(target: &mut T, value: Option<T>) {
    if let Some(value) = value {
        *target = value;
    }
}

/// Reads values and keeps track of the ones that do not have the expected type.
struct Fields<'a> {
    class: &'static str,
    unreadable: &'a mut BTreeSet<String>,
}

impl Fields<'_> {
    /// The value has to be used up entirely. If something is left, it has a different type.
    fn read<'a, T>(&mut self, p: &Property<'a>, read: impl FnOnce(&mut BitReader<'a>) -> Result<T>) -> Option<T> {
        let mut value = p.value.clone();
        match read(&mut value) {
            Ok(result) if value.is_empty() => Some(result),
            _ => {
                self.unreadable.insert(format!("{}.{}", self.class, p.name));
                None
            }
        }
    }
}

impl Visitor for Builder {
    fn update(&mut self, cx: &Context, update: &Update) {
        let name = update.group.short_name();
        if name.starts_with("FortPlayerState") && name.ends_with("Athena") {
            self.player_state(cx, update);
        } else if name.contains("PlayerPawn") {
            self.pawn(cx, update);
        } else if name.starts_with("SafeZoneIndicator") {
            self.safe_zone(cx, update);
        } else if name.contains("GameState") {
            self.game_state(update);
        }
    }

    fn function_call(&mut self, cx: &Context, call: &Update) {
        if call.group.path.ends_with(":NetMulticast_Athena_BatchedDamageCues") {
            self.damage_cue(cx, call);
        }
    }

    fn external_data(&mut self, cx: &Context, net_guid: u32, data: BitReader) {
        if let Ok(position) = read_legacy_movement(data.clone(), cx.time) {
            if let Some(state) = self.pawns.get(&net_guid).and_then(|p| self.players.get_mut(p)) {
                state.player.positions.push(position);
            }
        } else if let Ok(name) = read_player_name(data) {
            self.names.insert(net_guid, name);
        } else {
            // Other objects, such as vehicles, have external data as well.
            self.unknown_external.insert(net_guid);
        }
    }
}

impl Builder {
    fn player_state(&mut self, cx: &Context, update: &Update) {
        let order = self.players.len();
        let id = update.actor.net_guid;
        let state = self.players.entry(id).or_insert_with(|| PlayerState {
            order,
            player: Player { net_guid: id, ..Player::default() },
            ..PlayerState::default()
        });
        let player = &mut state.player;

        let mut fields = Fields { class: "PlayerState", unreadable: &mut self.unreadable };
        let mut entry = KillFeedEntry {
            time: cx.time,
            kind: KillFeedKind::Eliminated,
            player: 0,
            by: None,
            cause: None,
            distance: None,
            location: None,
            tags: Vec::new(),
        };
        let mut by = None;
        let (mut downed, mut died, mut rebooted, mut cleared) = (None, false, false, false);

        for p in update.properties() {
            match p.name {
                "UniqueId" | "UniqueID" => {
                    set(&mut player.account_id, fields.read(&p, |v| v.net_id().map(|i| i.map(|NetId(id)| id))))
                }
                "BotUniqueId" => {
                    set(&mut player.bot_id, fields.read(&p, |v| v.net_id().map(|i| i.map(|NetId(id)| id))))
                }
                "PlayerNamePrivate" if player.name.is_none() => player.name = fields.read(&p, |v| v.string()),
                "bIsABot" => set(&mut player.is_bot, fields.read(&p, |v| v.bit())),
                "bOnlySpectator" => set(&mut state.spectator, fields.read(&p, |v| v.bit())),
                "Platform" => set(
                    &mut player.platform,
                    fields.read(&p, |v| v.string().map(|p| Some(p).filter(|p| !p.is_empty()))),
                ),
                "Level" => set(&mut player.level, fields.read(&p, |v| v.i32().map(Some))),
                "TeamIndex" => set(&mut player.team, fields.read(&p, |v| v.enum_value().map(Some))),
                "Place" => set(&mut player.placement, fields.read(&p, |v| v.u32().map(Some))),
                "KillScore" => set(&mut player.kills, fields.read(&p, |v| v.u32())),
                "TeamKillScore" => set(&mut player.team_kills, fields.read(&p, |v| v.u32())),
                "HeroType" => {
                    if let Some(name) = fields.read(&p, |v| v.int_packed()).and_then(|id| cx.exports.object_name(id)) {
                        player.character = Some(name.to_owned());
                    }
                }
                "RebootCounter" => {
                    if let Some(count) = fields.read(&p, |v| v.u32()) {
                        rebooted = count > state.reboots;
                        state.reboots = count;
                    }
                }
                // Part of the death info, which is reset when a player respawns.
                "bInitialized" => cleared = fields.read(&p, |v| v.bit()) == Some(false),
                "bDBNO" => downed = fields.read(&p, |v| v.bit()),
                "FinisherOrDowner" => {
                    by = fields.read(&p, |v| v.int_packed());
                    died |= by != Some(0);
                }
                "DeathCause" => {
                    entry.cause = fields.read(&p, |v| v.enum_value());
                    died = true;
                }
                "Distance" => {
                    entry.distance = fields.read(&p, |v| v.f32());
                    died = true;
                }
                "DeathLocation" => {
                    entry.location = fields.read(&p, |v| v.vector());
                    died = true;
                }
                "DeathTags" => {
                    set(&mut entry.tags, fields.read(&p, |v| v.gameplay_tags(cx.exports)));
                    died |= !entry.tags.is_empty();
                }
                _ => {}
            }
        }

        let was_downed = state.downed;
        state.downed = downed.unwrap_or(was_downed);
        entry.kind = match downed {
            _ if rebooted => KillFeedKind::Revived,
            Some(true) => KillFeedKind::Downed,
            _ if died && !cleared => KillFeedKind::Eliminated,
            Some(false) if was_downed => KillFeedKind::Revived,
            _ => return,
        };
        if entry.kind == KillFeedKind::Revived {
            (state.downed_by, state.cause) = (0, None);
            by = None;
        } else {
            state.downed_by = by.unwrap_or(state.downed_by);
            state.cause = entry.cause.or(state.cause);
            by = Some(state.downed_by);
            entry.cause = state.cause;
        }
        self.kill_feed.push((entry, id, by.unwrap_or(0)));
    }

    fn pawn(&mut self, cx: &Context, update: &Update) {
        let mut fields = Fields { class: "Pawn", unreadable: &mut self.unreadable };
        let mut position = None;
        for p in update.properties() {
            match p.name {
                "PlayerState" => {
                    if let Some(state) = fields.read(&p, |v| v.int_packed()).filter(|s| *s != 0) {
                        self.pawns.insert(update.actor.net_guid, state);
                    }
                }
                "ReplicatedMovement" => position = fields.read(&p, |v| read_movement(v, cx.time)),
                _ => {}
            }
        }
        let Some(position) = position else { return };
        if let Some(state) = self.pawns.get(&update.actor.net_guid).and_then(|p| self.players.get_mut(p)) {
            state.player.positions.push(position);
        }
    }

    fn safe_zone(&mut self, cx: &Context, update: &Update) {
        let mut fields = Fields { class: "SafeZone", unreadable: &mut self.unreadable };
        let zone = &mut self.zone;
        let before = *zone;
        for p in update.properties() {
            match p.name {
                "Radius" => set(&mut zone.radius, fields.read(&p, |v| v.f32())),
                "NextRadius" => set(&mut zone.next_radius, fields.read(&p, |v| v.f32())),
                "NextCenter" => set(&mut zone.next_center, fields.read(&p, |v| v.packed_vector(100, 30))),
                "SafeZoneStartShrinkTime" => set(&mut zone.shrink_start, fields.read(&p, |v| v.f32())),
                "SafeZoneFinishShrinkTime" => set(&mut zone.shrink_end, fields.read(&p, |v| v.f32())),
                _ => {}
            }
        }
        if *zone != before {
            zone.time = cx.time;
            self.safe_zones.push(*zone);
        }
    }

    fn game_state(&mut self, update: &Update) {
        let mut fields = Fields { class: "GameState", unreadable: &mut self.unreadable };
        for p in update.properties() {
            match p.name {
                "GameSessionId" => set(&mut self.session_id, fields.read(&p, |v| v.string().map(Some))),
                "TeamSize" => set(&mut self.team_size, fields.read(&p, |v| v.u32().map(Some))),
                "RecorderPlayerState" => set(&mut self.recorder, fields.read(&p, |v| v.int_packed().map(Some))),
                _ => {}
            }
        }
    }

    fn damage_cue(&mut self, cx: &Context, call: &Update) {
        let mut fields = Fields { class: "Damage", unreadable: &mut self.unreadable };
        let mut target = 0;
        let mut damage = Damage {
            time: cx.time,
            by: 0,
            target: None,
            location: Vector::default(),
            amount: 0.0,
            is_fatal: false,
            is_critical: false,
            is_shield: false,
        };
        for p in call.properties() {
            match p.name {
                "HitActor" => set(&mut target, fields.read(&p, |v| v.int_packed())),
                "Location" => set(&mut damage.location, fields.read(&p, |v| v.packed_vector(100, 30))),
                "Magnitude" => set(&mut damage.amount, fields.read(&p, |v| v.f32())),
                "bIsFatal" => set(&mut damage.is_fatal, fields.read(&p, |v| v.bit())),
                "bIsCritical" => set(&mut damage.is_critical, fields.read(&p, |v| v.bit())),
                "bIsShield" => set(&mut damage.is_shield, fields.read(&p, |v| v.bit())),
                _ => {}
            }
        }
        self.damage.push((damage, call.actor.net_guid, target));
    }

    fn finish(mut self, stats: Stats) -> MatchData {
        if self.unknown_external.iter().any(|id| self.players.contains_key(id) || self.pawns.contains_key(id)) {
            self.unreadable.insert("external data".into());
        }
        let mut states: Vec<_> = self.players.into_values().filter(|s| !s.spectator).collect();
        states.sort_by_key(|s| s.order);
        let index: HashMap<u32, usize> = states.iter().enumerate().map(|(i, s)| (s.player.net_guid, i)).collect();
        let by_pawn = |pawn: &u32| index.get(self.pawns.get(pawn)?).copied();
        let mut players: Vec<Player> = states.into_iter().map(|s| s.player).collect();
        for player in &mut players {
            if let Some(name) = self.names.get(&player.net_guid) {
                player.name = Some(name.clone());
            }
        }
        let kill_feed = self.kill_feed.into_iter().filter_map(|(entry, player, by)| {
            Some(KillFeedEntry { player: *index.get(&player)?, by: index.get(&by).copied(), ..entry })
        });
        let damage = self
            .damage
            .iter()
            .filter_map(|(d, by, target)| Some(Damage { by: by_pawn(by)?, target: by_pawn(target), ..d.clone() }));
        MatchData {
            session_id: self.session_id,
            team_size: self.team_size,
            recorded_by: self.recorder.and_then(|r| index.get(&r).copied()),
            kill_feed: kill_feed.collect(),
            damage: damage.collect(),
            safe_zones: self.safe_zones,
            unreadable: self.unreadable,
            players,
            stats,
        }
    }
}

/// The precision of the rotation differs between versions without any version
/// number to tell. Only the right choice uses up exactly all bits.
fn read_movement(value: &mut BitReader, time: f32) -> Result<Position> {
    for quantization in [RotatorQuantization::Byte, RotatorQuantization::Short] {
        let mut r = value.clone();
        let Ok(m) = r.rep_movement(100, quantization, 1) else { continue };
        if r.is_empty() {
            *value = r;
            return Ok(Position { time, location: m.location, rotation: m.rotation, velocity: m.linear_velocity });
        }
    }
    Err(Error::Malformed("unknown movement encoding"))
}

/// Movement samples in replays from before 6.00 (`FCharacterReplaySample`).
fn read_legacy_movement(mut r: BitReader, time: f32) -> Result<Position> {
    let location = r.packed_vector(10, 24)?;
    let velocity = r.packed_vector(10, 24)?;
    r.packed_vector(10, 24)?; // acceleration
    let rotation = r.rotator_byte()?;
    r.u8()?; // view pitch
    r.f32()?; // time of the sample
    if r.is_empty() {
        Ok(Position { time, location, rotation, velocity })
    } else {
        Err(Error::Malformed("not a movement sample"))
    }
}

fn read_player_name(data: BitReader) -> Result<String> {
    let mut r = data.clone();
    let mut read = || {
        r.u16()?;
        let obfuscated = r.u8()? != 0;
        Ok((obfuscated, r.string()?))
    };
    let result: Result<_> = read();
    if let (Ok((obfuscated, name)), true) = (result, r.is_empty()) {
        return Ok(if obfuscated { deobfuscate_name(&name) } else { name });
    }
    // Before 4.00 there is only the name.
    let mut r = data;
    let name = r.string()?;
    if r.is_empty() { Ok(deobfuscate_name(&name)) } else { Err(Error::Malformed("not a player name")) }
}

/// Names of real players are stored with each character shifted by a small
/// amount that depends on its index and the length of the name.
fn deobfuscate_name(name: &str) -> String {
    let units: Vec<u16> = name.encode_utf16().collect();
    let start = units.len() % 4 * 3 % 8 + 1;
    let decoded: Vec<u16> =
        units.iter().enumerate().map(|(i, &u)| u.wrapping_add(((start + i) * 3 % 8) as u16)).collect();
    String::from_utf16_lossy(&decoded)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The inverse of the shift that is applied to the names in replays.
    fn obfuscate(name: &str) -> String {
        let units: Vec<u16> = name.encode_utf16().collect();
        let start = units.len() % 4 * 3 % 8 + 1;
        let shifted: Vec<u16> =
            units.iter().enumerate().map(|(i, &u)| u.wrapping_sub(((start + i) * 3 % 8) as u16)).collect();
        String::from_utf16_lossy(&shifted)
    }

    fn external_name(obfuscated: bool, name: &str) -> Vec<u8> {
        let mut data = vec![0, 0, obfuscated as u8];
        data.extend((name.len() as u32 + 1).to_le_bytes());
        data.extend(name.as_bytes());
        data.push(0);
        data
    }

    #[test]
    fn player_names() {
        for name in ["", "a", "Ab", "Abc", "SomePlayer123"] {
            let data = external_name(true, &obfuscate(name));
            assert_eq!(read_player_name(BitReader::new(&data, 0)).as_deref(), Ok(name));
        }
        // Worked out by hand: length 3 starts with a shift of 2 * 3 % 8 = 6, then 1, then 4.
        assert_eq!(deobfuscate_name("[a_"), "abc");
        // The format before 4.00.
        assert_eq!(read_player_name(BitReader::new(b"\x04\0\0\0[a_\0", 0)).as_deref(), Ok("abc"));
        let data = external_name(false, "Bot");
        assert_eq!(read_player_name(BitReader::new(&data, 0)).as_deref(), Ok("Bot"));
    }
}

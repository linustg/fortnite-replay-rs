//! Notices when a replay contains something this library has not seen before.
//!
//! `known_format.txt` lists the versions, events and fields of all replays tested so far. A
//! replay with anything else fails the test, even if it still parses fine. See
//! `tests/replays/README.md` for what to do then.

mod common;

use std::collections::BTreeSet;
use std::sync::Mutex;

use common::{for_each_replay, samples_dir};
use fortnite_replay::net::{Context, Update, Visitor};
use fortnite_replay::{ChunkKind, EventData, KillFeedKind, Replay};

fn is_update() -> bool {
    std::env::var_os("UPDATE_KNOWN").is_some()
}

/// Collects everything about the format that is not specific to the match.
#[derive(Default)]
struct Format(BTreeSet<String>);

impl Format {
    fn of(replay: &Replay) -> BTreeSet<String> {
        let mut format = Self::default();
        let mut add = |line: String| format.0.insert(line);
        add(format!("version file {:02}", replay.info.file_version));
        add(format!("version network {:02}", replay.header.network_version));
        add(format!("version engine {:02}", replay.header.engine_network_version));
        for bit in (0..32).filter(|bit| replay.header.has_flag(1 << bit)) {
            add(format!("header flag {bit}"));
        }
        for chunk in replay.chunks() {
            if let ChunkKind::Unknown(kind) = chunk.kind {
                add(format!("chunk type {kind}"));
            }
        }
        for event in &replay.events {
            // Older versions append a player id to this group.
            let group = if event.group.starts_with("CharacterSample") { "CharacterSample" } else { &event.group };
            let metadata = if group == "AthenaReplayBrowserEvents" { &event.metadata } else { "" };
            let opaque = matches!(event.data, EventData::Unknown(_));
            // The first bytes of events that are not understood are not necessarily a version.
            let version = event.version.filter(|_| !opaque).map(|v| format!(" version {v:02}")).unwrap_or_default();
            add(format!("event {group} {metadata}{version}{}", if opaque { " (not decoded)" } else { "" }));
        }
        replay.play(&mut format);
        format.0
    }

    fn fields(&mut self, class: &str, update: &Update) {
        for p in update.properties() {
            // More bits for an enum mean that it has new values.
            let is_enum = ["DeathCause", "TeamIndex"].contains(&p.name);
            let bits = if is_enum { format!(" {} bits", p.value.remaining_bits()) } else { String::new() };
            let line = format!("field {class}.{}{bits}", p.name);
            if !self.0.contains(&line) {
                self.0.insert(line);
            }
        }
    }
}

/// Covers the classes that `Replay::match_data` depends on.
impl Visitor for Format {
    fn update(&mut self, _: &Context, update: &Update) {
        match update.group.short_name() {
            "FortPlayerStateAthena" => self.fields("PlayerState", update),
            "PlayerPawn_Athena_C" => self.fields("Pawn", update),
            "Athena_GameState_C" => self.fields("GameState", update),
            "SafeZoneIndicator_C" => self.fields("SafeZone", update),
            _ => {}
        }
    }

    fn function_call(&mut self, _: &Context, call: &Update) {
        if call.group.path.ends_with(":NetMulticast_Athena_BatchedDamageCues") {
            self.fields("Damage", call);
        }
    }
}

#[test]
fn nothing_unknown() {
    let path = samples_dir().join("../known_format.txt");
    let known: BTreeSet<String> = std::fs::read_to_string(&path).unwrap_or_default().lines().map(Into::into).collect();
    let all = Mutex::new(known.clone());
    for_each_replay(|name, bytes| {
        let replay = Replay::parse(bytes).unwrap();
        let format = Format::of(&replay);
        if is_update() {
            all.lock().unwrap().extend(format);
            return;
        }
        let new: Vec<_> = format.difference(&known).map(|l| format!("  {l}\n")).collect();
        assert!(new.is_empty(), "{name} ({}) has something new:\n{}", replay.header.branch, new.concat());
    });
    if is_update() {
        let lines: Vec<_> = all.into_inner().unwrap().into_iter().map(|l| l + "\n").collect();
        std::fs::write(path, lines.concat()).unwrap();
    }
}

#[test]
fn everything_has_the_expected_type() {
    for_each_replay(|name, bytes| {
        let replay = Replay::parse(bytes).unwrap();
        let data = replay.match_data();
        assert!(data.unreadable.is_empty(), "{name}: type changed: {:?}", data.unreadable);
        assert_eq!(replay.header.unread_bytes, 0, "{name}: the header has new fields");
    });
}

/// If a class or field gets renamed, its data is just missing without any error.
#[test]
fn nothing_essential_is_missing() {
    for_each_replay(|name, bytes| {
        let replay = Replay::parse(bytes).unwrap();
        let data = replay.match_data();
        // Old versions do not have all of this. And some server recordings only have events.
        let is_old = replay.header.game_version().is_some_and(|v| v < (8, 0));
        if is_old || replay.data_chunks().next().is_none() {
            return;
        }
        let count = |what: &str, n: usize| assert!(n > 0, "{name}: no {what}, was it renamed?");
        let players = |f: fn(&fortnite_replay::Player) -> bool| data.players.iter().filter(|p| f(p)).count();
        count("players", data.players.len());
        count("account ids", players(|p| p.account_id.is_some()));
        count("teams", players(|p| p.team.is_some()));
        count("platforms", players(|p| p.platform.is_some()));
        count("characters", players(|p| p.character.is_some()));
        count("positions", players(|p| !p.positions.is_empty()));
        count("session id", data.session_id.iter().count());
        count("damage", data.damage.len());
        if data.kill_feed.len() >= 10 {
            count("damage to players", data.damage.iter().filter(|d| d.target.is_some()).count());
            count("kills", players(|p| p.kills > 0));
            count("death causes", data.kill_feed.iter().filter(|k| k.cause.is_some()).count());
            count("eliminations", data.kill_feed.iter().filter(|k| k.kind == KillFeedKind::Eliminated).count());
        }
    });
}

/// Catches changes in this library: the results for the included replays have to stay the same.
#[test]
fn results_stay_the_same() {
    let mut results = String::new();
    let mut files: Vec<_> = std::fs::read_dir(samples_dir()).unwrap().map(|f| f.unwrap().path()).collect();
    files.sort();
    for path in files.iter().filter(|p| p.extension().is_some_and(|e| e == "replay")) {
        let bytes = std::fs::read(path).unwrap();
        let replay = Replay::parse(&bytes).unwrap();
        let data = replay.match_data();
        let kinds = |kind| data.kill_feed.iter().filter(|k| k.kind == kind).count();
        let positions: Vec<_> = data.players.iter().flat_map(|p| &p.positions).collect();
        let sum: f64 = positions.iter().map(|p| p.location.x + p.location.y + p.location.z).sum();
        results += &format!(
            "{}: {} events, {} players, {} bots, {} named, {} kills, {} downed, {} eliminated, {} revived, \
             {} damage, {} storm, {} positions, average {:.1}\n",
            path.file_stem().unwrap().to_string_lossy(),
            replay.events.len(),
            data.players.len(),
            data.players.iter().filter(|p| p.is_bot).count(),
            data.players.iter().filter(|p| p.name.is_some()).count(),
            data.players.iter().map(|p| p.kills).sum::<u32>(),
            kinds(KillFeedKind::Downed),
            kinds(KillFeedKind::Eliminated),
            kinds(KillFeedKind::Revived),
            data.damage.len(),
            data.safe_zones.len(),
            positions.len(),
            sum / positions.len().max(1) as f64,
        );
    }
    let path = samples_dir().join("../expected_results.txt");
    if is_update() {
        std::fs::write(path, results).unwrap();
    } else {
        assert_eq!(results, std::fs::read_to_string(path).unwrap());
    }
}

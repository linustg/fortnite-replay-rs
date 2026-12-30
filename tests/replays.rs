//! Checks against real replays: the ones in `tests/replays`, and those in the
//! directory that the `FORTNITE_REPLAYS` environment variable points to.
//!
//! The same match is stored twice in a replay: as events, and as raw network
//! data. The tests compare the two, which would not work out by accident.
//!
//! To check a new game version, see `tests/replays/README.md`.

mod common;

use common::for_each_replay;
use fortnite_replay::net::{Actor, ArrayItem, CloseReason, Context, CustomProperty, Update, Visitor, read_fast_array};
use fortnite_replay::{BitReader, Event, EventData, KillFeedKind, MatchData, PlayerId, Replay};

fn is_player(data: &MatchData, index: usize, id: &PlayerId) -> bool {
    let p = &data.players[index];
    match id {
        PlayerId::Player(id) | PlayerId::NamedBot(id) => {
            [&p.account_id, &p.bot_id, &p.name].into_iter().any(|v| v.as_ref() == Some(id))
        }
        PlayerId::Bot => p.is_bot,
    }
}

fn seconds(event: &Event) -> f32 {
    event.start_ms as f32 / 1000.0
}

#[test]
fn network_stream_parses_completely() {
    for_each_replay(|name, bytes| {
        let replay = Replay::parse(bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
        let data = replay.match_data();
        let s = data.stats;
        assert_eq!((s.failed_chunks, s.failed_packets, s.orphaned_bunches), (0, 0, 0), "{name}: {s:?}");
        assert!(s.failed_bunches * 100_000 <= s.bunches, "{name}: {s:?}");
        assert!(data.players.iter().all(|p| p.name.is_some()), "{name}: player without a name");
    });
}

/// Everything the visitor is told, as text.
#[derive(Default)]
struct Log(Vec<String>);

impl Visitor for Log {
    fn frame(&mut self, cx: &Context) {
        self.0.push(format!("frame {}", cx.time));
    }
    fn actor_opened(&mut self, _: &Context, actor: &Actor) {
        self.0.push(format!("opened {actor:?}"));
    }
    fn actor_closed(&mut self, _: &Context, actor: &Actor, reason: CloseReason) {
        self.0.push(format!("closed {actor:?} {reason:?}"));
    }
    fn update(&mut self, _: &Context, update: &Update) {
        let names = update.properties().map(|p| p.name).collect::<Vec<_>>();
        self.0.push(format!("update {} {} {names:?}", update.actor.net_guid, update.group.path));
    }
    fn function_call(&mut self, _: &Context, call: &Update) {
        self.0.push(format!("call {} {}", call.actor.net_guid, call.group.path));
    }
    fn custom_property(&mut self, _: &Context, p: &CustomProperty) {
        self.0.push(format!("custom {} {} {}", p.actor.net_guid, p.name, p.value.remaining_bits()));
    }
    fn external_data(&mut self, _: &Context, net_guid: u32, data: BitReader) {
        self.0.push(format!("external {net_guid} {}", data.remaining_bits()));
    }
}

#[test]
fn playback_in_steps_is_the_same() {
    for_each_replay(|name, bytes| {
        // Also with damage in the middle, to have chunks that fail.
        let mut damaged = bytes.to_vec();
        for i in (0..bytes.len()).skip(5000).step_by(700_001) {
            damaged[i] ^= 0xff;
        }
        for bytes in [bytes, &damaged] {
            let Ok(replay) = Replay::parse(bytes) else { continue };
            let mut expected = Log::default();
            let stats = replay.play(&mut expected);
            let mut playback = replay.into_playback(Log::default());
            let mut pieces = Vec::new();
            while playback.step() {
                pieces.append(&mut playback.visitor_mut().0);
            }
            assert!(!playback.step(), "{name}: goes on after the end");
            assert_eq!(playback.stats(), stats, "{name}");
            assert!(pieces == expected.0, "{name}: different content");
        }
    });
}

#[test]
fn known_events_are_decoded() {
    for_each_replay(|name, bytes| {
        for event in Replay::parse(bytes).unwrap().events {
            let opaque = ["sessionG0", "AdditionGFPEventGroup"].contains(&event.group.as_str());
            assert_eq!(matches!(event.data, EventData::Unknown(_)), opaque, "{name}: {}", event.group);
        }
    });
}

#[test]
fn kill_feed_matches_elimination_events() {
    for_each_replay(|name, bytes| {
        let replay = Replay::parse(bytes).unwrap();
        let data = replay.match_data();
        if data.players.is_empty() {
            return; // some server recordings only have events
        }
        let (mut events, mut total, mut found, mut wrong_killer) = (0, 0, 0, 0);
        for event in &replay.events {
            let EventData::Elimination(e) = &event.data else { continue };
            events += 1;
            if !(0..data.players.len()).any(|i| is_player(&data, i, &e.eliminated.id)) {
                continue;
            }
            total += 1;
            // Events do not tell older bots apart, so there can be several candidates.
            let entries = data.kill_feed.iter().filter(|k| {
                k.kind == if e.knocked { KillFeedKind::Downed } else { KillFeedKind::Eliminated }
                    && (k.time - seconds(event)).abs() < 3.5
                    && is_player(&data, k.player, &e.eliminated.id)
            });
            let killers: Vec<_> = entries.map(|k| k.by).collect();
            found += usize::from(!killers.is_empty());
            let is_killer = |i: usize| is_player(&data, i, &e.eliminator.id);
            if !killers.is_empty() && (0..data.players.len()).any(is_killer) {
                wrong_killer += usize::from(!killers.into_iter().flatten().any(is_killer));
            }
        }
        assert!(total * 10 >= events * 8, "{name}: only {total} of {events} eliminated players are known");
        // Players who left the match are missing from the network data, and
        // recordings can start late or end early. So a few may be missing.
        assert!(total - found <= 3.max(total / 10) + 2, "{name}: found {found} of {total}");
        assert_eq!(wrong_killer, 0, "{name}");
    });
}

#[test]
fn storm_matches_zone_events() {
    for_each_replay(|name, bytes| {
        let replay = Replay::parse(bytes).unwrap();
        let data = replay.match_data();
        if data.players.is_empty() {
            return; // some server recordings only have events
        }
        for event in &replay.events {
            let EventData::ZoneUpdate(zone) = &event.data else { continue };
            assert!(
                data.safe_zones.iter().any(|z| {
                    (z.time - seconds(event)).abs() < 30.0
                        && (z.next_radius - zone.radius).abs() < 1.0
                        && (z.next_center.x - zone.center.x).abs() < 100.0
                        && (z.next_center.y - zone.center.y).abs() < 100.0
                }),
                "{name}: {zone:?} at {} s",
                seconds(event)
            );
        }
    });
}

#[test]
fn positions_match_character_samples() {
    for_each_replay(|name, bytes| {
        let replay = Replay::parse(bytes).unwrap();
        let data = replay.match_data();
        let mut distances = Vec::new();
        for event in &replay.events {
            let EventData::CharacterSamples(characters) = &event.data else { continue };
            for c in characters {
                let id = PlayerId::Player(c.player_id.clone());
                let Some(i) = (0..data.players.len()).find(|&i| is_player(&data, i, &id)) else { continue };
                for s in &c.samples {
                    let off = |t: f32| (t - f32::from(s.time_s)).abs();
                    let nearest = data.players[i].positions.iter().min_by(|a, b| off(a.time).total_cmp(&off(b.time)));
                    if let Some(p) = nearest.filter(|p| off(p.time) < 0.6) {
                        distances.push((p.location.x - s.position.x).hypot(p.location.y - s.position.y));
                    }
                }
            }
        }
        distances.sort_by(f64::total_cmp);
        if let Some(median) = distances.get(distances.len() / 2) {
            // Samples have a resolution of one second. Running covers about 6 m in that time.
            assert!(*median < 600.0, "{name}: {median} cm apart");
        }
    });
}

#[test]
fn inventories_are_readable() {
    struct Inventories {
        good: usize,
        bad: usize,
    }
    impl Visitor for Inventories {
        fn custom_property(&mut self, cx: &Context, p: &CustomProperty) {
            if p.name != "Inventory" {
                return;
            }
            let group = cx.exports.group("/Script/FortniteGame.FortInventory").unwrap();
            let is_valid = |i: &ArrayItem| !matches!(i, ArrayItem::Changed { properties, .. } if properties.is_empty());
            match read_fast_array(p.value.clone(), group) {
                Ok(items) if items.iter().all(is_valid) => self.good += 1,
                _ => self.bad += 1,
            }
        }
    }
    for_each_replay(|name, bytes| {
        let mut inventories = Inventories { good: 0, bad: 0 };
        Replay::parse(bytes).unwrap().play(&mut inventories);
        assert_eq!(inventories.bad, 0, "{name}: {} were fine", inventories.good);
    });
}

/// Damaged files may give errors or nonsense, but must not panic or hang.
#[test]
fn damaged_replays_do_not_panic() {
    for_each_replay(|_, bytes| {
        if bytes.len() > 12_000_000 {
            return;
        }
        let mut seed = bytes.len() as u64 | 1;
        let mut random = |max: usize| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed as usize % max
        };
        for round in 0..6 {
            let mut damaged = bytes.to_vec();
            // The first rounds only hit the header, where the lengths and versions are.
            let range = if round < 3 { 2000 } else { damaged.len() };
            for _ in 0..[1, 3, 10][round % 3] {
                damaged[random(range)] = random(256) as u8;
            }
            damaged.truncate(bytes.len() - random(bytes.len() / 4));
            if let Ok(replay) = Replay::parse(&damaged) {
                replay.match_data();
            }
        }
    });
}

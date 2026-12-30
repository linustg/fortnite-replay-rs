//! Checks the schema and the decoder with the replays in `tests/replays`.

use std::collections::{BTreeMap, BTreeSet};

use fortnite_replay::net::{Actor, CloseReason, Context, CustomProperty, Update, Visitor};
use fortnite_replay::{BitReader, Replay};
use fortnite_replay_play::{Event, Fields, Type, Updates, Value, struct_types, types};

fn samples() -> Vec<(String, Vec<u8>)> {
    let folders = [Some(concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/replays").into()), more_replays()];
    let mut samples = Vec::new();
    for file in folders.into_iter().flatten().flat_map(|f| std::fs::read_dir(f).unwrap()) {
        let path = file.unwrap().path();
        if path.extension().is_some_and(|e| e == "replay") {
            samples.push((path.file_name().unwrap().to_string_lossy().into(), std::fs::read(path).unwrap()));
        }
    }
    assert!(!samples.is_empty(), "the sample replays are missing, run tests/replays/download.py");
    samples
}

/// The same variable as for the tests of the library.
fn more_replays() -> Option<std::ffi::OsString> {
    std::env::var_os("FORTNITE_REPLAYS")
}

fn updates<'a>(data: &'a [u8], wanted: Option<&[u16]>) -> Updates<'a> {
    Updates::new(Replay::parse(data).unwrap(), wanted)
}

fn for_each(data: &[u8], wanted: Option<&[u16]>, mut f: impl FnMut(Event, &[std::sync::Arc<str>])) {
    let mut updates = updates(data, wanted);
    loop {
        let batch = updates.next_batch();
        if batch.is_empty() {
            return;
        }
        batch.into_iter().for_each(|event| f(event, updates.texts()));
    }
}

fn type_id(name: &str) -> u16 {
    types().iter().position(|t| t.name == name).unwrap() as u16
}

#[derive(Default)]
struct Counter {
    events: usize,
    properties: usize,
}

impl Visitor for Counter {
    fn actor_opened(&mut self, _: &Context, _: &Actor) {
        self.events += 1;
    }
    fn actor_closed(&mut self, _: &Context, _: &Actor, _: CloseReason) {
        self.events += 1;
    }
    fn update(&mut self, _: &Context, update: &Update) {
        self.events += 1;
        self.properties += update.properties().count();
    }
    fn function_call(&mut self, cx: &Context, call: &Update) {
        self.update(cx, call);
    }
    fn custom_property(&mut self, _: &Context, _: &CustomProperty) {
        self.events += 1;
    }
    fn external_data(&mut self, _: &Context, _: u32, _: BitReader) {
        self.events += 1;
    }
}

#[test]
fn nothing_gets_lost() {
    for (name, data) in samples() {
        let mut expected = Counter::default();
        let stats = Replay::parse(&data).unwrap().play(&mut expected);
        let mut counted = Counter::default();
        for_each(&data, None, |event, _| {
            counted.events += 1;
            // The others do not consist of properties in the core library.
            let is_array = |v: &Value| matches!(v, Value::Items(..) | Value::Ids(_));
            let is_property = event.type_id > 2 && !event.fields.known.iter().any(|(_, v)| is_array(v));
            if is_property {
                counted.properties += event.fields.known.len() + event.fields.unknown.len();
            }
        });
        assert_eq!(counted.events, expected.events, "{name}");
        assert!(counted.properties >= expected.properties, "{name}: {} {}", counted.properties, expected.properties);

        let mut all = updates(&data, None);
        while !all.next_batch().is_empty() {}
        assert_eq!(all.stats(), stats, "{name}");
    }
}

#[test]
fn filters_only_leave_out_the_rest() {
    let wanted = ["Inventory", "PlayerState", "DamageCue", "ActorClosed", "UnknownCall"].map(type_id);
    let text = |event: &Event, texts: &[std::sync::Arc<str>]| {
        let id = |id: Option<u32>| id.map(|i| texts[i as usize].clone());
        let known: Vec<_> = event.fields.known.iter().map(|(i, _)| *i).collect();
        let unknown: Vec<_> = event.fields.unknown.iter().map(|(i, bytes)| (id(Some(*i)), bytes.clone())).collect();
        (event.type_id, event.time, event.actor, id(event.class), id(event.function), known, unknown)
    };
    for (name, data) in samples() {
        let (mut all, mut some) = (Vec::new(), Vec::new());
        for_each(&data, None, |event, texts| {
            if wanted.contains(&event.type_id) {
                all.push(text(&event, texts));
            }
        });
        for_each(&data, Some(&wanted), |event, texts| some.push(text(&event, texts)));
        assert!(all == some, "{name}: {} and {}", all.len(), some.len());
        for_each(&data, Some(&[]), |_, _| panic!("{name}: nothing was wanted"));
    }
}

/// How often each field had the expected type, and how often not.
type Usage = BTreeMap<String, [usize; 2]>;

fn count(usage: &mut Usage, t: &Type, fields: &Fields, texts: &[std::sync::Arc<str>]) {
    for (i, value) in &fields.known {
        usage.entry(format!("{}.{}", t.name, t.fields[*i as usize].name)).or_default()[0] += 1;
        if let Value::Items(index, items) = value {
            for item in items {
                count(usage, &struct_types()[*index as usize], &item.fields, texts);
            }
        }
    }
    for (name, _) in &fields.unknown {
        let raw = &*texts[*name as usize];
        if let Some(field) = t.fields.iter().find(|f| f.raw_names().contains(&raw)) {
            usage.entry(format!("{}.{}", t.name, field.name)).or_default()[1] += 1;
        }
    }
}

/// Every field in the schema has to exist, and to have the type from the schema.
#[test]
fn schema_fits_the_samples() {
    let mut usage = Usage::new();
    for (_, data) in samples() {
        for_each(&data, None, |event, texts| {
            count(&mut usage, types()[event.type_id as usize], &event.fields, texts);
        });
    }
    let show = |list: BTreeSet<String>| list.into_iter().collect::<Vec<_>>().join("\n");
    // A tag can lack its name, but this is rare.
    let wrong =
        usage.iter().filter(|(_, [good, bad])| *bad * 1000 > *good).map(|(f, n)| format!("{f} {n:?}")).collect();
    let wrong = show(wrong);

    // The samples in the repository are few. This file lists the fields that were only seen in others.
    let elsewhere: BTreeSet<_> = include_str!("not_in_samples.txt").lines().map(str::to_owned).collect();
    let all = types().iter().copied().chain(struct_types());
    let all = all.flat_map(|t| t.fields.iter().map(|f| format!("{}.{}", t.name, f.name)));
    let missing: BTreeSet<_> = all.filter(|f| !usage.contains_key(f)).collect();
    let missing = show(missing.difference(&elsewhere).cloned().collect());
    assert!(wrong.is_empty(), "values without the expected type:\n{wrong}");
    assert!(missing.is_empty(), "fields that do not occur:\n{missing}");
}

/// `match_data` in the core library reads the same things on its own way.
#[test]
fn agrees_with_match_data() {
    let mut checked = [0; 3];
    for (name, data) in samples() {
        let expected = Replay::parse(&data).unwrap().match_data();
        let field =
            |t: &str, f: &str| types()[type_id(t) as usize].fields.iter().position(|x| x.name == f).unwrap() as u16;
        let get = |event: &Event, f: u16| event.fields.known.iter().find(|(i, _)| *i == f).map(|(_, v)| v.clone());

        let (mut positions, mut kills) = (BTreeSet::new(), BTreeMap::new());
        let key = |time: f32, l: fortnite_replay::Vector| (time.to_bits(), [l.x, l.y, l.z].map(f64::to_bits));
        let mut damage = BTreeSet::new();
        for_each(&data, Some(&["PlayerPawn", "PlayerState", "DamageCue"].map(type_id)), |event, _| {
            if event.type_id == type_id("PlayerPawn") {
                if let Some(Value::Movement(m)) = get(&event, field("PlayerPawn", "movement")) {
                    positions.insert(key(event.time, m.location));
                }
            } else if event.type_id == type_id("PlayerState") {
                if let Some(Value::Int(n)) = get(&event, field("PlayerState", "kills")) {
                    kills.insert(event.actor, n);
                }
            } else if let Some(Value::Vector(l)) = get(&event, field("DamageCue", "location")) {
                damage.insert(key(event.time, l));
            }
        });
        for player in &expected.players {
            if let Some(n) = kills.get(&player.net_guid) {
                assert_eq!(*n, i64::from(player.kills), "{name}: kills of {:?}", player.name);
                checked[0] += 1;
            }
            // Before 6.00, and with shared movement, positions come from other data.
            let found = player.positions.iter().filter(|p| positions.contains(&key(p.time, p.location))).count();
            checked[1] += found;
        }
        for hit in &expected.damage {
            assert!(damage.contains(&key(hit.time, hit.location)), "{name}: {hit:?}");
            checked[2] += 1;
        }
        let total: usize = expected.players.iter().map(|p| p.positions.len()).sum();
        println!("{name}: {total} positions, {} pawn updates, {checked:?}", positions.len());
    }
    assert!(checked.iter().all(|n| *n > 50), "{checked:?}");
}

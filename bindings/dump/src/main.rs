//! Prints one line of JSON per replay. The tests of the wrappers compare their results with it.
//!
//! With `--play` it prints one line per update, and at the end of each replay one with the counts.
//! `--only=Inventory,Weapon` limits this to some types.

use std::io::Write;
use std::sync::Arc;

use fortnite_replay::Replay;
use fortnite_replay_play::{Field, Fields, Updates, Value as PlayValue, struct_types, types};
use serde_json::{Value, json, to_value};

fn dump(path: &str) -> Value {
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let replay = match Replay::parse(&bytes) {
        Ok(replay) => replay,
        Err(e) => return json!({ "error": e.to_string() }),
    };
    // `to_value` widens f32 to f64 exactly, like the wrappers do. Writing the
    // structs directly would shorten them to the nearest decimal number.
    json!({
        "info": to_value(&replay.info).unwrap(),
        "header": to_value(&replay.header).unwrap(),
        "events": to_value(&replay.events).unwrap(),
        "match_data": to_value(replay.match_data()).unwrap(),
        "is_truncated": replay.is_truncated(),
        "timestamp_unix": replay.info.timestamp_unix(),
        "game_version": replay.header.game_version(),
    })
}

fn fields(fields: &Fields, names: &[Field], texts: &[Arc<str>]) -> (Value, Value) {
    let known = fields.known.iter().map(|(i, v)| (names[*i as usize].name.to_owned(), play_value(v, texts))).collect();
    let unknown = fields.unknown.iter().map(|(n, bytes)| (texts[*n as usize].to_string(), json!(bytes))).collect();
    (Value::Object(known), Value::Object(unknown))
}

fn play_value(value: &PlayValue, texts: &[Arc<str>]) -> Value {
    match value {
        PlayValue::Bool(v) => json!(v),
        PlayValue::Int(v) => json!(v),
        PlayValue::Float(v) => json!(v),
        PlayValue::String(v) => json!(v),
        PlayValue::Text(id) => json!(*texts[*id as usize]),
        PlayValue::Ref(id, name) => json!({ "id": id, "name": name.map(|n| &*texts[n as usize]) }),
        PlayValue::Vector(v) => to_value(v).unwrap(),
        PlayValue::Rotator(v) => to_value(v).unwrap(),
        PlayValue::Movement(m) => json!({
            "location": to_value(m.location).unwrap(),
            "rotation": to_value(m.rotation).unwrap(),
            "velocity": to_value(m.velocity).unwrap(),
            "angular_velocity": to_value(m.angular_velocity).unwrap(),
            "acceleration": to_value(m.acceleration).unwrap(),
        }),
        PlayValue::Texts(ids) => ids.iter().map(|id| json!(*texts[*id as usize])).collect(),
        PlayValue::Items(index, items) => {
            let names = struct_types()[*index as usize].fields;
            let items = items.iter().map(|item| {
                let (known, unknown) = fields(&item.fields, names, texts);
                json!([item.id, known, unknown])
            });
            items.collect()
        }
        PlayValue::Ids(ids) => json!(ids),
        PlayValue::Bytes(bytes) => json!(bytes),
    }
}

/// Prints `[type, time, actor, class, function, fields, unknown]` for each update.
fn play(path: &str, wanted: Option<&[u16]>, out: &mut impl Write) -> std::io::Result<()> {
    let bytes = std::fs::read(path)?;
    let replay = match Replay::parse(&bytes) {
        Ok(replay) => replay,
        Err(e) => return writeln!(out, "{}", json!({ "error": e.to_string() })),
    };
    let mut updates = Updates::new(replay, wanted);
    loop {
        let batch = updates.next_batch();
        if batch.is_empty() {
            return writeln!(out, "{}", json!({ "stats": to_value(updates.stats()).unwrap() }));
        }
        let texts = updates.texts();
        let text = |id: Option<u32>| id.map(|i| &*texts[i as usize]);
        for e in batch {
            let t = types()[e.type_id as usize];
            let (known, unknown) = fields(&e.fields, t.fields, texts);
            let line = json!([t.name, f64::from(e.time), e.actor, text(e.class), text(e.function), known, unknown]);
            writeln!(out, "{line}")?;
        }
    }
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let (options, paths): (Vec<_>, Vec<_>) = std::env::args().skip(1).partition(|a| a.starts_with("--"));
    let only = options.iter().find_map(|o| o.strip_prefix("--only=")).map(|names| {
        let id = |name| types().iter().position(|t| t.name == name).unwrap_or_else(|| panic!("no type {name}"));
        names.split(',').map(|name| id(name) as u16).collect::<Vec<_>>()
    });
    if options.iter().any(|o| o == "--play") {
        let mut out = std::io::BufWriter::new(std::io::stdout().lock());
        paths.iter().try_for_each(|path| play(path, only.as_deref(), &mut out)).expect("the output works");
        return;
    }
    for path in paths {
        println!("{}", dump(&path));
    }
}

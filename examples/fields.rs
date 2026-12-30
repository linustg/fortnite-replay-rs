//! Lists every replicated class, its fields and a sample value. This is the
//! starting point for decoding something the library has no type for:
//! `cargo run --release --example fields -- match.replay [part of class name]`

use std::collections::BTreeMap;
use std::error::Error;

use fortnite_replay::net::{Context, CustomProperty, Update, Visitor};
use fortnite_replay::{BitReader, Replay};

#[derive(Default)]
struct Field {
    count: usize,
    bits: Option<(usize, usize)>,
    sample: String,
}

struct Fields {
    filter: String,
    classes: BTreeMap<String, BTreeMap<String, Field>>,
}

impl Fields {
    fn add(&mut self, class: &str, name: &str, value: &BitReader) {
        if !class.contains(&self.filter) {
            return;
        }
        let bits = value.remaining_bits();
        let field = self.classes.entry(class.to_owned()).or_default().entry(name.to_owned()).or_default();
        field.count += 1;
        field.bits = Some(field.bits.map_or((bits, bits), |(min, max)| (min.min(bits), max.max(bits))));
        if field.sample.is_empty() {
            let bytes = value.clone().remaining_to_vec().unwrap_or_default();
            field.sample = bytes.iter().take(16).map(|b| format!("{b:02x}")).collect();
        }
    }
}

impl Visitor for Fields {
    fn update(&mut self, _: &Context, update: &Update) {
        for p in update.properties() {
            self.add(&update.group.path, p.name, &p.value);
        }
    }

    fn function_call(&mut self, cx: &Context, call: &Update) {
        self.update(cx, call);
    }

    fn custom_property(&mut self, _: &Context, p: &CustomProperty) {
        self.add(&p.group.path, &format!("*{}", p.name), &p.value);
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let path = args.next().ok_or("usage: fields <file.replay> [class]")?;
    let bytes = std::fs::read(path)?;
    let mut fields = Fields { filter: args.next().unwrap_or_default(), classes: BTreeMap::new() };
    Replay::parse(&bytes)?.play(&mut fields);

    for (class, fields) in fields.classes {
        println!("{class}");
        for (name, f) in fields {
            let (min, max) = f.bits.unwrap_or_default();
            println!("  {name}: {} times, {min}..={max} bits, e.g. {}", f.count, f.sample);
        }
    }
    Ok(())
}

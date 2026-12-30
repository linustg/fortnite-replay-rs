//! What the wrappers have in common for `play`: it finds out which type an update has, drops the
//! ones that nobody asked for, and decodes the rest. The types come from `schema.toml`.

mod decode;
mod generated;
mod schema;

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

use fortnite_replay::net::{
    Actor, ArrayItem, CloseReason, Context, CustomProperty, ExportGroup, Exports, Playback, Property, Stats, Update,
    Visitor, read_fast_array,
};
use fortnite_replay::{BitReader, Replay, Rotator, Vector};

use schema::{ACTOR_CLOSED, ACTOR_OPENED, EXTERNAL_DATA};
pub use schema::{Field, Kind, Type, struct_types, types};

/// Index into [`Updates::texts`].
pub type TextId = u32;

/// Something that happened in the replay.
#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    /// Index into [`types`].
    pub type_id: u16,
    pub time: f32,
    pub actor: u32,
    /// Path of the class. `None` for external data.
    pub class: Option<TextId>,
    /// Only for calls.
    pub function: Option<TextId>,
    pub fields: Fields,
}

/// The fields that were sent.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Fields {
    /// Index into the fields of the type, and the value. In stream order, without duplicates.
    pub known: Vec<(u16, Value)>,
    /// Raw name and the bytes. Unused bits at the end are zero.
    pub unknown: Vec<(TextId, Vec<u8>)>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Bool(bool),
    Int(i64),
    Float(f64),
    String(String),
    /// A string that is likely to occur again.
    Text(TextId),
    /// Network id of an object, which is zero for none, and the name if it is known.
    Ref(u32, Option<TextId>),
    Vector(Vector),
    Rotator(Rotator),
    Movement(Box<Movement>),
    Texts(Vec<TextId>),
    /// Elements of an array, with the index of their struct.
    Items(u16, Vec<Item>),
    Ids(Vec<i32>),
    Bytes(Vec<u8>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Movement {
    pub location: Vector,
    pub rotation: Rotator,
    pub velocity: Vector,
    pub angular_velocity: Option<Vector>,
    pub acceleration: Option<Vector>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub id: i32,
    pub fields: Fields,
}

/// Runs through a replay and returns the updates of the wanted types.
pub struct Updates<'a> {
    playback: Playback<'a, Collector>,
    done: bool,
}

/// How many updates are decoded in advance, at most. A frame is never split, so it can be a few more.
const BATCH: usize = 512;
/// With a filter there may be few updates. They should not have to wait for a full batch.
const MAX_FRAMES: usize = 32;

impl<'a> Updates<'a> {
    /// `wanted` are indices into [`types`]. `None` means all.
    pub fn new(replay: Replay<'a>, wanted: Option<&[u16]>) -> Self {
        let mut flags = vec![wanted.is_none(); types().len()];
        for &id in wanted.unwrap_or_default() {
            if let Some(flag) = flags.get_mut(id as usize) {
                *flag = true;
            }
        }
        let collector = Collector {
            wanted: flags,
            texts: Texts::default(),
            classes: HashMap::new(),
            structs: HashMap::new(),
            events: VecDeque::new(),
        };
        Self { playback: replay.into_playback(collector), done: false }
    }

    /// Reads on until there are some updates. There are none only at the end of the replay.
    pub fn next_batch(&mut self) -> VecDeque<Event> {
        let mut frames = 0;
        while !self.done {
            self.done = !self.playback.step();
            frames += 1;
            let count = self.playback.visitor().events.len();
            if count >= BATCH || (count > 0 && frames >= MAX_FRAMES) {
                break;
            }
        }
        std::mem::take(&mut self.playback.visitor_mut().events)
    }

    /// Texts are only ever added, so the ids stay valid.
    pub fn texts(&self) -> &[Arc<str>] {
        &self.playback.visitor().texts.list
    }

    /// Counts of what was read so far.
    pub fn stats(&self) -> Stats {
        self.playback.stats()
    }
}

/// Gives numbers to strings, so that the wrappers have to convert each only once.
#[derive(Default)]
struct Texts {
    list: Vec<Arc<str>>,
    ids: HashMap<Arc<str>, TextId>,
}

impl Texts {
    fn id(&mut self, text: &str) -> TextId {
        if let Some(&id) = self.ids.get(text) {
            return id;
        }
        let id = self.list.len() as TextId;
        let text: Arc<str> = text.into();
        self.list.push(text.clone());
        self.ids.insert(text, id);
        id
    }
}

/// What to do with the updates of a class or function.
struct Class {
    /// `None` if nobody wants them.
    type_id: Option<u16>,
    path: TextId,
    function: Option<TextId>,
    /// By handle, filled on first use.
    handles: Vec<Option<Handle>>,
}

struct Handle {
    /// To notice when the server gives a handle to a different field.
    name: Arc<str>,
    /// Name for values that end up as unknown.
    text: TextId,
    field: Option<(u16, Kind)>,
}

/// Address of a group's path. Groups stay in `Exports` until the end, so it is unique.
type GroupKey = usize;

fn key(group: &ExportGroup) -> GroupKey {
    group.path.as_ptr() as usize
}

struct Collector {
    wanted: Vec<bool>,
    texts: Texts,
    classes: HashMap<GroupKey, Class>,
    /// Elements of arrays, by the group that describes them and the index of the struct.
    structs: HashMap<(GroupKey, u16), Class>,
    events: VecDeque<Event>,
}

impl Class {
    fn new(group: &ExportGroup, wanted: &[bool], texts: &mut Texts) -> Self {
        let type_id = schema::find(group);
        let (path, function) = match group.path.rsplit_once(':') {
            Some((class, function)) => (texts.id(class), Some(texts.id(function))),
            None => (texts.id(&group.path), None),
        };
        Self { type_id: wanted[type_id as usize].then_some(type_id), path, function, handles: Vec::new() }
    }

    fn handle(&mut self, p: &Property, group: &ExportGroup, fields: &[Field], texts: &mut Texts) -> &Handle {
        let index = p.handle as usize;
        if self.handles.len() <= index {
            self.handles.resize_with(index + 1, || None);
        }
        let slot = &mut self.handles[index];
        if slot.as_ref().is_none_or(|h| *h.name != *p.name) {
            // Such fields, for example the parts of a GUID, cannot be told apart by their name.
            let ambiguous = group.fields().filter(|(_, f)| *f.name == *p.name).count() > 1;
            let text = if ambiguous { texts.id(&format!("{}#{}", p.name, p.handle)) } else { texts.id(p.name) };
            let field = fields.iter().position(|f| !ambiguous && !f.kind.is_array() && f.raw.contains(&p.name));
            let field = field.map(|i| (i as u16, fields[i].kind));
            *slot = Some(Handle { name: p.name.into(), text, field });
        }
        slot.as_ref().expect("set above")
    }

    fn decode<'a>(
        &mut self,
        properties: impl Iterator<Item = Property<'a>>,
        group: &ExportGroup,
        fields: &[Field],
        exports: &Exports,
        texts: &mut Texts,
    ) -> Fields {
        let mut result = Fields::default();
        for p in properties {
            let &Handle { text, field, .. } = self.handle(&p, group, fields, texts);
            // A property can be sent twice, or under its old and its new name. The first one counts.
            let field = field.filter(|(i, _)| result.known.iter().all(|(k, _)| k != i));
            match field.and_then(|(i, kind)| Some((i, decode::value(p.value.clone(), kind, exports, texts)?))) {
                Some(known) => result.known.push(known),
                None => add_unknown(&mut result.unknown, text, p.value, texts),
            }
        }
        result
    }
}

fn add_unknown(unknown: &mut Vec<(TextId, Vec<u8>)>, name: TextId, value: BitReader, texts: &mut Texts) {
    let mut free = name;
    let mut number = 2;
    while unknown.iter().any(|(n, _)| *n == free) {
        let next = format!("{} ({number})", texts.list[name as usize]);
        free = texts.id(&next);
        number += 1;
    }
    unknown.push((free, decode::bytes(value)));
}

impl Collector {
    /// The class if someone wants its updates.
    fn class(&mut self, group: &ExportGroup) -> Option<(&mut Class, u16, &mut Texts)> {
        let Self { wanted, texts, classes, .. } = self;
        let class = classes.entry(key(group)).or_insert_with(|| Class::new(group, wanted, texts));
        let type_id = class.type_id?;
        Some((class, type_id, texts))
    }

    fn add(&mut self, cx: &Context, update: &Update) {
        let Some((class, type_id, texts)) = self.class(update.group) else { return };
        let fields = types()[type_id as usize].fields;
        let fields = class.decode(update.properties(), update.group, fields, cx.exports, texts);
        let (class, function) = (Some(class.path), class.function);
        let actor = update.actor.net_guid;
        self.events.push_back(Event { type_id, time: cx.time, actor, class, function, fields });
    }

    fn wants(&self, type_id: u16) -> bool {
        self.wanted[type_id as usize]
    }

    /// Path of the class of an actor that the server spawned, or of the actor itself if it is part of the map.
    fn actor_class(&mut self, cx: &Context, actor: &Actor) -> TextId {
        let id = if actor.archetype != 0 { actor.archetype } else { actor.net_guid };
        let path = cx.exports.object_path(id).unwrap_or_default();
        self.texts.id(&path.replace("Default__", ""))
    }

    fn add_built_in(&mut self, cx: &Context, type_id: u16, actor: &Actor, known: Vec<(u16, Value)>) {
        let class = Some(self.actor_class(cx, actor));
        let fields = Fields { known, unknown: Vec::new() };
        let event = Event { type_id, time: cx.time, actor: actor.net_guid, class, function: None, fields };
        self.events.push_back(event);
    }
}

impl Visitor for Collector {
    fn actor_opened(&mut self, cx: &Context, actor: &Actor) {
        if self.wants(ACTOR_OPENED) {
            let archetype = decode::reference(actor.archetype, cx.exports, &mut self.texts);
            let mut known = vec![(0, archetype)];
            known.extend(actor.location.map(|l| (1, Value::Vector(l))));
            known.extend(actor.rotation.map(|r| (2, Value::Rotator(r))));
            self.add_built_in(cx, ACTOR_OPENED, actor, known);
        }
    }

    fn actor_closed(&mut self, cx: &Context, actor: &Actor, reason: CloseReason) {
        if self.wants(ACTOR_CLOSED) {
            let reason = self.texts.id(match reason {
                CloseReason::Destroyed => "Destroyed",
                CloseReason::Dormancy => "Dormancy",
                CloseReason::LevelUnloaded => "LevelUnloaded",
                CloseReason::Relevancy => "Relevancy",
                CloseReason::TearOff => "TearOff",
                CloseReason::Unknown(_) => "Unknown",
            });
            self.add_built_in(cx, ACTOR_CLOSED, actor, vec![(0, Value::Text(reason))]);
        }
    }

    fn update(&mut self, cx: &Context, update: &Update) {
        self.add(cx, update);
    }

    fn function_call(&mut self, cx: &Context, call: &Update) {
        self.add(cx, call);
    }

    fn custom_property(&mut self, cx: &Context, p: &CustomProperty) {
        if is_call_without_arguments(&p.value) {
            self.add_call_without_arguments(cx, p);
            return;
        }
        let Some((class, type_id, texts)) = self.class(p.group) else { return };
        let class = Some(class.path);
        let name = texts.id(p.name);
        let mut fields = Fields::default();
        for (i, field) in (0..).zip(types()[type_id as usize].fields) {
            if field.raw.contains(&p.name) {
                let value = match field.kind {
                    Kind::Items(index) => self.items(cx, p, index),
                    Kind::Removed => removed(p),
                    kind => decode::value(p.value.clone(), kind, cx.exports, &mut self.texts),
                };
                fields.known.extend(value.map(|v| (i, v)));
            }
        }
        if fields.known.is_empty() {
            fields.unknown.push((name, decode::bytes(p.value.clone())));
        }
        let actor = p.actor.net_guid;
        self.events.push_back(Event { type_id, time: cx.time, actor, class, function: None, fields });
    }

    fn external_data(&mut self, cx: &Context, net_guid: u32, data: BitReader) {
        if self.wants(EXTERNAL_DATA) {
            let fields = Fields { known: vec![(0, Value::Bytes(decode::bytes(data)))], unknown: Vec::new() };
            let (type_id, time, actor) = (EXTERNAL_DATA, cx.time, net_guid);
            self.events.push_back(Event { type_id, time, actor, class: None, function: None, fields });
        }
    }
}

/// The export of a function without arguments never arrives, so the core library takes it for a
/// property. Its content is nothing, or an empty list of properties: a bit and the handle zero.
fn is_call_without_arguments(value: &BitReader) -> bool {
    match value.remaining_bits() {
        0 => true,
        9 => value.clone().bits(9) == Ok(0),
        _ => false,
    }
}

impl Collector {
    fn add_call_without_arguments(&mut self, cx: &Context, p: &CustomProperty) {
        let type_id = schema::find_call(p.name);
        if self.wants(type_id) {
            let (class, function) = (Some(self.texts.id(&p.group.path)), Some(self.texts.id(p.name)));
            let (actor, fields) = (p.actor.net_guid, Fields::default());
            self.events.push_back(Event { type_id, time: cx.time, actor, class, function, fields });
        }
    }

    fn items(&mut self, cx: &Context, p: &CustomProperty, index: u16) -> Option<Value> {
        let Self { texts, structs, .. } = self;
        let class = structs.entry((key(p.group), index)).or_insert_with(|| Class {
            type_id: None,
            path: 0,
            function: None,
            handles: Vec::new(),
        });
        let fields = struct_types()[index as usize].fields;
        let mut items = Vec::new();
        for item in read_fast_array(p.value.clone(), p.group).ok()? {
            if let ArrayItem::Changed { id, properties } = item {
                let fields = class.decode(properties.into_iter(), p.group, fields, cx.exports, texts);
                items.push(Item { id, fields });
            }
        }
        Some(Value::Items(index, items))
    }
}

fn removed(p: &CustomProperty) -> Option<Value> {
    let items = read_fast_array(p.value.clone(), p.group).ok()?;
    let ids = items.iter().filter_map(|item| match item {
        ArrayItem::Removed { id } => Some(*id),
        ArrayItem::Changed { .. } => None,
    });
    Some(Value::Ids(ids.collect()))
}

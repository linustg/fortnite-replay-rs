//! The WebAssembly side of `Replay.play`. `play.js` is the other one.
//!
//! Creating an object for every update through `wasm-bindgen` takes many calls into JavaScript.
//! Instead, a whole batch of updates goes over as bytes. Every playback also has an instance of its
//! own, so nothing has to be freed, and `parse` or `match_data` can be used at the same time. These
//! instances only use the functions here, which work without the code from `wasm-bindgen`.

use std::cell::RefCell;

use fortnite_replay::{Replay, Rotator, Vector};
use fortnite_replay_play::{Event, Fields, Updates, Value};

/// Stands for a missing text.
const NONE: u32 = u32::MAX;

#[derive(Default)]
struct State {
    /// The content of the file, until the start.
    data: Vec<u8>,
    wanted: Vec<u16>,
    updates: Option<Updates<'static>>,
    /// How many texts JavaScript has already.
    texts_sent: usize,
    out: Vec<u8>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::default();
}

/// Makes room for the content of the file and returns where to write it.
#[unsafe(no_mangle)]
pub extern "C" fn play_data(len: usize) -> *mut u8 {
    STATE.with_borrow_mut(|s| {
        s.data = vec![0; len];
        s.data.as_mut_ptr()
    })
}

/// Adds a type to the filter.
#[unsafe(no_mangle)]
pub extern "C" fn play_want(type_id: u16) {
    STATE.with_borrow_mut(|s| s.wanted.push(type_id));
}

/// Returns false if the file is not readable.
#[unsafe(no_mangle)]
pub extern "C" fn play_start(everything: bool) -> bool {
    STATE.with_borrow_mut(|s| {
        // The instance goes away as a whole, together with its memory.
        let data: &'static [u8] = std::mem::take(&mut s.data).leak();
        let wanted = (!everything).then_some(&s.wanted[..]);
        s.updates = Replay::parse(data).ok().map(|replay| Updates::new(replay, wanted));
        s.updates.is_some()
    })
}

/// Reads on and returns where the next batch is. Without updates it is the end of the replay.
#[unsafe(no_mangle)]
pub extern "C" fn play_next() -> *const u8 {
    STATE.with_borrow_mut(|s| {
        s.out.clear();
        if let Some(updates) = &mut s.updates {
            let events = updates.next_batch();
            let mut out = Writer { out: &mut s.out };
            out.stats(&updates.stats());
            let texts = &updates.texts()[s.texts_sent..];
            out.u32(texts.len() as u32);
            texts.iter().for_each(|t| out.string(t));
            s.texts_sent += texts.len();
            out.u32(events.len() as u32);
            events.iter().for_each(|e| out.event(e));
        }
        s.out.as_ptr()
    })
}

/// Writes little-endian numbers. `play.js` has to read everything in the same order.
struct Writer<'a> {
    out: &'a mut Vec<u8>,
}

impl Writer<'_> {
    fn u8(&mut self, v: u8) {
        self.out.push(v);
    }

    fn u16(&mut self, v: u16) {
        self.out.extend(v.to_le_bytes());
    }

    fn u32(&mut self, v: u32) {
        self.out.extend(v.to_le_bytes());
    }

    fn i32(&mut self, v: i32) {
        self.out.extend(v.to_le_bytes());
    }

    fn f64(&mut self, v: f64) {
        self.out.extend(v.to_le_bytes());
    }

    fn bytes(&mut self, v: &[u8]) {
        self.u32(v.len() as u32);
        self.out.extend(v);
    }

    fn string(&mut self, v: &str) {
        self.bytes(v.as_bytes());
    }

    fn vector(&mut self, v: &Vector) {
        [v.x, v.y, v.z].into_iter().for_each(|n| self.f64(n));
    }

    fn rotator(&mut self, v: &Rotator) {
        [v.pitch, v.yaw, v.roll].into_iter().for_each(|n| self.f64(n.into()));
    }

    fn optional_vector(&mut self, v: &Option<Vector>) {
        self.u8(v.is_some().into());
        v.iter().for_each(|v| self.vector(v));
    }

    fn stats(&mut self, stats: &fortnite_replay::net::Stats) {
        let fortnite_replay::net::Stats {
            frames,
            packets,
            bunches,
            updates,
            properties,
            function_calls,
            failed_chunks,
            failed_packets,
            failed_bunches,
            orphaned_bunches,
            unknown_objects,
        } = *stats;
        let numbers = [
            frames,
            packets,
            bunches,
            updates,
            properties,
            function_calls,
            failed_chunks,
            failed_packets,
            failed_bunches,
            orphaned_bunches,
            unknown_objects,
        ];
        numbers.into_iter().for_each(|n| self.f64(n as f64));
    }

    fn event(&mut self, e: &Event) {
        self.u16(e.type_id);
        self.f64(e.time.into());
        self.u32(e.actor);
        self.u32(e.class.unwrap_or(NONE));
        self.u32(e.function.unwrap_or(NONE));
        self.fields(&e.fields);
    }

    fn fields(&mut self, fields: &Fields) {
        self.u32(fields.known.len() as u32);
        for (index, value) in &fields.known {
            self.u16(*index);
            self.value(value);
        }
        self.u32(fields.unknown.len() as u32);
        for (name, bytes) in &fields.unknown {
            self.u32(*name);
            self.bytes(bytes);
        }
    }

    fn value(&mut self, value: &Value) {
        match value {
            Value::Bool(v) => {
                self.u8(0);
                self.u8((*v).into());
            }
            Value::Int(v) => {
                self.u8(1);
                self.f64(*v as f64); // they have 32 bits at most
            }
            Value::Float(v) => {
                self.u8(1);
                self.f64(*v);
            }
            Value::String(v) => {
                self.u8(2);
                self.string(v);
            }
            Value::Text(id) => {
                self.u8(3);
                self.u32(*id);
            }
            Value::Ref(id, name) => {
                self.u8(4);
                self.u32(*id);
                self.u32(name.unwrap_or(NONE));
            }
            Value::Vector(v) => {
                self.u8(5);
                self.vector(v);
            }
            Value::Rotator(v) => {
                self.u8(6);
                self.rotator(v);
            }
            Value::Movement(m) => {
                self.u8(7);
                self.vector(&m.location);
                self.rotator(&m.rotation);
                self.vector(&m.velocity);
                self.optional_vector(&m.angular_velocity);
                self.optional_vector(&m.acceleration);
            }
            Value::Texts(ids) => {
                self.u8(8);
                self.u32(ids.len() as u32);
                ids.iter().for_each(|id| self.u32(*id));
            }
            Value::Items(index, items) => {
                self.u8(9);
                self.u16(*index);
                self.u32(items.len() as u32);
                for item in items {
                    self.i32(item.id);
                    self.fields(&item.fields);
                }
            }
            Value::Ids(ids) => {
                self.u8(10);
                self.u32(ids.len() as u32);
                ids.iter().for_each(|id| self.i32(*id));
            }
            Value::Bytes(bytes) => {
                self.u8(11);
                self.bytes(bytes);
            }
        }
    }
}

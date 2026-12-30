//! The recorded network stream: frames, packets, bunches, actors and properties.
//!
//! A replay is a recording of what the server sent to a client. [`Replay::play`]
//! runs through that recording and reports what happened to a [`Visitor`].

mod exports;
mod value;

use std::collections::HashMap;
use std::ops::Range;

pub use exports::{ExportField, ExportGroup, Exports};
pub use value::{ArrayElement, ArrayItem, NetId, RepMovement, RotatorQuantization, read_fast_array};

use crate::container::{ChunkKind, Replay};
use crate::error::{Error, Result};
use crate::reader::BitReader;
use crate::types::{Rotator, Vector};
use crate::version::{engine, header_flags, network};
use exports::GroupId;

const MAX_PACKET_BYTES: usize = 2048;
const MAX_BUNCH_BITS: u32 = MAX_PACKET_BYTES as u32 * 8;
const OLD_MAX_CHANNELS: u32 = 10240;

/// A replicated object in the world.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Actor {
    /// Network id, unique within a replay. Property values refer to actors by it.
    pub net_guid: u32,
    /// Network id of the template the actor was spawned from. Zero for actors that are part of the map.
    pub archetype: u32,
    /// Where it was when it appeared, if that was sent.
    pub location: Option<Vector>,
    /// How it was rotated when it appeared, if that was sent.
    pub rotation: Option<Rotator>,
}

/// Why an actor channel was closed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub enum CloseReason {
    /// The actor no longer exists.
    Destroyed,
    /// The actor still exists but will not change for a while.
    Dormancy,
    /// The level that the actor is in was unloaded.
    LevelUnloaded,
    /// The actor still exists but is too far away to matter.
    Relevancy,
    /// The server stopped replicating the actor. Clients go on with it on their own.
    TearOff,
    /// Any other reason, with the number from the file.
    Unknown(u8),
}

/// State shared by all visitor callbacks.
#[derive(Debug)]
pub struct Context<'a> {
    /// Seconds since the start of the recording.
    pub time: f32,
    /// Names of objects and fields that were registered so far.
    pub exports: &'a Exports,
}

/// One property in an [`Update`].
#[derive(Debug, Clone)]
pub struct Property<'a> {
    /// Number of the field in its [`ExportGroup`].
    pub handle: u32,
    /// Name of the field, such as `TeamIndex`.
    pub name: &'a str,
    /// The undecoded value. The replay does not say what type it has; use the
    /// reader method that fits.
    pub value: BitReader<'a>,
}

/// New property values for an object, or the arguments of a function call.
#[derive(Debug)]
pub struct Update<'a> {
    /// The actor that the object belongs to.
    pub actor: &'a Actor,
    /// The updated object: the actor's archetype (or the actor itself), or the class of one of its components.
    pub object: u32,
    /// The class of the object, or the called function.
    pub group: &'a ExportGroup,
    data: BitReader<'a>,
    entries: &'a [PropertyEntry],
}

#[derive(Debug, Clone)]
struct PropertyEntry {
    handle: u32,
    bits: Range<usize>,
}

impl<'a> Update<'a> {
    /// The properties whose names are known, in stream order.
    pub fn properties(&self) -> impl Iterator<Item = Property<'a>> + use<'a> {
        let (group, data) = (self.group, self.data.clone());
        self.entries.iter().filter_map(move |e| {
            let field = group.field(e.handle)?;
            Some(Property { handle: e.handle, name: &field.name, value: data.at(e.bits.clone()) })
        })
    }

    /// The value of the property with this name, if it was sent.
    pub fn property(&self, name: &str) -> Option<BitReader<'a>> {
        self.properties().find(|p| p.name == name).map(|p| p.value)
    }
}

/// A property with its own serialisation format, such as an inventory.
#[derive(Debug)]
pub struct CustomProperty<'a> {
    /// The actor that has the property.
    pub actor: &'a Actor,
    /// The object with the property, like [`Update::object`].
    pub object: u32,
    /// Group of the class that has the property.
    pub group: &'a ExportGroup,
    /// Name of the property.
    pub name: &'a str,
    /// The undecoded value. Many of these are arrays readable with [`read_fast_array`].
    pub value: BitReader<'a>,
}

/// Receives the contents of the network stream. All methods default to doing nothing.
#[allow(unused_variables)]
pub trait Visitor {
    /// A frame begins. Everything until the next call happened at this time.
    fn frame(&mut self, cx: &Context) {}
    /// An actor appeared, either because it was created or because it became relevant for the recording player.
    fn actor_opened(&mut self, cx: &Context, actor: &Actor) {}
    /// There are no more updates for the actor, at least for now.
    fn actor_closed(&mut self, cx: &Context, actor: &Actor, reason: CloseReason) {}
    /// Properties of an actor or one of its components changed.
    fn update(&mut self, cx: &Context, update: &Update) {}
    /// The server called a function on an actor. `call.group` describes the function.
    fn function_call(&mut self, cx: &Context, call: &Update) {}
    /// A property with its own serialisation format changed.
    fn custom_property(&mut self, cx: &Context, property: &CustomProperty) {}
    /// Extra data attached to an actor. Fortnite uses it for player names, and
    /// replays before 6.00 for the movement of characters.
    fn external_data(&mut self, cx: &Context, net_guid: u32, data: BitReader) {}
}

impl<V: Visitor + ?Sized> Visitor for &mut V {
    fn frame(&mut self, cx: &Context) {
        (**self).frame(cx);
    }
    fn actor_opened(&mut self, cx: &Context, actor: &Actor) {
        (**self).actor_opened(cx, actor);
    }
    fn actor_closed(&mut self, cx: &Context, actor: &Actor, reason: CloseReason) {
        (**self).actor_closed(cx, actor, reason);
    }
    fn update(&mut self, cx: &Context, update: &Update) {
        (**self).update(cx, update);
    }
    fn function_call(&mut self, cx: &Context, call: &Update) {
        (**self).function_call(cx, call);
    }
    fn custom_property(&mut self, cx: &Context, property: &CustomProperty) {
        (**self).custom_property(cx, property);
    }
    fn external_data(&mut self, cx: &Context, net_guid: u32, data: BitReader) {
        (**self).external_data(cx, net_guid, data);
    }
}

/// Counts of what was processed and what had to be skipped.
///
/// Errors inside of a packet do not abort parsing, since every packet is
/// framed separately. Check these counters to judge how complete the result is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Stats {
    /// Frames of the recording.
    pub frames: u64,
    /// Network packets.
    pub packets: u64,
    /// Bunches, which are the parts of packets that belong to one actor.
    pub bunches: u64,
    /// Updates of objects.
    pub updates: u64,
    /// Properties in all updates and function calls.
    pub properties: u64,
    /// Function calls by the server.
    pub function_calls: u64,
    /// Data chunks that failed to decode or contained an invalid frame.
    pub failed_chunks: u64,
    /// Packets that could not be read to the end.
    pub failed_packets: u64,
    /// Bunches whose content did not parse.
    pub failed_bunches: u64,
    /// Continuations of bunches whose beginning is missing.
    pub orphaned_bunches: u64,
    /// Content blocks of objects without a known export group. Normal for
    /// classes that never sent an export.
    pub unknown_objects: u64,
}

#[derive(Debug, Default)]
struct Channel {
    actor: Option<Actor>,
    partial: Option<Partial>,
}

#[derive(Debug)]
struct Partial {
    data: Vec<u8>,
    bits: usize,
    sequence: u32,
    reliable: bool,
    open: bool,
    must_be_mapped: bool,
}

struct Bunch {
    open: bool,
    close: Option<CloseReason>,
    must_be_mapped: bool,
}

impl<'a> Replay<'a> {
    /// Runs through the whole network stream.
    pub fn play(&self, visitor: &mut impl Visitor) -> Stats {
        let mut player = self.player(visitor);
        for chunk in self.data_chunks() {
            let result = chunk.and_then(|c| self.decode_data(c.payload)).and_then(|data| player.chunk(&data));
            if result.is_err() {
                player.stats.failed_chunks += 1;
            }
        }
        player.stats
    }

    /// Like [`Replay::play`], but the caller decides when to go on. This allows to stop early,
    /// or to handle what the visitor collected before reading more.
    pub fn into_playback<V: Visitor>(self, visitor: V) -> Playback<'a, V> {
        Playback { player: self.player(visitor), replay: self, next_chunk: 0, data: Vec::new(), position: 0 }
    }

    fn player<V: Visitor>(&self, visitor: V) -> Player<V> {
        Player {
            engine_version: self.header.engine_network_version,
            network_version: self.header.network_version,
            flags: self.header.flags,
            time: 0.0,
            packet_id: 0,
            exports: Exports::default(),
            channels: HashMap::new(),
            reliable_sequence: HashMap::new(),
            entries: Vec::new(),
            stats: Stats::default(),
            visitor,
        }
    }
}

/// A run through the network stream that can be paused. Created by [`Replay::into_playback`].
pub struct Playback<'a, V> {
    replay: Replay<'a>,
    player: Player<V>,
    /// Index into the chunks of all kinds.
    next_chunk: usize,
    /// The current chunk, decompressed.
    data: Vec<u8>,
    /// How many bits of `data` were read.
    position: usize,
}

impl<V: Visitor> Playback<'_, V> {
    /// Reads the next frame. Returns false at the end of the replay.
    pub fn step(&mut self) -> bool {
        while self.position >= self.data.len() * 8 {
            let Some(chunk) = self.replay.chunks().get(self.next_chunk) else { return false };
            self.next_chunk += 1;
            if chunk.kind != ChunkKind::ReplayData {
                continue;
            }
            let chunk = self.replay.read_data_chunk(chunk.data);
            self.position = 0;
            match chunk.and_then(|c| self.replay.decode_data(c.payload)) {
                Ok(data) => self.data = data.into_owned(),
                Err(_) => {
                    self.data.clear();
                    self.player.stats.failed_chunks += 1;
                }
            }
        }
        let end = self.data.len() * 8;
        let mut r = BitReader::new(&self.data, self.player.engine_version).at(self.position..end);
        self.position = match self.player.frame(&mut r) {
            Ok(()) => r.position(),
            Err(_) => {
                self.player.stats.failed_chunks += 1;
                end
            }
        };
        true
    }

    /// The visitor, with what it collected so far.
    pub fn visitor(&self) -> &V {
        &self.player.visitor
    }

    /// The visitor, for example to take out what it collected.
    pub fn visitor_mut(&mut self) -> &mut V {
        &mut self.player.visitor
    }

    /// Counts of what was read so far.
    pub fn stats(&self) -> Stats {
        self.player.stats
    }
}

struct Player<V> {
    engine_version: u32,
    network_version: u32,
    flags: u32,
    time: f32,
    packet_id: u32,
    exports: Exports,
    channels: HashMap<u32, Channel>,
    reliable_sequence: HashMap<u32, u32>,
    /// Scratch buffer for the properties of the current update.
    entries: Vec<PropertyEntry>,
    stats: Stats,
    visitor: V,
}

impl<V: Visitor> Player<V> {
    fn chunk(&mut self, data: &[u8]) -> Result<()> {
        let mut r = BitReader::new(data, self.engine_version);
        while !r.is_empty() {
            self.frame(&mut r)?;
        }
        Ok(())
    }

    fn frame(&mut self, r: &mut BitReader) -> Result<()> {
        if self.network_version >= network::MULTIPLE_LEVELS {
            r.u32()?; // current level index
        }
        self.time = r.f32()?;
        self.stats.frames += 1;
        if self.network_version >= network::LEVEL_STREAMING_FIXES {
            self.exports.read_frame_exports(r)?;
        }
        self.visitor.frame(&Context { time: self.time, exports: &self.exports });

        let streaming_fixes = self.flags & header_flags::HAS_STREAMING_FIXES != 0;
        let levels = r.int_packed()?;
        for _ in 0..levels {
            r.string()?;
            if !streaming_fixes {
                r.string()?;
                r.quat()?;
                r.vector()?;
                r.vector()?;
            }
        }
        if streaming_fixes {
            r.u64()?; // offset for skipping the external data
        }

        loop {
            let bits = r.int_packed()? as usize;
            if bits == 0 {
                break;
            }
            let net_guid = r.int_packed()?;
            let data = BitReader::with_bit_len(r.byte_slice(bits.div_ceil(8))?, bits, self.engine_version);
            self.visitor.external_data(&Context { time: self.time, exports: &self.exports }, net_guid, data);
        }

        if self.flags & header_flags::GAME_SPECIFIC_FRAME_DATA != 0 {
            let len = r.u64()?;
            r.skip_bytes(usize::try_from(len).map_err(|_| Error::Malformed("length overflow"))?)?;
        }

        loop {
            if streaming_fixes {
                r.int_packed()?; // level index
            }
            let len = r.u32()? as usize;
            if len == 0 {
                return Ok(());
            }
            if len > MAX_PACKET_BYTES {
                return Err(Error::Malformed("packet too large"));
            }
            let packet = r.byte_slice(len)?;
            self.stats.packets += 1;
            if self.packet(packet).is_err() {
                self.stats.failed_packets += 1;
            }
        }
    }

    fn packet(&mut self, data: &[u8]) -> Result<()> {
        self.packet_id += 1;
        // The last set bit marks the end of the packet.
        let last = *data.last().ok_or(Error::Malformed("empty packet"))?;
        if last == 0 {
            return Err(Error::Malformed("packet without end marker"));
        }
        let bits = data.len() * 8 - 1 - last.leading_zeros() as usize;
        let mut r = BitReader::with_bit_len(data, bits, self.engine_version);
        while !r.is_empty() {
            self.bunch(&mut r)?;
        }
        Ok(())
    }

    fn bunch(&mut self, r: &mut BitReader) -> Result<()> {
        let version = self.engine_version;
        if version < engine::ACKS_INCLUDED_IN_HEADER {
            r.bit()?;
        }
        let control = r.bit()?;
        let open = control && r.bit()?;
        let closing = control && r.bit()?;
        let close = if !closing {
            None
        } else if version < engine::CHANNEL_CLOSE_REASON {
            Some(if r.bit()? { CloseReason::Dormancy } else { CloseReason::Destroyed })
        } else {
            Some(match r.int_max(15)? {
                0 => CloseReason::Destroyed,
                1 => CloseReason::Dormancy,
                2 => CloseReason::LevelUnloaded,
                3 => CloseReason::Relevancy,
                4 => CloseReason::TearOff,
                other => CloseReason::Unknown(other as u8),
            })
        };
        r.bit()?; // replication paused
        let reliable = r.bit()?;
        let index = if version < engine::MAX_ACTOR_CHANNELS_CUSTOMIZATION {
            r.int_max(OLD_MAX_CHANNELS)?
        } else {
            r.int_packed()?
        };
        let has_exports = r.bit()?;
        let must_be_mapped = r.bit()?;
        let partial = r.bit()?;
        let sequence = if reliable {
            let s = self.reliable_sequence.entry(index).or_default();
            *s += 1;
            *s
        } else {
            self.packet_id
        };
        let partial_initial = partial && r.bit()?;
        if partial && version >= engine::CUSTOM_EXPORTS {
            r.bit()?; // end of custom exports
        }
        let partial_final = partial && r.bit()?;
        if reliable || open {
            // Channel type. Replays only contain actor channels.
            if version < engine::CHANNEL_NAMES {
                r.int_max(8)?;
            } else {
                r.name()?;
            }
        }
        let len = r.int_max(MAX_BUNCH_BITS)? as usize;
        let mut data = r.sub(len)?;
        self.stats.bunches += 1;

        // From here on the position of the next bunch is known, so errors only affect this one.
        if has_exports && self.exports.read_bunch_exports(&mut data).is_err() {
            self.stats.failed_bunches += 1;
            return Ok(());
        }
        if !partial {
            self.finish_bunch(index, data, Bunch { open, close, must_be_mapped });
            return Ok(());
        }

        let channel = self.channels.entry(index).or_default();
        if partial_initial {
            channel.partial = Some(Partial { data: Vec::new(), bits: 0, sequence, reliable, open, must_be_mapped });
        } else {
            let continues = channel.partial.as_ref().is_some_and(|p| {
                p.reliable == reliable && (sequence == p.sequence + 1 || (!reliable && sequence == p.sequence))
            });
            if !continues {
                channel.partial = None;
                self.stats.orphaned_bunches += 1;
                return Ok(());
            }
        }
        let buffer = channel.partial.as_mut().expect("set above");
        buffer.sequence = sequence;
        // Bunches with exports do not carry any data of the partial bunch itself.
        if !has_exports {
            if buffer.bits % 8 != 0 {
                channel.partial = None;
                self.stats.failed_bunches += 1;
                return Ok(());
            }
            buffer.bits += data.remaining_bits();
            buffer.data.append(&mut data.remaining_to_vec()?);
        }
        if partial_final {
            let p = channel.partial.take().expect("set above");
            let data = BitReader::with_bit_len(&p.data, p.bits, version);
            let must_be_mapped = p.must_be_mapped || must_be_mapped;
            self.finish_bunch(index, data, Bunch { open: p.open, close, must_be_mapped });
        }
        Ok(())
    }

    fn finish_bunch(&mut self, index: u32, data: BitReader, bunch: Bunch) {
        if self.actor_bunch(index, data, &bunch).is_err() {
            self.stats.failed_bunches += 1;
        }
        if let Some(reason) = bunch.close {
            let actor = self.channels.remove(&index).and_then(|c| c.actor);
            if let Some(actor) = actor {
                let cx = Context { time: self.time, exports: &self.exports };
                self.visitor.actor_closed(&cx, &actor, reason);
            }
        }
    }

    fn actor_bunch(&mut self, index: u32, mut r: BitReader, bunch: &Bunch) -> Result<()> {
        if bunch.must_be_mapped {
            let count = r.u16()?;
            for _ in 0..count {
                r.int_packed()?;
            }
        }
        // Taken out of the map while in use so that `self` stays available.
        let known = self.channels.get_mut(&index).and_then(|c| c.actor.take());
        let actor = match known {
            Some(actor) => actor,
            None if !bunch.open => {
                self.stats.orphaned_bunches += 1;
                return Ok(());
            }
            None => {
                let actor = self.read_actor(&mut r)?;
                let cx = Context { time: self.time, exports: &self.exports };
                self.visitor.actor_opened(&cx, &actor);
                let class = self.exports.object_name(actor.archetype).map(exports::short_name);
                if class.is_some_and(|c| c.contains("_ReplayPC_")) && !r.is_empty() {
                    r.u8()?; // player controllers send their player index
                    // Replays from 43.11 have another eight zero bytes here, 33.11 did not. The
                    // exact version is unknown, but property data never starts with that many zeros.
                    if self.engine_version > engine::CUSTOM_EXPORTS && r.clone().u64() == Ok(0) {
                        r.u64()?;
                    }
                }
                actor
            }
        };
        let mut result = Ok(());
        while !r.is_empty() && result.is_ok() {
            result = self.content_block(&actor, &mut r);
        }
        self.channels.entry(index).or_default().actor = Some(actor);
        result
    }

    fn read_actor(&mut self, r: &mut BitReader) -> Result<Actor> {
        let net_guid = self.exports.read_object(r, false)?;
        let mut actor = Actor { net_guid, archetype: 0, location: None, rotation: None };
        // Odd ids belong to objects from the map, which exist on the client already.
        let is_dynamic = net_guid > 0 && net_guid & 1 == 0;
        if !is_dynamic || r.is_empty() {
            return Ok(actor);
        }
        actor.archetype = self.exports.read_object(r, false)?;
        if self.engine_version >= engine::NEW_ACTOR_OVERRIDE_LEVEL {
            self.exports.read_object(r, false)?;
        }
        actor.location = read_spawn_vector(r)?;
        if r.bit()? {
            actor.rotation = Some(r.rotator_short()?);
        }
        read_spawn_vector(r)?; // scale
        read_spawn_vector(r)?; // velocity
        Ok(actor)
    }

    /// Reads updates and calls for the actor or one of its components.
    fn content_block(&mut self, actor: &Actor, r: &mut BitReader) -> Result<()> {
        let has_properties = r.bit()?;
        let is_actor = r.bit()?;
        let object = if is_actor {
            if actor.archetype != 0 { actor.archetype } else { actor.net_guid }
        } else {
            match self.read_component(r)? {
                Some(object) => object,
                None => return Ok(()), // deleted
            }
        };
        let len = r.int_packed()? as usize;
        let mut data = r.sub(len)?;
        if data.is_empty() {
            return Ok(());
        }
        let Some(group) = self.exports.group_for_object(object) else {
            self.stats.unknown_objects += 1;
            return Ok(());
        };
        if has_properties {
            self.properties(actor, object, group, &mut data, false)?;
        }
        if data.is_empty() {
            return Ok(());
        }
        let Some(cache) = self.exports.class_net_cache(group, self.engine_version) else {
            self.stats.unknown_objects += 1;
            return Ok(());
        };
        while !data.is_empty() {
            let field_count = self.exports.by_id(cache).fields.len().max(2) as u32;
            let handle = data.int_max(field_count)?;
            let len = data.int_packed()? as usize;
            let mut value = data.sub(len)?;
            let Some(field) = self.exports.by_id(cache).field(handle) else { continue };
            if let Some(function) = self.exports.function(group, &field.name) {
                self.properties(actor, object, function, &mut value, true)?;
            } else {
                let property =
                    CustomProperty { actor, object, group: self.exports.by_id(group), name: &field.name, value };
                let cx = Context { time: self.time, exports: &self.exports };
                self.visitor.custom_property(&cx, &property);
            }
        }
        Ok(())
    }

    /// Reads which component a content block is for. Returns `None` if it was deleted.
    fn read_component(&mut self, r: &mut BitReader) -> Result<Option<u32>> {
        let object = self.exports.read_object(r, false)?;
        if r.bit()? {
            return Ok(Some(object)); // part of the actor's class, no need to describe it
        }
        if self.engine_version >= engine::SUBOBJECT_DESTROY_FLAG && r.bit()? {
            r.u8()?;
            return Ok(None);
        }
        let class = self.exports.read_object(r, false)?;
        if class == 0 {
            return Ok(None);
        }
        if self.engine_version >= engine::SUBOBJECT_OUTER_CHAIN && !r.is_empty() && !r.bit()? {
            self.exports.read_object(r, false)?;
        }
        Ok(Some(class))
    }

    fn properties(
        &mut self,
        actor: &Actor,
        object: u32,
        group: GroupId,
        r: &mut BitReader,
        is_call: bool,
    ) -> Result<()> {
        self.entries.clear();
        if r.is_empty() {
            // Function without arguments.
        } else {
            r.bit()?; // checksums enabled
            read_property_entries(r, &mut self.entries)?;
        }
        self.stats.properties += self.entries.len() as u64;
        let update =
            Update { actor, object, group: self.exports.by_id(group), data: r.clone(), entries: &self.entries };
        let cx = Context { time: self.time, exports: &self.exports };
        if is_call {
            self.stats.function_calls += 1;
            self.visitor.function_call(&cx, &update);
        } else {
            self.stats.updates += 1;
            self.visitor.update(&cx, &update);
        }
        Ok(())
    }
}

/// Reads `(handle, length, value)` triples up to the terminating zero.
fn read_property_entries(r: &mut BitReader, entries: &mut Vec<PropertyEntry>) -> Result<()> {
    loop {
        let handle = r.int_packed()?;
        if handle == 0 {
            return Ok(());
        }
        // Handles past the end of the group occur if the field gets registered
        // later. The value has an explicit length, so it can be skipped safely.
        let handle = handle - 1;
        let len = r.int_packed()? as usize;
        let value = r.sub(len)?;
        entries.push(PropertyEntry { handle, bits: value.position()..value.position() + len });
    }
}

fn read_spawn_vector(r: &mut BitReader) -> Result<Option<Vector>> {
    if !r.bit()? {
        return Ok(None);
    }
    let quantized = r.engine_version() < engine::OPTIONALLY_QUANTIZE_SPAWN_INFO || r.bit()?;
    Ok(Some(if quantized { r.packed_vector(10, 24)? } else { r.vector()? }))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tries every value reader on everything.
    struct ReadAll;

    impl Visitor for ReadAll {
        fn update(&mut self, cx: &Context, update: &Update) {
            for p in update.properties() {
                let _ = p.value.clone().string();
                let _ = p.value.clone().name();
                let _ = p.value.clone().net_id();
                let _ = p.value.clone().enum_value();
                let _ = p.value.clone().packed_vector(100, 30);
                let _ = p.value.clone().gameplay_tags(cx.exports);
                let _ = p.value.clone().dynamic_array(update.group);
                for rotation in [RotatorQuantization::Byte, RotatorQuantization::Short] {
                    let _ = p.value.clone().rep_movement(100, rotation, 1);
                }
            }
        }

        fn function_call(&mut self, cx: &Context, call: &Update) {
            self.update(cx, call);
        }

        fn custom_property(&mut self, _: &Context, p: &CustomProperty) {
            let _ = read_fast_array(p.value.clone(), p.group);
        }
    }

    /// Damages the network stream after decompression. Damaging the file itself
    /// would mostly be caught by the decompressor.
    #[test]
    fn damaged_streams_do_not_panic() {
        let samples = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/replays").to_owned();
        let dir = std::env::var("FORTNITE_REPLAYS").unwrap_or(samples);
        let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
        let mut random = |max: usize| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed as usize % max
        };
        let files = std::fs::read_dir(dir).unwrap().map(|f| f.unwrap().path());
        let files: Vec<_> = files.filter(|p| p.extension().is_some_and(|e| e == "replay")).collect();
        assert!(!files.is_empty(), "the sample replays are missing, run tests/replays/download.py");
        for path in files {
            let bytes = std::fs::read(path).unwrap();
            let replay = Replay::parse(&bytes).unwrap();
            let mut visitor = ReadAll;
            let mut player = replay.player(&mut visitor);
            for chunk in replay.data_chunks().take(3) {
                let mut data = replay.decode_data(chunk.unwrap().payload).unwrap().into_owned();
                for _ in 0..data.len() / 1500 {
                    let i = random(data.len());
                    data[i] = random(256) as u8;
                }
                // Continue after invalid frames, to get further into the data.
                let _ = player.chunk(&data);
                for _ in 0..20 {
                    let _ = player.chunk(&data[random(data.len())..]);
                }
                // Most frames break early, so also go through the packets on their own.
                for packet in data.chunks(700) {
                    let _ = player.packet(packet);
                }
            }
        }
    }
}

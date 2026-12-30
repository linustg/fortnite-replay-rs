//! Reads single values.

use fortnite_replay::net::{Exports, RotatorQuantization};
use fortnite_replay::{BitReader, Result};

use crate::schema::Kind;
use crate::{Movement, Texts, Value};

/// Reads a value. `None` if it does not have the expected type, which shows by the number of bits.
pub(crate) fn value(mut r: BitReader, kind: Kind, exports: &Exports, texts: &mut Texts) -> Option<Value> {
    let start = r.clone();
    let value = match kind {
        Kind::Bool => Value::Bool(r.bit().ok()?),
        Kind::Int => Value::Int(r.i32().ok()?.into()),
        Kind::Uint if r.is_empty() => return None,
        Kind::Uint => Value::Int(r.enum_value().ok()?.into()),
        Kind::Float if r.remaining_bits() == 64 => Value::Float(r.f64().ok()?),
        Kind::Float => Value::Float(r.f32().ok()?.into()),
        Kind::String => Value::String(r.string().ok()?),
        Kind::Name => Value::Text(texts.id(&r.name().ok()?)),
        Kind::Ref => reference(r.int_packed().ok()?, exports, texts),
        Kind::NetId => Value::String(r.net_id().ok()?.map(|id| id.0).unwrap_or_default()),
        Kind::Vector => Value::Vector(r.vector().ok()?),
        Kind::PackedVector(scale) => Value::Vector(packed_vector(&mut r, scale).ok()?),
        Kind::Rotator => Value::Rotator(r.rotator_short().ok()?),
        Kind::Movement(scale) => return movement(&start, scale),
        Kind::Tag => tag(&mut r, exports, texts)?,
        Kind::Tags => Value::Texts(r.gameplay_tags(exports).ok()?.iter().map(|t| texts.id(t)).collect()),
        Kind::Items(_) | Kind::Removed | Kind::BuiltIn => return None,
    };
    r.is_empty().then_some(value)
}

fn packed_vector(r: &mut BitReader, scale: u32) -> Result<fortnite_replay::Vector> {
    let max_bits = match scale {
        100 => 30,
        10 => 27,
        _ => 24,
    };
    r.packed_vector(scale, max_bits)
}

pub(crate) fn reference(id: u32, exports: &Exports, texts: &mut Texts) -> Value {
    Value::Ref(id, exports.object_name(id).map(|name| texts.id(name)))
}

/// The precision of the rotation depends on the class. The right one uses all bits.
fn movement(start: &BitReader, scale: u32) -> Option<Value> {
    [RotatorQuantization::Byte, RotatorQuantization::Short].into_iter().find_map(|rotation| {
        let mut r = start.clone();
        let m = r.rep_movement(scale, rotation, 1).ok().filter(|_| r.is_empty())?;
        Some(Value::Movement(Box::new(Movement {
            location: m.location,
            rotation: m.rotation,
            velocity: m.linear_velocity,
            angular_velocity: m.angular_velocity,
            acceleration: m.acceleration,
        })))
    })
}

/// A single gameplay tag. The index has the same format as in a list of tags.
fn tag(r: &mut BitReader, exports: &Exports, texts: &mut Texts) -> Option<Value> {
    let mut dynamic = false;
    if r.engine_version() >= fortnite_replay::version::engine::CUSTOM_EXPORTS && !r.bit().ok()? {
        dynamic = r.bit().ok()?;
        if !dynamic {
            return Some(Value::Text(texts.id("")));
        }
    }
    let index = r.int_packed().ok()?;
    if dynamic && index > 0 {
        r.bit().ok()?;
    }
    // An index without a name would be lost, so it rather counts as unknown.
    exports.gameplay_tag(index).map(|tag| Value::Text(texts.id(tag)))
}

/// All bits. The unused ones of the last byte are zero.
pub(crate) fn bytes(mut r: BitReader) -> Vec<u8> {
    r.remaining_to_vec().unwrap_or_default()
}

//! Decoders for property values that need more than a single primitive read.

use super::{ExportGroup, Exports, Property, PropertyEntry, read_property_entries};
use crate::error::{Error, Result};
use crate::reader::BitReader;
use crate::types::{Rotator, Vector};
use crate::version::engine;

/// Position and velocity of an actor (`FRepMovement`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct RepMovement {
    /// Position in the world.
    pub location: Vector,
    /// Rotation of the actor.
    pub rotation: Rotator,
    /// Centimetres per second.
    pub linear_velocity: Vector,
    /// Speed of the rotation. Only sent for actors with physics.
    pub angular_velocity: Option<Vector>,
    /// Acceleration. Only sent in newer versions, and not always.
    pub acceleration: Option<Vector>,
}

/// How precise the angles in a [`RepMovement`] are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RotatorQuantization {
    /// 8 bits per angle.
    Byte,
    /// 16 bits per angle.
    Short,
}

/// An online account or platform id (`FUniqueNetIdRepl`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct NetId(pub String);

/// A changed element of a dynamic array.
#[derive(Debug, Clone)]
pub struct ArrayElement<'a> {
    /// Position in the array, starting at 0.
    pub index: u32,
    /// The fields of the element that changed.
    pub properties: Vec<Property<'a>>,
}

/// An element of a replicated array.
#[derive(Debug)]
pub enum ArrayItem<'a> {
    /// The element is gone.
    Removed {
        /// Id of the element, which stays the same while it exists.
        id: i32,
    },
    /// The element is new, or some of its fields changed.
    Changed {
        /// Id of the element, which stays the same while it exists.
        id: i32,
        /// The fields that were sent.
        properties: Vec<Property<'a>>,
    },
}

impl<'a> BitReader<'a> {
    /// Reads a `ReplicatedMovement` property. Location, rotation and velocity
    /// precision depend on the class; for player pawns the location scale is 100.
    pub fn rep_movement(
        &mut self,
        location_scale: u32,
        rotation: RotatorQuantization,
        velocity_scale: u32,
    ) -> Result<RepMovement> {
        fn quantized(r: &mut BitReader, scale: u32) -> Result<Vector> {
            r.packed_vector(
                scale,
                match scale {
                    100 => 30,
                    10 => 27,
                    _ => 24,
                },
            )
        }
        let v = self.engine_version();
        self.bit()?; // physics asleep
        let physics = self.bit()?;
        let (mut server_frame, mut server_handle) = (false, false);
        if v >= engine::REPMOVE_SERVERFRAME_AND_HANDLE && v != engine::V21_AND_VIEWPITCH_ONLY {
            server_frame = self.bit()?;
            server_handle = self.bit()?;
        }
        let location = quantized(self, location_scale)?;
        let rotation = match rotation {
            RotatorQuantization::Byte => self.rotator_byte()?,
            RotatorQuantization::Short => self.rotator_short()?,
        };
        let linear_velocity = quantized(self, velocity_scale)?;
        let angular_velocity = if physics { Some(quantized(self, velocity_scale)?) } else { None };
        if server_frame {
            self.int_packed()?;
        }
        if server_handle {
            self.int_packed()?;
        }
        let acceleration = if v >= engine::REPMOVE_OPTIONAL_ACCELERATION && self.bit()? {
            Some(quantized(self, velocity_scale)?)
        } else {
            None
        };
        Ok(RepMovement { location, rotation, linear_velocity, angular_velocity, acceleration })
    }

    /// Reads an online id. `None` if it is unset.
    pub fn net_id(&mut self) -> Result<Option<NetId>> {
        let flags = self.u8()?;
        let (encoded, empty, kind) = (flags & 1 != 0, flags & 2 != 0, flags >> 3);
        if (encoded && empty) || kind == 0 {
            return Ok(None);
        }
        if kind == 31 && self.string()? == "None" {
            return Ok(None);
        }
        if encoded {
            let len = self.u8()? as usize;
            return Ok(Some(NetId(crate::hex(&self.bytes(len)?))));
        }
        Ok(Some(NetId(self.string()?)))
    }

    /// Reads all remaining bits as an enum value. Enums are sent with just
    /// enough bits for their largest value.
    pub fn enum_value(&mut self) -> Result<u32> {
        let bits = self.remaining_bits();
        if bits > 32 {
            return Err(Error::Malformed("enum value too wide"));
        }
        Ok(self.bits(bits as u32)? as u32)
    }

    /// Reads a set of gameplay tags and resolves their names. Unknown ones are skipped.
    pub fn gameplay_tags(&mut self, exports: &Exports) -> Result<Vec<String>> {
        if self.bit()? {
            return Ok(Vec::new()); // explicitly empty
        }
        let count = self.bits(7)?;
        let mut tags = Vec::new();
        for _ in 0..count {
            let mut dynamic = false;
            if self.engine_version() >= engine::CUSTOM_EXPORTS && !self.bit()? {
                dynamic = self.bit()?;
                if !dynamic {
                    continue;
                }
            }
            let index = self.int_packed()?;
            if dynamic && index > 0 {
                self.bit()?; // assigned by the server
            }
            tags.extend(exports.gameplay_tag(index).map(str::to_owned));
        }
        Ok(tags)
    }

    /// Reads a dynamic array of structs or plain values (`TArray` in a class).
    /// Returns the new array length and the changed elements. `group` is the one that has the array.
    pub fn dynamic_array(&mut self, group: &'a ExportGroup) -> Result<(u32, Vec<ArrayElement<'a>>)> {
        let len = self.int_packed()?;
        let mut items = Vec::new();
        while !self.is_empty() {
            let index = self.int_packed()?;
            if index == 0 {
                break;
            }
            items.push(ArrayElement { index: index - 1, properties: read_properties(self, group)? });
        }
        Ok((len, items))
    }
}

fn read_properties<'a>(r: &mut BitReader<'a>, group: &'a ExportGroup) -> Result<Vec<Property<'a>>> {
    let mut entries: Vec<PropertyEntry> = Vec::new();
    read_property_entries(r, &mut entries)?;
    Ok(entries
        .into_iter()
        .filter_map(|e| {
            let name = &*group.field(e.handle)?.name;
            Some(Property { handle: e.handle, name, value: r.at(e.bits) })
        })
        .collect())
}

/// Reads a [`CustomProperty`](super::CustomProperty) that is a fast array.
///
/// `group` describes the elements, for example `/Script/FortniteGame.FortInventory`.
pub fn read_fast_array<'a>(mut r: BitReader<'a>, group: &'a ExportGroup) -> Result<Vec<ArrayItem<'a>>> {
    // Items written as delta structs lack the checksum bit that otherwise precedes the properties.
    let delta_structs = r.engine_version() >= engine::FAST_ARRAY_DELTA_STRUCT && r.bit()?;
    r.skip_bits(64)?; // replication keys
    let (removed, changed) = (r.u32()?, r.u32()?);
    let mut items = Vec::new();
    for _ in 0..removed {
        items.push(ArrayItem::Removed { id: r.i32()? });
    }
    for _ in 0..changed {
        let id = r.i32()?;
        if !delta_structs {
            r.bit()?;
        }
        items.push(ArrayItem::Changed { id, properties: read_properties(&mut r, group)? });
    }
    Ok(items)
}

//! Names that the server registers for objects and properties while it is running.

use std::collections::HashMap;
use std::sync::Arc;

use crate::error::{Error, Result};
use crate::reader::BitReader;
use crate::version::engine;

/// Refuse groups with more fields than this. Real ones have at most a few tens
/// of thousands (gameplay tags).
const MAX_FIELDS: usize = 1 << 20;

/// A property or function of a replicated class.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportField {
    /// Name of the property or function.
    pub name: Arc<str>,
    /// Hash over the type of the field. Changes when the field's type changes.
    pub compatible_checksum: u32,
}

/// The replicated fields of a class, function or struct.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportGroup {
    /// Path such as `/Script/FortniteGame.FortPlayerStateAthena`.
    pub path: Arc<str>,
    pub(crate) fields: Vec<Option<ExportField>>,
}

impl ExportGroup {
    /// The field with this handle, if it is registered.
    pub fn field(&self, handle: u32) -> Option<&ExportField> {
        self.fields.get(handle as usize)?.as_ref()
    }

    /// Fields that have been registered so far, with their handles.
    pub fn fields(&self) -> impl Iterator<Item = (u32, &ExportField)> {
        self.fields.iter().enumerate().filter_map(|(i, f)| Some((i as u32, f.as_ref()?)))
    }

    /// Last component of the path, such as `FortPlayerStateAthena`.
    pub fn short_name(&self) -> &str {
        short_name(&self.path)
    }
}

/// Everything after the last dot, without the prefix for class default objects.
pub(crate) fn short_name(path: &str) -> &str {
    let name = path.rsplit(['.', '/']).next().unwrap_or(path);
    name.strip_prefix("Default__").unwrap_or(name)
}

/// Removes the numeric suffix of an object name: `Chest_C_12` becomes `Chest_C`.
fn strip_instance_suffix(name: &str) -> &str {
    name.trim_end_matches(|c: char| c.is_ascii_digit() || c == '_')
}

#[derive(Debug, Clone)]
struct GuidEntry {
    path: Arc<str>,
    outer: u32,
}

pub(crate) type GroupId = usize;

/// Maps network ids to object paths, and paths to [`ExportGroup`]s.
#[derive(Debug, Default)]
pub struct Exports {
    guids: HashMap<u32, GuidEntry>,
    groups: Vec<ExportGroup>,
    by_path: HashMap<Arc<str>, GroupId>,
    by_short_name: HashMap<Arc<str>, GroupId>,
    by_index: HashMap<u32, GroupId>,
    /// Lookup results per object. The number is the group count at the time of a
    /// failed lookup, after which it is worth trying again.
    resolved: HashMap<u32, Result<GroupId, usize>>,
}

impl Exports {
    /// Name of the object with the given network id, without its outer objects.
    pub fn object_name(&self, net_guid: u32) -> Option<&str> {
        self.guids.get(&net_guid).map(|e| &*e.path)
    }

    /// Path of an object including its outer objects, such as
    /// `/Game/Athena/PlayerPawn_Athena.Default__PlayerPawn_Athena_C`.
    pub fn object_path(&self, net_guid: u32) -> Option<String> {
        let mut entry = self.guids.get(&net_guid)?;
        let mut parts = vec![&*entry.path];
        while let Some(outer) = self.guids.get(&entry.outer) {
            parts.push(&outer.path);
            entry = outer;
            if parts.len() > 16 {
                break;
            }
        }
        parts.reverse();
        Some(parts.join("."))
    }

    /// The group with this path.
    pub fn group(&self, path: &str) -> Option<&ExportGroup> {
        self.group_id(path).map(|id| &self.groups[id])
    }

    /// All groups that were registered so far.
    pub fn groups(&self) -> impl Iterator<Item = &ExportGroup> {
        self.groups.iter()
    }

    /// Resolves the index of a gameplay tag to its name.
    pub fn gameplay_tag(&self, index: u32) -> Option<&str> {
        ["NetworkGameplayTagNodeIndex", "NetworkGameplayTagDynamicIndex"]
            .iter()
            .find_map(|g| Some(&*self.group(g)?.field(index)?.name))
    }

    pub(crate) fn by_id(&self, id: GroupId) -> &ExportGroup {
        &self.groups[id]
    }

    pub(crate) fn group_id(&self, path: &str) -> Option<GroupId> {
        self.by_path.get(path).copied()
    }

    /// Group describing the functions and special properties of a class.
    pub(crate) fn class_net_cache(&self, class: GroupId, engine_version: u32) -> Option<GroupId> {
        let class = &self.groups[class];
        let base = if engine_version >= engine::CLASSNETCACHE_FULLNAME { &*class.path } else { class.short_name() };
        self.group_id(&format!("{base}_ClassNetCache"))
    }

    /// Finds the group of a function, which may be declared in a base class of `class`.
    pub(crate) fn function(&self, class: GroupId, name: &str) -> Option<GroupId> {
        self.group_id(&format!("{}:{name}", self.groups[class].path))
            .or_else(|| self.by_short_name.get(&*format!(":{name}")).copied())
    }

    /// Finds the group for an object from the name of its class, archetype or instance.
    pub(crate) fn group_for_object(&mut self, net_guid: u32) -> Option<GroupId> {
        match self.resolved.get(&net_guid) {
            Some(Ok(id)) => return Some(*id),
            Some(Err(count)) if *count == self.groups.len() => return None,
            _ => {}
        }
        let entry = self.guids.get(&net_guid)?;
        let name = short_name(&entry.path);
        let stripped = strip_instance_suffix(name);
        let found = self
            .by_path
            .get(&entry.path)
            .or_else(|| self.by_short_name.get(name))
            .or_else(|| self.by_short_name.get(stripped))
            .copied()
            .or_else(|| self.longest_prefix(name));
        self.resolved.insert(net_guid, found.ok_or(self.groups.len()));
        found
    }

    /// Placed actors are named after their class plus arbitrary suffixes, and
    /// blueprint classes have an extra `_C`. Find the closest class name.
    fn longest_prefix(&self, name: &str) -> Option<GroupId> {
        self.by_short_name
            .iter()
            .filter(|(n, _)| {
                let class = n.strip_suffix("_C").unwrap_or(n);
                let digit = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
                // `Wall_237` is not necessarily an instance of `Wall_23`.
                name.strip_prefix(class).is_some_and(|rest| {
                    class.len() >= 6 && !(digit(class.chars().last()) && digit(rest.chars().next()))
                })
            })
            .max_by_key(|(n, _)| n.len())
            .map(|(_, id)| *id)
    }

    fn add_group(&mut self, path: String, index: u32, len: usize) -> Result<GroupId> {
        if len > MAX_FIELDS {
            return Err(Error::Malformed("export group too large"));
        }
        let id = match self.by_path.get(&*path) {
            Some(&id) => id,
            None => {
                let id = self.groups.len();
                let path: Arc<str> = path.into();
                self.by_path.insert(path.clone(), id);
                if let Some((_, function)) = path.rsplit_once(':') {
                    self.by_short_name.entry(format!(":{function}").into()).or_insert(id);
                } else if !path.ends_with("_ClassNetCache") {
                    self.by_short_name.entry(short_name(&path).into()).or_insert(id);
                }
                self.groups.push(ExportGroup { path, fields: Vec::new() });
                id
            }
        };
        if self.groups[id].fields.len() < len {
            self.groups[id].fields.resize(len, None);
        }
        self.by_index.insert(index, id);
        Ok(id)
    }

    fn set_field(&mut self, group: Option<GroupId>, field: Option<(u32, ExportField)>) {
        if let (Some(group), Some((handle, field))) = (group, field) {
            if let Some(slot) = self.groups[group].fields.get_mut(handle as usize) {
                *slot = Some(field);
            }
        }
    }

    /// Reads the export section at the start of a demo frame.
    pub(crate) fn read_frame_exports(&mut self, r: &mut BitReader) -> Result<()> {
        let count = r.int_packed()?;
        for _ in 0..count {
            let index = r.int_packed()?;
            let group = if r.int_packed()? == 1 {
                let path = r.string()?;
                let len = r.int_packed()? as usize;
                Some(self.add_group(path, index, len)?)
            } else {
                self.by_index.get(&index).copied()
            };
            let field = read_field(r, true)?;
            self.set_field(group, field);
        }
        let count = r.int_packed()?;
        for _ in 0..count {
            let len = r.u32()? as usize;
            let mut entry = r.sub(len.saturating_mul(8))?;
            self.read_object(&mut entry, true)?;
        }
        Ok(())
    }

    /// Reads the exports that older replays embed in bunches.
    pub(crate) fn read_bunch_exports(&mut self, r: &mut BitReader) -> Result<()> {
        if r.bit()? {
            let count = r.u32()?;
            for _ in 0..count {
                let index = r.int_packed()?;
                let group = if r.bit()? {
                    let path = r.string()?;
                    let len = r.u32()? as usize;
                    Some(self.add_group(path, index, len)?)
                } else {
                    self.by_index.get(&index).copied()
                };
                let field = read_field(r, false)?;
                self.set_field(group, field);
            }
            return Ok(());
        }
        let count = r.i32()?;
        if count > 2048 {
            return Err(Error::Malformed("too many network ids in bunch"));
        }
        for _ in 0..count {
            self.read_object(r, true)?;
        }
        Ok(())
    }

    /// Reads an object reference. When `exporting`, or for the special id 1, it
    /// is followed by the object's path, which is remembered.
    pub(crate) fn read_object(&mut self, r: &mut BitReader, exporting: bool) -> Result<u32> {
        self.read_object_at_depth(r, exporting, 0)
    }

    fn read_object_at_depth(&mut self, r: &mut BitReader, exporting: bool, depth: u32) -> Result<u32> {
        if depth > 16 {
            return Err(Error::Malformed("object nesting too deep"));
        }
        let guid = r.int_packed()?;
        if guid == 0 || !(guid == 1 || exporting) {
            return Ok(guid);
        }
        let flags = r.u8()?;
        if flags & 1 != 0 {
            let outer = self.read_object_at_depth(r, true, depth + 1)?;
            let path = r.string()?;
            if flags & 4 != 0 {
                r.u32()?; // checksum
            }
            if exporting {
                let known = self.guids.get(&guid).is_some_and(|e| *e.path == *path);
                if !known {
                    self.resolved.remove(&guid);
                }
                self.guids.insert(guid, GuidEntry { path: path.into(), outer });
            }
        }
        Ok(guid)
    }
}

fn read_field(r: &mut BitReader, aligned: bool) -> Result<Option<(u32, ExportField)>> {
    let exported = if aligned { r.u8()? != 0 } else { r.bit()? };
    if !exported {
        return Ok(None);
    }
    let handle = r.int_packed()?;
    let compatible_checksum = r.u32()?;
    let name = if r.engine_version() < engine::NETEXPORT_SERIALIZE_FIX {
        let name = r.string()?;
        if r.engine_version() < engine::NETEXPORT_SERIALIZATION {
            r.string()?; // type name
        }
        name
    } else if aligned {
        r.name_aligned()?
    } else {
        r.name()?
    };
    Ok(Some((handle, ExportField { name: name.into(), compatible_checksum })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(short_name("/Game/Athena/PlayerPawn_Athena.PlayerPawn_Athena_C"), "PlayerPawn_Athena_C");
        assert_eq!(short_name("Default__PlayerPawn_Athena_C"), "PlayerPawn_Athena_C");
        assert_eq!(strip_instance_suffix("Tiered_Chest_C_12"), "Tiered_Chest_C");
    }
}

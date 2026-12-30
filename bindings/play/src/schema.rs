//! Which types there are, and which one a class belongs to.

use std::sync::LazyLock;

use fortnite_replay::net::ExportGroup;

use crate::generated;

#[derive(Debug)]
pub struct Type {
    pub name: &'static str,
    /// True for functions that the server calls.
    pub is_call: bool,
    pub(crate) matches: &'static [&'static str],
    pub(crate) except: &'static [&'static str],
    pub(crate) marker: &'static [&'static str],
    pub fields: &'static [Field],
}

#[derive(Debug)]
pub struct Field {
    /// As in `schema.toml`.
    pub name: &'static str,
    pub(crate) raw: &'static [&'static str],
    pub(crate) kind: Kind,
}

/// See `schema.toml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Bool,
    Int,
    Uint,
    Float,
    String,
    Name,
    Ref,
    NetId,
    Vector,
    PackedVector(u32),
    Rotator,
    Movement(u32),
    Tag,
    Tags,
    /// With the index of the struct.
    Items(u16),
    Removed,
    /// Only for the built-in types.
    BuiltIn,
}

impl Field {
    pub fn raw_names(&self) -> &'static [&'static str] {
        self.raw
    }
}

impl Kind {
    pub(crate) fn is_array(self) -> bool {
        matches!(self, Self::Items(_) | Self::Removed)
    }
}

const fn built_in(name: &'static str, is_call: bool, fields: &'static [Field]) -> Type {
    Type { name, is_call, matches: &[], except: &[], marker: &[], fields }
}

const fn field(name: &'static str) -> Field {
    Field { name, raw: &[], kind: Kind::BuiltIn }
}

pub(crate) const ACTOR_OPENED: u16 = 0;
pub(crate) const ACTOR_CLOSED: u16 = 1;
pub(crate) const EXTERNAL_DATA: u16 = 2;
pub(crate) const UNKNOWN_OBJECT: u16 = 3;
pub(crate) const UNKNOWN_CALL: u16 = 4;

/// The order is also in `bindings/generate`.
static BUILT_IN: [Type; 5] = [
    built_in("ActorOpened", false, &[field("archetype"), field("location"), field("rotation")]),
    built_in("ActorClosed", false, &[field("reason")]),
    built_in("ExternalData", false, &[field("data")]),
    built_in("UnknownObject", false, &[]),
    built_in("UnknownCall", true, &[]),
];

/// All types. The index is their id.
pub fn types() -> &'static [&'static Type] {
    static TYPES: LazyLock<Vec<&Type>> = LazyLock::new(|| BUILT_IN.iter().chain(generated::TYPES).collect());
    &TYPES
}

/// The types of the elements of arrays.
pub fn struct_types() -> &'static [Type] {
    generated::STRUCTS
}

/// Finds the type for a class or function.
pub(crate) fn find(group: &ExportGroup) -> u16 {
    if let Some((_, function)) = group.path.rsplit_once(':') {
        return find_call(function);
    }
    let has_field = |name: &str| group.fields().any(|(_, f)| *f.name == *name);
    let found = types().iter().position(|t| {
        let fits = |pattern: &&str| glob(pattern, if pattern.contains('/') { &group.path } else { group.short_name() });
        !t.is_call
            && (t.matches.iter().any(fits) || t.marker.iter().any(|m| has_field(m)))
            && !t.except.iter().any(fits)
    });
    found.map_or(UNKNOWN_OBJECT, |i| i as u16)
}

pub(crate) fn find_call(function: &str) -> u16 {
    let found = types().iter().position(|t| t.is_call && t.matches.iter().any(|p| glob(p, function)));
    found.map_or(UNKNOWN_CALL, |i| i as u16)
}

/// `*` in the pattern stands for anything.
fn glob(pattern: &str, text: &str) -> bool {
    let Some((start, mut pattern)) = pattern.split_once('*') else { return pattern == text };
    let Some(mut text) = text.strip_prefix(start) else { return false };
    while let Some((part, rest)) = pattern.split_once('*') {
        let Some(at) = text.find(part) else { return false };
        text = &text[at + part.len()..];
        pattern = rest;
    }
    text.ends_with(pattern)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn globs() {
        for (pattern, text, expected) in [
            ("abc", "abc", true),
            ("abc", "abcd", false),
            ("a*", "abc", true),
            ("*c", "abc", true),
            ("a*c", "abc", true),
            ("a*c", "ac", true),
            ("ab*bc", "abc", false),
            ("*b*", "abc", true),
            ("*x*", "abc", false),
            ("a*b*c", "a1b2c", true),
            ("a*b*c", "a1b2", false),
        ] {
            assert_eq!(glob(pattern, text), expected, "{pattern} {text}");
        }
    }

    /// The first type wins, so a type further down could be out of reach.
    #[test]
    fn every_type_is_reachable() {
        for (i, t) in types().iter().enumerate().filter(|(_, t)| t.is_call) {
            for name in t.matches {
                assert_eq!(find_call(name) as usize, i, "{}", t.name);
            }
        }
        let first = |path: &str| {
            let short = path.rsplit(['.', '/']).next().unwrap();
            let fits = |p: &&str| glob(p, if p.contains('/') { path } else { short });
            types().iter().position(|t| !t.is_call && t.matches.iter().any(fits) && !t.except.iter().any(fits))
        };
        for (i, t) in types().iter().enumerate().filter(|(_, t)| !t.is_call) {
            for name in t.matches {
                assert_eq!(first(&name.replace('*', "_")), Some(i), "{}", t.name);
            }
        }
    }
}

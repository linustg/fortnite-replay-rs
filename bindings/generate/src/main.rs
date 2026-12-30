//! Writes the types for `play` from `bindings/play/schema.toml`. See there.
//!
//! With `--check` it only compares the files, and fails if one of them is not up to date.

use std::collections::HashSet;
use std::fmt::Write;
use std::path::Path;
use std::process::ExitCode;

const HEADER: &str = "Generated from bindings/play/schema.toml by bindings/generate. Do not edit.";

/// Types that the wrappers define by hand. They come first in the table.
const BUILT_IN: [&str; 5] = ["ActorOpened", "ActorClosed", "ExternalData", "UnknownObject", "UnknownCall"];
/// More names that are taken in the wrappers.
const TAKEN: [&str; 5] = ["Update", "ObjectUpdate", "FunctionCall", "AnyUpdate", "UpdateType"];
/// Attributes that all updates have.
const COMMON: [&str; 9] =
    ["time", "actor", "class_name", "function_name", "unknown", "kind", "className", "functionName", "id"];

struct Field {
    name: String,
    kind: String,
    raw: Vec<String>,
    doc: Option<String>,
}

struct Type {
    name: String,
    doc: Option<String>,
    is_call: bool,
    matches: Vec<String>,
    except: Vec<String>,
    marker: Vec<String>,
    fields: Vec<Field>,
}

struct Schema {
    /// With clean names.
    types: Vec<Type>,
    structs: Vec<Type>,
    /// With the names from Fortnite.
    fortnite: Vec<Type>,
}

fn strings(table: &toml::Table, key: &str) -> Vec<String> {
    let list = table.get(key).map(|v| v.as_array().unwrap_or_else(|| panic!("{key} is not an array")));
    list.into_iter().flatten().map(|v| v.as_str().expect("a string").to_owned()).collect()
}

fn parse_field(name: &str, spec: &str) -> Field {
    let (spec, doc) = spec.split_once(" # ").map_or((spec, None), |(s, d)| (s, Some(d.trim().to_owned())));
    let (kind, raw) = spec.trim().split_once(' ').unwrap_or_else(|| panic!("{name}: expected a type and a name"));
    Field { name: name.into(), kind: kind.into(), raw: raw.split('|').map(str::to_owned).collect(), doc }
}

fn parse_types(parent: &toml::Table, key: &str) -> Vec<Type> {
    let list = parent.get(key).and_then(|v| v.as_array()).unwrap_or_else(|| panic!("no [[{key}]]"));
    list.iter().map(|value| parse_type(value.as_table().expect("a table"), key == "call")).collect()
}

fn parse_type(table: &toml::Table, is_call: bool) -> Type {
    let name = table["name"].as_str().expect("a name").to_owned();
    let known = ["name", "doc", "match", "except", "marker", "fields"];
    if let Some(key) = table.keys().find(|k| !known.contains(&k.as_str())) {
        panic!("{name}: unknown key {key}");
    }
    let mut fields = Vec::new();
    for (key, value) in table["fields"].as_table().expect("fields") {
        match value {
            toml::Value::String(spec) => fields.push(parse_field(key, spec)),
            // `type = [names]`, for fields that keep their name.
            toml::Value::Array(names) => fields.extend(names.iter().map(|n| {
                let name = n.as_str().expect("a string").to_owned();
                Field { raw: vec![name.clone()], name, kind: key.clone(), doc: None }
            })),
            _ => panic!("{name}.{key} is neither a string nor an array"),
        }
    }
    Type {
        doc: table.get("doc").map(|d| d.as_str().expect("a string").to_owned()),
        is_call,
        matches: strings(table, "match"),
        except: strings(table, "except"),
        marker: strings(table, "marker"),
        fields,
        name,
    }
}

impl Schema {
    fn parse(text: &str) -> Self {
        let root: toml::Table = text.parse().unwrap_or_else(|e| panic!("schema.toml: {e}"));
        let mut types = parse_types(&root, "object");
        types.extend(parse_types(&root, "call"));
        let fortnite_table = root["fortnite"].as_table().expect("a table");
        let mut fortnite = parse_types(fortnite_table, "object");
        fortnite.extend(parse_types(fortnite_table, "call"));
        let schema = Self { types, structs: parse_types(&root, "struct"), fortnite };
        schema.check();
        schema
    }

    fn check(&self) {
        let mut names: HashSet<&str> = BUILT_IN.into_iter().chain(TAKEN).collect();
        for t in self.types.iter().chain(&self.structs).chain(&self.fortnite) {
            assert!(names.insert(&t.name), "{} is used twice", t.name);
            assert!(is_identifier(&t.name), "{} is not a valid name", t.name);
            let mut fields = HashSet::new();
            for f in &t.fields {
                assert!(fields.insert(&f.name), "{}.{} is used twice", t.name, f.name);
                assert!(!COMMON.contains(&f.name.as_str()), "{}.{} has another meaning", t.name, f.name);
                assert!(is_identifier(&f.name), "{}.{} is not a valid name", t.name, f.name);
                rust_kind(&f.kind, &self.structs);
            }
        }
        for t in self.types.iter().chain(&self.fortnite) {
            assert!(!t.matches.is_empty() || !t.marker.is_empty(), "{} matches nothing", t.name);
        }
    }

    fn struct_index(structs: &[Type], name: &str) -> usize {
        structs.iter().position(|s| s.name == name).unwrap_or_else(|| panic!("no struct {name}"))
    }
}

fn is_identifier(name: &str) -> bool {
    let reserved =
        ["None", "True", "False", "class", "def", "in", "is", "from", "function", "new", "delete", "default"];
    name.starts_with(|c: char| c.is_ascii_alphabetic())
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        && !reserved.contains(&name)
}

fn rust_kind(kind: &str, structs: &[Type]) -> String {
    if let Some(name) = kind.strip_prefix("items:") {
        return format!("Items({})", Schema::struct_index(structs, name));
    }
    let (name, scale) = kind.split_at(kind.find(|c: char| c.is_ascii_digit()).unwrap_or(kind.len()));
    match (name, scale) {
        ("vector", "1" | "10" | "100") => format!("PackedVector({scale})"),
        ("movement", "1" | "10" | "100") => format!("Movement({scale})"),
        ("bool", "") => "Bool".into(),
        ("int", "") => "Int".into(),
        ("uint", "") => "Uint".into(),
        ("float", "") => "Float".into(),
        ("string", "") => "String".into(),
        ("name", "") => "Name".into(),
        ("ref", "") => "Ref".into(),
        ("net_id", "") => "NetId".into(),
        ("vector", "") => "Vector".into(),
        ("rotator", "") => "Rotator".into(),
        ("tag", "") => "Tag".into(),
        ("tags", "") => "Tags".into(),
        ("removed", "") => "Removed".into(),
        _ => panic!("unknown type {kind}"),
    }
}

fn python_type(kind: &str) -> String {
    match kind.trim_end_matches(|c: char| c.is_ascii_digit()) {
        "bool" => "bool".into(),
        "int" | "uint" => "int".into(),
        "float" => "float".into(),
        "string" | "name" | "net_id" | "tag" => "str".into(),
        "ref" => "ObjectRef".into(),
        "vector" => "Vector".into(),
        "rotator" => "Rotator".into(),
        "movement" => "Movement".into(),
        "tags" => "list[str]".into(),
        "removed" => "list[int]".into(),
        other => format!("list[{}]", other.strip_prefix("items:").expect("checked before")),
    }
}

fn typescript_type(kind: &str) -> String {
    match kind.trim_end_matches(|c: char| c.is_ascii_digit()) {
        "bool" => "boolean".into(),
        "int" | "uint" | "float" => "number".into(),
        "string" | "name" | "net_id" | "tag" => "string".into(),
        "ref" => "ObjectRef | null".into(),
        "vector" => "Vector".into(),
        "rotator" => "Rotator".into(),
        "movement" => "Movement".into(),
        "tags" => "string[]".into(),
        "removed" => "number[]".into(),
        other => format!("{}[]", other.strip_prefix("items:").expect("checked before")),
    }
}

fn camel_case(name: &str) -> String {
    let mut parts = name.split('_');
    let first = parts.next().unwrap_or_default().to_owned();
    parts.fold(first, |mut out, part| {
        let (head, tail) = part.split_at(part.len().min(1));
        out.push_str(&head.to_ascii_uppercase());
        out.push_str(tail);
        out
    })
}

fn quoted(list: &[String]) -> String {
    list.iter().map(|s| format!("{s:?}")).collect::<Vec<_>>().join(", ")
}

/// Sorted by name, without duplicates.
fn imports<'a>(names: impl IntoIterator<Item = &'a str>, text: &str) -> String {
    let used = |n: &&str| text.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').any(|word| word == *n);
    let mut names: Vec<_> = names.into_iter().filter(used).collect();
    names.sort_by_key(|n| n.to_ascii_lowercase());
    names.join(", ")
}

fn rust(schema: &Schema) -> String {
    let mut out = format!("// {HEADER}\n\nuse crate::schema::{{Field, Kind, Type}};\n\n");
    let mut list = |name: &str, doc: &str, types: &mut dyn Iterator<Item = &Type>| {
        let _ = writeln!(out, "/// {doc}\n#[rustfmt::skip]\npub static {name}: &[Type] = &[");
        for t in types {
            let _ = writeln!(out, "    Type {{\n        name: {:?},\n        is_call: {},", t.name, t.is_call);
            let _ = writeln!(out, "        matches: &[{}],", quoted(&t.matches));
            let _ = writeln!(out, "        except: &[{}],", quoted(&t.except));
            let _ = writeln!(out, "        marker: &[{}],\n        fields: &[", quoted(&t.marker));
            for f in &t.fields {
                let kind = rust_kind(&f.kind, &schema.structs);
                let raw = quoted(&f.raw);
                let _ = writeln!(out, "            Field {{ name: {:?}, raw: &[{raw}], kind: Kind::{kind} }},", f.name);
            }
            out.push_str("        ],\n    },\n");
        }
        out.push_str("];\n\n");
    };
    list("TYPES", "The types after the built-in ones.", &mut schema.types.iter().chain(&schema.fortnite));
    list("STRUCTS", "Elements of arrays.", &mut schema.structs.iter());
    out.truncate(out.trim_end().len());
    out.push('\n');
    out
}

fn python_class(out: &mut String, t: &Type, base: &str) {
    let _ = writeln!(out, "\n\nclass {}({base}):", t.name);
    if let Some(doc) = &t.doc {
        let _ = writeln!(out, "    \"\"\"{}\"\"\"\n", doc.replace('`', "``"));
    }
    for f in &t.fields {
        let _ = writeln!(out, "    {}: {} | None = None", f.name, python_type(&f.kind));
        if let Some(doc) = &f.doc {
            let _ = writeln!(out, "    \"\"\"{}\"\"\"", doc.replace('`', "``"));
        }
    }
}

fn python_types(types: &[Type], structs: &[Type], doc: &str) -> String {
    let mut classes = String::new();
    for t in structs {
        python_class(&mut classes, t, "ArrayItem");
    }
    for t in types {
        python_class(&mut classes, t, if t.is_call { "FunctionCall" } else { "ObjectUpdate" });
    }
    let play = imports(["ArrayItem", "FunctionCall", "Movement", "ObjectRef", "ObjectUpdate"], &classes);
    let plain = imports(["Rotator", "Vector"], &classes);
    let names: String = structs.iter().chain(types).map(|t| format!("    {:?},\n", t.name)).collect();
    format!(
        "# {HEADER}\n\"\"\"{doc}\"\"\"\n\nfrom __future__ import annotations\n\nfrom ._play import {play}\n\
         from ._types import {plain}\n\n__all__ = [\n{names}]\n{classes}"
    )
}

fn typescript_docs(out: &mut String, doc: Option<&String>, indent: &str) {
    if let Some(doc) = doc {
        let _ = writeln!(out, "{indent}/** {doc} */");
    }
}

fn typescript_types(types: &[Type], structs: &[Type], union: &str) -> String {
    let mut body = String::new();
    for t in structs.iter().chain(types) {
        let is_struct = structs.iter().any(|s| s.name == t.name);
        body.push('\n');
        typescript_docs(&mut body, t.doc.as_ref(), "");
        let base = if t.is_call { "FunctionCallBase" } else { "ObjectUpdateBase" };
        let base = if is_struct { "ArrayItem".into() } else { format!("{base}<{:?}>", t.name) };
        let _ = writeln!(body, "export interface {} extends {base} {{", t.name);
        for f in &t.fields {
            typescript_docs(&mut body, f.doc.as_ref(), "  ");
            let _ = writeln!(body, "  {}?: {};", camel_case_if_clean(t, f), typescript_type(&f.kind));
        }
        body.push_str("}\n");
        if !is_struct {
            let _ = writeln!(body, "export const {0}: UpdateType<{0}>;", t.name);
        }
    }
    let play = ["ArrayItem", "FunctionCallBase", "Movement", "ObjectRef", "ObjectUpdateBase", "UpdateType"];
    let play = imports(play, &body);
    let plain = imports(["Rotator", "Vector"], &body);
    let mut out = format!(
        "// {HEADER}\nimport type {{ {plain} }} from \"./index.js\";\nimport type {{ {play} }} from \"./play.js\";\n{body}"
    );
    let _ = writeln!(out, "\n/** Any type in this file. */\nexport type {union} =");
    for t in types {
        let _ = writeln!(out, "  | {}", t.name);
    }
    out.truncate(out.trim_end().len());
    out.push_str(";\n");
    out
}

/// The names from Fortnite stay as they are.
fn camel_case_if_clean(t: &Type, f: &Field) -> String {
    if t.doc.is_some() { camel_case(&f.name) } else { f.name.clone() }
}

fn javascript(types: &[Type], structs: &[Type], first_id: usize) -> String {
    let fields = |t: &Type| {
        let names: Vec<_> = t.fields.iter().map(|f| camel_case_if_clean(t, f)).collect();
        quoted(&names)
    };
    let helpers = if structs.is_empty() { "defineType" } else { "defineStruct, defineType" };
    let mut out = format!("// {HEADER}\nimport {{ {helpers} }} from \"./types.js\";\n\n");
    for (i, t) in structs.iter().enumerate() {
        let _ = writeln!(out, "defineStruct({i}, [{}]);", fields(t));
    }
    for (i, t) in types.iter().enumerate() {
        let base = if t.is_call { "call" } else { "object" };
        let _ = writeln!(
            out,
            "export const {0} = defineType({1}, {0:?}, {base:?}, [{2}]);",
            t.name,
            first_id + i,
            fields(t)
        );
    }
    out
}

fn main() -> ExitCode {
    let bindings = Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("the folder `bindings`");
    let text = std::fs::read_to_string(bindings.join("play/schema.toml")).expect("schema.toml");
    let schema = Schema::parse(&text);
    let (types, structs, fortnite) = (&schema.types, &schema.structs, &schema.fortnite);
    let first = BUILT_IN.len();
    let files = [
        ("play/src/generated.rs", rust(&schema)),
        (
            "python/python/fortnite_replay/_updates.py",
            python_types(types, structs, "The most useful updates, with clean names."),
        ),
        (
            "python/python/fortnite_replay/classes.py",
            python_types(fortnite, &[], "More types for ``Replay.play``, with the names that Fortnite has for them."),
        ),
        ("js/updates.js", javascript(types, structs, first)),
        ("js/updates.d.ts", typescript_types(types, structs, "CleanUpdate")),
        ("js/classes.js", javascript(fortnite, &[], first + types.len())),
        ("js/classes.d.ts", typescript_types(fortnite, &[], "FortniteUpdate")),
    ];

    let check = std::env::args().any(|a| a == "--check");
    let mut stale = false;
    for (name, content) in files {
        let path = bindings.join(name);
        // Git may have changed the line endings.
        if std::fs::read_to_string(&path).is_ok_and(|old| old.replace("\r\n", "\n") == content) {
            continue;
        }
        if check {
            eprintln!("bindings/{name} is not up to date");
            stale = true;
        } else {
            std::fs::write(&path, content).unwrap_or_else(|e| panic!("{name}: {e}"));
            println!("wrote bindings/{name}");
        }
    }
    if stale {
        eprintln!("run: cargo run --manifest-path bindings/generate/Cargo.toml");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

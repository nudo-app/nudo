//! The JSON Schema that schemars gives the wire types, read into the few shapes that the Dart
//! generator knows how to write (ADR 0067). A shape it does not know is a panic that names it,
//! so a new serde feature in a wire type fails the test instead of generating wrong Dart.

use std::collections::BTreeMap;

use serde_json::{Map, Value};

/// What a field holds, before it is nullable.
#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    Str,
    Int,
    Double,
    Bool,
    Date,
    Time,
    Utc,
    /// A def of the schema, by name.
    Ref(String),
    List(Box<Ty>),
    /// A JSON object with any keys: a Dart map with `String` keys.
    Map(Box<Ty>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Ty {
    pub kind: Kind,
    pub nullable: bool,
}

#[derive(Debug, Clone)]
pub struct Field {
    /// The key in the JSON.
    pub json: String,
    pub ty: Ty,
    /// The key must be there when reading.
    pub required: bool,
    /// What a missing key reads as, when it is not null.
    pub default: Option<Value>,
    pub doc: Option<String>,
    /// `Option<Option<T>>` in Rust: keep, clear or set (`x-nudo-patch`).
    pub patch: bool,
    /// The server leaves the key out when the value is null (`skip_serializing_if`).
    pub omit_null: bool,
}

#[derive(Debug, Clone)]
pub struct EnumValue {
    pub json: String,
}

#[derive(Debug, Clone)]
pub struct Variant {
    /// The value of the `type` key.
    pub tag: String,
    pub fields: Vec<Field>,
}

#[derive(Debug, Clone)]
pub enum Def {
    /// A `transparent` newtype of a UUID.
    Id,
    Enum {
        values: Vec<EnumValue>,
        /// The value that `#[serde(other)]` reads unknown ones as.
        unknown: Option<String>,
    },
    Struct {
        fields: Vec<Field>,
    },
    /// An enum with `tag = "type"`.
    Union {
        variants: Vec<Variant>,
    },
    /// A struct that flattens a union of the schema and adds fields of its own.
    Envelope {
        union: String,
        fields: Vec<Field>,
    },
}

#[derive(Debug, Clone)]
pub struct Item {
    pub name: String,
    pub doc: Option<String>,
    pub def: Def,
}

pub type Items = BTreeMap<String, Item>;

/// The items of `defs`, the schemas in deserialize mode. `ser` holds the same schemas in
/// serialize mode: a field that is optional there is one that the server omits when null.
pub fn parse_items(defs: &Map<String, Value>, ser: &Map<String, Value>) -> Items {
    let unions: Vec<(&String, &Value)> =
        defs.iter().filter(|(_, schema)| is_union(schema)).collect();
    defs.iter()
        .map(|(name, schema)| {
            let required = required_set(&ser[name]);
            let def = parse_def(name, schema, &required, &unions);
            let item = Item {
                name: name.clone(),
                doc: doc_of(schema),
                def,
            };
            (name.clone(), item)
        })
        .collect()
}

fn required_set(schema: &Value) -> Vec<String> {
    schema["required"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(str::to_string))
        .collect()
}

/// A union has only variants (`oneOf` of objects); an envelope adds `properties`.
fn is_union(schema: &Value) -> bool {
    let Some(variants) = schema["oneOf"].as_array() else {
        return false;
    };
    schema.get("properties").is_none()
        && variants
            .iter()
            .all(|v| v["properties"]["type"]["const"].is_string())
}

fn parse_def(
    name: &str,
    schema: &Value,
    ser_required: &[String],
    unions: &[(&String, &Value)],
) -> Def {
    if let Some(variants) = schema["oneOf"].as_array() {
        if variants
            .iter()
            .all(|v| v["properties"]["type"]["const"].is_string())
        {
            return parse_union_like(name, schema, ser_required, unions);
        }
        return parse_enum(schema);
    }
    if schema["format"] == "uuid" && schema["type"] == "string" {
        return Def::Id;
    }
    if schema["enum"].is_array() {
        return parse_enum(schema);
    }
    if schema["type"] == "object" {
        return Def::Struct {
            fields: parse_fields(schema, ser_required),
        };
    }
    panic!("{name}: a schema the Dart generator does not know: {schema}");
}

/// A union itself, or a struct that flattens one.
fn parse_union_like(
    name: &str,
    schema: &Value,
    ser_required: &[String],
    unions: &[(&String, &Value)],
) -> Def {
    if schema.get("properties").is_some() {
        let union = unions
            .iter()
            .find(|(_, other)| other["oneOf"] == schema["oneOf"])
            .unwrap_or_else(|| panic!("{name}: flattens a union that is not a root"))
            .0
            .clone();
        return Def::Envelope {
            union,
            fields: parse_fields(schema, ser_required),
        };
    }
    let variants = schema["oneOf"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|variant| {
            let mut fields = parse_fields(variant, &required_set(variant));
            fields.retain(|f| f.json != "type");
            Variant {
                tag: variant["properties"]["type"]["const"]
                    .as_str()
                    .unwrap_or_default()
                    .to_string(),
                fields,
            }
        })
        .collect();
    Def::Union { variants }
}

fn parse_enum(schema: &Value) -> Def {
    let groups: Vec<&Value> = match schema["oneOf"].as_array() {
        Some(variants) => variants.iter().collect(),
        None => vec![schema],
    };
    let values = groups
        .into_iter()
        .flat_map(|group| match group["enum"].as_array() {
            Some(values) => values.clone(),
            None => vec![group["const"].clone()],
        })
        .map(|value| EnumValue {
            json: value
                .as_str()
                .unwrap_or_else(|| panic!("an enum value that is not a string: {value}"))
                .to_string(),
        })
        .collect();
    Def::Enum {
        values,
        unknown: schema["x-nudo-unknown"].as_str().map(str::to_string),
    }
}

fn parse_fields(schema: &Value, ser_required: &[String]) -> Vec<Field> {
    let required = required_set(schema);
    let properties = schema["properties"]
        .as_object()
        .cloned()
        .unwrap_or_default();
    let mut fields: Vec<Field> = properties
        .iter()
        .map(|(json, field)| Field {
            json: json.clone(),
            ty: parse_ty(field),
            required: required.contains(json),
            default: field.get("default").filter(|d| !d.is_null()).cloned(),
            doc: doc_of(field),
            patch: field["x-nudo-patch"] == true,
            omit_null: !ser_required.contains(json),
        })
        .collect();
    // The order of the Rust struct, which schemars keeps in `required` and loses in
    // `properties` (a sorted map): required fields first, as they were declared.
    fields.sort_by_key(|f| {
        required
            .iter()
            .position(|r| *r == f.json)
            .unwrap_or(usize::MAX)
    });
    fields
}

/// The first paragraph of a doc comment: what a Dart doc comment says.
fn doc_of(schema: &Value) -> Option<String> {
    let text = schema["description"].as_str()?;
    let first = text.split("\n\n").next().unwrap_or(text).trim();
    (!first.is_empty()).then(|| first.to_string())
}

/// `schema` without its `null` alternative, and whether it had one.
fn without_null(schema: &Value) -> (Value, bool) {
    if let Some(alternatives) = schema["anyOf"].as_array() {
        let (nulls, rest): (Vec<&Value>, Vec<&Value>) =
            alternatives.iter().partition(|a| a["type"] == "null");
        if let ([_], [only]) = (nulls.as_slice(), rest.as_slice()) {
            return ((*only).clone(), true);
        }
    }
    if let Some(types) = schema["type"].as_array() {
        let rest: Vec<&Value> = types.iter().filter(|t| *t != "null").collect();
        if let [only] = rest.as_slice() {
            let mut inner = schema.clone();
            inner["type"] = (*only).clone();
            return (inner, true);
        }
    }
    (schema.clone(), false)
}

pub fn parse_ty(schema: &Value) -> Ty {
    let (schema, nullable) = without_null(schema);
    Ty {
        kind: parse_kind(&schema),
        nullable,
    }
}

fn parse_kind(schema: &Value) -> Kind {
    if let Some(reference) = schema["$ref"].as_str() {
        let name = reference.rsplit('/').next().unwrap_or(reference);
        return Kind::Ref(name.to_string());
    }
    match schema["type"].as_str() {
        Some("string") => string_kind(schema),
        Some("integer") => Kind::Int,
        Some("number") => Kind::Double,
        Some("boolean") => Kind::Bool,
        Some("array") => Kind::List(Box::new(parse_ty(&schema["items"]))),
        Some("object") => Kind::Map(Box::new(parse_ty(&schema["additionalProperties"]))),
        _ => panic!("a field schema the Dart generator does not know: {schema}"),
    }
}

fn string_kind(schema: &Value) -> Kind {
    match schema["format"].as_str() {
        Some("date") => Kind::Date,
        Some("partial-time") => Kind::Time,
        Some("date-time") => Kind::Utc,
        _ => Kind::Str,
    }
}

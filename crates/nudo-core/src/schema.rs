//! JSON Schema of the wire types that serialize by hand (ADR 0067), behind the
//! `json-schema` feature. Only the generator of the Dart types reads it.

use std::borrow::Cow;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};

use crate::model::{Rgb, StageId};

/// A hand-serialized type whose JSON is that of its `*Wire` struct: its schema is the
/// wire struct's, under the type's own name.
macro_rules! delegate_json_schema {
    ($ty:ty => $wire:ty) => {
        impl schemars::JsonSchema for $ty {
            fn schema_name() -> std::borrow::Cow<'static, str> {
                <$wire as schemars::JsonSchema>::schema_name()
            }

            fn schema_id() -> std::borrow::Cow<'static, str> {
                <$wire as schemars::JsonSchema>::schema_id()
            }

            fn json_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
                <$wire as schemars::JsonSchema>::json_schema(generator)
            }
        }
    };
}

pub(crate) use delegate_json_schema;

/// A colour is the text of six lowercase hex digits (`d93f0b`), as `Display` writes it.
impl JsonSchema for Rgb {
    fn schema_name() -> Cow<'static, str> {
        "Rgb".into()
    }

    fn inline_schema() -> bool {
        true
    }

    fn json_schema(_generator: &mut SchemaGenerator) -> Schema {
        json_schema!({ "type": "string", "pattern": "^[0-9a-f]{6}$" })
    }
}

/// A stage is a free id: text of lowercase words joined by hyphens, up to 32 characters.
impl JsonSchema for StageId {
    fn schema_name() -> Cow<'static, str> {
        "StageId".into()
    }

    fn inline_schema() -> bool {
        true
    }

    fn json_schema(_generator: &mut SchemaGenerator) -> Schema {
        json_schema!({ "type": "string", "maxLength": 32, "pattern": "^[a-z0-9]+(-[a-z0-9]+)*$" })
    }
}

//! Dart source for the items of the schema: freezed 4 classes with `json_serializable`, the
//! serde to Dart mapping of ADR 0067.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use nudo_core::color::{
    EXTRA_LABEL_COLORS, EXTRA_STAGE_COLORS, PALETTE, StageColors, TONE_COLORS, role_fallback,
};
use nudo_core::model::{Rgb, StageDef, StageTone};
use serde_json::Value;

use crate::defs::{Def, EnumValue, Field, Item, Items, Kind, Ty, Variant};

const HEADER: &str = "// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;\n\
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.\n";

/// What the generator needs to know besides the items.
pub struct Ctx<'a> {
    pub items: &'a Items,
    /// The types that travel in the query string: they get `toQueryParameters`, not JSON.
    pub queries: &'a [&'a str],
}

/// `task_created` as `taskCreated`, and `on-review` as `onReview`.
pub fn camel(text: &str) -> String {
    let mut out = String::new();
    for (i, part) in text.split(['_', '-']).enumerate() {
        let mut chars = part.chars();
        match chars.next() {
            Some(first) if i > 0 => {
                out.extend(first.to_uppercase());
                out.push_str(chars.as_str());
            }
            Some(first) => {
                out.extend(first.to_lowercase());
                out.push_str(chars.as_str());
            }
            None => {}
        }
    }
    out
}

/// `TaskPatch` as `task_patch`.
pub fn snake(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            out.push('_');
        }
        out.extend(c.to_lowercase());
    }
    out
}

/// What `x-nudo-unknown` says for an enum whose unknown values read as `null`.
const NULL_UNKNOWN: &str = "null";

/// The Dart name of an enum value: `no_date` is `noDate`, and the empty text is `unknown`.
pub fn value_name(json: &str) -> String {
    if json.is_empty() {
        "unknown".to_string()
    } else {
        camel(json)
    }
}

fn is_id(ctx: &Ctx, name: &str) -> bool {
    matches!(ctx.items.get(name).map(|i| &i.def), Some(Def::Id))
}

fn doc_lines(doc: Option<&str>, indent: &str) -> String {
    doc.map(|text| {
        text.lines()
            .map(|line| format!("{indent}/// {line}").trim_end().to_string() + "\n")
            .collect()
    })
    .unwrap_or_default()
}

/// The Dart type of `ty`, with its `?`.
pub fn dart_type(ty: &Ty) -> String {
    let base = match &ty.kind {
        Kind::Str => "String".to_string(),
        Kind::Int => "int".to_string(),
        Kind::Double => "double".to_string(),
        Kind::Bool => "bool".to_string(),
        Kind::Date => "LocalDate".to_string(),
        Kind::Time => "LocalTime".to_string(),
        Kind::Utc => "DateTime".to_string(),
        Kind::Ref(name) => name.clone(),
        Kind::List(inner) => format!("List<{}>", dart_type(inner)),
        Kind::Map(inner) => format!("Map<String, {}>", dart_type(inner)),
    };
    if ty.nullable {
        format!("{base}?")
    } else {
        base
    }
}

/// The relative imports that the types of `fields` need.
fn imports_of(ctx: &Ctx, tys: &[&Ty], patch: bool) -> BTreeSet<String> {
    let mut imports = BTreeSet::new();
    for ty in tys {
        collect_imports(ctx, ty, &mut imports);
    }
    if patch {
        imports.insert("../patch.dart".to_string());
    }
    imports
}

fn collect_imports(ctx: &Ctx, ty: &Ty, imports: &mut BTreeSet<String>) {
    match &ty.kind {
        Kind::Date => drop(imports.insert("../local_date.dart".to_string())),
        Kind::Time => drop(imports.insert("../local_time.dart".to_string())),
        Kind::Utc => drop(imports.insert("../wire_time.dart".to_string())),
        Kind::Ref(name) if is_id(ctx, name) => drop(imports.insert("ids.dart".to_string())),
        Kind::Ref(name) => drop(imports.insert(format!("{}.dart", snake(name)))),
        Kind::List(inner) | Kind::Map(inner) => collect_imports(ctx, inner, imports),
        Kind::Str | Kind::Int | Kind::Double | Kind::Bool => {}
    }
}

fn import_block(imports: &BTreeSet<String>, packages: &[&str]) -> String {
    let mut out = String::new();
    for package in packages {
        let _ = writeln!(out, "import 'package:{package}';");
    }
    if !imports.is_empty() {
        out.push('\n');
    }
    for import in imports {
        let _ = writeln!(out, "import '{import}';");
    }
    out
}

fn quote(text: &str) -> String {
    format!(
        "'{}'",
        text.replace('\\', "\\\\")
            .replace('\'', "\\'")
            .replace('$', "\\$")
    )
}

/// The enum of `name`, if it is one: its definition.
fn enum_of<'a>(ctx: &Ctx<'a>, ty: &Ty) -> Option<(&'a Item, &'a [EnumValue], Option<&'a str>)> {
    let Kind::Ref(name) = &ty.kind else {
        return None;
    };
    match ctx.items.get(name) {
        Some(item) => match &item.def {
            Def::Enum { values, unknown } => Some((item, values.as_slice(), unknown.as_deref())),
            _ => None,
        },
        None => None,
    }
}

/// The Dart expression of the value a missing key reads as.
fn default_expr(ctx: &Ctx, ty: &Ty, value: &Value) -> String {
    match (&ty.kind, value) {
        (Kind::Str, Value::String(text)) => quote(text),
        (Kind::Int | Kind::Double | Kind::Bool, Value::Number(_) | Value::Bool(_)) => {
            value.to_string()
        }
        (Kind::List(inner), Value::Array(items)) if items.is_empty() => {
            format!("<{}>[]", dart_type(inner))
        }
        (Kind::Map(inner), Value::Object(entries)) if entries.is_empty() => {
            format!("<String, {}>{{}}", dart_type(inner))
        }
        (Kind::Ref(name), Value::String(text)) if enum_of(ctx, ty).is_some() => {
            format!("{name}.{}", value_name(text))
        }
        _ => panic!("a default the Dart generator does not know: {value} for {ty:?}"),
    }
}

/// What serde's `default` gives a field whose schema does not say: the empty value.
fn implicit_default(ty: &Ty) -> Value {
    match &ty.kind {
        Kind::List(_) => Value::Array(Vec::new()),
        Kind::Map(_) => Value::Object(serde_json::Map::new()),
        Kind::Bool => Value::Bool(false),
        Kind::Int | Kind::Double => Value::from(0),
        Kind::Str => Value::String(String::new()),
        other => panic!("a field of {other:?} has no default in its schema"),
    }
}

/// The converter of a field whose type `json_serializable` cannot read by itself.
fn converter(ctx: &Ctx, ty: &Ty) -> Option<String> {
    let prefix = if ty.nullable { "Nullable" } else { "" };
    match &ty.kind {
        Kind::Utc => Some(format!("@{prefix}UtcConverter()")),
        Kind::Ref(name) if is_id(ctx, name) => Some(format!("@{prefix}{name}Converter()")),
        Kind::List(inner) | Kind::Map(inner) => {
            assert!(
                converter(ctx, inner).is_none(),
                "{ty:?}: a converted type inside a list or a map is not supported"
            );
            None
        }
        _ => None,
    }
}

fn json_key(ctx: &Ctx, field: &Field) -> Option<String> {
    let mut args = Vec::new();
    if camel(&field.json) != field.json {
        args.push(format!("name: {}", quote(&field.json)));
    }
    if field.patch {
        args.push("includeFromJson: false".to_string());
        args.push("includeToJson: false".to_string());
    } else {
        if field.ty.nullable && field.omit_null {
            args.push("includeIfNull: false".to_string());
        }
        if let Some((item, _, Some(unknown))) = enum_of(ctx, &field.ty) {
            // `x-nudo-unknown = "null"` marks an enum that reads an unknown value as no value.
            if unknown == NULL_UNKNOWN {
                args.push("unknownEnumValue: JsonKey.nullForUndefinedEnumValue".to_string());
            } else {
                args.push(format!(
                    "unknownEnumValue: {}.{}",
                    item.name,
                    value_name(unknown)
                ));
            }
        }
    }
    (!args.is_empty()).then(|| format!("@JsonKey({})", args.join(", ")))
}

/// The inner type of a patch field: what it is when it is set.
fn patch_inner(field: &Field) -> Ty {
    Ty {
        kind: field.ty.kind.clone(),
        nullable: false,
    }
}

/// A parameter of a freezed factory, with its doc comment. `json` is false for a type that
/// has no JSON (a query).
fn param(ctx: &Ctx, field: &Field, json: bool) -> String {
    let mut notes: Vec<String> = Vec::new();
    if json {
        notes.extend(json_key(ctx, field));
        if !field.patch {
            notes.extend(converter(ctx, &field.ty));
        }
    }
    let name = camel(&field.json);
    let (ty, required) = if field.patch {
        let inner = dart_type(&patch_inner(field));
        notes.push(format!("@Default(Patch<{inner}>.keep())"));
        (format!("Patch<{inner}>"), "")
    } else {
        if !field.required && !field.ty.nullable {
            let default = field
                .default
                .clone()
                .unwrap_or_else(|| implicit_default(&field.ty));
            notes.push(format!(
                "@Default({})",
                default_expr(ctx, &field.ty, &default)
            ));
        }
        (
            dart_type(&field.ty),
            if field.required { "required " } else { "" },
        )
    };
    let notes = notes.iter().map(|n| format!("{n} ")).collect::<String>();
    format!(
        "{}    {notes}{required}{ty} {name},\n",
        doc_lines(field.doc.as_deref(), "    ")
    )
}

fn params(ctx: &Ctx, fields: &[Field], json: bool) -> String {
    fields.iter().map(|f| param(ctx, f, json)).collect()
}

fn field_tys(fields: &[Field]) -> Vec<&Ty> {
    fields.iter().map(|f| &f.ty).collect()
}

fn struct_class(ctx: &Ctx, item: &Item, fields: &[Field]) -> String {
    let name = &item.name;
    let tys = field_tys(fields);
    let imports = imports_of(ctx, &tys, false);
    format!(
        "{HEADER}\n{imports}\npart '{file}.freezed.dart';\npart '{file}.g.dart';\n\n{doc}@freezed\nabstract class {name} with _${name} {{\n  const factory {name}({{\n{params}  }}) = _{name};\n\n  factory {name}.fromJson(Map<String, dynamic> json) => _${name}FromJson(json);\n}}\n",
        imports = import_block(&imports, &["freezed_annotation/freezed_annotation.dart"]),
        file = snake(name),
        doc = doc_lines(item.doc.as_deref(), ""),
        params = params(ctx, fields, true),
    )
}

/// How a patch field is read from and written to the JSON.
fn patch_codec(ctx: &Ctx, field: &Field) -> (String, String) {
    let inner = patch_inner(field);
    if let Some((_, _, unknown)) = enum_of(ctx, &inner) {
        let name = dart_type(&inner);
        let fallback = unknown.map_or_else(String::new, |text| {
            format!(", orElse: () => {name}.{}", value_name(text))
        });
        let decode =
            format!("(String v) => {name}.values.firstWhere((e) => e.value == v{fallback})");
        return (decode, "(v) => v.value".to_string());
    }
    let decode = match &inner.kind {
        Kind::Date | Kind::Time | Kind::Ref(_) => format!("{}.fromJson", dart_type(&inner)),
        Kind::Str => "(String v) => v".to_string(),
        other => panic!("a patch field of {other:?} is not supported"),
    };
    let encode = match &inner.kind {
        Kind::Str => "(v) => v".to_string(),
        _ => "(v) => v.toJson()".to_string(),
    };
    (decode, encode)
}

fn patch_class(ctx: &Ctx, item: &Item, fields: &[Field]) -> String {
    let name = &item.name;
    let tys = field_tys(fields);
    let imports = imports_of(ctx, &tys, true);
    let patches: Vec<&Field> = fields.iter().filter(|f| f.patch).collect();
    let reads: String = patches
        .iter()
        .map(|f| {
            let (decode, _) = patch_codec(ctx, f);
            let inner = dart_type(&patch_inner(f));
            format!(
                "      {}: Patch.read<{inner}, String>(json, {}, {decode}),\n",
                camel(&f.json),
                quote(&f.json)
            )
        })
        .collect();
    let writes: String = patches
        .iter()
        .map(|f| {
            let (_, encode) = patch_codec(ctx, f);
            format!(
                "    {}.writeTo<String>(json, {}, {encode});\n",
                camel(&f.json),
                quote(&f.json)
            )
        })
        .collect();
    // A flag the server leaves out when false (`skip_serializing_if`) is left out here too.
    let flags: String = fields
        .iter()
        .filter(|f| f.omit_null && !f.ty.nullable && matches!(f.ty.kind, Kind::Bool))
        .map(|f| {
            format!(
                "    if (!{}) json.remove({});\n",
                camel(&f.json),
                quote(&f.json)
            )
        })
        .collect();
    format!(
        "{HEADER}\n{imports}\npart '{file}.freezed.dart';\npart '{file}.g.dart';\n\n{doc}@Freezed(toJson: false)\nabstract class {name} with _${name} {{\n  const {name}._();\n\n  @JsonSerializable(createToJson: true)\n  const factory {name}({{\n{params}  }}) = _{name};\n\n  /// A key that is absent is [Patch.keep], `null` is [Patch.clear], a value is [Patch.set].\n  factory {name}.fromJson(Map<String, dynamic> json) =>\n      _${name}FromJson(json).copyWith(\n{reads}      );\n\n  /// A [Patch.keep] field is left out of the JSON.\n  Map<String, dynamic> toJson() {{\n    final json = _${name}ToJson(this as _{name});\n{writes}{flags}    return json;\n  }}\n}}\n",
        imports = import_block(&imports, &["freezed_annotation/freezed_annotation.dart"]),
        file = snake(name),
        doc = doc_lines(item.doc.as_deref(), ""),
        params = params(ctx, fields, true),
    )
}

/// How a value of `ty` is written in a query string.
fn query_text(ctx: &Ctx, ty: &Ty, value: &str) -> String {
    match &ty.kind {
        Kind::Str => value.to_string(),
        Kind::Int | Kind::Double | Kind::Bool | Kind::Date | Kind::Time => {
            format!("{value}.toString()")
        }
        Kind::Utc => format!("formatUtc({value})"),
        Kind::Ref(name) if is_id(ctx, name) || enum_of(ctx, ty).is_some() => {
            format!("{value}.value")
        }
        other => panic!("a query parameter of {other:?} is not supported"),
    }
}

fn query_entry(ctx: &Ctx, field: &Field) -> String {
    let name = camel(&field.json);
    let key = quote(&field.json);
    if field.ty.nullable && field.ty.kind == Kind::Str {
        format!("    {key}: ?{name},\n")
    } else if field.ty.nullable {
        let text = query_text(ctx, &field.ty, "value");
        format!("    if ({name} case final value?) {key}: {text},\n")
    } else {
        format!("    {key}: {},\n", query_text(ctx, &field.ty, &name))
    }
}

fn query_class(ctx: &Ctx, item: &Item, fields: &[Field]) -> String {
    let name = &item.name;
    let tys = field_tys(fields);
    let imports = imports_of(ctx, &tys, false);
    let entries: String = fields.iter().map(|f| query_entry(ctx, f)).collect();
    format!(
        "{HEADER}\n{imports}\npart '{file}.freezed.dart';\n\n{doc}@freezed\nabstract class {name} with _${name} {{\n  const {name}._();\n\n  const factory {name}({{\n{params}  }}) = _{name};\n\n  /// The query string parameters; a field that is not set is left out.\n  Map<String, String> toQueryParameters() => {{\n{entries}  }};\n}}\n",
        imports = import_block(&imports, &["freezed_annotation/freezed_annotation.dart"]),
        file = snake(name),
        doc = doc_lines(item.doc.as_deref(), ""),
        params = params(ctx, fields, false),
    )
}

fn factory_of(ctx: &Ctx, union: &str, variant: &Variant) -> String {
    let name = camel(&variant.tag);
    let class = format!("{union}{}", name[..1].to_uppercase() + &name[1..]);
    let body = if variant.fields.is_empty() {
        String::new()
    } else {
        format!("{{\n{}  }}", params(ctx, &variant.fields, true))
    };
    let args = if body.is_empty() {
        "()".to_string()
    } else {
        format!("({body})")
    };
    format!(
        "  @FreezedUnionValue({})\n  const factory {union}.{name}{args} = {class};\n\n",
        quote(&variant.tag)
    )
}

fn union_class(ctx: &Ctx, item: &Item, variants: &[Variant]) -> String {
    let name = &item.name;
    let tys: Vec<&Ty> = variants
        .iter()
        .flat_map(|v| v.fields.iter().map(|f| &f.ty))
        .collect();
    let imports = imports_of(ctx, &tys, false);
    let factories: String = variants.iter().map(|v| factory_of(ctx, name, v)).collect();
    format!(
        "{HEADER}\n{imports}\npart '{file}.freezed.dart';\npart '{file}.g.dart';\n\n{doc}/// A `type` this version does not know reads as [{name}.unknown].\n@Freezed(unionKey: 'type', fallbackUnion: 'unknown')\nsealed class {name} with _${name} {{\n{factories}  const factory {name}.unknown() = {name}Unknown;\n\n  factory {name}.fromJson(Map<String, dynamic> json) => _${name}FromJson(json);\n}}\n",
        imports = import_block(&imports, &["freezed_annotation/freezed_annotation.dart"]),
        file = snake(name),
        doc = doc_lines(item.doc.as_deref(), ""),
    )
}

/// The struct that flattens `union` and adds a few text fields: its JSON is the union's with
/// those keys beside it.
fn envelope_class(item: &Item, union: &str, fields: &[Field]) -> String {
    let name = &item.name;
    let params: String = fields
        .iter()
        .map(|f| {
            assert!(
                f.ty.kind == Kind::Str && f.ty.nullable,
                "{name}.{}: an envelope only adds optional text fields",
                f.json
            );
            format!("    {} {},\n", dart_type(&f.ty), camel(&f.json))
        })
        .collect();
    let reads: String = fields
        .iter()
        .map(|f| format!(", {}: json[{}] as String?", camel(&f.json), quote(&f.json)))
        .collect();
    let writes: String = fields
        .iter()
        .map(|f| format!(", {}: ?{}", quote(&f.json), camel(&f.json)))
        .collect();
    let event = camel(union);
    format!(
        "{HEADER}\nimport 'package:freezed_annotation/freezed_annotation.dart';\n\nimport '{union_file}.dart';\n\npart '{file}.freezed.dart';\n\n{doc}@Freezed(fromJson: false, toJson: false)\nabstract class {name} with _${name} {{\n  const {name}._();\n\n  const factory {name}({{\n    required {union} {event},\n{params}  }}) = _{name};\n\n  /// Reads the event from the same map, which also carries the other keys.\n  factory {name}.fromJson(Map<String, dynamic> json) =>\n      {name}({event}: {union}.fromJson(json){reads});\n\n  Map<String, dynamic> toJson() => {{...{event}.toJson(){writes}}};\n}}\n",
        union_file = snake(union),
        file = snake(name),
        doc = doc_lines(item.doc.as_deref(), ""),
    )
}

fn enum_file(item: &Item, values: &[EnumValue]) -> String {
    let name = &item.name;
    let constants: String = values
        .iter()
        .map(|v| {
            let id = value_name(&v.json);
            let text = quote(&v.json);
            format!("  @JsonValue({text})\n  {id}({text}),\n")
        })
        .collect::<String>()
        .trim_end_matches(",\n")
        .to_string();
    format!(
        "{HEADER}\nimport 'package:json_annotation/json_annotation.dart';\n\n{doc}enum {name} {{\n{constants};\n\n  const {name}(this.value);\n\n  /// The text on the wire.\n  final String value;\n}}\n",
        doc = doc_lines(item.doc.as_deref(), ""),
    )
}

fn id_class(item: &Item) -> String {
    let name = &item.name;
    format!(
        "{doc}extension type const {name}(String value) {{\n  factory {name}.fromJson(String json) => {name}(json);\n\n  String toJson() => value;\n}}\n\n/// Reads a `{name}` field.\nclass {name}Converter implements JsonConverter<{name}, String> {{\n  const {name}Converter();\n\n  @override\n  {name} fromJson(String json) => {name}(json);\n\n  @override\n  String toJson({name} object) => object.value;\n}}\n\n/// Reads a `{name}?` field.\nclass Nullable{name}Converter implements JsonConverter<{name}?, String?> {{\n  const Nullable{name}Converter();\n\n  @override\n  {name}? fromJson(String? json) => json == null ? null : {name}(json);\n\n  @override\n  String? toJson({name}? object) => object?.value;\n}}\n",
        doc = doc_lines(item.doc.as_deref(), ""),
    )
}

fn ids_file(ctx: &Ctx) -> String {
    let classes: Vec<String> = ctx
        .items
        .values()
        .filter(|item| matches!(item.def, Def::Id))
        .map(id_class)
        .collect();
    format!(
        "{HEADER}\nimport 'package:json_annotation/json_annotation.dart';\n\n{}",
        classes.join("\n")
    )
}

fn fields_of(def: &Def) -> Option<&[Field]> {
    match def {
        Def::Struct { fields } | Def::Envelope { fields, .. } => Some(fields),
        _ => None,
    }
}

fn item_file(ctx: &Ctx, item: &Item) -> Option<String> {
    Some(match &item.def {
        Def::Id => return None,
        Def::Enum { values, .. } => enum_file(item, values),
        Def::Union { variants } => union_class(ctx, item, variants),
        Def::Envelope { union, fields } => envelope_class(item, union, fields),
        Def::Struct { fields } if ctx.queries.contains(&item.name.as_str()) => {
            query_class(ctx, item, fields)
        }
        Def::Struct { fields } if fields.iter().any(|f| f.patch) => patch_class(ctx, item, fields),
        Def::Struct { fields } => struct_class(ctx, item, fields),
    })
}

/// The registry that lets a test read any fixture by the name of its type.
fn codecs_file(ctx: &Ctx) -> String {
    let names: Vec<&String> = ctx
        .items
        .values()
        .filter(|item| {
            let json = !ctx.queries.contains(&item.name.as_str());
            json && matches!(
                item.def,
                Def::Struct { .. } | Def::Union { .. } | Def::Envelope { .. }
            )
        })
        .map(|item| &item.name)
        .collect();
    let entries: String = names
        .iter()
        .map(|n| {
            format!(
                "  '{n}': (fromJson: {n}.fromJson, toJson: (value) => (value as {n}).toJson()),\n"
            )
        })
        .collect();
    format!(
        "{HEADER}\nimport 'wire.dart';\n\n/// Reads and writes a wire type by its name in `nudo_core`.\ntypedef WireCodec = ({{\n  Object Function(Map<String, dynamic> json) fromJson,\n  Map<String, dynamic> Function(Object value) toJson,\n}});\n\n/// Every wire type that travels as JSON: what the fixtures of the contract are read with.\nfinal Map<String, WireCodec> wireCodecs = {{\n{entries}}};\n"
    )
}

fn barrel_file(ctx: &Ctx, files: &BTreeMap<String, String>) -> String {
    let mut exports: Vec<&str> = files.keys().map(String::as_str).collect();
    exports.push("ids.dart");
    exports.sort_unstable();
    let _ = ctx;
    let lines: String = exports.iter().map(|f| format!("export '{f}';\n")).collect();
    format!("{HEADER}\n{lines}")
}

/// The preset colours of a label and of a stage, and the stages every project has or is
/// offered, so that the app offers what the TUI does without a copy that drifts.
fn palette_file() -> String {
    let list = |name: &str, doc: &str, colors: &[Rgb]| {
        let lines: String = colors.iter().map(|c| format!("  '{c}',\n")).collect();
        format!("\n/// {doc}\nconst {name} = <String>[\n{lines}];\n")
    };
    let palette = list(
        "labelPalette",
        "`PALETTE` of `nudo_core::color`: the colors the server gives new labels.",
        &PALETTE,
    );
    let extra = list(
        "extraLabelColors",
        "`EXTRA_LABEL_COLORS` of `nudo_core::color`: more colors to choose for a label.",
        &EXTRA_LABEL_COLORS,
    );
    let imports = "\nimport 'stage_def.dart';\nimport 'stage_tone.dart';\n";
    format!("{HEADER}{imports}{palette}{extra}{}", stage_presets())
}

/// The Dart name of the value of `tone`.
fn tone(tone: StageTone) -> String {
    format!("StageTone.{}", value_name(tone.as_str()))
}

fn stage_colors(pair: StageColors) -> String {
    format!("(dark: '{}', light: '{}')", pair.dark, pair.light)
}

fn stage_defs(name: &str, doc: &str, stages: &[StageDef]) -> String {
    let lines: String = stages
        .iter()
        .map(|stage| {
            let light = stage
                .color_light
                .map_or_else(String::new, |color| format!("    colorLight: '{color}',\n"));
            let blink = if stage.blink {
                "    blink: true,\n"
            } else {
                ""
            };
            let toned = stage
                .tone
                .map_or_else(String::new, |t| format!("    tone: {},\n", tone(t)));
            format!(
                "  StageDef(\n    id: '{}',\n    color: '{}',\n{light}{blink}{toned}  ),\n",
                stage.id, stage.color
            )
        })
        .collect();
    format!("\n/// {doc}\nconst {name} = <StageDef>[\n{lines}];\n")
}

fn stage_presets() -> String {
    let pairs: String = StageTone::PICKABLE
        .into_iter()
        .zip(TONE_COLORS)
        .map(|(t, pair)| format!("  {}: {},\n", tone(t), stage_colors(pair)))
        .collect();
    let roles: String = [
        StageTone::Accent,
        StageTone::Success,
        StageTone::Warning,
        StageTone::Danger,
    ]
    .into_iter()
    .map(|role| format!("  {}: {},\n", tone(role), tone(role_fallback(role))))
    .collect();
    let extra: String = EXTRA_STAGE_COLORS
        .into_iter()
        .map(|pair| format!("  {},\n", stage_colors(pair)))
        .collect();
    format!(
        "\n/// The colours of a stage on a dark and on a light background.\n\
         typedef StageColors = ({{String dark, String light}});\n\
         \n/// `TONE_COLORS` of `nudo_core::color` by tone, in the order of `StageTone::PICKABLE`.\n\
         const toneColors = <StageTone, StageColors>{{\n{pairs}}};\n\
         \n/// `role_fallback` of `nudo_core::color`: the tone that stands for each role.\n\
         const roleFallbacks = <StageTone, StageTone>{{\n{roles}}};\n\
         \n/// `EXTRA_STAGE_COLORS` of `nudo_core::color`: pairs that follow no tone.\n\
         const extraStageColors = <StageColors>[\n{extra}];\n{}{}",
        stage_defs(
            "mandatoryStages",
            "`StageDef::MANDATORY`: the stages no project can lack.",
            &StageDef::MANDATORY,
        ),
        stage_defs(
            "templateStages",
            "`StageDef::TEMPLATE`: the stages offered after the mandatory ones.",
            &StageDef::TEMPLATE,
        ),
    )
}

/// Every Dart file of `lib/src/wire`, by name.
pub fn wire_files(ctx: &Ctx) -> BTreeMap<String, String> {
    let mut files = BTreeMap::new();
    for item in ctx.items.values() {
        if let Some(text) = item_file(ctx, item) {
            files.insert(format!("{}.dart", snake(&item.name)), text);
        }
    }
    files.insert("palette.dart".to_string(), palette_file());
    let barrel = barrel_file(ctx, &files);
    files.insert("ids.dart".to_string(), ids_file(ctx));
    files.insert("wire.dart".to_string(), barrel);
    files.insert("codecs.dart".to_string(), codecs_file(ctx));
    files
}

/// Whether any item has fields, for the sanity check of the roots.
pub fn has_fields(item: &Item) -> bool {
    fields_of(&item.def).is_some()
}

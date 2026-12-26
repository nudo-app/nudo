//! The wire types that the app reads and writes, and their schemas.

use nudo_core::api::{
    AcceptInvitation, AddComment, AddDependency, AddLink, AddMember, CompletionHistory,
    CompletionsQuery, CreateInvitation, CreatePairing, CreateProject, Device, EditComment,
    ErrorBody, Event, EventEnvelope, Health, LabelsQuery, LinkQuery, PairRequest, Paired, Pairing,
    ProjectInvitation, ProjectMember, ProjectsQuery, RenameProjectRequest, ReorderRequest,
    SearchQuery, SetStages, UpdateLabel, User,
};
use nudo_core::model::{
    Comment, Completion, Label, LabelSummary, NewTask, Project, ProjectSummary, SearchHit, Task,
    TaskCount, TaskFilter, TaskLink, TaskPatch, TaskRef,
};
use schemars::generate::SchemaSettings;
use schemars::{JsonSchema, SchemaGenerator};
use serde_json::{Map, Value};

use crate::defs::{Items, parse_items};

/// The types that travel in the query string (ADR 0067): `toQueryParameters`, no JSON.
pub const QUERIES: &[&str] = &[
    "TaskFilter",
    "ProjectsQuery",
    "SearchQuery",
    "LabelsQuery",
    "LinkQuery",
    "CompletionsQuery",
];

/// Registers every root, and what they reach, in `generator`.
fn register(generator: &mut SchemaGenerator) {
    fn root<T: JsonSchema>(generator: &mut SchemaGenerator) {
        generator.subschema_for::<T>();
    }
    // Left out (ADR 0067): backup types, `ResolveRequest` and `ProjectIdentity` (the app does
    // not resolve projects), and `PairLink` (a URL, parsed by hand).
    root::<Health>(generator);
    root::<ErrorBody>(generator);
    root::<Event>(generator);
    root::<EventEnvelope>(generator);
    root::<Project>(generator);
    root::<ProjectSummary>(generator);
    root::<Task>(generator);
    root::<SearchHit>(generator);
    root::<NewTask>(generator);
    root::<TaskPatch>(generator);
    root::<Completion>(generator);
    root::<TaskCount>(generator);
    root::<Label>(generator);
    root::<LabelSummary>(generator);
    root::<Comment>(generator);
    root::<TaskLink>(generator);
    root::<TaskRef>(generator);
    root::<AddComment>(generator);
    root::<EditComment>(generator);
    root::<AddLink>(generator);
    root::<AddDependency>(generator);
    root::<ReorderRequest>(generator);
    root::<CreateProject>(generator);
    root::<RenameProjectRequest>(generator);
    root::<SetStages>(generator);
    root::<UpdateLabel>(generator);
    root::<CreatePairing>(generator);
    root::<Pairing>(generator);
    root::<PairRequest>(generator);
    root::<Paired>(generator);
    root::<CreateInvitation>(generator);
    root::<User>(generator);
    root::<ProjectMember>(generator);
    root::<AddMember>(generator);
    root::<ProjectInvitation>(generator);
    root::<AcceptInvitation>(generator);
    root::<Device>(generator);
    root::<TaskFilter>(generator);
    root::<ProjectsQuery>(generator);
    root::<SearchQuery>(generator);
    root::<LabelsQuery>(generator);
    root::<LinkQuery>(generator);
    root::<CompletionsQuery>(generator);
    root::<CompletionHistory>(generator);
}

fn definitions(settings: SchemaSettings) -> Map<String, Value> {
    let mut generator = settings.with(|s| s.meta_schema = None).into_generator();
    register(&mut generator);
    generator.take_definitions(true)
}

/// The items of every wire type reachable from the roots.
pub fn items() -> Items {
    let read = definitions(SchemaSettings::draft2020_12());
    let written = definitions(SchemaSettings::draft2020_12().for_serialize());
    parse_items(&read, &written)
}

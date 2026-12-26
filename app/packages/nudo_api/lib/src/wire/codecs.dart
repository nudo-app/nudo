// GENERATED: do not edit. Written by crates/nudo-core/tests/dart_types.rs;
// regenerate with `UPDATE_DART_TYPES=1 cargo test -p nudo-core --features json-schema --test dart_types`.

import 'wire.dart';

/// Reads and writes a wire type by its name in `nudo_core`.
typedef WireCodec = ({
  Object Function(Map<String, dynamic> json) fromJson,
  Map<String, dynamic> Function(Object value) toJson,
});

/// Every wire type that travels as JSON: what the fixtures of the contract are read with.
final Map<String, WireCodec> wireCodecs = {
  'AcceptInvitation': (
    fromJson: AcceptInvitation.fromJson,
    toJson: (value) => (value as AcceptInvitation).toJson(),
  ),
  'AddComment': (fromJson: AddComment.fromJson, toJson: (value) => (value as AddComment).toJson()),
  'AddDependency': (
    fromJson: AddDependency.fromJson,
    toJson: (value) => (value as AddDependency).toJson(),
  ),
  'AddLink': (fromJson: AddLink.fromJson, toJson: (value) => (value as AddLink).toJson()),
  'AddMember': (fromJson: AddMember.fromJson, toJson: (value) => (value as AddMember).toJson()),
  'Comment': (fromJson: Comment.fromJson, toJson: (value) => (value as Comment).toJson()),
  'Completion': (fromJson: Completion.fromJson, toJson: (value) => (value as Completion).toJson()),
  'CompletionHistory': (
    fromJson: CompletionHistory.fromJson,
    toJson: (value) => (value as CompletionHistory).toJson(),
  ),
  'CompletionSlot': (
    fromJson: CompletionSlot.fromJson,
    toJson: (value) => (value as CompletionSlot).toJson(),
  ),
  'CreateInvitation': (
    fromJson: CreateInvitation.fromJson,
    toJson: (value) => (value as CreateInvitation).toJson(),
  ),
  'CreatePairing': (
    fromJson: CreatePairing.fromJson,
    toJson: (value) => (value as CreatePairing).toJson(),
  ),
  'CreateProject': (
    fromJson: CreateProject.fromJson,
    toJson: (value) => (value as CreateProject).toJson(),
  ),
  'Device': (fromJson: Device.fromJson, toJson: (value) => (value as Device).toJson()),
  'EditComment': (
    fromJson: EditComment.fromJson,
    toJson: (value) => (value as EditComment).toJson(),
  ),
  'ErrorBody': (fromJson: ErrorBody.fromJson, toJson: (value) => (value as ErrorBody).toJson()),
  'Event': (fromJson: Event.fromJson, toJson: (value) => (value as Event).toJson()),
  'EventEnvelope': (
    fromJson: EventEnvelope.fromJson,
    toJson: (value) => (value as EventEnvelope).toJson(),
  ),
  'Health': (fromJson: Health.fromJson, toJson: (value) => (value as Health).toJson()),
  'Label': (fromJson: Label.fromJson, toJson: (value) => (value as Label).toJson()),
  'LabelSummary': (
    fromJson: LabelSummary.fromJson,
    toJson: (value) => (value as LabelSummary).toJson(),
  ),
  'NewTask': (fromJson: NewTask.fromJson, toJson: (value) => (value as NewTask).toJson()),
  'PairRequest': (
    fromJson: PairRequest.fromJson,
    toJson: (value) => (value as PairRequest).toJson(),
  ),
  'Paired': (fromJson: Paired.fromJson, toJson: (value) => (value as Paired).toJson()),
  'Pairing': (fromJson: Pairing.fromJson, toJson: (value) => (value as Pairing).toJson()),
  'Project': (fromJson: Project.fromJson, toJson: (value) => (value as Project).toJson()),
  'ProjectInvitation': (
    fromJson: ProjectInvitation.fromJson,
    toJson: (value) => (value as ProjectInvitation).toJson(),
  ),
  'ProjectMember': (
    fromJson: ProjectMember.fromJson,
    toJson: (value) => (value as ProjectMember).toJson(),
  ),
  'ProjectSummary': (
    fromJson: ProjectSummary.fromJson,
    toJson: (value) => (value as ProjectSummary).toJson(),
  ),
  'RenameProjectRequest': (
    fromJson: RenameProjectRequest.fromJson,
    toJson: (value) => (value as RenameProjectRequest).toJson(),
  ),
  'ReorderRequest': (
    fromJson: ReorderRequest.fromJson,
    toJson: (value) => (value as ReorderRequest).toJson(),
  ),
  'SearchHit': (fromJson: SearchHit.fromJson, toJson: (value) => (value as SearchHit).toJson()),
  'SetStages': (fromJson: SetStages.fromJson, toJson: (value) => (value as SetStages).toJson()),
  'StageDef': (fromJson: StageDef.fromJson, toJson: (value) => (value as StageDef).toJson()),
  'Task': (fromJson: Task.fromJson, toJson: (value) => (value as Task).toJson()),
  'TaskCount': (fromJson: TaskCount.fromJson, toJson: (value) => (value as TaskCount).toJson()),
  'TaskLink': (fromJson: TaskLink.fromJson, toJson: (value) => (value as TaskLink).toJson()),
  'TaskPatch': (fromJson: TaskPatch.fromJson, toJson: (value) => (value as TaskPatch).toJson()),
  'TaskRef': (fromJson: TaskRef.fromJson, toJson: (value) => (value as TaskRef).toJson()),
  'UpdateLabel': (
    fromJson: UpdateLabel.fromJson,
    toJson: (value) => (value as UpdateLabel).toJson(),
  ),
  'User': (fromJson: User.fromJson, toJson: (value) => (value as User).toJson()),
};

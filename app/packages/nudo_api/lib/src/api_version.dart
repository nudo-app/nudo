/// The API levels a client may need (ADR 0051): twins of `API_VERSION_*` in `nudo_core::api`.
/// A server that does not say its level is level 0.
const apiVersionDevices = 1;

/// Task dependencies.
const apiVersionDependencies = 2;

/// A client-chosen id for a new task (ADR 0068).
const apiVersionClientIds = 3;

/// Changing the key of a project (ADR 0071).
const apiVersionRekey = 4;

/// `TaskPatch.ifNotesHash`: a change of notes refused if they are not the ones read (ADR 0115).
const apiVersionNotesPrecondition = 14;

/// `GET /completions`: the completion history of every project (ADR 0123).
const apiVersionAllCompletions = 17;

/// `PATCH /labels/{id}` and `DELETE /labels/{id}`.
const apiVersionLabelEdit = 19;

/// `GET /me`, `GET /users` and `POST /users/invitations`.
const apiVersionUsers = 21;

/// Project members: `GET`/`POST /projects/{id}/members` and `DELETE …/members/{user}`.
const apiVersionMembers = 22;

/// Project invitations: `GET /invitations`, `POST /invitations/{project}/accept` and
/// `DELETE /invitations/{project}`.
const apiVersionProjectInvitations = 25;

/// `TaskPatch.continuesEdit`: the saves of one notes edit leave a single version.
const apiVersionContinuedNotes = 26;

/// `POST /projects`: a project without a directory.
const apiVersionCreateProject = 27;

/// The highest level the app uses: a server below it lacks something. A test checks that
/// no constant of this file is higher.
const apiVersionLatest = apiVersionCreateProject;

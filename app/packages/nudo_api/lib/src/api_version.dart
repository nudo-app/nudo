/// The API levels a client may need (ADR 0051): twins of `API_VERSION_*` in `nudo_core::api`.
/// A server that does not say its level is level 0.
const apiVersionDevices = 1;

/// Task dependencies.
const apiVersionDependencies = 2;

/// A client-chosen id for a new task (ADR 0068).
const apiVersionClientIds = 3;

/// Changing the key of a project (ADR 0071).
const apiVersionRekey = 4;

/// `GET /me`, `GET /users` and `POST /users/invitations`.
const apiVersionUsers = 21;

/// Project members: `GET`/`POST /projects/{id}/members` and `DELETE …/members/{user}`.
const apiVersionMembers = 22;

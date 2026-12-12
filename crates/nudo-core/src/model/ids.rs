use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Defines an id type: a transparent wrapper of a [`Uuid`] with a `UUIDv7` constructor,
/// `Display` and `FromStr`. Each id is a type of its own, so one can't be passed where
/// another is expected.
macro_rules! uuid_id {
    ($(#[$meta:meta])* $name:ident, $word:literal) => {
        $(#[$meta])*
        #[derive(
            Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
        )]
        #[serde(transparent)]
        #[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
        pub struct $name(Uuid);

        impl $name {
            /// A new id, ordered after the ones made before it.
            pub fn now_v7() -> Self {
                Self(Uuid::now_v7())
            }

            #[doc = concat!("The id that is this UUID. Nothing checks that a ", $word, " has it.")]
            pub const fn from_uuid(id: Uuid) -> Self {
                Self(id)
            }

            pub const fn as_uuid(self) -> Uuid {
                self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                fmt::Display::fmt(&self.0, f)
            }
        }

        /// Parses what [`Uuid::parse_str`] does: hyphenated or not, in either case.
        impl FromStr for $name {
            type Err = uuid::Error;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                s.parse().map($name)
            }
        }
    };
}

uuid_id! {
/// The id of a task: a `UUIDv7`, written as the hyphenated lowercase text of the UUID on the
/// wire, in `--json` output and in the database. It is a different type from
/// [`ProjectId`], so one can't be passed where the other is expected:
///
/// ```
/// use nudo_core::model::TaskId;
///
/// fn takes_task(_: TaskId) {}
/// takes_task(TaskId::now_v7());
/// ```
///
/// ```compile_fail,E0308
/// use nudo_core::model::{ProjectId, TaskId};
///
/// fn takes_task(_: TaskId) {}
/// takes_task(ProjectId::now_v7());
/// ```
///
/// `Default` is the nil UUID, which names no task.
TaskId, "task"
}

uuid_id! {
/// The id of a project: a `UUIDv7`, written like a [`TaskId`], and a different type from it,
/// so one can't be passed where the other is expected:
///
/// ```
/// use nudo_core::model::ProjectId;
///
/// fn takes_project(_: ProjectId) {}
/// takes_project(ProjectId::now_v7());
/// ```
///
/// ```compile_fail,E0308
/// use nudo_core::model::{ProjectId, TaskId};
///
/// fn takes_project(_: ProjectId) {}
/// takes_project(TaskId::now_v7());
/// ```
///
/// `Default` is the nil UUID, which names no project.
ProjectId, "project"
}

uuid_id! {
/// The id of a label: a `UUIDv7`, written like a [`TaskId`], and a type of its own.
/// `Default` is the nil UUID, which names no label.
LabelId, "label"
}

uuid_id! {
/// The id of a comment on a task: a `UUIDv7`, written like a [`TaskId`], and a type of its
/// own. `Default` is the nil UUID, which names no comment.
CommentId, "comment"
}

uuid_id! {
/// The id of a task's link to a remote item (ADR 0038): a `UUIDv7`, written like a
/// [`TaskId`], and a type of its own. `Default` is the nil UUID, which names no link.
LinkId, "link"
}

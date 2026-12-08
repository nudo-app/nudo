//! What a task's link to a remote item is, and the state the remote reports for it.

use serde::{Deserialize, Serialize};

/// What a linked remote item is. GitHub and Forgejo number issues and pull requests in one
/// sequence, Bitbucket does not, so the same number can be two items (ADR 0038).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "json-schema", schemars(extend("x-nudo-unknown" = "unknown")))]
pub enum LinkKind {
    Issue,
    /// A pull request, or a GitLab merge request.
    PullRequest,
    /// A web page that is no forge item, with no remote behind it (ADR 0094).
    Link,
    /// What a kind this build does not know reads as. Last: serde only takes `other` on
    /// the last variant. `parse` never gives it, so in the database it stays corrupt.
    #[serde(other)]
    Unknown,
}

impl LinkKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Issue => "issue",
            Self::PullRequest => "pull_request",
            Self::Link => "link",
            Self::Unknown => "unknown",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "issue" => Some(Self::Issue),
            "pull_request" => Some(Self::PullRequest),
            "link" => Some(Self::Link),
            _ => None,
        }
    }
}

/// The remote's state of a linked item, as the last sync heard it (ADR 0038, point 6).
/// `Unknown`, written `""`, is the state of a link added by hand, and the one that a state
/// this build does not know reads as.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "json-schema", schemars(extend("x-nudo-unknown" = "")))]
pub enum LinkState {
    Open,
    Closed,
    Merged,
    Deleted,
    /// Last: serde only takes `other` on the last variant.
    #[serde(rename = "", other)]
    Unknown,
}

impl LinkState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Closed => "closed",
            Self::Merged => "merged",
            Self::Deleted => "deleted",
            Self::Unknown => "",
        }
    }

    /// The state written `s`; anything else is `Unknown`.
    pub fn parse(s: &str) -> Self {
        match s {
            "open" => Self::Open,
            "closed" => Self::Closed,
            "merged" => Self::Merged,
            "deleted" => Self::Deleted,
            _ => Self::Unknown,
        }
    }
}

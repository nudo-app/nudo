//! The forges nudo parses (ADR 0094, point 1): one row per service, with the hosts it is
//! known by and the shape of the path of each kind of item. Adding a forge is adding a row.

use crate::model::LinkKind;

/// One segment of an item's path.
#[derive(Clone, Copy)]
enum Seg {
    /// This text, as is.
    Lit(&'static str),
    /// This text, as is, and part of the repo path (Azure DevOps Server's `tfs`).
    Keep(&'static str),
    /// One segment of the repo path.
    One,
    /// One segment of the repo path, written twice (Azure's short form, where the project
    /// and the repo share a name).
    Twice,
    /// One segment of the repo path, with a `~` before it (Bitbucket Data Center's
    /// `/users/<u>/`).
    User,
    /// One segment that is no part of the repo path.
    Skip,
    /// At least this many segments of the repo path, up to the literal that follows.
    Many(usize),
    /// The item's number (digits), where the pattern ends: what follows it is a view.
    Id,
    /// The item's id, letters and digits (Gitee's `I8ABCD`), where the pattern ends.
    Alnum,
}

use Seg::{Alnum, Id, Keep, Lit, Many, One, Skip, Twice, User};

/// The path of one kind of item.
struct Shape {
    pattern: &'static [Seg],
    kind: LinkKind,
    /// What the short reference writes before the id.
    marker: &'static str,
    /// Only this forge has such a path, so a host nobody knows is recognised by it.
    own: bool,
}

const fn pr(pattern: &'static [Seg], marker: &'static str, own: bool) -> Shape {
    Shape {
        pattern,
        kind: LinkKind::PullRequest,
        marker,
        own,
    }
}

const fn issue(pattern: &'static [Seg], marker: &'static str, own: bool) -> Shape {
    Shape {
        pattern,
        kind: LinkKind::Issue,
        marker,
        own,
    }
}

/// The canonical host of Azure DevOps, which every other host of the forge is rewritten to.
pub(super) const AZURE_HOST: &str = "dev.azure.com";

/// How a host and the path after it are rewritten to the forge's canonical form.
#[derive(Clone, Copy)]
enum Canon {
    None,
    /// Every host of the forge is this one (Launchpad's bugs and code hosts).
    Host(&'static str),
    /// `<org>.visualstudio.com/[DefaultCollection/]…` is `dev.azure.com/<org>/…`.
    VisualStudio,
    /// `<name>-review.googlesource.com` is `<name>.googlesource.com`, the clone host.
    Googlesource,
}

struct Forge {
    service: &'static str,
    /// The hosts it is known by; `*` at the start is any prefix.
    hosts: &'static [&'static str],
    canon: Canon,
    shapes: &'static [Shape],
}

/// `<o>/<r>/<marker>/<n>`, the path of most forges.
macro_rules! owner_repo {
    ($marker:literal, $kind:expr) => {
        Shape {
            pattern: &[One, One, Lit($marker), Id],
            kind: $kind,
            marker: $marker,
            own: false,
        }
    };
}

const PULL: Shape = owner_repo!("pull", LinkKind::PullRequest);
const PULLS: Shape = owner_repo!("pulls", LinkKind::PullRequest);
const ISSUES: Shape = owner_repo!("issues", LinkKind::Issue);

const FORGES: &[Forge] = &[
    Forge {
        service: "github",
        hosts: &["github.com"],
        canon: Canon::None,
        shapes: &[PULL, ISSUES],
    },
    Forge {
        service: "gitlab",
        hosts: &["gitlab.com"],
        canon: Canon::None,
        shapes: &[
            pr(
                &[Many(2), Lit("-"), Lit("merge_requests"), Id],
                "merge_requests",
                true,
            ),
            issue(&[Many(2), Lit("-"), Lit("issues"), Id], "issues", true),
            issue(
                &[Many(2), Lit("-"), Lit("work_items"), Id],
                "work_items",
                true,
            ),
        ],
    },
    Forge {
        service: "forgejo",
        hosts: &["codeberg.org"],
        canon: Canon::None,
        shapes: &[PULLS, ISSUES],
    },
    Forge {
        service: "gitea",
        hosts: &["gitea.com"],
        canon: Canon::None,
        shapes: &[PULLS, ISSUES],
    },
    Forge {
        service: "bitbucket",
        hosts: &["bitbucket.org"],
        canon: Canon::None,
        shapes: &[
            pr(
                &[One, One, Lit("pull-requests"), Id],
                "pull-requests",
                false,
            ),
            ISSUES,
        ],
    },
    Forge {
        service: "bitbucketserver",
        hosts: &[],
        canon: Canon::None,
        shapes: &[
            pr(
                &[
                    Lit("projects"),
                    One,
                    Lit("repos"),
                    One,
                    Lit("pull-requests"),
                    Id,
                ],
                "pull-requests",
                true,
            ),
            pr(
                &[
                    Lit("users"),
                    User,
                    Lit("repos"),
                    One,
                    Lit("pull-requests"),
                    Id,
                ],
                "pull-requests",
                true,
            ),
        ],
    },
    Forge {
        service: "azure",
        hosts: &["dev.azure.com", "*.visualstudio.com"],
        canon: Canon::VisualStudio,
        shapes: &[
            pr(
                &[One, One, Lit("_git"), One, Lit("pullrequest"), Id],
                "pullrequest",
                true,
            ),
            pr(
                &[One, Lit("_git"), Twice, Lit("pullrequest"), Id],
                "pullrequest",
                true,
            ),
            pr(
                &[
                    Keep("tfs"),
                    One,
                    One,
                    Lit("_git"),
                    One,
                    Lit("pullrequest"),
                    Id,
                ],
                "pullrequest",
                true,
            ),
            issue(
                &[One, Skip, Lit("_workitems"), Lit("edit"), Id],
                "workitems",
                true,
            ),
            issue(
                &[Keep("tfs"), One, Skip, Lit("_workitems"), Lit("edit"), Id],
                "workitems",
                true,
            ),
        ],
    },
    Forge {
        service: "gitee",
        hosts: &["gitee.com"],
        canon: Canon::None,
        shapes: &[
            PULLS,
            issue(&[One, One, Lit("issues"), Alnum], "issues", false),
        ],
    },
    Forge {
        service: "sourcehut",
        hosts: &["todo.sr.ht"],
        canon: Canon::None,
        shapes: &[issue(&[One, One, Id], "todo", false)],
    },
    Forge {
        service: "sourcehut",
        hosts: &["lists.sr.ht"],
        canon: Canon::None,
        shapes: &[pr(&[One, One, Lit("patches"), Id], "patches", false)],
    },
    Forge {
        service: "gerrit",
        hosts: &["*-review.googlesource.com", "review.opendev.org"],
        canon: Canon::Googlesource,
        shapes: &[pr(&[Lit("c"), Many(1), Lit("+"), Id], "c", true)],
    },
    Forge {
        service: "launchpad",
        hosts: &["bugs.launchpad.net", "launchpad.net", "code.launchpad.net"],
        canon: Canon::Host("launchpad.net"),
        shapes: &[
            pr(
                &[One, One, Lit("+git"), One, Lit("+merge"), Id],
                "+merge",
                false,
            ),
            issue(&[Skip, Lit("+bug"), Id], "+bug", false),
            issue(&[Lit("bugs"), Id], "+bug", false),
        ],
    },
    Forge {
        service: "pagure",
        hosts: &["pagure.io", "src.fedoraproject.org"],
        canon: Canon::None,
        shapes: &[
            pr(&[One, Lit("pull-request"), Id], "pull-request", false),
            pr(&[One, One, Lit("pull-request"), Id], "pull-request", false),
            issue(&[One, Lit("issue"), Id], "issue", false),
            issue(&[One, One, Lit("issue"), Id], "issue", false),
        ],
    },
];

/// The hosts that 0038 knew, whose paths keep being read by its rule first.
const LEGACY_HOSTS: [(&str, &str); 4] = [
    ("github.com", "github"),
    ("gitlab.com", "gitlab"),
    ("bitbucket.org", "bitbucket"),
    ("codeberg.org", "forgejo"),
];

/// What a path named: the item, with the host and the repo path in their canonical form.
pub(super) struct Matched {
    pub service: &'static str,
    pub host: String,
    pub repo: Vec<String>,
    pub kind: LinkKind,
    pub id: String,
    pub marker: &'static str,
}

/// The service that `host` is a known host of.
pub(super) fn service_of_host(host: &str) -> Option<&'static str> {
    rows_of_host(host).next().map(|f| f.service)
}

/// The service of a host that 0038 already knew.
pub(super) fn legacy_service(host: &str) -> Option<&'static str> {
    LEGACY_HOSTS
        .iter()
        .find(|(h, _)| *h == host)
        .map(|(_, s)| *s)
}

/// The hosts spelled out, for the message of an unknown host.
pub(super) fn known_hosts() -> Vec<&'static str> {
    let hosts = FORGES.iter().flat_map(|f| f.hosts.iter().copied());
    hosts.filter(|h| !h.starts_with('*')).collect()
}

fn host_matches(forge: &Forge, host: &str) -> bool {
    forge
        .hosts
        .iter()
        .any(|known| match known.strip_prefix('*') {
            Some(suffix) => host.len() > suffix.len() && host.ends_with(suffix),
            None => *known == host,
        })
}

fn rows_of_host(host: &str) -> impl Iterator<Item = &'static Forge> + '_ {
    FORGES.iter().filter(move |f| host_matches(f, host))
}

fn rows_of_service(service: &str) -> impl Iterator<Item = &'static Forge> + '_ {
    FORGES.iter().filter(move |f| f.service == service)
}

/// What `segments` of an item on `host` name, by the rows of the forge `host` belongs to.
pub(super) fn match_known_host(host: &str, segments: &[&str]) -> Option<Matched> {
    find(rows_of_host(host), host, segments, false)
}

/// The same by the rows of `service`, whatever the host.
pub(super) fn match_service(service: &str, host: &str, segments: &[&str]) -> Option<Matched> {
    find(rows_of_service(service), host, segments, false)
}

/// The same by the paths that only one forge has, for a host nobody knows.
pub(super) fn match_own_path(host: &str, segments: &[&str]) -> Option<Matched> {
    find(FORGES.iter(), host, segments, true)
}

fn find<'a>(
    rows: impl Iterator<Item = &'a Forge>,
    host: &str,
    segments: &[&str],
    own_only: bool,
) -> Option<Matched> {
    for forge in rows {
        let (host, segments) = if host_matches(forge, host) {
            canonical(forge.canon, host, segments)
        } else {
            (
                host.to_string(),
                segments.iter().map(ToString::to_string).collect(),
            )
        };
        let segments: Vec<&str> = segments.iter().map(String::as_str).collect();
        for shape in forge.shapes.iter().filter(|s| s.own || !own_only) {
            if let Some((repo, id)) = match_shape(shape.pattern, &segments) {
                return Some(Matched {
                    service: forge.service,
                    host,
                    repo,
                    kind: shape.kind,
                    id,
                    marker: shape.marker,
                });
            }
        }
    }
    None
}

/// `host` and `segments` in the canonical form of the forge `service`, as its rows write
/// the source of an item; `None` for a service that is not in the table.
pub(super) fn canonical_of(
    service: &str,
    host: &str,
    segments: &[&str],
) -> Option<(String, Vec<String>)> {
    let forge = rows_of_service(service).next()?;
    Some(canonical(forge.canon, host, segments))
}

fn canonical(canon: Canon, host: &str, segments: &[&str]) -> (String, Vec<String>) {
    let owned = || segments.iter().map(ToString::to_string).collect();
    match canon {
        Canon::None => (host.to_string(), owned()),
        Canon::Host(fixed) => (fixed.to_string(), owned()),
        Canon::Googlesource => (host.replacen("-review.", ".", 1), owned()),
        Canon::VisualStudio => match host.strip_suffix(".visualstudio.com") {
            Some(org) => {
                let rest = match segments {
                    [first, rest @ ..] if first.eq_ignore_ascii_case("DefaultCollection") => rest,
                    all => all,
                };
                let path = std::iter::once(org).chain(rest.iter().copied());
                (AZURE_HOST.to_string(), path.map(String::from).collect())
            }
            None => (host.to_string(), owned()),
        },
    }
}

/// The repo path and the id of `segments`, if they follow `pattern`.
fn match_shape(pattern: &[Seg], segments: &[&str]) -> Option<(Vec<String>, String)> {
    let mut repo = Vec::new();
    let mut at = 0;
    for (p, seg) in pattern.iter().enumerate() {
        let current = segments.get(at).copied();
        match *seg {
            Lit(text) => (current? == text).then_some(())?,
            Keep(text) => {
                (current? == text).then_some(())?;
                repo.push(text.to_string());
            }
            // A lone `-` is GitLab's separator, never a name.
            One => repo.push(current.filter(|s| *s != "-")?.to_string()),
            Twice => repo.extend([current?.to_string(), current?.to_string()]),
            User => repo.push(format!("~{}", current?)),
            Skip => {
                current?;
            }
            Many(min) => {
                let Some(Lit(next)) = pattern.get(p + 1) else {
                    unreachable!("a Many is followed by a literal");
                };
                let end = (at + min..segments.len()).find(|&i| segments[i] == *next)?;
                repo.extend(segments[at..end].iter().map(ToString::to_string));
                at = end;
                continue;
            }
            Id => {
                let id = current?;
                return digits(id).then(|| (repo, canonical_number(id)));
            }
            Alnum => {
                let id = current?;
                let ok = !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric());
                return ok.then(|| (repo, id.to_uppercase()));
            }
        }
        at += 1;
    }
    None
}

fn digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())
}

/// `number` without leading zeros (`"0"` if it is all zeros): two writings of the same
/// number would otherwise be two identities for one item.
pub(super) fn canonical_number(number: &str) -> String {
    let trimmed = number.trim_start_matches('0');
    if trimmed.is_empty() { "0" } else { trimmed }.to_string()
}

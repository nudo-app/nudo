//! The release notes shown after an update: what each version changed that a user notices,
//! kept in the catalogs, and when to show them.
//!
//! The notes are written by hand, a few lines per version and in every language, in the PR
//! that releases it (`docs/release.md`). Only the semver counts to tell versions apart:
//! the `+commit` that `nudo_core::VERSION` carries is dropped (ADR 0162).

/// A change, as the keys of its title and of its description in the catalog, and the
/// functions that read them. `fl!` takes literal keys only, so each note spells both.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the keys are only read by the test that checks the catalogs"
    )
)]
pub struct Note {
    pub title_key: &'static str,
    pub body_key: &'static str,
    pub title: fn() -> String,
    pub body: fn() -> String,
}

/// What a release asks of a self-hosted server, compared with the previous one. It is the last
/// line of the version's section in `CHANGELOG.md`, in English, and the TUI does not show it
/// (ADR 2026-12-25-each-release-says-whether-the-server-needs-updating).
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the reasons are only read by the test that checks the changelog"
    )
)]
pub enum ServerChange {
    /// Nothing that reaches `nudod` changed: no need to update it.
    Unchanged,
    /// `nudod` changed at the same API level: why updating it is worth it.
    Recommended(&'static str),
    /// The API level went up: what needs the new server.
    Needed(&'static str),
}

/// The notes of one version, in the order they show.
pub struct Release {
    /// The semver, as `X.Y.Z`.
    pub version: &'static str,
    pub notes: &'static [Note],
    /// Required, so that whoever adds the row has to choose.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "only read by the test that checks the changelog")
    )]
    pub server: ServerChange,
}

/// Every version, newest first. A release with nothing a user notices has no notes, and the
/// TUI says nothing about it. The release PR adds its row, the keys
/// `news-<x>-<y>-<z>-<n>-title` and `-body` to every catalog, and the section of
/// `CHANGELOG.md` with the English notes (ADR 0170) and the line about the server.
pub const RELEASES: &[Release] = &[
    Release {
        version: "0.5.0",
        server: ServerChange::Needed(
            "sharing projects, subtasks below the second level and projects without a folder",
        ),
        notes: &[
            Note {
                title_key: "news-0-5-0-1-title",
                body_key: "news-0-5-0-1-body",
                title: || fl!("news-0-5-0-1-title"),
                body: || fl!("news-0-5-0-1-body"),
            },
            Note {
                title_key: "news-0-5-0-2-title",
                body_key: "news-0-5-0-2-body",
                title: || fl!("news-0-5-0-2-title"),
                body: || fl!("news-0-5-0-2-body"),
            },
            Note {
                title_key: "news-0-5-0-3-title",
                body_key: "news-0-5-0-3-body",
                title: || fl!("news-0-5-0-3-title"),
                body: || fl!("news-0-5-0-3-body"),
            },
            Note {
                title_key: "news-0-5-0-4-title",
                body_key: "news-0-5-0-4-body",
                title: || fl!("news-0-5-0-4-title"),
                body: || fl!("news-0-5-0-4-body"),
            },
            Note {
                title_key: "news-0-5-0-5-title",
                body_key: "news-0-5-0-5-body",
                title: || fl!("news-0-5-0-5-title"),
                body: || fl!("news-0-5-0-5-body"),
            },
        ],
    },
    Release {
        version: "0.4.3",
        server: ServerChange::Recommended("`nudo watch --since` needs it to resume"),
        notes: &[
            Note {
                title_key: "news-0-4-3-1-title",
                body_key: "news-0-4-3-1-body",
                title: || fl!("news-0-4-3-1-title"),
                body: || fl!("news-0-4-3-1-body"),
            },
            Note {
                title_key: "news-0-4-3-2-title",
                body_key: "news-0-4-3-2-body",
                title: || fl!("news-0-4-3-2-title"),
                body: || fl!("news-0-4-3-2-body"),
            },
            Note {
                title_key: "news-0-4-3-3-title",
                body_key: "news-0-4-3-3-body",
                title: || fl!("news-0-4-3-3-title"),
                body: || fl!("news-0-4-3-3-body"),
            },
            Note {
                title_key: "news-0-4-3-4-title",
                body_key: "news-0-4-3-4-body",
                title: || fl!("news-0-4-3-4-title"),
                body: || fl!("news-0-4-3-4-body"),
            },
        ],
    },
    Release {
        version: "0.4.2",
        server: ServerChange::Unchanged,
        notes: &[
            Note {
                title_key: "news-0-4-2-1-title",
                body_key: "news-0-4-2-1-body",
                title: || fl!("news-0-4-2-1-title"),
                body: || fl!("news-0-4-2-1-body"),
            },
            Note {
                title_key: "news-0-4-2-2-title",
                body_key: "news-0-4-2-2-body",
                title: || fl!("news-0-4-2-2-title"),
                body: || fl!("news-0-4-2-2-body"),
            },
        ],
    },
    Release {
        version: "0.4.1",
        server: ServerChange::Unchanged,
        notes: &[Note {
            title_key: "news-0-4-1-1-title",
            body_key: "news-0-4-1-1-body",
            title: || fl!("news-0-4-1-1-title"),
            body: || fl!("news-0-4-1-1-body"),
        }],
    },
    Release {
        version: "0.4.0",
        server: ServerChange::Recommended("it keeps the `open` stage first"),
        notes: &[
            Note {
                title_key: "news-0-4-0-1-title",
                body_key: "news-0-4-0-1-body",
                title: || fl!("news-0-4-0-1-title"),
                body: || fl!("news-0-4-0-1-body"),
            },
            Note {
                title_key: "news-0-4-0-2-title",
                body_key: "news-0-4-0-2-body",
                title: || fl!("news-0-4-0-2-title"),
                body: || fl!("news-0-4-0-2-body"),
            },
            Note {
                title_key: "news-0-4-0-3-title",
                body_key: "news-0-4-0-3-body",
                title: || fl!("news-0-4-0-3-title"),
                body: || fl!("news-0-4-0-3-body"),
            },
        ],
    },
    Release {
        version: "0.3.1",
        server: ServerChange::Unchanged,
        notes: &[Note {
            title_key: "news-0-3-1-1-title",
            body_key: "news-0-3-1-1-body",
            title: || fl!("news-0-3-1-1-title"),
            body: || fl!("news-0-3-1-1-body"),
        }],
    },
    Release {
        version: "0.3.0",
        server: ServerChange::Unchanged,
        notes: &[
            Note {
                title_key: "news-0-3-0-1-title",
                body_key: "news-0-3-0-1-body",
                title: || fl!("news-0-3-0-1-title"),
                body: || fl!("news-0-3-0-1-body"),
            },
            Note {
                title_key: "news-0-3-0-2-title",
                body_key: "news-0-3-0-2-body",
                title: || fl!("news-0-3-0-2-title"),
                body: || fl!("news-0-3-0-2-body"),
            },
            Note {
                title_key: "news-0-3-0-3-title",
                body_key: "news-0-3-0-3-body",
                title: || fl!("news-0-3-0-3-title"),
                body: || fl!("news-0-3-0-3-body"),
            },
        ],
    },
];

/// A version's notes, read in the language in use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    /// The semver, as `X.Y.Z`.
    pub version: String,
    pub entries: Vec<Entry>,
}

/// A change: a bold title and a line or two under it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub title: String,
    pub body: String,
}

/// What opening the TUI does about the notes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Start {
    /// Nothing: no news, an older build than the one that was seen, or a build that does not
    /// open them by itself.
    Nothing,
    /// Remember this version as seen, with nothing to show.
    Remember(String),
    /// Show these sections, newest first; the version is remembered when they close.
    Show(Vec<Section>, String),
}

/// The `(major, minor, patch)` of a version, without `-pre-release` or `+build`.
pub fn semver(version: &str) -> Option<(u64, u64, u64)> {
    let core = version.split(['+', '-']).next()?;
    let mut parts = core.split('.').map(|part| part.parse::<u64>().ok());
    let found = (parts.next()??, parts.next()??, parts.next()??);
    parts.next().is_none().then_some(found)
}

fn section(release: &Release) -> Section {
    Section {
        version: release.version.to_owned(),
        entries: (release.notes.iter())
            .map(|note| Entry {
                title: (note.title)(),
                body: (note.body)(),
            })
            .collect(),
    }
}

/// What to do on opening, with `seen` the last version whose notes were shown (empty on the
/// first run), `current` the running version, and `opens` whether this build may open the
/// dialog by itself (a development build or an archive downloaded by hand may not).
///
/// A first run shows nothing and remembers the version, so a new install does not read the
/// history. After an update, the notes of every version in between that has some show,
/// newest first.
pub fn at_start(table: &[Release], seen: &str, current: &str, opens: bool) -> Start {
    let Some(now) = semver(current) else {
        return Start::Nothing;
    };
    if !opens {
        return Start::Nothing;
    }
    let remember = format!("{}.{}.{}", now.0, now.1, now.2);
    if seen.is_empty() {
        return Start::Remember(remember);
    }
    let Some(before) = semver(seen) else {
        return Start::Remember(remember);
    };
    if before >= now {
        return Start::Nothing;
    }
    let news: Vec<Section> = (table.iter())
        .filter(|release| {
            semver(release.version).is_some_and(|v| before < v && v <= now)
                && !release.notes.is_empty()
        })
        .map(section)
        .collect();
    if news.is_empty() {
        Start::Remember(remember)
    } else {
        Start::Show(news, remember)
    }
}

/// The notes of the newest version that has some and is not newer than `current`, for the key
/// that shows them again: empty when none does.
pub fn latest(table: &[Release], current: &str) -> Vec<Section> {
    let Some(now) = semver(current) else {
        return Vec::new();
    };
    (table.iter())
        .filter(|release| semver(release.version).is_some_and(|v| v <= now))
        .filter(|release| !release.notes.is_empty())
        .max_by_key(|release| semver(release.version))
        .map(section)
        .into_iter()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOTE: Note = Note {
        title_key: "news-test-title",
        body_key: "news-test-body",
        title: || "Title".to_owned(),
        body: || "Body".to_owned(),
    };

    fn release(version: &'static str, notes: &'static [Note]) -> Release {
        Release {
            version,
            notes,
            server: ServerChange::Unchanged,
        }
    }

    /// The last line of a version's section in `CHANGELOG.md`.
    fn server_line(server: &ServerChange) -> String {
        let says = match server {
            ServerChange::Unchanged => "no changes, no need to update it".to_owned(),
            ServerChange::Recommended(reason) => format!("update recommended: {reason}"),
            ServerChange::Needed(feature) => format!("update needed for {feature}"),
        };
        format!("**Server (nudod):** {says}.")
    }

    #[test]
    fn the_server_line_says_each_of_the_three_cases() {
        assert_eq!(
            server_line(&ServerChange::Unchanged),
            "**Server (nudod):** no changes, no need to update it."
        );
        assert_eq!(
            server_line(&ServerChange::Recommended("it fixes a bug")),
            "**Server (nudod):** update recommended: it fixes a bug."
        );
        assert_eq!(
            server_line(&ServerChange::Needed("members")),
            "**Server (nudod):** update needed for members."
        );
    }

    /// Every release says something about the server, so every version has a row, even one
    /// without notes.
    #[test]
    fn the_running_version_has_a_row() {
        let current = semver(nudo_core::SEMVER);
        assert!(
            RELEASES.iter().any(|r| semver(r.version) == current),
            "no row in RELEASES for {}",
            nudo_core::SEMVER
        );
    }

    fn table() -> Vec<Release> {
        vec![
            release("0.4.0", &[NOTE]),
            release("0.3.1", &[]),
            release("0.3.0", &[NOTE, NOTE]),
            release("0.2.0", &[NOTE]),
        ]
    }

    fn shown(start: Start) -> Vec<String> {
        match start {
            Start::Show(sections, _) => sections.into_iter().map(|s| s.version).collect(),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn the_build_and_the_pre_release_do_not_count() {
        assert_eq!(semver("0.3.0+abc1234"), Some((0, 3, 0)));
        assert_eq!(semver("0.3.0-rc.1"), Some((0, 3, 0)));
        assert_eq!(semver("12.0.7"), Some((12, 0, 7)));
        for bad in ["", "1.2", "1.2.3.4", "a.b.c", "1..3"] {
            assert_eq!(semver(bad), None, "{bad}");
        }
        assert!(semver("0.10.0") > semver("0.9.0"), "numbers, not text");
    }

    #[test]
    fn a_first_run_shows_nothing_and_remembers_the_version() {
        assert_eq!(
            at_start(&table(), "", "0.4.0+abc", true),
            Start::Remember("0.4.0".to_owned())
        );
    }

    #[test]
    fn an_update_shows_the_versions_in_between_that_have_notes_newest_first() {
        let start = at_start(&table(), "0.2.0", "0.4.0+abc", true);
        assert_eq!(shown(start), ["0.4.0", "0.3.0"]);
        let start = at_start(&table(), "0.3.0", "0.4.0", true);
        assert_eq!(shown(start), ["0.4.0"]);
    }

    #[test]
    fn a_version_that_is_not_there_yet_is_left_out() {
        let start = at_start(&table(), "0.2.0", "0.3.5", true);
        assert_eq!(shown(start), ["0.3.0"]);
    }

    #[test]
    fn an_update_without_notes_only_remembers_the_version() {
        assert_eq!(
            at_start(&table(), "0.3.0", "0.3.1", true),
            Start::Remember("0.3.1".to_owned())
        );
        assert_eq!(
            at_start(&[], "0.1.0", "0.3.1", true),
            Start::Remember("0.3.1".to_owned())
        );
    }

    #[test]
    fn the_same_or_a_later_version_seen_shows_nothing() {
        assert_eq!(at_start(&table(), "0.4.0", "0.4.0+x", true), Start::Nothing);
        assert_eq!(at_start(&table(), "0.5.0", "0.4.0", true), Start::Nothing);
    }

    #[test]
    fn a_build_that_does_not_open_them_leaves_everything_as_it_is() {
        assert_eq!(at_start(&table(), "", "0.4.0+x", false), Start::Nothing);
        assert_eq!(at_start(&table(), "0.2.0", "0.4.0", false), Start::Nothing);
    }

    #[test]
    fn a_seen_version_that_does_not_parse_is_replaced() {
        assert_eq!(
            at_start(&table(), "garbage", "0.4.0", true),
            Start::Remember("0.4.0".to_owned())
        );
        assert_eq!(at_start(&table(), "0.2.0", "garbage", true), Start::Nothing);
    }

    #[test]
    fn the_key_shows_the_newest_notes_the_running_version_has() {
        let versions = |current| -> Vec<String> {
            latest(&table(), current)
                .into_iter()
                .map(|s| s.version)
                .collect()
        };
        assert_eq!(versions("0.4.0+x"), ["0.4.0"]);
        assert_eq!(versions("0.3.5"), ["0.3.0"]);
        assert_eq!(versions("0.1.0"), Vec::<String>::new());
        assert_eq!(latest(&table(), "0.3.0")[0].entries.len(), 2);
        assert_eq!(latest(&table(), "0.3.0")[0].entries[0].title, "Title");
    }

    /// The keys of the real table are in every catalog, and every `news-` key of English is
    /// in the table: a release with notes in one language and not in another, or notes that
    /// nothing shows, fails here.
    #[test]
    fn every_note_of_the_table_is_in_every_catalog_and_the_other_way_round() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("i18n");
        let wanted: Vec<&str> = RELEASES
            .iter()
            .flat_map(|release| release.notes)
            .flat_map(|note| [note.title_key, note.body_key])
            .collect();
        let mut problems = Vec::new();
        let mut checked = 0;
        for dir in std::fs::read_dir(&root).unwrap() {
            let dir = dir.unwrap().path();
            if !dir.is_dir() {
                continue;
            }
            checked += 1;
            let source = std::fs::read_to_string(dir.join("nudo.ftl")).unwrap();
            let keys: Vec<&str> = source
                .lines()
                .filter_map(|line| line.split_once(" = ").map(|(key, _)| key))
                .collect();
            for key in &wanted {
                if !keys.contains(key) {
                    problems.push(format!("{}: missing {key}", dir.display()));
                }
            }
            for key in keys.iter().filter(|key| key.starts_with("news-")) {
                if !wanted.contains(key) {
                    problems.push(format!("{}: {key} is in no release", dir.display()));
                }
            }
        }
        assert_eq!(checked, crate::i18n::LANGUAGES.len(), "every catalog");
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }

    #[test]
    fn the_table_is_newest_first_and_every_version_parses() {
        let versions: Vec<_> = RELEASES.iter().map(|r| semver(r.version)).collect();
        assert!(versions.iter().all(Option::is_some));
        assert!(versions.windows(2).all(|pair| pair[0] > pair[1]));
    }

    /// `CHANGELOG.md` has the English notes of every release and its line about the server, as
    /// the GitHub Release shows them: one `## v<version>` section per row of the table, newest
    /// first, none more.
    /// cargo-dist does not fail when a section is missing, so this is the only guard.
    #[test]
    fn the_changelog_has_the_english_notes_of_every_release() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../CHANGELOG.md");
        let source = std::fs::read_to_string(&path).unwrap();
        let mut sections: Vec<(&str, String)> = Vec::new();
        for line in source.lines() {
            if let Some(heading) = line.strip_prefix("## ") {
                sections.push((heading.trim(), String::new()));
            } else {
                // What comes before the first heading is not a section.
                if let Some((_, body)) = sections.last_mut() {
                    body.push_str(line);
                    body.push('\n');
                }
            }
        }
        let headings: Vec<&str> = sections.iter().map(|(heading, _)| *heading).collect();
        let wanted: Vec<String> = RELEASES.iter().map(|r| format!("v{}", r.version)).collect();
        assert_eq!(headings, wanted, "the versions of CHANGELOG.md");
        for (release, (_, body)) in RELEASES.iter().zip(&sections) {
            let expected = release
                .notes
                .iter()
                .map(|note| format!("**{}**\n\n{}", (note.title)(), (note.body)()))
                .chain([server_line(&release.server)])
                .collect::<Vec<_>>()
                .join("\n\n");
            assert_eq!(
                body.trim(),
                expected,
                "the section of v{} must be:\n\n## v{}\n\n{expected}\n",
                release.version,
                release.version
            );
        }
    }
}

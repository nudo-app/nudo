use std::path::Path;

use nudo_core::config::tilde;
use nudo_core::model::{InitOutcome, Label, LabelSummary, Project, ProjectKind};
use nudo_core::project::ProjectIdentity;
use nudo_core::text::escape_line;

use super::Style;
use crate::commands::projects::{ProjectRow, is_gone};
use crate::i18n::project_name;
use crate::width::{display_width, pad_to_width};

/// A directory as printed for a person, its control characters escaped.
pub fn shown_path(path: &Path) -> String {
    escape_line(&path.display().to_string()).into_owned()
}

/// The lines of `nudo projects`, with the name column padded to the display width of the
/// widest name (names are user content and may hold wide characters). With `show_paths`,
/// each project is followed by its paths on this machine.
pub fn project_table(rows: &[ProjectRow], show_paths: bool, style: &Style) -> String {
    if rows.is_empty() {
        return style.dim(&fl!("cli-no-projects"));
    }
    let width = rows
        .iter()
        .map(|row| display_width(&project_name(&row.summary.project)))
        .max()
        .unwrap_or(0);
    rows.iter()
        .map(|row| {
            let p = row.summary;
            let mut line = format!(
                "{}  {:>3}  {}",
                pad_to_width(&project_name(&p.project), width),
                p.open_tasks,
                style.dim(&escape_line(&p.project.key))
            );
            if p.project.shared {
                line = format!("{line}  {}", style.dim(&fl!("cli-project-shared-mark")));
            }
            let mut lines = vec![if row.missing_path {
                format!("{line}  {}", fl!("cli-project-path-missing"))
            } else {
                line
            }];
            if show_paths {
                lines.extend(row.paths.iter().map(|path| path_line(path, style)));
            }
            lines.join("\n")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The lines of `nudo labels`: each label with its open tasks and its description, the
/// counts lined up after the widest name.
pub fn label_table(labels: &[LabelSummary], style: &Style) -> String {
    if labels.is_empty() {
        return style.dim(&fl!("cli-no-labels"));
    }
    let width = labels
        .iter()
        .map(|l| display_width(&escape_line(&l.label.name)))
        .max()
        .unwrap_or(0);
    labels
        .iter()
        .map(|l| {
            let pad = width - display_width(&escape_line(&l.label.name));
            let line = format!(
                "{}{}  {:>3}",
                style.label(&l.label),
                " ".repeat(pad),
                l.open_tasks
            );
            if l.label.description.is_empty() {
                line
            } else {
                format!("{line}  {}", style.dim(&escape_line(&l.label.description)))
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// A path under its project in `nudo projects --paths`.
fn path_line(path: &str, style: &Style) -> String {
    let line = format!("  {}", style.dim(&escape_line(&tilde(Path::new(path)))));
    if is_gone(path) {
        format!("{line}  {}", fl!("cli-project-path-missing"))
    } else {
        line
    }
}

/// `nudo init`: the project made of the directory `identity` describes, the project
/// around it, and the projects inside it.
pub fn project_initialized(
    outcome: &InitOutcome,
    identity: &ProjectIdentity,
    style: &Style,
) -> String {
    let git = identity.kind == ProjectKind::Git;
    let name = style.bold(&project_name(&outcome.project));
    let mut out = vec![if git {
        fl!("cli-project-git", name = name)
    } else {
        let path = shown_path(&identity.root);
        fl!("cli-project-at", name = name, path = path)
    }];
    if let Some(parent) = &outcome.parent {
        out.push(inside_notice(&project_name(parent), style));
    }
    if !outcome.nested_paths.is_empty() {
        out.push(if git {
            fl!("cli-project-took-over")
        } else {
            fl!("cli-project-keeps-nested")
        });
        let nested = outcome.nested_paths.iter();
        out.extend(nested.map(|p| format!("  {}", escape_line(p))));
    }
    out.join("\n")
}

/// `nudo link`: `project` is now at `root`, as one more path when it was `attached` (it
/// had none on this machine) or in place of a path that is gone. `parent` is the project
/// around `root`, if any.
pub fn project_linked(
    project: &Project,
    root: &Path,
    parent: Option<&str>,
    attached: bool,
    style: &Style,
) -> String {
    let name = style.bold(&project_name(project));
    let path = shown_path(root);
    let mut out = vec![if attached {
        fl!("cli-project-now-also-at", name = name, path = path)
    } else {
        fl!("cli-project-now-at", name = name, path = path)
    }];
    out.extend(parent.map(|parent| inside_notice(parent, style)));
    out.join("\n")
}

/// `nudo rename`: `old` is now called as `new` says.
pub fn project_renamed(old: &Project, new: &Project, style: &Style) -> String {
    fl!(
        "cli-project-renamed",
        old = project_name(old).into_owned(),
        new = style.bold(&project_name(new))
    )
}

/// `nudo projects rm`: `project` is gone.
pub fn project_deleted(project: &Project, style: &Style) -> String {
    fl!(
        "cli-project-deleted",
        name = style.bold(&project_name(project))
    )
}

/// `nudo labels rename`.
pub fn label_renamed(old: &Label, new: &Label, style: &Style) -> String {
    fl!(
        "cli-label-renamed",
        old = escape_line(&old.name).into_owned(),
        new = style.label(new)
    )
}

/// `nudo labels color`: the label in its new color.
pub fn label_recolored(label: &Label, style: &Style) -> String {
    fl!(
        "cli-label-recolored",
        name = style.label(label),
        color = label.color.to_string()
    )
}

/// `nudo labels rm`: `label` is gone.
pub fn label_deleted(label: &Label, style: &Style) -> String {
    fl!("cli-label-deleted", name = style.label(label))
}

/// A project sits inside another, `parent`, whose tasks stay there.
fn inside_notice(parent: &str, style: &Style) -> String {
    fl!("cli-project-inside", parent = style.bold(parent))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use chrono::Utc;
    use nudo_core::model::{ProjectId, ProjectSummary, Rgb};

    use super::*;
    use crate::output::tests::{label, plain};

    fn project(name: &str, kind: ProjectKind) -> Project {
        Project {
            id: ProjectId::now_v7(),
            key: "KEY".into(),
            name: name.into(),
            kind,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            archived_at: None,
            stages: Vec::new(),
            role: nudo_core::model::Role::Owner,
            shared: false,
        }
    }

    fn summary(name: &str) -> ProjectSummary {
        ProjectSummary {
            project: project(name, ProjectKind::Git),
            open_tasks: 7,
            overdue_tasks: 0,
        }
    }

    #[test]
    fn project_names_line_up_by_display_width() {
        let summaries = ["nudo", "收件箱", "项目 a"].map(summary);
        let rows: Vec<ProjectRow> = summaries
            .iter()
            .map(|summary| ProjectRow {
                summary,
                paths: Vec::new(),
                missing_path: false,
            })
            .collect();
        let table = project_table(&rows, false, &plain());
        let columns: Vec<usize> = table
            .lines()
            .map(|line| display_width(&line[..line.find("KEY").unwrap()]))
            .collect();
        assert_eq!(columns.len(), 3, "{table}");
        assert!(columns.iter().all(|c| *c == columns[0]), "{table}");
    }

    #[test]
    fn project_table_marks_missing_paths_and_says_when_there_are_none() {
        assert_eq!(project_table(&[], true, &plain()), "No projects.");
        let summary = summary("notes");
        let rows = [ProjectRow {
            summary: &summary,
            paths: vec!["/nudo-test/gone"],
            missing_path: true,
        }];
        assert_eq!(
            project_table(&rows, false, &plain()),
            "notes    7  KEY  (path missing, see `nudo link`)"
        );
        assert_eq!(
            project_table(&rows, true, &plain()),
            "notes    7  KEY  (path missing, see `nudo link`)\n  \
             /nudo-test/gone  (path missing, see `nudo link`)"
        );
    }

    fn identity(kind: ProjectKind, root: &str) -> ProjectIdentity {
        ProjectIdentity {
            key: root.into(),
            aliases: Vec::new(),
            name: "notes".into(),
            kind,
            root: PathBuf::from(root),
        }
    }

    #[test]
    fn project_initialized_names_the_project_its_parent_and_the_nested_ones() {
        let outcome = InitOutcome {
            project: project("notes", ProjectKind::Dir),
            nested_paths: vec!["/home/me/notes/a\u{1b}[2J".into()],
            parent: Some(project("home", ProjectKind::Dir)),
        };
        assert_eq!(
            project_initialized(
                &outcome,
                &identity(ProjectKind::Dir, "/home/me/notes"),
                &plain()
            ),
            "Project notes at /home/me/notes\n\
             It is inside project home, whose tasks stay there.\n\
             These projects inside it keep their own tasks:\n  \
             /home/me/notes/a\\u{1b}[2J"
        );
        let repo = InitOutcome {
            parent: None,
            ..outcome
        };
        assert_eq!(
            project_initialized(&repo, &identity(ProjectKind::Git, "/src/nudo"), &plain()),
            "notes is a git repo: it is a project already.\n\
             The repo took over these projects; their tasks only show in global views:\n  \
             /home/me/notes/a\\u{1b}[2J"
        );
        let alone = InitOutcome {
            nested_paths: Vec::new(),
            ..repo
        };
        assert_eq!(
            project_initialized(&alone, &identity(ProjectKind::Git, "/src/nudo"), &plain()),
            "notes is a git repo: it is a project already."
        );
    }

    #[test]
    fn project_linked_says_whether_the_path_was_added_or_replaced() {
        let notes = project("notes", ProjectKind::Dir);
        let root = Path::new("/home/me/notes");
        assert_eq!(
            project_linked(&notes, root, None, true, &plain()),
            "Project notes is now also at /home/me/notes"
        );
        assert_eq!(
            project_linked(&notes, root, Some("home"), false, &plain()),
            "Project notes is now at /home/me/notes\n\
             It is inside project home, whose tasks stay there."
        );
    }

    #[test]
    fn label_table_lines_up_counts_and_shows_descriptions() {
        assert_eq!(label_table(&[], &plain()), "No labels.");
        let summary = |name: &str, open_tasks, description: &str| LabelSummary {
            label: label(name, Rgb::new(0, 0x75, 0xca), description),
            open_tasks,
        };
        let labels = [
            summary("bug", 3, "Something is broken"),
            summary("优先级", 12, ""),
        ];
        assert_eq!(
            label_table(&labels, &plain()),
            "[bug]       3  Something is broken\n[优先级]   12"
        );
    }

    #[test]
    fn project_renamed_escapes_the_old_name() {
        let old = project("old\u{7}name", ProjectKind::Dir);
        let new = project("new", ProjectKind::Dir);
        assert_eq!(
            project_renamed(&old, &new, &plain()),
            "Renamed old\\u{7}name to new"
        );
    }
}

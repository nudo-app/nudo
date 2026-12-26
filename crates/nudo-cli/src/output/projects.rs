use std::path::Path;

use nudo_core::config::tilde;
use nudo_core::model::{InitOutcome, Label, LabelSummary, Project, ProjectId, ProjectKind};
use nudo_core::project::ProjectIdentity;
use nudo_core::text::escape_line;

use super::Style;
use super::table::{Cell, Table};
use crate::commands::projects::{ProjectRow, is_gone};
use crate::i18n::project_name;

/// A directory as printed for a person, its control characters escaped.
pub fn shown_path(path: &Path) -> String {
    escape_line(&path.display().to_string()).into_owned()
}

/// Whether `key` is the one the server gives `project` when no repo or directory has one:
/// an internal key, never shown to a person.
pub(crate) fn is_no_folder_key(project: ProjectId, key: &str) -> bool {
    key.strip_prefix("project:")
        .is_some_and(|id| id == project.to_string())
}

/// The lines of `nudo projects`, with the name column padded to the display width of the
/// widest name (names are user content and may hold wide characters). With `show_paths`,
/// each project is followed by its paths on this machine. In colour, a git repo's name is
/// bold, the inbox is set apart in the accent colour and a count of nothing is dimmed.
pub fn project_table(rows: &[ProjectRow], show_paths: bool, style: &Style) -> String {
    if rows.is_empty() {
        return style.dim(&fl!("cli-no-projects"));
    }
    let mut table = Table::new(2).right(1);
    for row in rows {
        let p = row.summary;
        let name = project_name(&p.project);
        let painted = match p.project.kind {
            ProjectKind::Git => style.bold(&name),
            ProjectKind::Inbox => style.accent(&name),
            _ => name.to_string(),
        };
        let (key_text, key_painted) = key_cell(row, style);
        table.row([
            Cell::painted(&name, painted),
            count_cell(p.open_tasks, style),
            Cell::painted(&key_text, key_painted),
        ]);
    }
    // The paths sit under their project, which a table does not know: the rows come back
    // as lines and each project's paths are put after its own.
    let rendered = table.render();
    let mut out = Vec::new();
    for (line, row) in rendered.lines().zip(rows) {
        out.push(line.to_string());
        if show_paths {
            out.extend(row.paths.iter().map(|path| path_line(path, style)));
        }
    }
    out.join("\n")
}

/// The last column of a project in `nudo projects`: its key and what else there is to say
/// about it, as plain text and as painted.
fn key_cell(row: &ProjectRow, style: &Style) -> (String, String) {
    let p = row.summary;
    // A project with no key of its own says that it has no folder, unless it was given one
    // here since: then `--paths` shows it.
    let key = if !is_no_folder_key(p.project.id, &p.project.key) {
        Some(escape_line(&p.project.key))
    } else if row.paths.is_empty() {
        Some(fl!("cli-project-no-folder").into())
    } else {
        None
    };
    let mut notes: Vec<(String, String)> = Vec::new();
    if let Some(key) = key {
        notes.push((key.to_string(), style.dim(&key)));
    }
    if p.project.shared {
        let shared = fl!("cli-project-shared-mark");
        let painted = style.dim(&shared);
        notes.push((shared, painted));
    }
    if row.missing_path {
        let missing = fl!("cli-project-path-missing");
        let painted = style.warning(&missing);
        notes.push((missing, painted));
    }
    let (text, painted): (Vec<_>, Vec<_>) = notes.into_iter().unzip();
    (text.join("  "), painted.join("  "))
}

/// A count of open tasks, at least three wide; dimmed when it is nothing.
fn count_cell(count: impl std::fmt::Display, style: &Style) -> Cell {
    let text = format!("{count:>3}");
    let number = text.trim_start();
    let painted = if number == "0" {
        style.dim(number)
    } else {
        style.accent(number)
    };
    let pad = " ".repeat(text.len() - number.len());
    Cell::painted(&text, format!("{pad}{painted}"))
}

/// The lines of `nudo labels`: each label with its open tasks and its description, the
/// counts lined up after the widest name.
pub fn label_table(labels: &[LabelSummary], style: &Style) -> String {
    if labels.is_empty() {
        return style.dim(&fl!("cli-no-labels"));
    }
    let mut table = Table::new(2).right(1);
    for l in labels {
        let pill = format!("[{}]", escape_line(&l.label.name));
        let mut cells = vec![
            Cell::painted(&pill, style.label(&l.label)),
            count_cell(l.open_tasks, style),
        ];
        if !l.label.description.is_empty() {
            let description = escape_line(&l.label.description);
            cells.push(Cell::painted(&description, style.dim(&description)));
        }
        table.row(cells);
    }
    table.render()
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
    use crate::width::display_width;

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
    fn the_key_of_a_project_with_no_folder_is_recognised() {
        let id = ProjectId::now_v7();
        assert!(is_no_folder_key(id, &format!("project:{id}")));
        assert!(!is_no_folder_key(
            id,
            &format!("project:{}", ProjectId::now_v7())
        ));
        assert!(!is_no_folder_key(id, "project:notes"));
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

    #[test]
    fn colour_does_not_move_the_columns_of_projects_and_labels() {
        let git = summary("nudo");
        let mut inbox = summary("inbox");
        inbox.project.kind = ProjectKind::Inbox;
        inbox.open_tasks = 0;
        let rows = [&git, &inbox].map(|summary| ProjectRow {
            summary,
            paths: vec!["/nudo-test/p"],
            missing_path: false,
        });
        let coloured = project_table(&rows, true, &Style::coloured());
        assert_eq!(strip(&coloured), project_table(&rows, true, &plain()));
        // Git: bold name. Inbox: accent name and a dimmed zero.
        assert!(coloured.starts_with("\x1b[1mnudo\x1b[0m"), "{coloured:?}");
        assert!(coloured.contains("\x1b[2m0\x1b[0m"), "{coloured:?}");

        let labels = [LabelSummary {
            label: label("bug", Rgb::new(0, 0x75, 0xca), "Broken"),
            open_tasks: 3,
        }];
        let coloured = label_table(&labels, &Style::coloured());
        // The pill's brackets become its padding, which takes the same width.
        assert_eq!(
            strip(&coloured),
            label_table(&labels, &plain()).replace(['[', ']'], " ")
        );
        assert!(coloured.contains("\x1b[2mBroken\x1b[0m"), "{coloured:?}");
    }

    /// `text` without its colour escape sequences.
    fn strip(text: &str) -> String {
        let mut out = String::new();
        let mut chars = text.chars();
        while let Some(c) = chars.next() {
            if c == '\x1b' {
                for end in chars.by_ref() {
                    if end == 'm' {
                        break;
                    }
                }
            } else {
                out.push(c);
            }
        }
        out
    }
}

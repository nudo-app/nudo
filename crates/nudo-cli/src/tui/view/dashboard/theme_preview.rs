//! A sample of the theme under the Settings tab's help while the Theme row has the focus:
//! a few tasks, then some markdown, a comment and a popup band, drawn with the code of the real
//! components so that the theme's colours show where they are used.

use std::borrow::Cow;
use std::sync::LazyLock;

use chrono::{Days, NaiveDate, NaiveTime};
use nudo_core::config::Density;
use nudo_core::model::{Label, LabelId, ProjectId, Rgb, StageDef, StageId, Task, TaskId};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};
use uuid::Uuid;

use crate::tui::app::{Row, Subtasks};
use crate::tui::shared::anim::BlinkPhase;
use crate::tui::shared::links::TaskRefs;
use crate::tui::shared::text::to_u16;
use crate::tui::shared::theme::Theme;
use crate::tui::view::markdown::render_rows;
use crate::tui::view::pills::Pill;
use crate::tui::view::row_layout::{ListRows, RowContext, TaskSource};
use crate::tui::view::task_row::row_text_and_title;
use crate::tui::view::task_tree::Branch;

/// Rows under which nothing is drawn: less than this leaves no room for a block worth seeing.
const MIN_ROWS: u16 = 4;
/// Columns left empty on each side, as the help has.
const MARGIN: u16 = 2;

/// The stages a project can have, for the stage pill of the sample task.
static STAGES: LazyLock<Vec<StageDef>> = LazyLock::new(|| {
    (StageDef::MANDATORY.iter().chain(&StageDef::TEMPLATE))
        .cloned()
        .collect()
});

/// The sample, with what it is drawn from.
pub(in crate::tui) struct ThemePreview {
    tasks: Vec<Task>,
    today: NaiveDate,
    theme: Theme,
    icons: bool,
    density: Density,
    markdown: String,
    comment: String,
    band: String,
}

impl TaskSource for ThemePreview {
    fn task(&self, id: TaskId) -> Option<&Task> {
        self.tasks.iter().find(|task| task.id == id)
    }

    fn project_name(&self, _: ProjectId) -> Cow<'_, str> {
        Cow::Borrowed("")
    }

    fn is_highlighted(&self, _: TaskId) -> bool {
        false
    }

    fn stage_def(&self, _: ProjectId, stage: StageId) -> Option<&StageDef> {
        STAGES.iter().find(|def| def.id == stage)
    }
}

/// What the sample is drawn with, which the app decides.
#[derive(Clone, Copy)]
pub(in crate::tui) struct Look {
    pub today: NaiveDate,
    pub theme: Theme,
    pub icons: bool,
    pub density: Density,
}

/// The sample for `look`.
pub(in crate::tui) fn preview(look: Look) -> ThemePreview {
    let Look {
        today,
        theme,
        icons,
        density,
    } = look;
    let day = |back: u64| today.checked_sub_days(Days::new(back)).unwrap_or(today);
    let mut labelled = task(5, fl!("tui-preview-task-label"), Some(today));
    labelled.stage = Some(StageId::IN_PROGRESS);
    labelled.stage_entered_at = Some(at(today));
    labelled.labels.push(Label {
        id: LabelId::now_v7(),
        project_id: labelled.project_id,
        name: fl!("tui-preview-label"),
        color: Rgb::new(0x3b, 0x82, 0xf6),
        description: String::new(),
    });
    let mut done = task(3, fl!("tui-preview-task-done"), None);
    done.completed_at = Some(at(today));
    let tasks = vec![
        task(1, fl!("tui-preview-task-normal"), None),
        task(2, fl!("tui-preview-task-selected"), None),
        done,
        task(4, fl!("tui-preview-task-overdue"), Some(day(3))),
        task(6, fl!("tui-preview-task-today"), Some(today)),
        labelled,
    ];
    let markdown = [
        fl!("tui-preview-markdown-text"),
        format!("- {}", fl!("tui-preview-markdown-item")),
        format!("- {}", fl!("tui-preview-markdown-quote")),
    ]
    .join("\n");
    ThemePreview {
        tasks,
        today,
        theme,
        icons,
        density,
        markdown,
        comment: fl!("tui-preview-comment"),
        band: fl!("tui-preview-band"),
    }
}

/// Midnight of `day`, as a moment.
fn at(day: NaiveDate) -> chrono::DateTime<chrono::Utc> {
    day.and_time(NaiveTime::MIN).and_utc()
}

/// An open task with the id `n`, with no stage, due date or labels.
fn task(n: u128, title: String, due: Option<NaiveDate>) -> Task {
    let made = at(NaiveDate::default());
    Task {
        stage: None,
        completed_from: None,
        stage_entered_at: None,
        created_by: None,
        completed_by: None,
        id: TaskId::from_uuid(Uuid::from_u128(n)),
        project_id: ProjectId::from_uuid(Uuid::from_u128(1000)),
        parent_id: None,
        title,
        notes_md: String::new(),
        due_date: due,
        due_time: None,
        completed_at: None,
        position: 1.0,
        created_at: made,
        updated_at: made,
        deleted_at: None,
        labels: Vec::new(),
        comments: Vec::new(),
        links: Vec::new(),
        depends_on: Vec::new(),
        blocks: Vec::new(),
    }
}

impl ThemePreview {
    /// The blocks of the sample, each as its lines, drawn `width` columns wide.
    fn blocks(&self, width: usize) -> Vec<Vec<Line<'static>>> {
        let context = RowContext {
            source: self,
            today: self.today,
            theme: self.theme,
            icons: self.icons,
            blink: BlinkPhase::Steady,
            density: self.density,
            global: false,
            ids: false,
            stage_pills: true,
        };
        let mut rows = ListRows::new(context, width);
        let mut tasks: Vec<Line<'static>> = Vec::new();
        for task in &self.tasks {
            let row = Row::Task {
                id: task.id,
                depth: 0,
                subtasks: Subtasks::None,
            };
            let selected = task.id == self.tasks[1].id;
            let (text, _) = row_text_and_title(&mut rows, &row, None, (selected, Branch::NONE));
            tasks.extend(text.lines);
        }
        let theme = self.theme;
        let mut rest: Vec<Line<'static>> =
            render_rows(&self.markdown, width, theme, &TaskRefs::default())
                .rows
                .into_iter()
                .map(|(line, _)| line)
                // The blank lines between the blocks of markdown take room the sample lacks.
                .filter(|line| !line.spans.is_empty())
                .collect();
        let selected = Style::new().bg(theme.comment_selected());
        rest.push(Line::styled(self.comment.clone(), theme.text()).style(selected));
        let pill = Pill::auto(fl!("tui-preview-pill"), theme.popup(), theme.accent());
        let mut band = vec![Span::styled(format!(" {}  ", self.band), theme.text())];
        band.extend(pill.spans(self.icons));
        rest.push(Line::from(band).style(Style::new().bg(theme.popup())));
        vec![tasks, rest]
    }

    /// Draws as many whole blocks as fit in `area`, a blank row apart, and nothing when it
    /// has fewer than [`MIN_ROWS`].
    pub(in crate::tui) fn render(&self, area: Rect, buf: &mut Buffer) {
        if area.height < MIN_ROWS {
            return;
        }
        let area = Rect {
            x: area.x + MARGIN,
            width: area.width.saturating_sub(2 * MARGIN),
            ..area
        };
        let mut y = area.y;
        for block in self.blocks(usize::from(area.width)) {
            let height = to_u16(block.len());
            if y + height > area.bottom() {
                break;
            }
            let rect = Rect { y, height, ..area };
            Paragraph::new(block).render(rect, buf);
            y += height + 1;
        }
    }
}

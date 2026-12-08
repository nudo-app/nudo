//! A theme file resolved for a light or a dark terminal: every value is picked for the mode and
//! every palette name replaced by its colour. A key the file leaves out is an error that
//! names it.

use ratatui::style::{Color, Modifier, Style};

use super::file::{
    Colour, MarkdownFile, Modal, PaletteFile, PaletteKey, StageSpec, StagesFile, StyleSpec,
    SurfaceFile, SurfacesFile, SyntaxFile, ThemeFile,
};
use super::{Markdown, Palette, StageLook, Stages, Styles, Surface, Surfaces, Syntax};

pub(super) fn resolve(file: &ThemeFile, light: bool) -> Result<Styles, String> {
    let palette = palette(&file.palette, light)?;
    let markdown = markdown(&file.markdown, light, &palette)?;
    Ok(Styles {
        palette,
        surfaces: surfaces(&file.surfaces, light)?,
        markdown,
        syntax: syntax(&file.syntax, light, &palette, markdown.code),
        stages: stages(&file.stages, light, &palette)?,
    })
}

/// The value of `key` for the mode, or the error that names the missing key.
fn need<'a, T>(value: Option<&'a Modal<T>>, key: &str, light: bool) -> Result<&'a T, String> {
    value
        .map(|v| v.pick(light))
        .ok_or_else(|| fl!("theme-detail-missing-key", key = key))
}

fn palette(file: &PaletteFile, light: bool) -> Result<Palette, String> {
    let colour = |value: &Option<Modal<Colour>>, key: &str| match need(value.as_ref(), key, light)?
    {
        Colour::Direct(color) => Ok(*color),
        Colour::Palette(_) => Err(fl!("theme-detail-colour", key = key)),
    };
    Ok(Palette {
        accent: colour(&file.accent, "palette.accent")?,
        text: colour(&file.text, "palette.text")?,
        dim: colour(&file.dim, "palette.dim")?,
        danger: colour(&file.danger, "palette.danger")?,
        warning: colour(&file.warning, "palette.warning")?,
        success: colour(&file.success, "palette.success")?,
        glow: need(file.glow.as_ref(), "palette.glow", light)?.0,
    })
}

fn surfaces(file: &SurfacesFile, light: bool) -> Result<Surfaces, String> {
    let get = |surface: &Option<SurfaceFile>, key: &str, text: bool| {
        let surface = surface.as_ref().ok_or_else(|| {
            fl!(
                "theme-detail-missing-table",
                key = format!("surfaces.{key}")
            )
        })?;
        resolve_surface(surface, &format!("surfaces.{key}"), text, light)
    };
    Ok(Surfaces {
        selection: get(&file.selection, "selection", false)?,
        highlight: get(&file.highlight, "highlight", false)?,
        pill: get(&file.pill, "pill", false)?,
        pill_faint: get(&file.pill_faint, "pill_faint", false)?,
        pill_done: get(&file.pill_done, "pill_done", true)?,
        separator: get(&file.separator, "separator", false)?,
        comment_selected: get(&file.comment_selected, "comment_selected", false)?,
        // Newer than the other surfaces: a theme written before it keeps working with the
        // default theme's.
        popup: match &file.popup {
            Some(_) => get(&file.popup, "popup", false)?,
            None => super::default_styles(light).surfaces.popup,
        },
    })
}

/// A surface; `text` for those with a text of their own (the done pill), which also need `fallback_fg`.
fn resolve_surface(
    file: &SurfaceFile,
    path: &str,
    text: bool,
    light: bool,
) -> Result<Surface, String> {
    let optional = |value: &Option<Modal<Colour>>, key: &str| {
        value
            .as_ref()
            .map(|v| match v.pick(light) {
                Colour::Direct(color) => Ok(*color),
                Colour::Palette(_) => {
                    Err(fl!("theme-detail-colour", key = format!("{path}.{key}")))
                }
            })
            .transpose()
    };
    let surface = Surface {
        amount: file
            .amount
            .ok_or_else(|| fl!("theme-detail-missing-key", key = format!("{path}.amount")))?,
        fallback: optional(&file.fallback, "fallback")?,
        fallback_256: optional(&file.fallback_256, "fallback_256")?,
        fallback_fg: optional(&file.fallback_fg, "fallback_fg")?,
    };
    if !(0.0..=1.0).contains(&surface.amount) {
        return Err(fl!("theme-detail-amount", key = format!("{path}.amount")));
    }
    if surface.fallback.is_none() && surface.fallback_256.is_none() {
        return Err(fl!("theme-detail-fallback", key = path));
    }
    if text && surface.fallback_fg.is_none() {
        return Err(fl!(
            "theme-detail-missing-key",
            key = format!("{path}.fallback_fg")
        ));
    }
    Ok(surface)
}

fn markdown(file: &MarkdownFile, light: bool, palette: &Palette) -> Result<Markdown, String> {
    let style = |value: &Option<Modal<StyleSpec>>, key: &str| {
        let spec = need(value.as_ref(), &format!("markdown.{key}"), light)?;
        Ok::<_, String>(style(spec, palette))
    };
    let task_link = style(&file.task_link, "task_link")?;
    // `is_task_link` finds the short ids of tasks by this style: one with neither a colour
    // nor an effect would match every span.
    if task_link.fg.is_none() && task_link.add_modifier.is_empty() {
        return Err(fl!("theme-detail-task-link", key = "markdown.task_link"));
    }
    Ok(Markdown {
        heading: style(&file.heading, "heading")?,
        url: style(&file.url, "url")?,
        task_link,
        link_text: style(&file.link_text, "link_text")?,
        link_url: style(&file.link_url, "link_url")?,
        rule: style(&file.rule, "rule")?,
        quote: style(&file.quote, "quote")?,
        list_marker: style(&file.list_marker, "list_marker")?,
        html: style(&file.html, "html")?,
        checklist_done: style(&file.checklist_done, "checklist_done")?,
        table_border: style(&file.table_border, "table_border")?,
        table_header: style(&file.table_header, "table_header")?,
        code: style(&file.code, "code")?,
    })
}

/// The styles of the code tokens: a key the file leaves out is the style of the code.
fn syntax(file: &SyntaxFile, light: bool, palette: &Palette, code: Style) -> Syntax {
    let pick = |value: &Option<Modal<StyleSpec>>| {
        value
            .as_ref()
            .map_or(code, |v| style(v.pick(light), palette))
    };
    Syntax {
        comment: pick(&file.comment),
        keyword: pick(&file.keyword),
        function: pick(&file.function),
        variable: pick(&file.variable),
        string: pick(&file.string),
        number: pick(&file.number),
        r#type: pick(&file.r#type),
        operator: pick(&file.operator),
        punctuation: pick(&file.punctuation),
    }
}

/// The marks of the stages: every stage must have a style; `blink` is `false` unless set.
fn stages(file: &StagesFile, light: bool, palette: &Palette) -> Result<Stages, String> {
    let style = |value: &Option<StageSpec>, key: &str| {
        let look = value.as_ref().and_then(|spec| spec.look.as_ref());
        let spec = need(look, &format!("stages.{key}"), light)?;
        let blink = value.as_ref().and_then(|spec| spec.blink).unwrap_or(false);
        Ok::<_, String>(StageLook {
            style: style(spec, palette),
            blink,
        })
    };
    Ok(Stages {
        open: style(&file.open, "open")?,
        refinement: style(&file.refinement, "refinement")?,
        ready: style(&file.ready, "ready")?,
        wip: style(&file.wip, "wip")?,
        on_review: style(&file.on_review, "on_review")?,
        ci: style(&file.ci, "ci")?,
        needs_input: style(&file.needs_input, "needs_input")?,
    })
}

fn style(spec: &StyleSpec, palette: &Palette) -> Style {
    let color = |colour: Colour| match colour {
        Colour::Direct(color) => color,
        Colour::Palette(key) => named(palette, key),
    };
    let mut style = Style::new();
    style.fg = spec.fg.map(color);
    style.bg = spec.bg.map(color);
    for (on, modifier) in [
        (spec.bold, Modifier::BOLD),
        (spec.italic, Modifier::ITALIC),
        (spec.underlined, Modifier::UNDERLINED),
    ] {
        if on {
            style = style.add_modifier(modifier);
        }
    }
    style
}

fn named(palette: &Palette, key: PaletteKey) -> Color {
    match key {
        PaletteKey::Accent => palette.accent,
        PaletteKey::Text => palette.text,
        PaletteKey::Dim => palette.dim,
        PaletteKey::Danger => palette.danger,
        PaletteKey::Warning => palette.warning,
        PaletteKey::Success => palette.success,
    }
}

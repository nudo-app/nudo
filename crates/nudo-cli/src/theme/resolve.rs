//! A theme file resolved for a light or a dark terminal: every value is picked for the mode and
//! every palette name replaced by its colour. A key the file leaves out is an error that
//! names it.

use ratatui::style::{Color, Modifier, Style};

use super::file::{
    Colour, MarkdownFile, Modal, PaletteFile, PaletteKey, StyleSpec, SurfaceFile, SurfacesFile,
    SyntaxFile, ThemeFile, TonesFile,
};
use nudo_core::color::{StageColors, tone_colors};
use nudo_core::model::StageTone;

use super::{Markdown, Palette, Styles, Surface, Surfaces, Syntax, Tones, color_rgb, mix};

pub(super) fn resolve(file: &ThemeFile, light: bool) -> Result<Styles, String> {
    let palette = palette(&file.palette, light)?;
    let markdown = markdown(&file.markdown, light, &palette)?;
    Ok(Styles {
        palette,
        surfaces: surfaces(&file.surfaces, light)?,
        markdown,
        syntax: syntax(&file.syntax, light, &palette, markdown.code),
        tones: tones(&file.tones, light, &palette),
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

/// The tones: an ANSI key the file leaves out is the default theme's, a role key the theme's
/// own palette colour, which is what a theme that does not extend `default` and was written
/// before `[tones]` relies on, and a mixed key (ADR 0146) the mix of its two normal ANSI
/// neighbours.
fn tones(file: &TonesFile, light: bool, palette: &Palette) -> Tones {
    let own = [
        &file.red,
        &file.green,
        &file.yellow,
        &file.blue,
        &file.magenta,
        &file.cyan,
        &file.orange,
        &file.lime,
        &file.teal,
        &file.azure,
        &file.violet,
        &file.pink,
        &file.bright_red,
        &file.bright_green,
        &file.bright_yellow,
        &file.bright_blue,
        &file.bright_magenta,
        &file.bright_cyan,
        &file.accent,
        &file.success,
        &file.warning,
        &file.danger,
    ];
    let tones: Vec<StageTone> = StageTone::PICKABLE
        .into_iter()
        .chain([
            StageTone::Accent,
            StageTone::Success,
            StageTone::Warning,
            StageTone::Danger,
        ])
        .collect();
    // The normal tones come first in the order, so a mixed one finds its neighbours done.
    let mut colors: Vec<Color> = Vec::with_capacity(tones.len());
    for (tone, own) in tones.iter().zip(own) {
        let color = match own {
            Some(value) => match value.pick(light) {
                Colour::Direct(color) => *color,
                Colour::Palette(key) => named(palette, *key),
            },
            None => match tone {
                StageTone::Accent => palette.accent,
                StageTone::Success => palette.success,
                StageTone::Warning => palette.warning,
                StageTone::Danger => palette.danger,
                mixed if mixed.mixed_from().is_some() => mix_neighbours(*mixed, &colors, light),
                ansi => super::default_styles(light).tones.get(*ansi),
            },
        };
        colors.push(color);
    }
    Tones(std::array::from_fn(|i| colors[i]))
}

/// The colour of the mixed `tone` when the theme does not define it: the 50/50 mix, per
/// channel in sRGB, of its two normal ANSI neighbours, taken from `colors` (which holds the
/// tones in [`StageTone::PICKABLE`] order up to the normal ones). The fixed pair of the tone
/// is used instead when a neighbour has no known RGB (`reset`) or when both neighbours are
/// the core's own pairs, as in the default theme, so that its colour matches the wire hex.
fn mix_neighbours(tone: StageTone, colors: &[Color], light: bool) -> Color {
    let pick = |pair: StageColors| {
        let [r, g, b] = if light { pair.light } else { pair.dark }.channels();
        Color::Rgb(r, g, b)
    };
    let fixed = pick(tone_colors(tone));
    let Some((first, second)) = tone.mixed_from() else {
        return fixed;
    };
    let index = |t: StageTone| {
        StageTone::PICKABLE
            .iter()
            .position(|p| *p == t)
            .expect("a neighbour is pickable")
    };
    let (a, b) = (colors[index(first)], colors[index(second)]);
    if a == pick(tone_colors(first)) && b == pick(tone_colors(second)) {
        return fixed;
    }
    let (Some(a), Some(b)) = (color_rgb(a), color_rgb(b)) else {
        return fixed;
    };
    let [ar, ag, ab] = a.channels();
    let [br, bg, bb] = b.channels();
    Color::Rgb(
        mix(ar, f32::from(br), 0.5),
        mix(ag, f32::from(bg), 0.5),
        mix(ab, f32::from(bb), 0.5),
    )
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
            .as_ref()
            .map(|a| *a.pick(light))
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

//! A theme file resolved for a light or a dark terminal: every value is picked for the mode and
//! every palette name replaced by its colour. A key the file leaves out is an error that
//! names it.

use ratatui::style::{Color, Modifier, Style};

use super::file::{
    Colour, MarkdownFile, Modal, PaletteFile, PaletteKey, StyleSpec, SurfaceFile, SurfacesFile,
    ThemeFile,
};
use super::{Markdown, Palette, Styles, Surface, Surfaces};

pub(super) fn resolve(file: &ThemeFile, light: bool) -> Result<Styles, String> {
    let palette = palette(&file.palette, light)?;
    Ok(Styles {
        palette,
        surfaces: surfaces(&file.surfaces, light)?,
        markdown: markdown(&file.markdown, light, &palette)?,
    })
}

/// The value of `key` for the mode, or the error that names the missing key.
fn need<'a, T>(value: Option<&'a Modal<T>>, key: &str, light: bool) -> Result<&'a T, String> {
    value
        .map(|v| v.pick(light))
        .ok_or_else(|| format!("missing key `{key}`"))
}

fn palette(file: &PaletteFile, light: bool) -> Result<Palette, String> {
    let colour = |value: &Option<Modal<Colour>>, key: &str| match need(value.as_ref(), key, light)?
    {
        Colour::Direct(color) => Ok(*color),
        Colour::Palette(_) => Err(format!("`{key}` must be a colour, not a palette name")),
    };
    Ok(Palette {
        accent: colour(&file.accent, "palette.accent")?,
        text: colour(&file.text, "palette.text")?,
        dim: colour(&file.dim, "palette.dim")?,
        danger: colour(&file.danger, "palette.danger")?,
        warning: colour(&file.warning, "palette.warning")?,
        success: colour(&file.success, "palette.success")?,
        on_alert: colour(&file.on_alert, "palette.on_alert")?,
        glow: need(file.glow.as_ref(), "palette.glow", light)?.0,
    })
}

fn surfaces(file: &SurfacesFile, light: bool) -> Result<Surfaces, String> {
    let get = |surface: &Option<SurfaceFile>, key: &str, text: bool| {
        let surface = surface
            .as_ref()
            .ok_or_else(|| format!("missing table `surfaces.{key}`"))?;
        resolve_surface(surface, &format!("surfaces.{key}"), text, light)
    };
    Ok(Surfaces {
        selection: get(&file.selection, "selection", false)?,
        highlight: get(&file.highlight, "highlight", false)?,
        code: get(&file.code, "code", false)?,
        pill: get(&file.pill, "pill", true)?,
        pill_faint: get(&file.pill_faint, "pill_faint", true)?,
        pill_done: get(&file.pill_done, "pill_done", true)?,
    })
}

/// A surface; `text` for those of the pills, which also need `fallback_fg`.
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
                Colour::Palette(_) => Err(format!("`{path}.{key}` must be a colour")),
            })
            .transpose()
    };
    let surface = Surface {
        amount: file
            .amount
            .ok_or_else(|| format!("missing key `{path}.amount`"))?,
        fallback: optional(&file.fallback, "fallback")?,
        fallback_256: optional(&file.fallback_256, "fallback_256")?,
        fallback_fg: optional(&file.fallback_fg, "fallback_fg")?,
    };
    if !(0.0..=1.0).contains(&surface.amount) {
        return Err(format!("`{path}.amount` must be between 0 and 1"));
    }
    if surface.fallback.is_none() && surface.fallback_256.is_none() {
        return Err(format!("`{path}` needs a `fallback` or a `fallback_256`"));
    }
    if text && surface.fallback_fg.is_none() {
        return Err(format!("missing key `{path}.fallback_fg`"));
    }
    Ok(surface)
}

fn markdown(file: &MarkdownFile, light: bool, palette: &Palette) -> Result<Markdown, String> {
    let style = |value: &Option<Modal<StyleSpec>>, key: &str| {
        let spec = need(value.as_ref(), &format!("markdown.{key}"), light)?;
        Ok::<_, String>(style(spec, palette))
    };
    Ok(Markdown {
        heading: style(&file.heading, "heading")?,
        url: style(&file.url, "url")?,
        task_link: style(&file.task_link, "task_link")?,
        link_text: style(&file.link_text, "link_text")?,
        link_url: style(&file.link_url, "link_url")?,
        rule: style(&file.rule, "rule")?,
        quote: style(&file.quote, "quote")?,
        list_marker: style(&file.list_marker, "list_marker")?,
        html: style(&file.html, "html")?,
        checklist_done: style(&file.checklist_done, "checklist_done")?,
        table_border: style(&file.table_border, "table_border")?,
        table_header: style(&file.table_header, "table_header")?,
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
        PaletteKey::OnAlert => palette.on_alert,
    }
}

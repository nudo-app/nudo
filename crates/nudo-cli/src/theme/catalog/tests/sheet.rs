//! A colour sheet in Ghostty format: `palette = N=#rrggbb`, `background`, `foreground` and
//! `selection-background`, with the `#` optional and anything else ignored.

use std::str::FromStr;

use nudo_core::model::Rgb;

/// What the catalog takes from a sheet.
#[derive(Clone, Copy, Debug)]
pub(super) struct Sheet {
    /// The 16 ANSI colours, in order.
    pub palette: [Rgb; 16],
    pub background: Rgb,
    pub foreground: Rgb,
    pub selection: Rgb,
}

fn colour(text: &str) -> Result<Rgb, String> {
    Rgb::from_str(text.trim()).map_err(|e| e.to_string())
}

/// `N=#rrggbb`: the index and the colour of a `palette` line.
fn palette_entry(value: &str) -> Result<(usize, Rgb), String> {
    let (index, text) = value
        .split_once('=')
        .ok_or_else(|| format!("palette `{value}` is not `N=#rrggbb`"))?;
    let index = index
        .trim()
        .parse()
        .map_err(|_| format!("palette index `{index}` is not a number"))?;
    Ok((index, colour(text)?))
}

pub(super) fn parse(text: &str) -> Result<Sheet, String> {
    let mut palette = [None; 16];
    let (mut background, mut foreground, mut selection) = (None, None, None);
    for line in text.lines().map(str::trim) {
        let Some((key, value)) = line.split_once('=').filter(|_| !line.starts_with('#')) else {
            continue;
        };
        match key.trim() {
            "palette" => {
                let (index, rgb) = palette_entry(value)?;
                *palette
                    .get_mut(index)
                    .ok_or_else(|| format!("palette index {index} is past 15"))? = Some(rgb);
            }
            "background" => background = Some(colour(value)?),
            "foreground" => foreground = Some(colour(value)?),
            "selection-background" => selection = Some(colour(value)?),
            _ => {}
        }
    }
    let mut full = [Rgb::BLACK; 16];
    for (index, (slot, rgb)) in full.iter_mut().zip(palette).enumerate() {
        *slot = rgb.ok_or_else(|| format!("palette {index} is missing"))?;
    }
    let need = |value: Option<Rgb>, key: &str| value.ok_or_else(|| format!("`{key}` is missing"));
    Ok(Sheet {
        palette: full,
        background: need(background, "background")?,
        foreground: need(foreground, "foreground")?,
        selection: need(selection, "selection-background")?,
    })
}

#[test]
fn a_sheet_is_read_with_or_without_the_hash_and_comments_are_skipped() {
    let mut text = String::from("# palette = 0=#ffffff\n\n");
    for i in 0..16 {
        text.push_str(&format!("palette = {i}=#0000{i:02x}\n"));
    }
    text.push_str("background = 1e1e2e\nforeground = #cdd6f4\nselection-background = 353749\n");
    text.push_str("cursor-color = f5e0dc\n");
    let sheet = parse(&text).unwrap();
    assert_eq!(sheet.palette[15], Rgb::new(0, 0, 15));
    assert_eq!(sheet.background, Rgb::new(0x1e, 0x1e, 0x2e));
    assert_eq!(sheet.foreground, Rgb::new(0xcd, 0xd6, 0xf4));
    assert_eq!(sheet.selection, Rgb::new(0x35, 0x37, 0x49));
}

#[test]
fn a_sheet_that_lacks_something_says_what() {
    assert!(
        parse("background = #000000")
            .unwrap_err()
            .contains("palette 0")
    );
    assert!(
        parse("palette = 16=#000000")
            .unwrap_err()
            .contains("past 15")
    );
    assert!(parse("palette = 1=#00000").is_err());
}

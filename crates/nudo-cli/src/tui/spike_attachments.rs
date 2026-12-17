//! Spike: images pasted from the clipboard into the open task with Ctrl+V, kept in memory
//! for the session only, and drawn as thumbnails in the detail.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, OnceLock};

use image::{DynamicImage, RgbaImage};
use nudo_core::model::TaskId;
use ratatui::buffer::Buffer;
use ratatui::layout::{Rect, Size};
use ratatui::widgets::Widget;
use ratatui_image::picker::{Picker, ProtocolType};
use ratatui_image::sliced::{SignedPosition, SlicedImage, SlicedProtocol};
use ratatui_image::{FilterType, FontSize, Resize};

/// The most cells a thumbnail takes.
pub(in crate::tui) const THUMB_WIDTH: u16 = 24;
pub(in crate::tui) const THUMB_HEIGHT: u16 = 8;
/// Pixels per point on the screen the spike runs on.
const RETINA: u16 = 2;
/// Blank columns between two thumbnails.
const GAP: u16 = 2;

static PICKER: OnceLock<Picker> = OnceLock::new();
static THUMBS: LazyLock<Mutex<HashMap<TaskId, Vec<SlicedProtocol>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// Asks the terminal which graphics protocol it speaks and the size of its cells. Must run
/// in raw mode, before the event loop reads stdin.
pub(in crate::tui) fn init() {
    let result = Picker::from_query_stdio();
    let log = match &result {
        Ok(p) => format!(
            "ok protocol={:?} font={:?} caps={:?} tmux={}\n",
            p.protocol_type(),
            p.font_size(),
            p.capabilities(),
            p.tmux_detected()
        ),
        Err(e) => format!("err {e:?}\n"),
    };
    let _ = std::fs::write(std::env::temp_dir().join("nudo-spike-picker.log"), log);
    let mut picker = result.unwrap_or_else(|_| Picker::halfblocks());
    // Herdr draws Kitty images but does not answer the query: trust the terminal's name.
    let ghostty = std::env::var("TERM_PROGRAM").is_ok_and(|t| t == "ghostty");
    if ghostty && picker.protocol_type() == ProtocolType::Halfblocks {
        picker.set_protocol_type(ProtocolType::Kitty);
    }
    // The cell size comes in points; a Retina screen has twice the pixels. Kitty scales the
    // image into the cells it is placed on, so it can carry the real resolution.
    if picker.protocol_type() == ProtocolType::Kitty {
        let font = picker.font_size();
        let caps = picker.capabilities().clone();
        let mut sharp = Picker::from_fontsize(FontSize {
            width: font.width * RETINA,
            height: font.height * RETINA,
        });
        sharp.set_protocol_type(ProtocolType::Kitty);
        let _ = caps;
        picker = sharp;
    }
    let _ = PICKER.set(picker);
}

/// Adds the image in the file `text` names to `task`, as terminals paste a dropped file or
/// iTerm2 an image it saved: a path, maybe quoted, maybe with escaped spaces. False when
/// it is not one.
pub(in crate::tui) fn paste_path(task: TaskId, text: &str) -> bool {
    let path = text.trim().trim_matches(['\'', '"']).replace("\\ ", " ");
    let path = path.strip_prefix("file://").unwrap_or(&path);
    let Ok(image) = image::open(path) else {
        return false;
    };
    add(task, image)
}

/// Reads an image from the clipboard and adds it to `task`. False when there is none.
pub(in crate::tui) fn paste(task: TaskId) -> bool {
    let Ok(mut clipboard) = arboard::Clipboard::new() else {
        return false;
    };
    let Ok(data) = clipboard.get_image() else {
        return false;
    };
    let (Ok(width), Ok(height)) = (u32::try_from(data.width), u32::try_from(data.height)) else {
        return false;
    };
    let Some(rgba) = RgbaImage::from_raw(width, height, data.bytes.into_owned()) else {
        return false;
    };
    add(task, DynamicImage::ImageRgba8(rgba))
}

fn add(task: TaskId, image: DynamicImage) -> bool {
    let Some(picker) = PICKER.get() else {
        return false;
    };
    let size = Size::new(THUMB_WIDTH, THUMB_HEIGHT);
    let resize = Resize::Fit(Some(FilterType::Lanczos3));
    let Ok(thumb) = SlicedProtocol::new_with_resize(picker, image, size, resize)
    else {
        return false;
    };
    THUMBS.lock().unwrap().entry(task).or_default().push(thumb);
    true
}

/// How many images `task` has.
pub(in crate::tui) fn count(task: TaskId) -> usize {
    THUMBS.lock().unwrap().get(&task).map_or(0, Vec::len)
}

/// Draws the thumbnails of `task` in a row whose top is `top` rows below the top of `area`
/// (above it when negative), cut to `area`: as many as fit across.
pub(in crate::tui) fn render(task: TaskId, area: Rect, top: i16, buf: &mut Buffer) {
    let thumbs = THUMBS.lock().unwrap();
    let Some(thumbs) = thumbs.get(&task) else {
        return;
    };
    let mut x: u16 = 0;
    for thumb in thumbs {
        let size = thumb.size();
        if x + size.width > area.width {
            break;
        }
        let at = SignedPosition::from((i16::try_from(x).unwrap_or(i16::MAX), top));
        Widget::render(SlicedImage::new(thumb, at), area, buf);
        x += size.width + GAP;
    }
}

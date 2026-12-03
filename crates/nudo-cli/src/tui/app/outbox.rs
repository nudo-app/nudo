//! What the TUI leaves for the event loop to do outside the terminal's screen: text to put
//! on the clipboard and an address to open with the system's opener. Selecting text in the
//! detail or the list, and following a link, produce them; the event loop takes each once.

use super::App;
use crate::tui::shared::links::OpenUrl;

#[derive(Default)]
pub struct Outbox {
    /// Text to put on the terminal's clipboard, once the event loop gets to it.
    clipboard: Option<String>,
    /// A web or mail address for the system to open, once the event loop gets to it.
    to_open: Option<OpenUrl>,
}

impl Outbox {
    /// Leaves `text` for the event loop to put on the clipboard.
    pub(super) fn copy(&mut self, text: String) {
        self.clipboard = Some(text);
    }

    /// Text waiting to be put on the clipboard.
    pub(super) fn take_clipboard(&mut self) -> Option<String> {
        self.clipboard.take()
    }

    /// Leaves `url` for the event loop to open with the system's opener.
    pub(super) fn open_url(&mut self, url: OpenUrl) {
        self.to_open = Some(url);
    }

    /// The address waiting to be opened.
    pub(super) fn take_to_open(&mut self) -> Option<OpenUrl> {
        self.to_open.take()
    }
}

impl App {
    /// Leaves `text` for the event loop to put on the clipboard.
    pub(in crate::tui) fn copy_to_clipboard(&mut self, text: String) {
        self.outbox.copy(text);
    }

    /// Text waiting to be put on the clipboard.
    pub fn take_clipboard(&mut self) -> Option<String> {
        self.outbox.take_clipboard()
    }

    /// A web, mail or file address waiting to be opened with the system's opener.
    pub fn take_link_to_open(&mut self) -> Option<OpenUrl> {
        self.outbox.take_to_open()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tui::tests::fixture::open_url;

    #[test]
    fn copied_text_waits_for_the_clipboard_once() {
        let mut outbox = Outbox::default();
        outbox.copy("milk".into());
        assert_eq!(outbox.take_clipboard().as_deref(), Some("milk"));
        assert_eq!(outbox.take_clipboard(), None);
    }

    #[test]
    fn an_address_waits_to_be_opened_once() {
        let mut outbox = Outbox::default();
        outbox.open_url(open_url("https://example.com"));
        assert_eq!(outbox.take_to_open(), Some(open_url("https://example.com")));
        assert_eq!(outbox.take_to_open(), None);
    }
}

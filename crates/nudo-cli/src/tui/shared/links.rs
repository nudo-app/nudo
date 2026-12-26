//! Links in the text of the detail: bare URLs, which the terminal opens, the short ids of
//! tasks, which name another task, and the only addresses the TUI ever opens ([`OpenUrl`]).

use std::collections::HashMap;
use std::fmt::{self, Write as _};
use std::ops::Range;

use nudo_core::model::{SHORT_ID_LEN, TaskId};

/// The schemes a link the terminal or the system's opener opens can have: web pages, mail
/// and files.
const SCHEMES: [&str; 4] = ["http", "https", "mailto", "file"];

/// The longest address such a link can have, once encoded: terminals cap it near here.
const MAX_LEN: usize = 2048;

/// A web, mail or file address that the TUI may send the terminal as an OSC 8 hyperlink
/// (ADR 0032) and hand the system's opener (ADR 0033). [`Self::parse`] is the only way to
/// make one, so whatever holds an `OpenUrl` holds an address that it let through.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenUrl(String);

impl OpenUrl {
    /// The address of the destination `dest`, if it can be a hyperlink and be opened: an
    /// `http`, `https`, `mailto` or `file` URL, in any case, with no control character nor
    /// whitespace, not longer than [`MAX_LEN`] bytes once its other non-ASCII characters are
    /// percent-encoded. What comes back is printable ASCII only.
    pub(in crate::tui) fn parse(dest: &str) -> Option<Self> {
        let (scheme, _) = dest.split_once(':')?;
        if !SCHEMES.iter().any(|s| s.eq_ignore_ascii_case(scheme)) {
            return None;
        }
        let mut url = String::with_capacity(dest.len());
        for c in dest.chars() {
            if c.is_control() || c.is_whitespace() {
                return None;
            }
            if c.is_ascii() {
                url.push(c);
            } else {
                for byte in c.encode_utf8(&mut [0; 4]).bytes() {
                    let _ = write!(url, "%{byte:02X}");
                }
            }
        }
        (url.len() <= MAX_LEN).then_some(Self(url))
    }

    pub(in crate::tui) fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether this is a `file:` address, which nudo alone opens (no OSC 8).
    pub(in crate::tui) fn names_file(&self) -> bool {
        let scheme = self.0.split_once(':').map_or("", |(scheme, _)| scheme);
        scheme.eq_ignore_ascii_case("file")
    }
}

impl fmt::Display for OpenUrl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Byte range of the first http(s) URL in `text`, without trailing punctuation.
pub(in crate::tui) fn find_url(text: &str) -> Option<(usize, usize)> {
    let (start, scheme_len) = ["https://", "http://"]
        .iter()
        .filter_map(|scheme| text.find(scheme).map(|at| (at, scheme.len())))
        .min_by_key(|&(at, _)| at)?;
    let len = text[start..]
        .find(|c: char| c.is_whitespace() || matches!(c, '<' | '>' | '"'))
        .unwrap_or(text.len() - start);
    let mut url = &text[start..start + len];
    loop {
        let trimmed = url.trim_end_matches(['.', ',', ';', ':', '!', '?', '\'', '*', '_']);
        // A closing parenthesis belongs to the URL only when it opened one.
        let trimmed = match trimmed.strip_suffix(')') {
            Some(t) if trimmed.matches('(').count() < trimmed.matches(')').count() => t,
            _ => trimmed,
        };
        if trimmed == url {
            break;
        }
        url = trimmed;
    }
    let end = start + url.len();
    if url.len() <= scheme_len {
        // Just a scheme: look past it.
        return find_url(&text[end..]).map(|(s, e)| (end + s, end + e));
    }
    Some((start, end))
}

/// Whether a byte can be part of a word around a short id: an ASCII letter or digit, or
/// `_`. Anything else (spaces, punctuation, `#`, non-ASCII text) ends one.
fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Whether `word` reads as a short id: exactly [`SHORT_ID_LEN`] lowercase hex digits.
fn is_short_id(word: &str) -> bool {
    word.len() == SHORT_ID_LEN && word.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Byte ranges of the words in `text` that read as a short id: [`SHORT_ID_LEN`] lowercase
/// hex digits with no ASCII letter, digit or `_` right before or after them, so that
/// `#44862a` and `(44862a)` count but a full UUID or a longer git SHA do not.
pub(in crate::tui) fn short_id_ranges(text: &str) -> impl Iterator<Item = Range<usize>> + '_ {
    let bytes = text.as_bytes();
    let mut at = 0;
    std::iter::from_fn(move || {
        while at < bytes.len() {
            if !is_word_byte(bytes[at]) {
                at += 1;
                continue;
            }
            let start = at;
            at = bytes[start..]
                .iter()
                .position(|&b| !is_word_byte(b))
                .map_or(bytes.len(), |n| start + n);
            // Word bytes are ASCII, so both ends are on a character boundary.
            if is_short_id(&text[start..at]) {
                return Some(start..at);
            }
        }
        None
    })
}

/// The first word of `text` that reads as a short id; see [`short_id_ranges`].
#[cfg(test)]
pub(in crate::tui) fn find_short_id(text: &str) -> Option<Range<usize>> {
    short_id_ranges(text).next()
}

/// The words of `text` that read as a short id, in order; see [`short_id_ranges`].
pub(in crate::tui) fn short_ids(text: &str) -> impl Iterator<Item = &str> {
    short_id_ranges(text).map(move |range| &text[range])
}

/// The bytes a short id stands for: the key of the index of short ids. `None` when `short`
/// does not read as a short id.
pub(in crate::tui) fn short_key(short: &str) -> Option<[u8; SHORT_ID_LEN / 2]> {
    if !is_short_id(short) {
        return None;
    }
    let mut key = [0; SHORT_ID_LEN / 2];
    for (i, byte) in key.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&short[2 * i..2 * i + 2], 16).ok()?;
    }
    Some(key)
}

/// The short id of `id` as [`short_key`] gives it: the last bytes of the UUID.
pub(in crate::tui) fn short_key_of(id: TaskId) -> [u8; SHORT_ID_LEN / 2] {
    let bytes = *id.as_uuid().as_bytes();
    let mut key = [0; SHORT_ID_LEN / 2];
    key.copy_from_slice(&bytes[16 - SHORT_ID_LEN / 2..]);
    key
}

/// Whether `short` is the short id of `id`, without formatting the id: the last
/// [`SHORT_ID_LEN`] hex digits of a UUID are its last bytes.
pub(in crate::tui) fn has_short_id(id: TaskId, short: &str) -> bool {
    short_key(short) == Some(short_key_of(id))
}

/// What a piece of text links to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::tui) enum Link {
    /// A bare URL, which the terminal opens.
    Url,
    /// The short id of a task `refs` knows.
    Task,
    /// A local path `refs` knows exists, as the address that opens it.
    Path(OpenUrl),
}

/// The words of `text` that read as a local path, each as the byte range that is the link
/// (the path and its `:line` or `:line:column` suffix) and the path as written, without
/// that suffix. A path starts with `/`, `~/`, `./` or `../`, or has a `/` after at least
/// one character (`src/main.rs`); a word with no `/` (`README.md`) or that is an address
/// (`://`) is not one. Trailing punctuation and opening brackets are not part of it.
pub(in crate::tui) fn path_candidates(text: &str) -> Vec<(Range<usize>, &str)> {
    const OPENERS: [char; 5] = ['(', '[', '\'', '`', '*'];
    const CLOSERS: [char; 12] = ['`', '.', ',', ';', ':', '!', '?', '\'', '*', '_', ')', ']'];
    let is_break = |c: char| c.is_whitespace() || matches!(c, '<' | '>' | '"');
    let mut found = Vec::new();
    let breaks = text
        .match_indices(is_break)
        .map(|(at, c)| (at, at + c.len()));
    let mut start = 0;
    for (end, next) in breaks.chain([(text.len(), text.len())]) {
        let (origin, word) = (start, &text[start..end]);
        start = next;
        let lead = word.len() - word.trim_start_matches(OPENERS).len();
        let word = word[lead..].trim_end_matches(CLOSERS);
        // `:12` or `:12:3`, the way compilers and editors name a place in a file.
        let mut path = word;
        for _ in 0..2 {
            match path.rsplit_once(':') {
                Some((head, tail))
                    if !tail.is_empty() && tail.bytes().all(|b| b.is_ascii_digit()) =>
                {
                    path = head;
                }
                _ => break,
            }
        }
        let path = path.trim_end_matches(CLOSERS);
        if is_path(path) {
            let from = origin + lead;
            found.push((from..from + word.len(), path));
        }
    }
    found
}

/// Whether `word` has the shape of a path; see [`path_candidates`].
fn is_path(word: &str) -> bool {
    if word.contains("://") || word.trim_matches('/').is_empty() {
        return false;
    }
    word.starts_with('/')
        || word.starts_with("~/")
        || word.starts_with("./")
        || word.starts_with("../")
        || word.find('/').is_some_and(|slash| slash > 0)
}

/// The `file://` address of `path`, an absolute path on this machine, for [`OpenUrl`]:
/// with its spaces and other characters a URL cannot hold encoded.
pub(in crate::tui) fn file_url(path: &std::path::Path) -> Option<OpenUrl> {
    OpenUrl::parse(&file_address(path.to_str()?, cfg!(windows)))
}

/// [`file_url`] before it is checked. A Windows path, which `canonicalize` gives in its
/// verbatim form (`\\?\C:\…`, `\\?\UNC\server\…`), is written with `/`, its drive as
/// `file:///C:/…` and its server as the host.
fn file_address(path: &str, windows: bool) -> String {
    let mut url = String::from("file://");
    let path = if !windows {
        path.to_owned()
    } else if let Some(share) = path.strip_prefix(r"\\?\UNC\").or_else(|| {
        path.strip_prefix(r"\\")
            .filter(|rest| !rest.starts_with('?'))
    }) {
        share.replace('\\', "/")
    } else {
        let path = path
            .strip_prefix(r"\\?\")
            .unwrap_or(path)
            .replace('\\', "/");
        if !path.starts_with('/') {
            url.push('/');
        }
        path
    };
    for byte in path.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'/' | b'-' | b'_' | b'.' | b'~' => {
                url.push(char::from(byte));
            }
            b':' if windows => url.push(':'),
            _ => {
                let _ = write!(url, "%{byte:02X}");
            }
        }
    }
    url
}

/// The links in `text`, in order and apart: its bare URLs if `urls`, and the short ids and
/// local paths `refs` knows outside them. Short ids are told in the whole text, so one glued to a URL
/// (`abc123https://…`) is not one.
pub(in crate::tui) fn link_ranges(
    text: &str,
    refs: &TaskRefs,
    urls: bool,
) -> Vec<(Range<usize>, Link)> {
    let mut links = Vec::new();
    let mut at = 0;
    while let Some((start, end)) = find_url(&text[at..]).filter(|_| urls) {
        links.push((at + start..at + end, Link::Url));
        at += end;
    }
    if refs.is_empty() {
        return links;
    }
    let apart = |links: &[(Range<usize>, Link)], r: &Range<usize>| {
        !links
            .iter()
            .any(|(u, _)| u.start < r.end && r.start < u.end)
    };
    let ids: Vec<_> = short_id_ranges(text)
        .filter(|r| refs.contains(&text[r.clone()]))
        .filter(|r| apart(&links, r))
        .map(|r| (r, Link::Task))
        .collect();
    links.extend(ids);
    if !refs.paths.is_empty() {
        for (range, path) in path_candidates(text) {
            if let Some(url) = refs.paths.get(path)
                && apart(&links, &range)
            {
                links.push((range, Link::Path(url.clone())));
            }
        }
    }
    links.sort_by_key(|(r, _)| r.start);
    links
}

/// The short ids written in a task's text that name another task the TUI knows, each with
/// that task, and the local paths written in it that exist on this machine, each with the
/// address that opens it: the ones the detail draws as links.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(in crate::tui) struct TaskRefs {
    tasks: HashMap<String, TaskId>,
    /// By the path as written, without its `:line` suffix.
    paths: HashMap<String, OpenUrl>,
}

impl TaskRefs {
    /// The task `short` names, if it is one of them.
    pub(in crate::tui) fn get(&self, short: &str) -> Option<TaskId> {
        self.tasks.get(short).copied()
    }

    pub(in crate::tui) fn insert(&mut self, short: &str, id: TaskId) {
        self.tasks.insert(short.to_string(), id);
    }

    /// Makes the path `path`, as written, a link to `url`.
    pub(in crate::tui) fn insert_path(&mut self, path: &str, url: OpenUrl) {
        self.paths.insert(path.to_string(), url);
    }

    pub(in crate::tui) fn contains(&self, short: &str) -> bool {
        self.tasks.contains_key(short)
    }

    pub(in crate::tui) fn is_empty(&self) -> bool {
        self.tasks.is_empty() && self.paths.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use nudo_core::model::short_id;
    use uuid::Uuid;

    use super::*;

    fn found(text: &str) -> Option<&str> {
        find_short_id(text).map(|range| &text[range])
    }

    #[test]
    fn a_short_id_is_six_lowercase_hex_digits_standing_alone() {
        assert_eq!(found("Depends on 44862a"), Some("44862a"));
        assert_eq!(found("44862a."), Some("44862a"));
        assert_eq!(found("see #44862a, then"), Some("44862a"));
        assert_eq!(found("(44862a)"), Some("44862a"));
        assert_eq!(found("a/44862a-b"), Some("44862a"));
        assert_eq!(found("é44862aé"), Some("44862a"));
        assert_eq!(found("decade"), Some("decade"));
    }

    #[test]
    fn longer_shorter_or_uppercase_words_are_not_short_ids() {
        assert_eq!(found("44862"), None);
        assert_eq!(found("44862ab"), None, "a 7-character git SHA");
        assert_eq!(found("x44862a"), None);
        assert_eq!(found("44862a_"), None);
        assert_eq!(found("44862A"), None);
        assert_eq!(found("44862g"), None);
        assert_eq!(found("019a3c4d-0000-7000-8000-00000044862a"), None);
        assert_eq!(found(""), None);
    }

    #[test]
    fn every_short_id_of_a_text_is_found_in_order() {
        let text = "abc123 then x00000 and (def456), not abc1234 nor ABC123; 0a0a0a";
        assert_eq!(
            short_ids(text).collect::<Vec<_>>(),
            ["abc123", "def456", "0a0a0a"]
        );
        for range in short_id_ranges(text) {
            assert_eq!(range.len(), SHORT_ID_LEN);
        }
    }

    #[test]
    fn a_task_has_the_short_id_its_id_ends_in() {
        let id = TaskId::from_uuid(Uuid::from_u128(0x019a_0000_0000_7000_8000_0000_0044_862a));
        assert_eq!(short_id(&id), "44862a");
        assert!(has_short_id(id, "44862a"));
        assert!(!has_short_id(id, "44862b"));
        assert!(!has_short_id(id, "04862a"));
        assert!(!has_short_id(id, "44862A"));
        assert!(!has_short_id(id, "+4862a"));
        assert!(!has_short_id(id, "862a"));
    }

    #[test]
    fn refs_know_only_what_was_put_in() {
        let id = TaskId::from_uuid(Uuid::from_u128(1));
        let mut refs = TaskRefs::default();
        assert!(refs.is_empty());
        refs.insert("000001", id);
        assert!(!refs.is_empty());
        assert!(refs.contains("000001"));
        assert_eq!(refs.get("000001"), Some(id));
        assert_eq!(refs.get("000002"), None);
    }

    #[test]
    fn links_are_urls_and_known_short_ids_outside_them() {
        let mut refs = TaskRefs::default();
        refs.insert("abc123", TaskId::from_uuid(Uuid::from_u128(1)));
        let text = "abc123https://a.io abc123 https://a.io/abc123 def456";
        let pieces = |urls| -> Vec<(&str, Link)> {
            link_ranges(text, &refs, urls)
                .into_iter()
                .map(|(r, link)| (&text[r], link))
                .collect()
        };
        assert_eq!(
            pieces(true),
            [
                ("https://a.io", Link::Url),
                ("abc123", Link::Task),
                ("https://a.io/abc123", Link::Url),
            ]
        );
        assert_eq!(
            pieces(false),
            [("abc123", Link::Task), ("abc123", Link::Task)]
        );
        assert_eq!(
            link_ranges(text, &TaskRefs::default(), true).len(),
            2,
            "the URLs only"
        );
    }

    fn paths(text: &str) -> Vec<(&str, &str)> {
        path_candidates(text)
            .into_iter()
            .map(|(range, path)| (&text[range], path))
            .collect()
    }

    #[test]
    fn words_with_a_slash_read_as_paths_with_their_line_suffix() {
        assert_eq!(
            paths("see /etc/hosts, ~/a/b.rs and ./c or ../d/e.rs:12:3."),
            [
                ("/etc/hosts", "/etc/hosts"),
                ("~/a/b.rs", "~/a/b.rs"),
                ("./c", "./c"),
                ("../d/e.rs:12:3", "../d/e.rs"),
            ]
        );
        assert_eq!(
            paths("(src/main.rs:7) `crates/x/` é src/ñ.rs"),
            [
                ("src/main.rs:7", "src/main.rs"),
                ("crates/x/", "crates/x/"),
                ("src/ñ.rs", "src/ñ.rs"),
            ]
        );
    }

    #[test]
    fn other_words_do_not_read_as_paths() {
        assert_eq!(
            paths("README.md / // and https://a.io/b mailto:a@b.c /").len(),
            0
        );
        assert_eq!(paths("a/b:x v1.2:3 12:30 :5").len(), 1);
    }

    #[test]
    fn a_windows_path_without_a_drive_gets_no_second_slash() {
        assert_eq!(file_address("/tmp/a b", true), "file:///tmp/a%20b");
        assert_eq!(file_address(r"\\?\C:\a b", true), "file:///C:/a%20b");
    }

    #[test]
    fn paths_are_links_only_when_known_and_apart_from_the_rest() {
        let mut refs = TaskRefs::default();
        let url = file_url(std::path::Path::new("/tmp/a b")).unwrap();
        assert_eq!(url.as_str(), "file:///tmp/a%20b");
        refs.insert_path("src/a.rs", url.clone());
        refs.insert("abc123", TaskId::from_uuid(Uuid::from_u128(1)));
        let text = "src/a.rs:4 abc123 src/b.rs https://x.io/src/a.rs abc123/src/a.rs";
        let found: Vec<_> = link_ranges(text, &refs, true)
            .into_iter()
            .map(|(r, link)| (&text[r], link))
            .collect();
        assert_eq!(
            found,
            [
                ("src/a.rs:4", Link::Path(url)),
                ("abc123", Link::Task),
                ("https://x.io/src/a.rs", Link::Url),
                ("abc123", Link::Task),
            ]
        );
    }

    #[test]
    fn urls_are_found_without_trailing_punctuation() {
        let text = "See https://example.com/a_b, or http:// alone";
        let (start, end) = find_url(text).unwrap();
        assert_eq!(&text[start..end], "https://example.com/a_b");
    }

    #[test]
    fn an_http_url_with_a_one_letter_host_is_a_url() {
        let text = "see http://a now";
        let (start, end) = find_url(text).unwrap();
        assert_eq!(&text[start..end], "http://a");
    }

    #[test]
    fn an_https_url_with_a_one_letter_host_is_a_url() {
        let text = "see https://a now";
        let (start, end) = find_url(text).unwrap();
        assert_eq!(&text[start..end], "https://a");
    }

    #[test]
    fn a_bare_http_scheme_is_still_skipped() {
        assert_eq!(find_url("just http:// here"), None);
        assert_eq!(find_url("just https:// here"), None);
    }

    fn parse(dest: &str) -> Option<OpenUrl> {
        OpenUrl::parse(dest)
    }

    #[test]
    fn web_mail_and_file_urls_can_be_hyperlinks_in_any_case() {
        for dest in [
            "http://a.b/c",
            "HTTPS://a.b/c?d=e;f#g",
            "mailto:me@a.b",
            "File:///tmp/a.png",
        ] {
            assert_eq!(parse(dest).as_ref().map(OpenUrl::as_str), Some(dest));
        }
    }

    #[test]
    fn other_destinations_cannot() {
        for dest in [
            "javascript:alert(1)",
            "./notes.md",
            "#x",
            "",
            "https://a.b/\x1b]8;;evil\x1b\\",
            "https://a.b/\x07",
            "https://a.b/\u{9c}",
            "https://a.b/c d",
            "https://a.b/\u{2028}",
        ] {
            assert_eq!(parse(dest), None, "{dest:?}");
        }
        let long = format!("https://a.b/{}", "x".repeat(MAX_LEN - 12));
        assert_eq!(long.len(), MAX_LEN);
        assert!(parse(&long).is_some());
        assert_eq!(parse(&format!("{long}x")), None);
        let encoded_too_long = format!("https://a.b/{}", "ñ".repeat(MAX_LEN / 6));
        assert!(encoded_too_long.len() <= MAX_LEN);
        assert_eq!(parse(&encoded_too_long), None);
    }

    #[test]
    fn other_characters_are_percent_encoded() {
        assert_eq!(
            parse("https://es.wikipedia.org/wiki/Año")
                .as_ref()
                .map(OpenUrl::as_str),
            Some("https://es.wikipedia.org/wiki/A%C3%B1o")
        );
    }

    #[test]
    fn a_windows_path_is_written_with_its_drive_or_server() {
        assert_eq!(
            file_address(r"\\?\C:\a b\c.txt", true),
            "file:///C:/a%20b/c.txt"
        );
        assert_eq!(
            file_address(r"\\?\UNC\server\share\a", true),
            "file://server/share/a"
        );
        assert_eq!(file_address(r"C:\a", true), "file:///C:/a");
        assert_eq!(file_address("/a:b", false), "file:///a%3Ab");
    }
}

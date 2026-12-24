//! A cache of rendered Markdown: the detail draws the same notes and comments on every frame
//! of a scroll, and parsing and wrapping them is most of what a frame costs.

use std::cell::RefCell;
use std::collections::hash_map::RandomState;
use std::hash::BuildHasher;
use std::rc::Rc;

use super::markdown::{self, Rendered};
use crate::tui::shared::links::TaskRefs;
use crate::tui::shared::theme::Theme;

/// Renderings kept: the notes and the comments of the open tasks drawn at the last widths
/// (a detail lays out at two), with room for the next ones, so that a frame walking them
/// in order does not evict one it needs. A task with 100 comments takes about 200, and
/// several are on screen on a wide terminal.
const CACHE_LEN: usize = 1024;

/// A rendering and what it was rendered from.
struct Entry {
    hash: u64,
    md: String,
    width: usize,
    theme: Theme,
    refs: TaskRefs,
    rendered: Rc<Rendered>,
    used: u64,
}

impl Entry {
    fn is(&self, hash: u64, md: &str, width: usize, theme: Theme, refs: &TaskRefs) -> bool {
        self.hash == hash
            && self.width == width
            && self.md == md
            && self.theme == theme
            && self.refs == *refs
    }
}

/// Renderings by everything they depend on, the least recently used first out. The whole key
/// is compared after the hash, so nothing needs invalidating: another text, width, theme or
/// set of refs is another entry.
#[derive(Default)]
struct Cache {
    entries: Vec<Entry>,
    clock: u64,
    hasher: RandomState,
}

impl Cache {
    fn get(
        &mut self,
        hash: u64,
        md: &str,
        width: usize,
        theme: Theme,
        refs: &TaskRefs,
    ) -> Option<Rc<Rendered>> {
        let entry = (self.entries.iter_mut()).find(|e| e.is(hash, md, width, theme, refs))?;
        self.clock += 1;
        entry.used = self.clock;
        Some(Rc::clone(&entry.rendered))
    }

    fn insert(&mut self, entry: Entry) {
        if self.entries.len() >= CACHE_LEN
            && let Some(oldest) = (self.entries.iter().enumerate())
                .min_by_key(|(_, e)| e.used)
                .map(|(i, _)| i)
        {
            self.entries.swap_remove(oldest);
        }
        self.clock += 1;
        self.entries.push(Entry {
            used: self.clock,
            ..entry
        });
    }
}

thread_local! {
    static CACHE: RefCell<Cache> = RefCell::new(Cache::default());
}

/// [`markdown::render_rows`] of `md`, from the cache when it was rendered the same before.
pub fn render_rows(md: &str, width: usize, theme: Theme, refs: &TaskRefs) -> Rc<Rendered> {
    let hash = CACHE.with(|cache| cache.borrow().hasher.hash_one((md, width)));
    if let Some(hit) = CACHE.with(|cache| cache.borrow_mut().get(hash, md, width, theme, refs)) {
        return hit;
    }
    let rendered = Rc::new(markdown::render_rows(md, width, theme, refs));
    CACHE.with(|cache| {
        cache.borrow_mut().insert(Entry {
            hash,
            md: md.to_string(),
            width,
            theme,
            refs: refs.clone(),
            rendered: Rc::clone(&rendered),
            used: 0,
        });
    });
    rendered
}

#[cfg(test)]
mod tests {
    use nudo_core::model::TaskId;
    use uuid::Uuid;

    use super::*;

    fn same(a: &Rendered, b: &Rendered) -> bool {
        a.rows == b.rows && a.links == b.links
    }

    #[test]
    fn the_cache_gives_what_rendering_gives() {
        let md = "# Title\n\nSome *text* with a [link](https://example.com) and `code`.\n";
        let theme = Theme::default();
        let refs = TaskRefs::default();
        let direct = markdown::render_rows(md, 30, theme, &refs);
        let first = render_rows(md, 30, theme, &refs);
        let second = render_rows(md, 30, theme, &refs);
        assert!(same(&direct, &first));
        assert!(Rc::ptr_eq(&first, &second), "the second one is a hit");
    }

    #[test]
    fn another_text_or_width_is_a_miss() {
        let theme = Theme::default();
        let refs = TaskRefs::default();
        let md = "some words that wrap over a narrow width, more than one line of them";
        let base = render_rows(md, 20, theme, &refs);
        let narrower = render_rows(md, 12, theme, &refs);
        let other = render_rows("other words", 20, theme, &refs);
        assert!(!Rc::ptr_eq(&base, &narrower));
        assert!(!same(&base, &narrower));
        assert!(!Rc::ptr_eq(&base, &other));
        assert!(Rc::ptr_eq(&base, &render_rows(md, 20, theme, &refs)));
    }

    #[test]
    fn another_theme_or_refs_is_a_miss() {
        let md = "see 0a1b2c3d here, and [a link](https://example.com)";
        let refs = TaskRefs::default();
        let dark = Theme::new(false, false);
        let base = render_rows(md, 40, dark, &refs);
        let light = render_rows(md, 40, Theme::new(true, false), &refs);
        assert!(!Rc::ptr_eq(&base, &light));
        let mut known = TaskRefs::default();
        known.insert("0a1b2c3d", TaskId::from_uuid(Uuid::nil()));
        let with_refs = render_rows(md, 40, dark, &known);
        assert!(!Rc::ptr_eq(&base, &with_refs));
        assert!(Rc::ptr_eq(&with_refs, &render_rows(md, 40, dark, &known)));
    }

    #[test]
    fn the_least_recently_used_goes_first() {
        let theme = Theme::default();
        let refs = TaskRefs::default();
        let kept = render_rows("kept", 40, theme, &refs);
        for n in 0..CACHE_LEN * 2 {
            render_rows(&format!("filler {n}"), 40, theme, &refs);
            // Using it again keeps it the most recent.
            render_rows("kept", 40, theme, &refs);
        }
        assert!(Rc::ptr_eq(&kept, &render_rows("kept", 40, theme, &refs)));
        assert!(CACHE.with(|cache| cache.borrow().entries.len()) <= CACHE_LEN);
    }

    #[test]
    fn a_frame_of_more_texts_than_the_old_capacity_hits_on_the_second_pass() {
        let theme = Theme::default();
        let refs = TaskRefs::default();
        let texts: Vec<String> = (0..100).map(|n| format!("comment number {n}")).collect();
        // The detail alone renders each text at two widths, in order.
        let pass = || {
            (texts.iter())
                .flat_map(|md| [40, 30].map(|width| render_rows(md, width, theme, &refs)))
                .collect::<Vec<_>>()
        };
        let first = pass();
        let second = pass();
        assert_eq!(first.len(), 200);
        assert!(first.iter().zip(&second).all(|(a, b)| Rc::ptr_eq(a, b)));
    }
}

//! Comments in the store (ADR 0030): added to a live task, read with the task, found by a
//! fragment of their ID and deleted for good.

use nudo_core::model::{
    CommentId, MAX_AUTHOR_CHARS, MAX_COMMENT_CHARS, MIN_ID_FRAGMENT_LEN, NewTask, Project,
    StatusFilter, Task, TaskFilter,
};
use nudo_core::{Error, Store, TextField};

mod common;
use common::{MACHINE, git_identity};

fn store_with_project() -> (Store, Project) {
    let mut store = Store::open_in_memory().unwrap();
    let project = store
        .resolve_project(&git_identity("forgejo/xleon/foo", "/src/foo"), MACHINE)
        .unwrap();
    (store, project)
}

fn add(store: &mut Store, project: &Project, title: &str) -> Task {
    store
        .add_task(&NewTask {
            project_id: project.id,
            title: title.into(),
            ..Default::default()
        })
        .unwrap()
}

fn bodies(task: &Task) -> Vec<&str> {
    task.comments.iter().map(|c| c.body_md.as_str()).collect()
}

#[test]
fn comments_are_added_read_in_order_and_deleted() {
    let (mut store, project) = store_with_project();
    let task = add(&mut store, &project, "t");
    assert_eq!(task.comments, []);

    let first = store.add_comment(task.id, "", "first *idea*").unwrap();
    assert_eq!(first.task_id, task.id);
    assert_eq!(first.body_md, "first *idea*");
    let second = store
        .add_comment(task.id, "", "second\n\n- with\n- a list\tand a tab")
        .unwrap();
    store.add_comment(task.id, "", "third").unwrap();
    let read = store.task(task.id).unwrap();
    assert_eq!(
        bodies(&read),
        [
            "first *idea*",
            "second\n\n- with\n- a list\tand a tab",
            "third"
        ]
    );
    assert_eq!(read.comments[0], first);

    assert_eq!(store.delete_comment(second.id).unwrap(), task.id);
    assert_eq!(
        bodies(&store.task(task.id).unwrap()),
        ["first *idea*", "third"]
    );
    // Deleted for good: it can't be found or deleted again.
    let again = store.delete_comment(second.id).unwrap_err();
    assert!(matches!(again, Error::NotFound { .. }), "{again:?}");
}

#[test]
fn a_comment_leaves_the_task_updated_at_alone() {
    let (mut store, project) = store_with_project();
    let task = add(&mut store, &project, "t");
    let comment = store.add_comment(task.id, "", "c").unwrap();
    assert_eq!(store.task(task.id).unwrap().updated_at, task.updated_at);
    store.delete_comment(comment.id).unwrap();
    assert_eq!(store.task(task.id).unwrap().updated_at, task.updated_at);
}

#[test]
fn a_blank_or_controlled_body_is_refused() {
    let (mut store, project) = store_with_project();
    let task = add(&mut store, &project, "t");
    for blank in ["", "  ", "\n\t\n"] {
        let error = store.add_comment(task.id, "", blank).unwrap_err();
        assert_eq!(error.code(), "invalid", "{blank:?}: {error}");
    }
    let error = store.add_comment(task.id, "", "bell \u{7}").unwrap_err();
    assert!(
        matches!(
            error,
            Error::ControlCharacter {
                field: TextField::Comment,
                found: '\u{7}'
            }
        ),
        "{error:?}"
    );
    assert_eq!(store.task(task.id).unwrap().comments, []);
}

#[test]
fn a_comment_with_crlf_is_stored_with_line_feeds() {
    let (mut store, project) = store_with_project();
    let task = add(&mut store, &project, "t");
    let comment = store.add_comment(task.id, "", "a\r\nb\rc").unwrap();
    assert_eq!(comment.body_md, "a\nb\nc");
}

#[test]
fn a_stored_comment_with_crlf_has_line_feeds() {
    let (mut store, project) = store_with_project();
    let task = add(&mut store, &project, "t");
    store.add_comment(task.id, "", "a\r\nb\rc").unwrap();
    assert_eq!(store.task(task.id).unwrap().comments[0].body_md, "a\nb\nc");
}

#[test]
fn an_edited_comment_with_crlf_is_stored_with_line_feeds() {
    let (mut store, project) = store_with_project();
    let task = add(&mut store, &project, "t");
    let comment = store.add_comment(task.id, "", "old").unwrap();
    let edited = store.edit_comment(comment.id, "a\r\nb\rc").unwrap();
    assert_eq!(edited.body_md, "a\nb\nc");
    assert_eq!(store.task(task.id).unwrap().comments[0].body_md, "a\nb\nc");
}

#[test]
fn a_comment_of_only_carriage_returns_is_blank() {
    let (mut store, project) = store_with_project();
    let task = add(&mut store, &project, "t");
    let error = store.add_comment(task.id, "", "\r\n\r").unwrap_err();
    assert_eq!(error.code(), "invalid", "{error}");
}

#[test]
fn a_comment_over_the_limit_is_refused() {
    let (mut store, project) = store_with_project();
    let task = add(&mut store, &project, "t");
    // Characters, not bytes.
    let longest = "ñ".repeat(MAX_COMMENT_CHARS);
    assert_eq!(
        store.add_comment(task.id, "", &longest).unwrap().body_md,
        longest
    );
    let error = store
        .add_comment(task.id, "", &format!("{longest}ñ"))
        .unwrap_err();
    assert!(matches!(error, Error::Invalid(_)), "{error:?}");
    assert_eq!(store.task(task.id).unwrap().comments.len(), 1);
}

#[test]
fn a_deleted_or_missing_task_takes_no_comment_and_hides_its_own() {
    let (mut store, project) = store_with_project();
    let task = add(&mut store, &project, "t");
    let comment = store.add_comment(task.id, "", "before").unwrap();
    store.delete_task(task.id).unwrap();

    let error = store.add_comment(task.id, "", "after").unwrap_err();
    assert!(matches!(error, Error::NotFound { .. }), "{error:?}");
    let error = store.find_comment(&comment.id.to_string()).unwrap_err();
    assert!(matches!(error, Error::NotFound { .. }), "{error:?}");
    let error = store.delete_comment(comment.id).unwrap_err();
    assert!(matches!(error, Error::NotFound { .. }), "{error:?}");

    let missing = nudo_core::model::TaskId::now_v7();
    let error = store.add_comment(missing, "", "nobody").unwrap_err();
    assert!(matches!(error, Error::NotFound { .. }), "{error:?}");

    // Restored, the task has its comment back.
    store.restore_task(task.id).unwrap();
    assert_eq!(bodies(&store.task(task.id).unwrap()), ["before"]);
}

#[test]
fn a_comment_is_found_by_its_id_or_a_fragment_of_it() {
    let (mut store, project) = store_with_project();
    let task = add(&mut store, &project, "t");
    let one = store.add_comment(task.id, "", "one").unwrap();
    let two = store.add_comment(task.id, "", "two").unwrap();

    let full = one.id.to_string();
    assert_eq!(store.find_comment(&full).unwrap(), one);
    assert_eq!(store.find_comment(&full.to_uppercase()).unwrap(), one);
    assert_eq!(store.find_comment(&one.short_id()).unwrap(), one);
    assert_eq!(
        store
            .find_comment(&format!(" {} ", two.short_id().to_uppercase()))
            .unwrap(),
        two
    );

    // Both start with the same timestamp, so a short prefix names both.
    let prefix = &full[..MIN_ID_FRAGMENT_LEN];
    let error = store.find_comment(prefix).unwrap_err();
    assert!(matches!(error, Error::Ambiguous { .. }), "{error:?}");
    assert_eq!(error.code(), "ambiguous");

    let error = store.find_comment("ffffff").unwrap_err();
    assert!(matches!(error, Error::NotFound { .. }), "{error:?}");
    let error = store
        .find_comment(&CommentId::now_v7().to_string())
        .unwrap_err();
    assert!(matches!(error, Error::NotFound { .. }), "{error:?}");
    for junk in ["abc", "xyz123", "%%%%"] {
        let error = store.find_comment(junk).unwrap_err();
        assert_eq!(error.code(), "invalid", "{junk}: {error}");
    }
    // A task ID is not a comment's.
    let error = store.find_comment(&task.id.to_string()).unwrap_err();
    assert!(matches!(error, Error::NotFound { .. }), "{error:?}");
}

#[test]
fn comments_come_with_listed_found_and_searched_tasks() {
    let (mut store, project) = store_with_project();
    let commented = add(&mut store, &project, "commented docker");
    let quiet = add(&mut store, &project, "quiet docker");
    store.add_comment(commented.id, "", "a").unwrap();
    store.add_comment(commented.id, "", "b").unwrap();

    let by_id = |tasks: &[Task], id| tasks.iter().find(|t| t.id == id).unwrap().clone();
    let listed = store
        .list_tasks(&TaskFilter {
            status: StatusFilter::All,
            ..Default::default()
        })
        .unwrap();
    assert_eq!(bodies(&by_id(&listed, commented.id)), ["a", "b"]);
    assert_eq!(by_id(&listed, quiet.id).comments, []);

    let found = store.find_task(&commented.short_id()).unwrap();
    assert_eq!(bodies(&found), ["a", "b"]);
    assert_eq!(bodies(&store.live_task(commented.id).unwrap()), ["a", "b"]);

    let hits = store.search("docker", &TaskFilter::default()).unwrap();
    assert_eq!(hits.len(), 2);
    let hit = hits.iter().find(|h| h.task.id == commented.id).unwrap();
    assert_eq!(bodies(&hit.task), ["a", "b"]);
    let hits = store
        .search(&commented.short_id(), &TaskFilter::default())
        .unwrap();
    assert_eq!(bodies(&hits[0].task), ["a", "b"]);
}

#[test]
fn comments_are_not_searched() {
    let (mut store, project) = store_with_project();
    let task = add(&mut store, &project, "t");
    store.add_comment(task.id, "", "kubernetes").unwrap();
    let hits = store.search("kubernetes", &TaskFilter::default()).unwrap();
    assert_eq!(hits.len(), 0, "{hits:?}");
}

#[test]
fn an_author_is_trimmed_stored_and_read_back() {
    let (mut store, project) = store_with_project();
    let task = add(&mut store, &project, "t");
    let named = store
        .add_comment(task.id, "  DeepSeek 4.1 Flash · reviewer \t", "hi")
        .unwrap();
    assert_eq!(named.author, "DeepSeek 4.1 Flash · reviewer");
    let anonymous = store.add_comment(task.id, "", "hello").unwrap();
    assert_eq!(anonymous.author, "");
    let read = store.task(task.id).unwrap();
    assert_eq!(read.comments, [named, anonymous]);
}

#[test]
fn an_author_follows_the_line_rule_and_the_limit() {
    let (mut store, project) = store_with_project();
    let task = add(&mut store, &project, "t");
    let error = store.add_comment(task.id, "Di\nego", "hi").unwrap_err();
    assert!(
        matches!(
            error,
            Error::ControlCharacter {
                field: TextField::Author,
                found: '\n'
            }
        ),
        "{error:?}"
    );
    assert_eq!(error.code(), "control_character");

    let longest = "ñ".repeat(MAX_AUTHOR_CHARS);
    assert_eq!(
        store.add_comment(task.id, &longest, "hi").unwrap().author,
        longest
    );
    let error = store
        .add_comment(task.id, &format!("{longest}ñ"), "hi")
        .unwrap_err();
    assert_eq!(error.code(), "invalid", "{error:?}");
    assert_eq!(store.task(task.id).unwrap().comments.len(), 1);
}

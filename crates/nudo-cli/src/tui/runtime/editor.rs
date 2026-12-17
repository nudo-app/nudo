//! The external editor and the keyboard state around it: opening the notes of a task or a
//! comment in `$VISUAL`/`$EDITOR` with the TUI suspended, and pushing and popping the
//! keyboard enhancement flags, which the editor pops while it runs.

use std::borrow::Cow;
use std::io::Write;
use std::path::Path;
use std::process::Command as Process;
#[cfg(unix)]
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use nudo_core::model::Task;
use ratatui::DefaultTerminal;
use ratatui::crossterm::cursor::MoveTo;
use ratatui::crossterm::event::{
    DisableBracketedPaste, DisableFocusChange, EnableBracketedPaste, EnableFocusChange,
    KeyboardEnhancementFlags, PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::{
    Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::layout::Rect;

use crate::error::{Error, Result};
use crate::tui::app::App;
use crate::tui::shared::effect::InEditor;

/// Whether the keyboard enhancement flags are pushed on the terminal right now.
static KEYBOARD_PUSHED: AtomicBool = AtomicBool::new(false);

pub(in crate::tui) fn push_keyboard() {
    if !KEYBOARD_PUSHED.swap(true, Ordering::SeqCst)
        && execute!(
            std::io::stdout(),
            PushKeyboardEnhancementFlags(KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES)
        )
        .is_err()
    {
        KEYBOARD_PUSHED.store(false, Ordering::SeqCst);
    }
}

/// Does nothing unless the flags are pushed, so that it never pops what is not ours.
pub(in crate::tui) fn pop_keyboard() {
    if KEYBOARD_PUSHED.swap(false, Ordering::SeqCst) {
        let _ = execute!(std::io::stdout(), PopKeyboardEnhancementFlags);
    }
}

/// What the editor opens: the text, the prefix of its file's name and the notice that says
/// what it is.
pub(in crate::tui) struct EditorTarget {
    pub(in crate::tui) text: String,
    pub(in crate::tui) prefix: String,
    pub(in crate::tui) notice: String,
}

impl EditorTarget {
    /// The notes of a task, or the body of a comment of the open task, as the app has them.
    pub(in crate::tui) fn of(app: &App, what: InEditor, editor: &str) -> Result<Self> {
        let title = |task: &Task| nudo_core::text::escape_line(&task.title).into_owned();
        match what {
            InEditor::Notes(id) => {
                let task = app
                    .task(id)
                    .ok_or_else(|| Error::Invalid(fl!("tui-error-task-not-found")))?;
                Ok(Self {
                    text: task.notes_md.clone(),
                    prefix: format!("nudo-{}-", task.short_id()),
                    notice: fl!("tui-editing-notes", title = title(task), editor = editor),
                })
            }
            InEditor::Comment(id) => {
                let (comment, task) = app
                    .comment(id)
                    .zip(app.open_task())
                    .ok_or_else(|| Error::Invalid(fl!("tui-error-comment-not-found")))?;
                Ok(Self {
                    text: comment.body_md.clone(),
                    prefix: format!("nudo-{}-comment-", task.short_id()),
                    notice: fl!("tui-editing-comment", title = title(task), editor = editor),
                })
            }
        }
    }
}

/// Keeps SIGINT and SIGQUIT from killing nudo while it waits for the editor.
///
/// Without raw mode the terminal turns Ctrl+C into SIGINT for the whole foreground process
/// group. A terminal editor puts the terminal in raw mode itself, but a graphical one
/// (`code --wait`) does not, so nudo would die, leave the notes file behind and lose what
/// the editor saves later. The signals are not ignored (`SIG_IGN` would be inherited by the
/// editor, which could then not be interrupted either): a handler is installed once, which
/// `exec` resets to the default action in the child. While the guard lives, the handler does
/// nothing; the rest of the time it emulates the default action. Best effort: if the handler
/// cannot be installed, the guard does nothing. On other platforms it is empty.
struct QuietInterrupts;

#[cfg(unix)]
static INTERRUPTS: std::sync::OnceLock<Option<Arc<AtomicBool>>> = std::sync::OnceLock::new();

/// The flag of the handlers: `true` means "behave as the default action".
#[cfg(unix)]
fn interrupts_flag() -> Option<&'static Arc<AtomicBool>> {
    use signal_hook::consts::{SIGINT, SIGQUIT};
    use signal_hook::flag::register_conditional_default;

    INTERRUPTS
        .get_or_init(|| {
            let flag = Arc::new(AtomicBool::new(true));
            // `unregister` is never called: after it the signal would stay ignored.
            for signal in [SIGINT, SIGQUIT] {
                register_conditional_default(signal, Arc::clone(&flag)).ok()?;
            }
            Some(flag)
        })
        .as_ref()
}

impl QuietInterrupts {
    #[cfg(unix)]
    fn new() -> Self {
        if let Some(flag) = interrupts_flag() {
            flag.store(false, Ordering::SeqCst);
        }
        Self
    }

    #[cfg(not(unix))]
    fn new() -> Self {
        Self
    }
}

#[cfg(unix)]
impl Drop for QuietInterrupts {
    fn drop(&mut self) {
        if let Some(flag) = interrupts_flag() {
            flag.store(true, Ordering::SeqCst);
        }
    }
}

/// The editor to run: `$VISUAL`, else `$EDITOR`, skipping one that is empty or only
/// spaces, else the default of the operating system `os` (`std::env::consts::OS`):
/// `notepad` on Windows, `vi` elsewhere.
fn editor_from(visual: Option<String>, editor: Option<String>, os: &str) -> String {
    [visual, editor]
        .into_iter()
        .flatten()
        .find(|e| !e.trim().is_empty())
        .unwrap_or_else(|| default_editor(os).into())
}

/// The editor to run when neither `$VISUAL` nor `$EDITOR` names one.
fn default_editor(os: &str) -> &'static str {
    if os == "windows" { "notepad" } else { "vi" }
}

/// The command that opens `path` in `editor`. On unix the editor goes through a shell, as
/// git does (`sh -c '<editor> "$@"' <editor> <path>`), so that quoting, such as a path
/// with spaces, and arguments work and the path reaches the editor as one argument.
#[cfg(unix)]
fn editor_command(editor: &str, path: &Path) -> Process {
    let mut command = Process::new("sh");
    command
        .arg("-c")
        .arg(format!("{editor} \"$@\""))
        .arg(editor)
        .arg(path);
    command
}

/// The command that opens `path` in `editor`: the editor split on whitespace, with the
/// path as its last argument.
#[cfg(not(unix))]
fn editor_command(editor: &str, path: &Path) -> Process {
    let mut words = editor.split_whitespace();
    let mut command = Process::new(words.next().unwrap_or(default_editor(std::env::consts::OS)));
    command.args(words).arg(path);
    command
}

/// Runs `run` with the terminal given back to the shell: keyboard flags popped, raw mode,
/// bracketed paste, focus reports and the alternate screen off, interrupts kept from killing
/// nudo. Afterwards the TUI is back as it was and the next frame redraws everything. This is
/// for what needs the terminal itself: the editor, and the update.
pub(in crate::tui) fn with_terminal_released<T>(
    terminal: &mut DefaultTerminal,
    run: impl FnOnce() -> T,
) -> T {
    // Popped while still on the alternate screen, and pushed again once back on it.
    let enhanced = KEYBOARD_PUSHED.load(Ordering::SeqCst);
    pop_keyboard();
    // The program is on the terminal's own background; the next draw sets nudo's again.
    super::terminal_ground::reset();
    let quiet = QuietInterrupts::new();
    let _ = disable_raw_mode();
    let _ = execute!(
        std::io::stdout(),
        DisableBracketedPaste,
        DisableFocusChange,
        LeaveAlternateScreen,
        Clear(ClearType::All),
        MoveTo(0, 0)
    );
    let result = run();
    let _ = enable_raw_mode();
    // Only has a `Drop` on unix; the guard is empty elsewhere.
    #[cfg_attr(not(unix), allow(clippy::drop_non_drop))]
    drop(quiet);
    let _ = execute!(
        std::io::stdout(),
        EnterAlternateScreen,
        EnableBracketedPaste,
        EnableFocusChange
    );
    if enhanced {
        push_keyboard();
    }
    // Make the next frame redraw everything. `resize` clears the screen without asking
    // the terminal for the cursor position, which `clear` does and some terminals do not
    // answer. Best effort: a failed redraw must not lose the notes.
    if let Ok(size) = terminal.size() {
        let _ = terminal.resize(Rect::new(0, 0, size.width, size.height));
    }
    result
}

/// Opens the notes or the comment in `$VISUAL`/`$EDITOR` (default `vi`) with the TUI
/// suspended. Returns the text if it changed. It goes through a private temporary file (see
/// [`notes_file`]) that is removed afterwards, whatever happens.
pub(in crate::tui) fn edit_in_editor(
    terminal: &mut DefaultTerminal,
    app: &App,
    what: InEditor,
) -> Result<Option<String>> {
    let editor = editor_from(
        std::env::var("VISUAL").ok(),
        std::env::var("EDITOR").ok(),
        std::env::consts::OS,
    );
    let target = EditorTarget::of(app, what, &editor)?;
    let path = notes_file(&target.prefix, &target.text)?;

    // A terminal editor covers this; a graphical one (e.g. `code --wait`) leaves the
    // terminal waiting, so say why and how to get back. This goes to the plain terminal,
    // not through ratatui, so the title's control characters are escaped here.
    // Only a notice: one that cannot be printed must not keep the editor from opening.
    let status = with_terminal_released(terminal, || {
        let _ = writeln!(std::io::stdout().lock(), "{}", target.notice);
        editor_command(&editor, &path).status()
    });

    // By path, not through a handle: many editors save by writing a new file and renaming
    // it over this one.
    let text = std::fs::read_to_string(&path).map_err(|e| {
        Error::Io(fl!(
            "cli-err-notes-read",
            path = path.display().to_string(),
            reason = e.to_string()
        ))
    });
    match status {
        Ok(s) if s.success() => {}
        Ok(s) => {
            return Err(Error::Io(fl!(
                "tui-error-editor-exited",
                program = editor.as_str(),
                status = s.to_string()
            )));
        }
        Err(e) => {
            return Err(Error::Io(fl!(
                "tui-error-editor-run",
                program = editor.as_str(),
                error = e.to_string()
            )));
        }
    }
    let text = without_added_newline(text?, &target.text);
    Ok((text != target.text).then_some(text))
}

/// How note files are named: `<prefix><6 random characters>.md`, so that `$EDITOR` picks
/// Markdown mode. They are created exclusively (an existing file or symlink at that name
/// is an error, never followed) and readable only by the user.
fn notes_builder(prefix: &str) -> tempfile::Builder<'_, 'static> {
    let mut builder = tempfile::Builder::new();
    builder.prefix(prefix).suffix(".md");
    builder
}

/// Writes `text` (a task's notes or a comment) to a new file in the temp dir for `$EDITOR`,
/// named `prefix` followed by random characters, so that the editor shows which task it is.
/// A text that does not end in a newline gets one, so the file is a well-formed text file
/// (Markdown linters flag the lack, MD047); an empty text stays empty. The file is closed, and
/// removed when the returned path is dropped.
fn notes_file(prefix: &str, text: &str) -> Result<tempfile::TempPath> {
    let io = |e: std::io::Error| Error::Io(fl!("cli-err-notes-create", reason = e.to_string()));
    let mut file = notes_builder(prefix).tempfile().map_err(io)?;
    file.write_all(with_final_newline(text).as_bytes())
        .map_err(io)?;
    Ok(file.into_temp_path())
}

/// `text` with a final newline added when it is not empty and lacks one.
fn with_final_newline(text: &str) -> Cow<'_, str> {
    if text.is_empty() || text.ends_with('\n') {
        Cow::Borrowed(text)
    } else {
        Cow::Owned(format!("{text}\n"))
    }
}

/// Undoes [`with_final_newline`] on the text read back, if it was the one that added the
/// newline (`original` had none): drops a final `\r\n`, or else a final `\n`, and nothing else.
fn without_added_newline(mut read: String, original: &str) -> String {
    if original.is_empty() || original.ends_with('\n') {
        return read;
    }
    let cut = if read.ends_with("\r\n") {
        2
    } else {
        usize::from(read.ends_with('\n'))
    };
    read.truncate(read.len() - cut);
    read
}

#[cfg(test)]
mod notes_file_tests {
    use std::path::Path;

    #[cfg(unix)]
    use super::{editor_command, notes_builder};
    use super::{editor_from, notes_file, with_final_newline, without_added_newline};

    fn name(path: &Path) -> &str {
        path.file_name().unwrap().to_str().unwrap()
    }

    #[test]
    fn note_files_have_random_markdown_names() {
        let a = notes_file("nudo-abc123-", "x").unwrap();
        let b = notes_file("nudo-abc123-", "x").unwrap();
        assert_ne!(*a, *b);
        for file in [&a, &b] {
            let name = name(file);
            assert!(name.starts_with("nudo-abc123-"), "{name}");
            assert_eq!(file.extension(), Some("md".as_ref()), "{name}");
            assert!(name.len() > "nudo-abc123-.md".len(), "{name}");
            assert_eq!(file.parent(), Some(std::env::temp_dir().as_path()));
            assert_eq!(std::fs::read_to_string(file).unwrap(), "x\n");
        }
    }

    #[test]
    fn a_final_newline_is_added_only_when_missing_and_undone_on_read() {
        assert_eq!(with_final_newline("x"), "x\n");
        assert_eq!(with_final_newline("x\n"), "x\n");
        assert_eq!(with_final_newline("x\r\n"), "x\r\n");
        assert_eq!(with_final_newline(""), "");
        assert_eq!(without_added_newline("x\n".into(), "x"), "x");
        assert_eq!(without_added_newline("x\r\n".into(), "x"), "x");
        assert_eq!(without_added_newline("x".into(), "x"), "x");
        assert_eq!(without_added_newline("x\n\n\n".into(), "x"), "x\n\n");
        assert_eq!(without_added_newline(String::new(), "x"), "");
        assert_eq!(without_added_newline("y\n".into(), "x\n"), "y\n");
        assert_eq!(without_added_newline("y\n".into(), ""), "y\n");
    }

    #[test]
    fn an_untouched_file_reads_back_as_the_original() {
        let file = notes_file("nudo-abc123-", "x").unwrap();
        let read = std::fs::read_to_string(&file).unwrap();
        assert_eq!(without_added_newline(read, "x"), "x");
    }

    #[cfg(unix)]
    #[test]
    fn note_files_are_private() {
        use std::os::unix::fs::PermissionsExt;

        let file = notes_file("nudo-abc123-", "x").unwrap();
        let mode = std::fs::metadata(&file).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600, "{mode:o}");
    }

    #[test]
    fn note_files_go_when_dropped() {
        let file = notes_file("nudo-abc123-", "x").unwrap();
        let path = file.to_path_buf();
        assert!(path.exists());
        drop(file);
        assert!(!path.exists());
    }

    #[cfg(unix)]
    #[test]
    fn note_files_do_not_follow_a_planted_symlink() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("target");
        std::fs::write(&target, "secret").unwrap();
        std::os::unix::fs::symlink(&target, dir.path().join("nudo-x-.md")).unwrap();

        // No random part, so the name is the planted one.
        let err = notes_builder("nudo-x-")
            .rand_bytes(0)
            .tempfile_in(dir.path())
            .unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::AlreadyExists, "{err}");
        assert_eq!(std::fs::read_to_string(&target).unwrap(), "secret");
    }

    /// Writes an executable script `dir/<name>` and returns its path.
    #[cfg(unix)]
    fn script(dir: &Path, name: &str, body: &str) -> std::path::PathBuf {
        use std::os::unix::fs::PermissionsExt;

        let path = dir.join(name);
        std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    #[test]
    fn the_editor_falls_back_to_vi_when_unset_or_blank() {
        let some = |s: &str| Some(s.to_string());
        assert_eq!(editor_from(None, None, "linux"), "vi");
        assert_eq!(editor_from(None, None, "macos"), "vi");
        assert_eq!(editor_from(None, None, "windows"), "notepad");
        assert_eq!(editor_from(some(""), None, "windows"), "notepad");
        assert_eq!(editor_from(some("code -w"), None, "windows"), "code -w");
        assert_eq!(editor_from(some(""), some("  "), "linux"), "vi");
        assert_eq!(editor_from(some(""), some("nano"), "linux"), "nano");
        assert_eq!(
            editor_from(some("code -w"), some("nano"), "linux"),
            "code -w"
        );
    }

    /// Runs the editor on the file as `edit_in_editor` does. This one saves the way vim and
    /// many editors do, by renaming a new file over the old one.
    #[cfg(unix)]
    #[test]
    fn an_editor_that_replaces_the_file_is_read_back_and_cleaned_up() {
        let file = notes_file("nudo-abc123-", "original").unwrap();
        let status = editor_command(
            r#"sh -c 'printf edited > "$1.new" && mv "$1.new" "$1"' sh"#,
            &file,
        )
        .status()
        .unwrap();
        assert!(status.success());
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "edited");

        let path = file.to_path_buf();
        let new = path.with_file_name(format!("{}.new", name(&path)));
        drop(file);
        assert!(!path.exists());
        assert!(!new.exists());
    }

    #[cfg(unix)]
    #[test]
    fn an_editor_with_spaces_in_its_path_and_an_argument_runs() {
        let dir = tempfile::tempdir().unwrap();
        let bin = dir.path().join("dir with space");
        std::fs::create_dir(&bin).unwrap();
        let ed = script(&bin, "ed", r#"printf %s "$1" > "$2""#);
        let file = notes_file("nudo-abc123-", "original").unwrap();

        let editor = format!("\"{}\" -w", ed.display());
        assert!(editor_command(&editor, &file).status().unwrap().success());
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "-w");
    }

    #[cfg(unix)]
    #[test]
    fn a_path_with_spaces_and_quotes_reaches_the_editor_whole() {
        let dir = tempfile::tempdir().unwrap();
        let ed = script(dir.path(), "ed", r#"printf %s "$#:$1" > "$1.out""#);
        let odd = dir.path().join("a b 'c' \"d\".md");
        std::fs::write(&odd, "").unwrap();

        let status = editor_command(&ed.display().to_string(), &odd)
            .status()
            .unwrap();
        assert!(status.success());
        let out = odd.with_file_name("a b 'c' \"d\".md.out");
        assert_eq!(
            std::fs::read_to_string(out).unwrap(),
            format!("1:{}", odd.display())
        );
    }
}

#[cfg(all(test, unix))]
mod interrupt_tests {
    use std::os::unix::process::ExitStatusExt;
    use std::process::Command;
    use std::sync::atomic::Ordering;

    use signal_hook::consts::SIGINT;

    use super::{QuietInterrupts, interrupts_flag};

    /// One test, so nothing else races on the global flag.
    #[test]
    fn nudo_survives_an_interrupt_the_editor_still_gets() {
        let quiet = QuietInterrupts::new();
        let flag = interrupts_flag().expect("the handlers are installed");
        assert!(!flag.load(Ordering::SeqCst));

        // Would kill this process without the guard.
        signal_hook::low_level::raise(SIGINT).unwrap();

        // The editor starts with the default action, so it does die.
        let status = Command::new("sh")
            .args(["-c", "kill -INT $$; exit 0"])
            .status()
            .unwrap();
        assert_eq!(status.signal(), Some(SIGINT));

        drop(quiet);
        assert!(flag.load(Ordering::SeqCst));
    }
}

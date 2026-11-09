//! Pieces of the TUI that keep their own state and handle their own keys, apart from
//! `App`. Each one has the same shape: a state struct, `handle_key(..) -> Outcome<T>`, one
//! way to draw it, and tests that do not build an `App`.

pub mod text_input;

/// What a component did with a key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome<T> {
    /// Not one of its keys: the caller may use it.
    Ignored,
    /// Handled; the component stays as it is on screen.
    Consumed,
    /// Closed without a result (Esc).
    Cancel,
    /// The user confirmed. Whether the component closes is the caller's decision.
    Submit(T),
}

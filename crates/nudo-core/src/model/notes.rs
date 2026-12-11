//! The hash of a task's notes, which a client sends back to say what it read (ADR 0115).

const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// A fingerprint of `notes`: their 64-bit FNV-1a hash as 16 lowercase hex digits. It is
/// not secret and not a defence against anyone, only a way to tell that the notes are not
/// the ones a client read. Stable, and with no dependency, so every client computes it.
pub fn notes_hash(notes: &str) -> String {
    let hash = notes.bytes().fold(FNV_OFFSET, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(FNV_PRIME)
    });
    format!("{hash:016x}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hash_has_reference_values() {
        assert_eq!(notes_hash(""), "cbf29ce484222325");
        assert_eq!(notes_hash("a"), "af63dc4c8601ec8c");
        assert_eq!(notes_hash("foobar"), "85944171f73967e8");
    }

    #[test]
    fn a_change_of_one_character_changes_the_hash() {
        assert_ne!(notes_hash("old"), notes_hash("olD"));
        assert_ne!(notes_hash("old"), notes_hash("old\n"));
        assert_eq!(notes_hash("old").len(), 16);
    }
}

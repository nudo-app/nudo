//! Who a comment is written as (ADR 0040), resolved here on the client and sent with the
//! comment; the server never guesses it. In order: `--author`, `NUDO_AUTHOR`, the
//! `author` config key (the last two are [`crate::client_settings::Config::author`]), the
//! system user's full name, and nothing.

use std::sync::OnceLock;

/// The author to send: the first of `flag` and `setting` that is not blank, trimmed, else
/// the system user's full name, else empty. The system name is only looked up when the
/// first two give none.
pub fn resolve(flag: Option<&str>, setting: Option<&str>) -> String {
    pick(flag, setting, system_name)
}

fn pick(flag: Option<&str>, setting: Option<&str>, system: impl FnOnce() -> String) -> String {
    [flag, setting]
        .into_iter()
        .flatten()
        .map(str::trim)
        .find(|name| !name.is_empty())
        .map_or_else(system, str::to_string)
}

/// The system user's full name, read once per process.
fn system_name() -> String {
    static NAME: OnceLock<String> = OnceLock::new();
    NAME.get_or_init(read_system_name).clone()
}

/// What the password database says about this user (`getpwuid`, which on macOS goes
/// through Directory Services). Outside Unix there is no such name.
#[cfg(unix)]
fn read_system_name() -> String {
    use nix::unistd::{Uid, User};

    match User::from_uid(Uid::current()) {
        Ok(Some(user)) => full_name(&user.gecos.to_string_lossy(), &user.name),
        _ => String::new(),
    }
}

#[cfg(not(unix))]
fn read_system_name() -> String {
    String::new()
}

/// The full name in a GECOS field: what comes before the first comma, trimmed. Empty if
/// there is none or it is just the `login` name, which says nothing a person would sign
/// with.
#[cfg_attr(not(unix), allow(dead_code))]
fn full_name(gecos: &str, login: &str) -> String {
    let name = gecos.split(',').next().unwrap_or_default().trim();
    if name == login {
        String::new()
    } else {
        name.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_gecos_field_gives_the_name_before_the_first_comma() {
        assert_eq!(full_name("Diego,,,", "xleon"), "Diego");
        assert_eq!(
            full_name("  Diego Example , Room 3", "xleon"),
            "Diego Example"
        );
        assert_eq!(full_name("xleon", "xleon"), "");
        assert_eq!(full_name("xleon,,,", "xleon"), "");
        assert_eq!(full_name("", "xleon"), "");
        assert_eq!(full_name(",,,", "xleon"), "");
    }

    #[test]
    fn the_first_given_name_wins_over_the_system_one() {
        let system = || "System".to_string();
        assert_eq!(pick(Some("Flag"), Some("Env"), system), "Flag");
        assert_eq!(pick(None, Some(" Env "), system), "Env");
        assert_eq!(pick(Some("  "), Some("Env"), system), "Env");
        assert_eq!(pick(None, None, system), "System");
        assert_eq!(pick(Some(""), Some(""), String::new), "");
    }

    #[test]
    fn the_system_name_is_not_looked_up_when_one_is_given() {
        let never = || panic!("looked up the system user");
        assert_eq!(pick(Some("Flag"), None, never), "Flag");
        assert_eq!(pick(None, Some("Env"), never), "Env");
    }
}

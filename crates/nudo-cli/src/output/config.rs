use nudo_core::config::Source;

use crate::commands::config::ConfigFile;
use crate::config_file;

/// `nudo config`: the config file as it is, or the keys it takes when it is empty.
pub fn config_contents(file: &ConfigFile) -> String {
    let path = file.path.display();
    if file.content.trim().is_empty() {
        let empty = fl!("cli-config-empty", path = path.to_string());
        format!("{empty}\n{}", config_file::key_list())
    } else {
        format!("# {path}\n{}", file.content.trim_end())
    }
}

/// `nudo config get`: the value of `key` and where it comes from.
pub fn config_value(key: &str, value: Option<&str>, source: Source) -> String {
    match (value, source) {
        // Only backup.dir: its default is computed by nudod.
        (None, Source::Default) if config_file::is_server_key(key) => {
            fl!("cli-config-not-set-backup-dir")
        }
        (None, _) => fl!("cli-config-not-set"),
        (Some(value), Source::Env) => {
            let env = nudo_core::config::key(key).map_or("environment", |k| k.env);
            fl!("cli-config-from-env", value = value, env = env)
        }
        (Some(value), Source::Default) => fl!("cli-config-default", value = value),
        (Some(value), Source::File) => value.to_string(),
    }
}

/// `nudo config set` and `unset`: the `key` saved, then the `note` on what it means for
/// the server, if any.
pub fn config_changed(key: &str, note: Option<&str>) -> String {
    let saved = fl!("cli-config-saved", key = key);
    match note {
        Some(note) => format!("{saved}\n{note}"),
        None => saved,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_contents_lists_the_keys_only_when_the_file_is_empty() {
        let file = |content: &str| ConfigFile {
            content: content.into(),
            path: "/home/me/.config/nudo/config.toml".into(),
            unknown_keys: Vec::new(),
        };
        assert_eq!(
            config_contents(&file("server = \"x\"\n\n")),
            "# /home/me/.config/nudo/config.toml\nserver = \"x\""
        );
        assert_eq!(
            config_contents(&file(" \n")),
            format!(
                "/home/me/.config/nudo/config.toml is empty or missing. Keys:\n{}",
                config_file::key_list()
            )
        );
    }

    #[test]
    fn config_value_says_where_the_value_comes_from() {
        let cases = [
            (
                "backup.dir",
                None,
                Source::Default,
                "(not set; nudod uses backups/ next to its database)",
            ),
            ("token", None, Source::Default, "(not set)"),
            ("backup.dir", None, Source::File, "(not set)"),
            (
                "server",
                Some("http://x"),
                Source::Env,
                "http://x (from NUDO_SERVER)",
            ),
            ("backup.keep", Some("10"), Source::Default, "10 (default)"),
            ("backup.keep", Some("5"), Source::File, "5"),
        ];
        for (key, value, source, shown) in cases {
            assert_eq!(config_value(key, value, source), shown, "{key}");
        }
        assert_eq!(config_changed("lang", None), "Saved lang.");
        assert_eq!(
            config_changed("backup.dir", Some("Restarted the local nudod to apply it.")),
            "Saved backup.dir.\nRestarted the local nudod to apply it."
        );
    }
}

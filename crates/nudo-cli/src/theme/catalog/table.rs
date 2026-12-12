//! The themes of the catalog and their text, generated with them (see `tests/`).

#[rustfmt::skip]
pub(crate) const CATALOG: &[(&str, &str)] = &[
    ("dracula", include_str!("dracula.toml")),
    ("catppuccin-latte", include_str!("catppuccin-latte.toml")),
    ("catppuccin-frappe", include_str!("catppuccin-frappe.toml")),
    ("catppuccin-macchiato", include_str!("catppuccin-macchiato.toml")),
    ("catppuccin-mocha", include_str!("catppuccin-mocha.toml")),
    ("nord", include_str!("nord.toml")),
    ("gruvbox-dark", include_str!("gruvbox-dark.toml")),
    ("gruvbox-light", include_str!("gruvbox-light.toml")),
    ("tokyonight-night", include_str!("tokyonight-night.toml")),
    ("tokyonight-storm", include_str!("tokyonight-storm.toml")),
    ("tokyonight-day", include_str!("tokyonight-day.toml")),
    ("solarized-dark", include_str!("solarized-dark.toml")),
    ("solarized-light", include_str!("solarized-light.toml")),
    ("rose-pine", include_str!("rose-pine.toml")),
    ("rose-pine-moon", include_str!("rose-pine-moon.toml")),
    ("rose-pine-dawn", include_str!("rose-pine-dawn.toml")),
    ("kanagawa-wave", include_str!("kanagawa-wave.toml")),
    ("kanagawa-lotus", include_str!("kanagawa-lotus.toml")),
    ("onedark", include_str!("onedark.toml")),
    ("onedark-light", include_str!("onedark-light.toml")),
];

use super::*;

fn installed(path: &str, resolved: &str) -> Installed {
    Installed {
        path: PathBuf::from(path),
        resolved: PathBuf::from(resolved),
        receipt: false,
        cargo_tracked: false,
    }
}

/// Both apps copied by hand into `/opt/bin`, nothing else on disk.
fn inputs(os: Os) -> Inputs {
    Inputs {
        os,
        nudo: installed("/opt/bin/nudo", "/opt/bin/nudo"),
        nudod: Some(installed("/opt/bin/nudod", "/opt/bin/nudod")),
        cargo_bin: Some(PathBuf::from("/home/a/.cargo/bin")),
        brew: PathBuf::from("/opt/homebrew/bin/brew"),
        cargo: PathBuf::from("/home/a/.cargo/bin/cargo"),
        receipts: Vec::new(),
        skill: None,
        purge: None,
        chosen: Vec::new(),
        home: Some(PathBuf::from("/home/a")),
    }
}

fn described(plan: &Plan) -> Vec<String> {
    plan.steps.iter().map(Step::describe).collect()
}

#[test]
fn homebrew_uninstalls_both_with_one_brew() {
    let mut inputs = inputs(Os::Unix);
    inputs.nudo = installed(
        "/opt/homebrew/bin/nudo",
        "/opt/homebrew/Cellar/nudo/0.4.0/bin/nudo",
    );
    inputs.nudod = Some(installed(
        "/opt/homebrew/bin/nudod",
        "/opt/homebrew/Cellar/nudod/0.4.0/bin/nudod",
    ));
    let plan = plan(&inputs);
    assert_eq!(plan.remover, Remover::Brew);
    assert_eq!(described(&plan), ["brew uninstall nudod nudo"]);
    assert_eq!(plan.deferred, None);
}

#[test]
fn cargo_uninstalls_what_it_tracks_in_its_own_bin() {
    let mut inputs = inputs(Os::Unix);
    inputs.nudo = installed("/home/a/.cargo/bin/nudo", "/home/a/.cargo/bin/nudo");
    inputs.nudo.cargo_tracked = true;
    inputs.nudod = Some(Installed {
        cargo_tracked: true,
        ..installed("/home/a/.cargo/bin/nudod", "/home/a/.cargo/bin/nudod")
    });
    let plan = plan(&inputs);
    assert_eq!(plan.remover, Remover::Cargo);
    assert_eq!(described(&plan), ["cargo uninstall nudod nudo"]);
}

#[test]
fn a_tracked_name_elsewhere_than_cargo_bin_is_a_file() {
    let mut inputs = inputs(Os::Unix);
    inputs.nudo.cargo_tracked = true;
    let plan = plan(&inputs);
    assert_eq!(plan.remover, Remover::Files);
    assert_eq!(
        described(&plan),
        ["rm /opt/bin/nudod", "rm /opt/bin/nudo"],
        "nudod goes first, then nudo"
    );
}

#[test]
fn the_installer_deletes_the_files_and_the_receipts() {
    let mut inputs = inputs(Os::Unix);
    inputs.nudo = installed("/home/a/.cargo/bin/nudo", "/home/a/.cargo/bin/nudo");
    inputs.nudo.receipt = true;
    // `cargo-home` layout: the receipt wins over a cargo record of the same name.
    inputs.nudo.cargo_tracked = true;
    inputs.nudod = None;
    inputs.receipts = vec![PathBuf::from("/home/a/.config/nudo/nudo-receipt.json")];
    let plan = plan(&inputs);
    assert_eq!(plan.remover, Remover::Installer);
    assert_eq!(
        described(&plan),
        [
            "rm /home/a/.cargo/bin/nudo",
            "rm /home/a/.config/nudo/nudo-receipt.json",
            "rmdir /home/a/.config/nudo",
        ]
    );
}

#[test]
fn each_app_goes_its_own_way() {
    let mut inputs = inputs(Os::Unix);
    inputs.nudo = installed("/home/a/.cargo/bin/nudo", "/home/a/.cargo/bin/nudo");
    inputs.nudo.cargo_tracked = true;
    inputs.nudod = Some(installed(
        "/home/a/.cargo/bin/nudod",
        "/home/a/.cargo/bin/nudod",
    ));
    let plan = plan(&inputs);
    assert_eq!(
        described(&plan),
        ["cargo uninstall nudo", "rm /home/a/.cargo/bin/nudod"]
    );
}

#[test]
fn windows_leaves_the_running_nudo_for_after() {
    let mut inputs = inputs(Os::Windows);
    let plan = plan(&inputs);
    assert_eq!(described(&plan), ["rm /opt/bin/nudod"]);
    assert_eq!(
        plan.deferred,
        Some(Deferred::Remove(PathBuf::from("/opt/bin/nudo")))
    );

    inputs.nudo = installed("/home/a/.cargo/bin/nudo", "/home/a/.cargo/bin/nudo");
    inputs.nudo.cargo_tracked = true;
    inputs.nudod = Some(Installed {
        cargo_tracked: true,
        ..installed("/home/a/.cargo/bin/nudod", "/home/a/.cargo/bin/nudod")
    });
    let plan = super::plan(&inputs);
    assert_eq!(described(&plan), ["cargo uninstall nudod"]);
    assert_eq!(
        plan.deferred,
        Some(Deferred::CargoUninstall(PathBuf::from(
            "/home/a/.cargo/bin/cargo"
        )))
    );
}

#[test]
fn the_skill_goes_and_its_parent_if_empty() {
    let mut inputs = inputs(Os::Unix);
    inputs.nudod = None;
    inputs.skill = Some(PathBuf::from("/home/a/.local/share/nudo/skill/nudo"));
    assert_eq!(
        described(&plan(&inputs)),
        [
            "rm /opt/bin/nudo",
            "rm -r /home/a/.local/share/nudo/skill/nudo",
            "rmdir /home/a/.local/share/nudo/skill",
        ]
    );
}

#[test]
fn purge_deletes_the_folders_and_lists_what_the_user_chose() {
    let mut inputs = inputs(Os::Unix);
    inputs.nudod = None;
    inputs.purge = Some(Purge {
        config_file: Some(PathBuf::from("/home/a/.config/nudo/config.toml")),
        config_is_default: true,
        themes: Some(PathBuf::from("/home/a/.config/nudo/themes")),
        data: Some(PathBuf::from("/home/a/.local/share/nudo")),
        state: Some(PathBuf::from("/home/a/.local/state/nudo")),
    });
    inputs.chosen = vec![PathBuf::from("/home/a/Dropbox/nudo")];
    let plan = plan(&inputs);
    assert_eq!(
        described(&plan),
        [
            "rm /opt/bin/nudo",
            "rm -r /home/a/.config/nudo",
            "rm -r /home/a/.local/share/nudo",
            "rm -r /home/a/.local/state/nudo",
        ]
    );
    assert_eq!(plan.left, [PathBuf::from("/home/a/Dropbox/nudo")]);
}

#[test]
fn without_purge_nothing_the_user_chose_is_listed() {
    let mut inputs = inputs(Os::Unix);
    inputs.chosen = vec![PathBuf::from("/home/a/Dropbox/nudo")];
    assert_eq!(plan(&inputs).left, Vec::<PathBuf>::new());
}

#[test]
fn a_config_of_its_own_goes_alone_with_its_themes() {
    let mut inputs = inputs(Os::Windows);
    inputs.nudod = None;
    inputs.purge = Some(Purge {
        config_file: Some(PathBuf::from("/c/my.toml")),
        config_is_default: false,
        themes: Some(PathBuf::from("/c/themes")),
        data: Some(PathBuf::from("/l/nudo")),
        state: Some(PathBuf::from("/l/nudo")),
    });
    assert_eq!(
        described(&plan(&inputs)),
        ["rm /c/my.toml", "rm -r /c/themes", "rm -r /l/nudo"],
        "on Windows data and state are one folder, deleted once"
    );
}

#[test]
fn a_folder_that_is_not_nudos_is_never_deleted() {
    let mut inputs = inputs(Os::Unix);
    inputs.nudod = None;
    inputs.purge = Some(Purge {
        // `NUDO_CONFIG` unset but `XDG_*` pointing somewhere odd.
        config_file: Some(PathBuf::from("/home/a/config.toml")),
        config_is_default: true,
        data: Some(PathBuf::from("/")),
        state: Some(PathBuf::from("/home/a/stuff")),
        ..Purge::default()
    });
    let plan = plan(&inputs);
    assert!(
        plan.steps
            .iter()
            .all(|step| !matches!(step, Step::RemoveDir(_))),
        "{:?}",
        described(&plan)
    );
    assert_eq!(
        plan.left,
        [
            PathBuf::from("/home/a"),
            PathBuf::from("/"),
            PathBuf::from("/home/a/stuff")
        ]
    );
}

#[test]
fn every_folder_deleted_is_nudos_own() {
    assert!(owned(
        Path::new("/home/a/.config/nudo"),
        Some(Path::new("/home/a"))
    ));
    assert!(owned(Path::new("/x/skill"), None));
    assert!(!owned(
        Path::new("/home/nudo"),
        Some(Path::new("/home/nudo"))
    ));
    assert!(!owned(Path::new("/"), None));
    assert!(!owned(Path::new("/home/a/Dropbox"), None));
}

//! What Windows needs to take away the running `nudo.exe`: it cannot be deleted while it
//! runs, so a hidden PowerShell started on the way out waits for this process to end
//! (`Wait-Process -Id`, no race on a fixed delay) and then deletes it, or runs
//! `cargo uninstall nudo`. The command is built on every system, so it is tested on all.

use super::plan::Deferred;

/// The PowerShell program and its arguments that finish `deferred` once the process `pid`
/// has ended.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn deferred_command(pid: u32, deferred: &Deferred) -> (String, Vec<String>) {
    let then = match deferred {
        Deferred::Remove(exe) => format!(
            "Remove-Item -LiteralPath {} -Force",
            quoted(&exe.to_string_lossy())
        ),
        Deferred::CargoUninstall(cargo) => {
            format!("& {} uninstall nudo", quoted(&cargo.to_string_lossy()))
        }
    };
    let script = format!("Wait-Process -Id {pid} -ErrorAction SilentlyContinue; {then}");
    let args = [
        "-NoProfile",
        "-NonInteractive",
        "-WindowStyle",
        "Hidden",
        "-Command",
        &script,
    ];
    (
        "powershell".to_string(),
        args.iter().map(ToString::to_string).collect(),
    )
}

/// A PowerShell string literal: in single quotes, where a quote is written twice.
#[cfg_attr(not(windows), allow(dead_code))]
fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', "''"))
}

/// Starts [`deferred_command`] for this process, in its own process group and without a
/// window (the flags `autostart` starts `nudod` with, so it outlives the terminal), and
/// does not wait for it.
#[cfg(windows)]
pub fn spawn(deferred: &Deferred) -> std::io::Result<()> {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    /// `CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW`.
    const FLAGS: u32 = 0x0000_0200 | 0x0800_0000;

    let (program, args) = deferred_command(std::process::id(), deferred);
    Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(FLAGS)
        .spawn()
        .map(drop)
}

/// Nothing is ever deferred outside Windows.
#[cfg(not(windows))]
#[allow(clippy::unnecessary_wraps, reason = "the same signature as on Windows")]
pub fn spawn(_deferred: &Deferred) -> std::io::Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    #[test]
    fn it_waits_for_this_process_then_deletes_the_file() {
        let deferred = Deferred::Remove(PathBuf::from(r"C:\Users\a\.cargo\bin\nudo.exe"));
        let (program, args) = deferred_command(4242, &deferred);
        assert_eq!(program, "powershell");
        assert_eq!(
            args.last().unwrap(),
            r"Wait-Process -Id 4242 -ErrorAction SilentlyContinue; Remove-Item -LiteralPath 'C:\Users\a\.cargo\bin\nudo.exe' -Force"
        );
    }

    #[test]
    fn a_quote_in_the_path_is_doubled() {
        let deferred = Deferred::CargoUninstall(PathBuf::from(r"C:\Users\o'brien\cargo.exe"));
        let (_, args) = deferred_command(1, &deferred);
        assert!(
            args.last()
                .unwrap()
                .ends_with(r"& 'C:\Users\o''brien\cargo.exe' uninstall nudo"),
            "{args:?}"
        );
    }
}

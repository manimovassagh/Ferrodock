//! Putting Ferrodock's `docker` on the PATH and its engine on the
//! standard socket, and taking them away again:
//!
//! - macOS: a link in /usr/local/bin, and a small launchd job that links
//!   /var/run/docker.sock to the engine at every start of the Mac (macOS
//!   empties /var/run), when nothing else is there. One administrator
//!   password does both.
//! - Linux: a link in ~/.local/bin. The engine's service links the
//!   standard socket itself (`vm/linux.rs`).
//! - Windows: Ferrodock's `bin` folder on the user's Path.

use std::path::Path;

/// The launchd job that links the standard socket (macOS).
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
const LABEL: &str = "io.github.manimovassagh.ferrodock.docker-socket";

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn job_file() -> String {
    format!("/Library/LaunchDaemons/{LABEL}.plist")
}

/// The shell command that links the standard socket to `socket`, unless
/// something answers there already.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn link_socket(socket: &Path) -> String {
    let standard = super::STANDARD_SOCKET;
    format!("test -e {standard} || ln -sfh {} {standard}", quote(socket))
}

/// The launchd job, run as root when the Mac starts.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn job(socket: &Path) -> String {
    let command = link_socket(socket)
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>{LABEL}</string>
    <key>ProgramArguments</key>
    <array>
        <string>/bin/sh</string>
        <string>-c</string>
        <string>{command}</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
</dict>
</plist>
"#
    )
}

#[cfg(not(windows))]
fn quote(path: &Path) -> String {
    super::super::cli_install::quote(path)
}

#[cfg(windows)]
fn quote(path: &Path) -> String {
    format!("'{}'", path.display())
}

/// Run as root: installs the job (written to `staged` first) and starts
/// it, and links `docker` into `link_dir` when `link` is.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn on_script(staged: &Path, docker: &Path, link: Option<&Path>) -> String {
    let job = job_file();
    let mut lines = Vec::new();
    if let Some(dir) = link {
        lines.push(format!("mkdir -p {}", quote(dir)));
        lines.push(format!(
            "ln -sf {} {}",
            quote(docker),
            quote(&dir.join("docker"))
        ));
    }
    lines.push(format!("cp {} {job}", quote(staged)));
    lines.push(format!("chown root:wheel {job}"));
    lines.push(format!("chmod 644 {job}"));
    lines.push(format!(
        "launchctl bootout system/{LABEL} 2>/dev/null || true"
    ));
    lines.push(format!("launchctl bootstrap system {job}"));
    lines.join(" && ")
}

/// Run as root: removes the job, and the links that are Ferrodock's.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn off_script(socket: &Path, docker: &Path, link_dir: &Path) -> String {
    let job = job_file();
    let standard = super::STANDARD_SOCKET;
    let link = quote(&link_dir.join("docker"));
    [
        format!("(launchctl bootout system/{LABEL} 2>/dev/null || true)"),
        format!("rm -f {job}"),
        format!(
            "(test \"$(readlink {standard})\" != {} || rm -f {standard})",
            quote(socket)
        ),
        format!(
            "(test \"$(readlink {link})\" != {} || rm -f {link})",
            quote(docker)
        ),
    ]
    .join(" && ")
}

/// Whether `link` is a link to `target`.
#[cfg(not(windows))]
fn links_to(link: &Path, target: &Path) -> bool {
    std::fs::read_link(link).is_ok_and(|t| t == target)
}

/// Puts the `docker` in `bin` on the PATH when `link` (no other `docker`
/// is there), and the engine at `socket` on the standard socket.
#[cfg(target_os = "macos")]
pub fn turn_on(bin: &Path, socket: &Path, link: bool) -> Result<(), String> {
    let dir = Path::new("/usr/local/bin");
    let docker = bin.join("docker");
    let mut link = link && !links_to(&dir.join("docker"), &docker);
    if link && std::fs::create_dir_all(dir).is_ok() {
        let _ = std::fs::remove_file(dir.join("docker"));
        link = std::os::unix::fs::symlink(&docker, dir.join("docker")).is_err();
    }
    let wanted = job(socket);
    let installed = std::fs::read_to_string(job_file()).is_ok_and(|text| text == wanted);
    if installed && !link {
        return Ok(());
    }
    let staged = std::env::temp_dir().join(format!("{LABEL}.plist"));
    std::fs::write(&staged, wanted).map_err(|e| e.to_string())?;
    let result = super::super::cli_install::administrator(
        &on_script(&staged, &docker, link.then_some(dir)),
        "Ferrodock wants to set up the docker command and /var/run/docker.sock.",
    );
    let _ = std::fs::remove_file(&staged);
    result
}

#[cfg(target_os = "macos")]
pub fn turn_off(bin: &Path, socket: &Path) -> Result<(), String> {
    let dir = Path::new("/usr/local/bin");
    let docker = bin.join("docker");
    let link = dir.join("docker");
    if links_to(&link, &docker) {
        let _ = std::fs::remove_file(&link);
    }
    let standard = Path::new(super::STANDARD_SOCKET);
    if !Path::new(&job_file()).exists() && !links_to(standard, socket) && !links_to(&link, &docker)
    {
        return Ok(());
    }
    super::super::cli_install::administrator(
        &off_script(socket, &docker, dir),
        "Ferrodock wants to give the docker command back.",
    )
}

/// ~/.local/bin, where Linux finds a user's own commands.
#[cfg(all(unix, not(target_os = "macos")))]
fn local_bin() -> Result<std::path::PathBuf, String> {
    std::env::var_os("HOME")
        .map(|home| Path::new(&home).join(".local/bin"))
        .ok_or_else(|| "No home folder".to_owned())
}

#[cfg(all(unix, not(target_os = "macos")))]
pub fn turn_on(bin: &Path, _socket: &Path, link: bool) -> Result<(), String> {
    let dir = local_bin()?;
    let docker = bin.join("docker");
    if !link || links_to(&dir.join("docker"), &docker) {
        return Ok(());
    }
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let _ = std::fs::remove_file(dir.join("docker"));
    std::os::unix::fs::symlink(&docker, dir.join("docker"))
        .map_err(|e| format!("{}: {e}", dir.join("docker").display()))
}

#[cfg(all(unix, not(target_os = "macos")))]
pub fn turn_off(bin: &Path, _socket: &Path) -> Result<(), String> {
    let link = local_bin()?.join("docker");
    if links_to(&link, &bin.join("docker")) {
        std::fs::remove_file(&link).map_err(|e| format!("{}: {e}", link.display()))?;
    }
    Ok(())
}

#[cfg(windows)]
pub fn turn_on(bin: &Path, _socket: &Path, link: bool) -> Result<(), String> {
    if !link {
        return Ok(());
    }
    super::super::cli_install::windows::add_to_user_path(bin)
}

#[cfg(windows)]
pub fn turn_off(bin: &Path, _socket: &Path) -> Result<(), String> {
    super::super::cli_install::windows::remove_from_user_path(bin)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    const SOCKET: &str = "/Users/me/.ferrodock/docker.sock";

    #[test]
    fn the_job_links_the_socket_only_when_its_free() {
        let job = job(Path::new(SOCKET));
        assert!(job.contains(&format!("<string>{LABEL}</string>")));
        assert!(job.contains("<key>RunAtLoad</key>"));
        assert!(job.contains(
            "test -e /var/run/docker.sock || ln -sfh '/Users/me/.ferrodock/docker.sock' \
             /var/run/docker.sock"
        ));
    }

    #[test]
    fn one_password_does_both() {
        let script = on_script(
            Path::new("/tmp/job.plist"),
            Path::new("/Users/me/.ferrodock/bin/docker"),
            Some(Path::new("/usr/local/bin")),
        );
        assert!(script.starts_with("mkdir -p '/usr/local/bin' && ln -sf "));
        assert!(script.contains(&format!(
            "cp '/tmp/job.plist' /Library/LaunchDaemons/{LABEL}.plist"
        )));
        assert!(script.ends_with(&format!(
            "launchctl bootstrap system /Library/LaunchDaemons/{LABEL}.plist"
        )));
        let without = on_script(
            Path::new("/tmp/job.plist"),
            Path::new("/Users/me/.ferrodock/bin/docker"),
            None,
        );
        assert!(!without.contains("ln -sf"));
    }

    #[test]
    fn turning_off_removes_only_whats_ours() {
        let script = off_script(
            Path::new(SOCKET),
            Path::new("/Users/me/.ferrodock/bin/docker"),
            Path::new("/usr/local/bin"),
        );
        assert!(script.contains(&format!("launchctl bootout system/{LABEL}")));
        assert!(script.contains(
            "(test \"$(readlink /var/run/docker.sock)\" != '/Users/me/.ferrodock/docker.sock' \
             || rm -f /var/run/docker.sock)"
        ));
        assert!(script.contains("readlink '/usr/local/bin/docker'"));
    }
}

//! Whether another Docker engine is set up on this computer (Docker
//! Desktop, OrbStack, Rancher Desktop, Colima, or the Docker engine from
//! the system's packages): then Ferrodock leaves the `docker` command to
//! it unless the user asks.

use std::path::{Path, PathBuf};

/// What was found, gathered by [`look`] and judged by [`other`].
#[derive(Debug, Default)]
pub struct Seen {
    /// The `docker` command a new terminal finds, followed to its file.
    pub docker: Option<PathBuf>,
    /// The folder Ferrodock's own `docker` is in.
    pub ours: PathBuf,
    /// Where the standard socket (/var/run/docker.sock) points, when
    /// something answers there (None when it's missing or a dead link).
    pub standard: Option<PathBuf>,
    /// Ferrodock's engine's socket.
    pub our_socket: PathBuf,
    /// Other engines' sockets that are there.
    pub sockets: Vec<PathBuf>,
    /// The Docker CLI's current context.
    pub context: Option<String>,
}

/// Why another engine has the `docker` command, if one has.
pub fn other(seen: &Seen) -> Option<String> {
    if let Some(docker) = &seen.docker
        && !docker.starts_with(&seen.ours)
    {
        return Some(format!("the docker command at {}", docker.display()));
    }
    if let Some(context) = &seen.context
        && context != "default"
        && context != crate::vm::CONTEXT
    {
        return Some(format!("the {context} context"));
    }
    if let Some(socket) = &seen.standard
        && *socket != seen.our_socket
    {
        return Some(format!("an engine at {}", super::STANDARD_SOCKET));
    }
    seen.sockets
        .first()
        .map(|socket| format!("an engine at {}", socket.display()))
}

/// Folders a new terminal looks for commands in.
fn search_dirs() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|path| std::env::split_paths(&path).collect())
        .unwrap_or_default();
    // An app opened from Finder has a short PATH.
    if cfg!(target_os = "macos") {
        dirs.extend(["/usr/local/bin", "/opt/homebrew/bin"].map(PathBuf::from));
    }
    if let Some(home) = home() {
        dirs.push(home.join(".local/bin"));
    }
    dirs
}

fn home() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
}

/// Where the standard socket points, if anything answers there.
fn standard(path: &Path) -> Option<PathBuf> {
    if !path.exists() {
        return None;
    }
    Some(std::fs::read_link(path).unwrap_or_else(|_| path.to_path_buf()))
}

/// Looks at this computer.
pub fn look(ours: &Path, our_socket: &Path) -> Seen {
    let file = ferrodock_core::docker_install::file_name("docker");
    let docker = search_dirs()
        .into_iter()
        .map(|dir| dir.join(&file))
        .find(|path| path.is_file())
        .map(|path| std::fs::canonicalize(&path).unwrap_or(path));
    let mut sockets = Vec::new();
    if let Some(home) = home() {
        for socket in [
            ".docker/run/docker.sock",
            ".orbstack/run/docker.sock",
            ".rd/docker.sock",
            ".colima/default/docker.sock",
        ] {
            sockets.push(home.join(socket));
        }
    }
    sockets.retain(|socket| socket.exists());
    Seen {
        docker,
        ours: std::fs::canonicalize(ours).unwrap_or_else(|_| ours.to_path_buf()),
        standard: if cfg!(windows) {
            None
        } else {
            standard(Path::new(super::STANDARD_SOCKET))
        },
        our_socket: our_socket.to_path_buf(),
        sockets,
        context: ferrodock_core::docker_dir().and_then(|dir| super::config::current(&dir)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seen() -> Seen {
        Seen {
            ours: "/Users/me/.ferrodock/bin".into(),
            our_socket: "/Users/me/.ferrodock/docker.sock".into(),
            ..Seen::default()
        }
    }

    #[test]
    fn nothing_else_set_up() {
        assert_eq!(other(&seen()), None);
        let ours = Seen {
            docker: Some("/Users/me/.ferrodock/bin/docker".into()),
            standard: Some("/Users/me/.ferrodock/docker.sock".into()),
            context: Some("ferrodock".into()),
            ..seen()
        };
        assert_eq!(other(&ours), None);
        let default = Seen {
            context: Some("default".into()),
            ..seen()
        };
        assert_eq!(other(&default), None);
    }

    #[test]
    fn another_docker_command() {
        let found = Seen {
            docker: Some("/Applications/Docker.app/Contents/Resources/bin/docker".into()),
            ..seen()
        };
        assert!(other(&found).unwrap().contains("Docker.app"));
    }

    #[test]
    fn another_context() {
        let found = Seen {
            context: Some("colima".into()),
            ..seen()
        };
        assert_eq!(other(&found).unwrap(), "the colima context");
    }

    #[test]
    fn another_engine_on_the_standard_socket() {
        let found = Seen {
            standard: Some("/var/run/docker.sock".into()),
            ..seen()
        };
        assert!(other(&found).is_some());
    }

    #[test]
    fn another_engines_own_socket() {
        let found = Seen {
            sockets: vec!["/Users/me/.orbstack/run/docker.sock".into()],
            ..seen()
        };
        assert!(other(&found).unwrap().contains("orbstack"));
    }

    #[cfg(unix)]
    #[test]
    fn a_dead_link_is_no_engine() {
        let dir = std::env::temp_dir().join(format!("ferrodock-dead-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let link = dir.join("docker.sock");
        std::os::unix::fs::symlink(dir.join("gone.sock"), &link).unwrap();
        assert_eq!(standard(&link), None);
        std::fs::write(dir.join("gone.sock"), b"").unwrap();
        assert_eq!(standard(&link), Some(dir.join("gone.sock")));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

//! "Use Ferrodock for the docker command": the `docker` command in any
//! terminal talks to Ferrodock's engine, as it would after installing any
//! other engine. Ferrodock downloads Docker's own CLI with Compose and
//! buildx (`ferrodock_core::docker_install`), puts it on the PATH, makes
//! the `ferrodock` context current and links the standard socket to the
//! engine. On by itself the first time Ferrodock runs, only when no other
//! engine is set up; a setting otherwise.
//!
//! - `detect.rs`: whether another engine has the `docker` command.
//! - `config.rs`: the current context and plugin folder in the Docker
//!   CLI's `config.json`.
//! - `setup.rs`: `docker` on the PATH and the standard socket, per system.

mod config;
mod detect;
mod setup;

use std::sync::Mutex;

use super::settings::Settings;
use crate::vm;

/// Where tools look for the Docker engine first (macOS and Linux).
const STANDARD_SOCKET: &str = "/var/run/docker.sock";

/// Whether this computer can have it: Ferrodock runs its own engine here
/// and Docker publishes a CLI for it.
pub const SUPPORTED: bool = vm::SUPPORTED && ferrodock_core::docker_install::SUPPORTED;

/// Where turning it on or off has got to.
#[derive(Clone, PartialEq)]
pub enum Progress {
    Idle,
    Running,
    Failed(String),
}

static PROGRESS: Mutex<Progress> = Mutex::new(Progress::Idle);

/// Why another engine has the `docker` command, once looked at.
static OTHER: Mutex<Option<Option<String>>> = Mutex::new(None);

pub fn progress() -> Progress {
    PROGRESS.lock().map(|p| p.clone()).unwrap_or(Progress::Idle)
}

struct Places {
    bin: std::path::PathBuf,
    socket: std::path::PathBuf,
}

fn places() -> Result<Places, String> {
    let paths = vm::Paths::locate().ok_or("No home folder")?;
    Ok(Places {
        bin: paths.bin(),
        socket: vm::socket().ok_or("No home folder")?,
    })
}

/// Why another engine has the `docker` command, if one has. Looked at
/// once, and again after turning it on or off.
pub fn other_engine() -> Option<String> {
    let mut other = OTHER.lock().ok()?;
    if other.is_none() {
        let found = places()
            .ok()
            .and_then(|p| detect::other(&detect::look(&p.bin, &p.socket)));
        *other = Some(found);
    }
    other.clone().flatten()
}

fn turn_on(replace: bool) -> Result<(), String> {
    let places = places()?;
    // Looked at before anything changes: the `docker` found now isn't
    // ours yet.
    let seen = detect::look(&places.bin, &places.socket);
    let link = seen
        .docker
        .as_ref()
        .is_none_or(|docker| docker.starts_with(&seen.ours));
    ferrodock_core::docker_install::install(&places.bin)?;
    #[cfg(engine)]
    vm::add_context()?;
    let dir = ferrodock_core::docker_dir().ok_or("No home folder")?;
    config::use_context(&dir, vm::CONTEXT, &places.bin, replace)?;
    setup::turn_on(&places.bin, &places.socket, link)
}

fn turn_off() -> Result<(), String> {
    let places = places()?;
    let dir = ferrodock_core::docker_dir().ok_or("No home folder")?;
    config::stop_using(&dir, vm::CONTEXT, &places.bin)?;
    setup::turn_off(&places.bin, &places.socket)
}

/// Runs `job` in the background, keeping [`progress`]; `done` runs
/// when it's finished.
fn run(
    job: impl FnOnce() -> Result<(), String> + Send + 'static,
    done: impl FnOnce() + Send + 'static,
) {
    if let Ok(mut progress) = PROGRESS.lock() {
        if *progress == Progress::Running {
            return;
        }
        *progress = Progress::Running;
    }
    std::thread::spawn(move || {
        let result = job();
        if let Ok(mut other) = OTHER.lock() {
            *other = None;
        }
        if let Ok(mut progress) = PROGRESS.lock() {
            *progress = match result {
                Ok(()) => Progress::Idle,
                Err(e) => Progress::Failed(e),
            };
        }
        done();
    });
}

/// Turns it on or off; `done` runs when it's finished. Turned on by the
/// user, the `ferrodock` context is made current even when another one
/// was.
pub fn start(on: bool, done: impl FnOnce() + Send + 'static) {
    if on {
        run(|| turn_on(true), done);
    } else {
        run(turn_off, done);
    }
}

/// The first time Ferrodock runs: turns it on when no other engine is
/// set up, and leaves it off (a setting) when one is. Only once, so what
/// the user changes later sticks.
pub fn set_up_once(settings: &mut Settings) {
    if settings.docker_command.is_some() || !SUPPORTED || cfg!(debug_assertions) {
        return;
    }
    let on = other_engine().is_none();
    settings.docker_command = Some(on);
    if on {
        run(|| turn_on(false), || {});
    }
}

/// Turns it on and off for real in a scratch home folder, downloading the
/// CLI. Changes HOME, so run it on its own:
/// `cargo test turns_on_and_off -- --ignored`.
#[cfg(all(test, target_os = "linux", engine))]
#[test]
#[ignore = "downloads the Docker CLI and changes HOME"]
fn turns_on_and_off() {
    let home = std::env::temp_dir().join(format!("ferrodock-home-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(&home).unwrap();
    // SAFETY: the test runs on its own (see above).
    unsafe {
        std::env::set_var("HOME", &home);
        // No other `docker` on the PATH.
        std::env::set_var("PATH", home.join(".local/bin"));
    }
    let docker = home.join(".local/bin/docker");
    let run = |args: &[&str]| {
        let output = std::process::Command::new(&docker)
            .args(args)
            .output()
            .unwrap();
        String::from_utf8_lossy(&output.stdout).into_owned()
            + &String::from_utf8_lossy(&output.stderr)
    };

    turn_on(false).unwrap();
    assert!(docker.is_symlink());
    assert!(run(&["context", "show"]).contains("ferrodock"));
    assert!(run(&["compose", "version"]).contains("Docker Compose"));
    assert!(run(&["buildx", "version"]).contains("buildx"));
    // Ours now: neither the `docker` command nor the context counts as
    // another engine (a real dockerd on the standard socket still would).
    let other = places()
        .ok()
        .and_then(|p| detect::other(&detect::look(&p.bin, &p.socket)));
    assert!(
        other.as_ref().is_none_or(|o| o.contains(STANDARD_SOCKET)),
        "{other:?}"
    );

    turn_off().unwrap();
    assert!(!docker.exists());
    let dir = ferrodock_core::docker_dir().unwrap();
    assert_eq!(config::current(&dir), None);
    std::fs::remove_dir_all(&home).unwrap();
}

//! Getting the `docker` command for Ferrodock's own engine, as Compose is
//! got in `compose_install`: Docker's official static `docker` program
//! (from download.docker.com) and the buildx plugin (from its releases),
//! downloaded once into Ferrodock's `bin` folder and checked against the
//! SHA-256s below. Both are Apache-2.0. Compose goes in the same folder,
//! so the folder holds the CLI and both of its plugins.

use std::io::Read;
use std::path::Path;

use sha2::{Digest, Sha256};

/// The Docker CLI release, the same as the engine's.
pub const DOCKER_VERSION: &str = "28.5.2";
/// The buildx release.
pub const BUILDX_VERSION: &str = "v0.39.1";

/// The archive with `docker` in it for this platform (under
/// download.docker.com) and its SHA-256. None where there's no build.
const DOCKER: Option<(&str, &str)> = if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
    Some((
        "mac/static/stable/aarch64",
        "b9b9cccc66cc571e5df13f0a3f68ec311a46ab29029468822aeeeffefeca6bc2",
    ))
} else if cfg!(all(target_os = "macos", target_arch = "x86_64")) {
    Some((
        "mac/static/stable/x86_64",
        "20aeea57e9340dc226c87f07d429182b0ff708f2d17a45536cd484defb8c0247",
    ))
} else if cfg!(all(windows, target_arch = "x86_64")) {
    Some((
        "win/static/stable/x86_64",
        "be76f32e6d92f4d3c64b8eb5e0e86e9597c00eb75ee41b5cc23e7674c5514810",
    ))
} else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
    Some((
        "linux/static/stable/x86_64",
        "ea90cfd12e1eeb12aa1c971741adb8bd4ed88e2a574eaac13f5029a1dbc6300d",
    ))
} else if cfg!(all(target_os = "linux", target_arch = "aarch64")) {
    Some((
        "linux/static/stable/aarch64",
        "9e4f82996ab790724094475ebed33a736434bfe5d45231b676fef22ffb80044d",
    ))
} else {
    None
};

/// This platform's buildx program and its SHA-256.
const BUILDX: Option<(&str, &str)> = if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
    Some((
        "darwin-arm64",
        "7a7f10602f0826d36b046e8db012b4cbfaa4ba56f9d2a5d374fe5bb7ae864fc4",
    ))
} else if cfg!(all(target_os = "macos", target_arch = "x86_64")) {
    Some((
        "darwin-amd64",
        "52f6c18ba57d1d103aaaecd9c38087af124909c83aa8aa66fd6f130fc6c0619d",
    ))
} else if cfg!(all(windows, target_arch = "x86_64")) {
    Some((
        "windows-amd64.exe",
        "4a665d2c71f6f87a42313cb8847b8e834e2dfb1626a1b57fcdbaacf41a6c8387",
    ))
} else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
    Some((
        "linux-amd64",
        "903090816da68f8bc1a2ff5346dd163a5adacfce4548d003c75df42cd47a9bf4",
    ))
} else if cfg!(all(target_os = "linux", target_arch = "aarch64")) {
    Some((
        "linux-arm64",
        "05c88e0f9152825e609a1cdb391faf14d5f94d23d071eaecb87bae69d98da8b8",
    ))
} else {
    None
};

/// Whether there's a Docker CLI to download for this computer.
pub const SUPPORTED: bool = DOCKER.is_some() && BUILDX.is_some();

/// A program's file name on this platform.
pub fn file_name(program: &str) -> String {
    if cfg!(windows) {
        format!("{program}.exe")
    } else {
        program.to_owned()
    }
}

/// Puts `docker`, `docker-buildx` and `docker-compose` in `bin`,
/// downloading those that aren't there yet.
pub fn install(bin: &Path) -> Result<(), String> {
    let docker = bin.join(file_name("docker"));
    if !docker.is_file() {
        let (folder, sha256) = DOCKER.ok_or("Docker has no CLI for this computer")?;
        let archive = if cfg!(windows) { "zip" } else { "tgz" };
        let url = format!("https://download.docker.com/{folder}/docker-{DOCKER_VERSION}.{archive}");
        let bytes = checked(&download(&url)?, sha256)?;
        save(&unpack(&bytes, &file_name("docker"))?, &docker)?;
    }
    let buildx = bin.join(file_name("docker-buildx"));
    if !buildx.is_file() {
        let (platform, sha256) = BUILDX.ok_or("buildx has no build for this computer")?;
        let url = format!(
            "https://github.com/docker/buildx/releases/download/{BUILDX_VERSION}/\
             buildx-{BUILDX_VERSION}.{platform}"
        );
        save(&checked(&download(&url)?, sha256)?, &buildx)?;
    }
    let compose = bin.join(file_name("docker-compose"));
    if !compose.is_file() {
        super::compose_install::install(&compose)?;
    }
    Ok(())
}

fn download(url: &str) -> Result<Vec<u8>, String> {
    let mut response = crate::ci::fetch::agent()
        .get(url)
        .call()
        .map_err(|e| format!("{url}: {e}"))?;
    let mut bytes = Vec::new();
    response
        .body_mut()
        .as_reader()
        .read_to_end(&mut bytes)
        .map_err(|e| format!("{url}: {e}"))?;
    Ok(bytes)
}

/// `bytes` if their SHA-256 is `sha256`.
fn checked(bytes: &[u8], sha256: &str) -> Result<Vec<u8>, String> {
    if crate::hex(&Sha256::digest(bytes)) == sha256 {
        Ok(bytes.to_vec())
    } else {
        Err("The Docker download doesn't match its checksum".into())
    }
}

/// The file `docker/<name>` from Docker's archive: a .tgz, or a .zip on
/// Windows.
#[cfg(not(windows))]
fn unpack(archive: &[u8], name: &str) -> Result<Vec<u8>, String> {
    let wanted = format!("docker/{name}");
    let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(archive));
    for entry in tar.entries().map_err(|e| e.to_string())? {
        let mut entry = entry.map_err(|e| e.to_string())?;
        if entry.path().is_ok_and(|p| p.to_string_lossy() == wanted) {
            let mut bytes = Vec::new();
            entry.read_to_end(&mut bytes).map_err(|e| e.to_string())?;
            return Ok(bytes);
        }
    }
    Err(format!("{wanted} isn't in Docker's download"))
}

#[cfg(windows)]
fn unpack(archive: &[u8], name: &str) -> Result<Vec<u8>, String> {
    let wanted = format!("docker/{name}");
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(archive)).map_err(|e| e.to_string())?;
    let mut file = zip
        .by_name(&wanted)
        .map_err(|_| format!("{wanted} isn't in Docker's download"))?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    Ok(bytes)
}

/// Writes `program` to `target`, runnable: to a temporary file first, so
/// a half-written one is never run.
fn save(program: &[u8], target: &Path) -> Result<(), String> {
    let dir = target.parent().ok_or("no folder for the program")?;
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let partial = target.with_extension("partial");
    std::fs::write(&partial, program).map_err(|e| format!("{}: {e}", partial.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&partial, std::fs::Permissions::from_mode(0o755))
            .map_err(|e| e.to_string())?;
    }
    std::fs::rename(&partial, target).map_err(|e| format!("{}: {e}", target.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_a_build_for_this_computer() {
        let (_, sha256) = DOCKER.unwrap();
        assert_eq!(sha256.len(), 64);
        let (_, sha256) = BUILDX.unwrap();
        assert_eq!(sha256.len(), 64);
    }

    #[test]
    fn keeps_only_what_matches_the_checksum() {
        let good = crate::hex(&Sha256::digest(b"docker"));
        assert!(checked(b"docker", &"0".repeat(64)).is_err());
        assert_eq!(checked(b"docker", &good).unwrap(), b"docker");
    }

    #[cfg(not(windows))]
    #[test]
    fn takes_the_program_out_of_the_archive() {
        let mut archive = tar::Builder::new(flate2::write::GzEncoder::new(
            Vec::new(),
            flate2::Compression::fast(),
        ));
        for (path, body) in [("docker/README", &b"readme"[..]), ("docker/docker", b"cli")] {
            let mut header = tar::Header::new_gnu();
            header.set_size(body.len() as u64);
            header.set_mode(0o755);
            header.set_cksum();
            archive.append_data(&mut header, path, body).unwrap();
        }
        let bytes = archive.into_inner().unwrap().finish().unwrap();
        assert_eq!(unpack(&bytes, "docker").unwrap(), b"cli");
        assert!(unpack(&bytes, "dockerd").is_err());
    }

    /// The real downloads, against the pinned checksums.
    #[test]
    #[ignore = "downloads the Docker CLI"]
    fn downloads_the_docker_cli() {
        let dir = std::env::temp_dir().join(format!("ferrodock-docker-dl-{}", std::process::id()));
        install(&dir).unwrap();
        let output = std::process::Command::new(dir.join(file_name("docker")))
            .args([
                "--config",
                &dir.display().to_string(),
                "version",
                "--format",
                "{{.Client.Version}}",
            ])
            .output()
            .unwrap();
        assert!(String::from_utf8_lossy(&output.stdout).contains(DOCKER_VERSION));
        for plugin in ["docker-buildx", "docker-compose"] {
            assert!(dir.join(file_name(plugin)).is_file());
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

---
sidebar_position: 4
title: Ferrodock's own engine
description: "Ferrodock's own Docker engine: a light VM on macOS, a WSL distro on Windows and a system service on Linux, set up in one click."
---

# Ferrodock's own engine

On a Mac (Apple Silicon or Intel), on Windows and on Linux, Ferrodock can
run Docker by itself, with nothing else installed.

## Setting it up

When Ferrodock finds no Docker engine, it shows **No Docker engine yet**.
Click **Set up Ferrodock's engine**. Ferrodock downloads the engine once,
checks it, and starts it. From then on:

- it starts when Ferrodock opens (unless you turn that off in
  [Settings → Startup](./using/settings.md#startup)), and stops when you
  quit Ferrodock;
- it shows up as **Ferrodock** in the [engine list](./engines.md#switching-engines),
  so you can switch to and from it at any time;
- images, containers and volumes you create in it are kept between runs;
- the `docker` command works with it in any terminal, with Compose and
  buildx: see [The docker command](#the-docker-command).

The first start can take a minute. Ferrodock connects as soon as the
engine is up.

## The docker command

As with any other engine you install, the `docker` command in your
terminal uses Ferrodock's engine, with nothing to set up:

```bash
docker run --rm hello-world
docker compose up -d
docker buildx build .
```

The first time Ferrodock runs, and only when no other Docker engine is
set up on your computer, it:

- downloads Docker's own `docker` command, with the Compose and buildx
  plugins, into `~/.ferrodock/bin` (`%LOCALAPPDATA%\Ferrodock\bin` on
  Windows), checked against pinned checksums;
- puts `docker` on your PATH: a link in `/usr/local/bin` on macOS, in
  `~/.local/bin` on Linux, and the folder on your Path on Windows;
- makes the `ferrodock` Docker context, which points at the engine, the
  current one, and adds the plugin folder to `~/.docker/config.json`;
- on macOS, links `/var/run/docker.sock` to the engine, for tools that only
  look there (Testcontainers, IDE plugins, local cloud emulators). macOS
  empties `/var/run` at every start, so a small system job
  (`/Library/LaunchDaemons/io.github.manimovassagh.ferrodock.docker-socket.plist`)
  makes the link again. This and the link in `/usr/local/bin` ask for your
  password once. On Linux the engine's service makes the same link,
  `/run/docker.sock`, and on Windows the engine serves Docker's usual pipe.

The standard socket is linked only when nothing else is there, so it never
takes it from another engine.

**Another engine already set up?** If Docker Desktop, OrbStack, Rancher
Desktop, Colima, the Docker engine from your system's packages, or another
`docker` command is found, Ferrodock leaves the `docker` command to it.
Turn on **Use Ferrodock for the docker command** in
[Settings → Docker command](./using/settings.md#docker-command) to make
`ferrodock` the current context anyway. Or switch by hand:

```bash
docker context use ferrodock   # Ferrodock's engine
docker context use default     # back to the other one
```

Turning the setting off makes `default` the current context again and
removes the links and the system job Ferrodock made.

## Updates

A new version of Ferrodock can bring a newer engine. The next time
Ferrodock starts its engine, it downloads the new one first (**Updating
Ferrodock's engine…**), checks it, and puts it in place of the old one.
Your images, containers and volumes are kept:

- **macOS:** the engine's kernel and root disk are replaced; the data disk
  with your images, containers and volumes isn't touched.
- **Windows:** the engine's programs inside the `ferrodock` distro are
  replaced; its data, `/var/lib/docker`, isn't touched.
- **Linux:** the engine's programs in `/opt/ferrodock/engine/bin` are
  replaced, which asks for your admin password again; its data folder,
  `/var/lib/ferrodock`, isn't touched. An engine that's already running
  keeps running (with your containers) and uses the new programs from its
  next start, such as when your computer restarts.

When the update can't be downloaded, for example offline, Ferrodock starts
the engine it has and tries again next time.

## macOS

On a Mac the engine is a small Linux VM with the Docker engine inside, run
through Apple's Virtualization framework at native speed. Ferrodock
downloads the one for your Mac's processor (Apple Silicon or Intel); the
download is about 120 MB.

- Everything lives in `~/.ferrodock`: the engine image, its data disk
  (images, containers and volumes; it only takes the space it uses) and the
  engine's log, `console.log`.
- The VM gets half your CPU cores (between 2 and 8), 4 GB of memory and a
  128 GB disk. Change that in [Settings → Ferrodock's engine](./using/settings.md#ferrodocks-engine).
  The disk can grow (32 to 256 GB) without losing anything; making it
  smaller takes a reset, which empties it.
- Your home folder is shared with the engine at the same path, so bind
  mounts such as `-v ~/project:/app` work as you'd expect. Folders outside
  your home folder aren't shared.
- Published ports are on `localhost`: after `docker run -p 8080:80 nginx`,
  http://localhost:8080 opens it, as on Linux. Ferrodock passes on TCP
  ports while it runs; UDP ports are only reachable from inside the engine.
- On Apple Silicon, images made only for Intel (`linux/amd64`) run too,
  through Apple's Rosetta, on macOS 13 or newer. If Rosetta isn't
  installed yet, the engine starts without it and says so in its log;
  install it once with `softwareupdate --install-rosetta --agree-to-license`,
  then restart the engine. To pick the Intel variant of an image that has
  both, add `--platform linux/amd64`.
- The `docker` command uses it ([The docker command](#the-docker-command)).
  Its socket is `~/.ferrodock/docker.sock`, and `/var/run/docker.sock`
  links to it.

## Windows

On Windows the engine is a WSL distro called `ferrodock`. WSL is part of
Windows. If it isn't installed or turned on yet, or it's the old version
that came with Windows 10, setting up the engine installs or updates it
first:

- Windows asks you to approve this as administrator. If you say no, setup
  stops there; click **Try starting Ferrodock's engine again** to be asked
  again.
- Installing WSL usually needs a restart. Ferrodock then shows **Restart
  Windows to finish setting up**: restart, open Ferrodock, and setup goes
  on (click **Set up Ferrodock's engine** if it doesn't by itself).
- To do it yourself instead, run `wsl --install --no-distribution` in a
  terminal opened as administrator, then restart.

Once it's set up:

- Everything lives in `%LOCALAPPDATA%\Ferrodock`: the distro's disk
  (images, containers and volumes) and the engine's log, `console.log`.
- Ferrodock talks to the engine privately, through WSL itself: no network
  port is opened.
- Ferrodock offers the engine on the named pipe
  `npipe:////./pipe/ferrodock_engine`. When nothing else uses Docker's usual
  pipe (`docker_engine`), it serves that one too, so the `docker` command
  works with no setup. Otherwise, point it at Ferrodock's:

  ```powershell
  docker context use ferrodock
  ```

- The engine trusts the certificates Windows trusts, so pulling images
  works behind company proxies that inspect TLS traffic.
- Your drives are in the engine under `/mnt`, so for bind mounts use paths
  such as `-v /mnt/c/Users/me/project:/app`.

## Linux

Docker runs natively on Linux, so there's no VM: Ferrodock's engine is the
Docker engine itself, run as a system service called `ferrodock-engine`.

- Setting it up downloads the engine once (about 70 MB) and asks for your
  admin password, because the Docker engine runs as root on Linux. You're
  asked only this once.
- It has its own socket, `/run/ferrodock/docker.sock`, which your user can
  use without `sudo`; its own data folder, `/var/lib/ferrodock`; and its
  programs in `/opt/ferrodock/engine/bin`. It doesn't touch another Docker
  installation.
- Like Docker on Linux, it starts with your computer and keeps running
  when you quit Ferrodock, so your containers keep running too.
- Published ports are on `localhost`, as usual on Linux.
- The `docker` command uses it ([The docker command](#the-docker-command)).
  When no other engine has `/run/docker.sock`, the service links it to
  Ferrodock's.
- Its log: `journalctl -u ferrodock-engine`.

If Docker is already installed as the `docker` service, Ferrodock uses
that instead and only offers its own engine when there's nothing else.

## Starting, stopping and resetting

[Settings → Ferrodock's engine](./using/settings.md#ferrodocks-engine) has
**Start engine** / **Stop engine**, **Restart engine** (macOS and Windows)
and **Reset engine…**, which deletes every image, container and volume in
the engine and starts it again, empty, as on first use. On Windows a reset
downloads the engine again; on Linux stopping and resetting ask for your
admin password.

## Removing the engine

Quit Ferrodock first, so the engine is stopped.

- **macOS:** delete the `~/.ferrodock` folder.
- **Windows:** run `wsl --unregister ferrodock`, then delete the
  `%LOCALAPPDATA%\Ferrodock` folder.
- **Linux:** run
  `sudo systemctl disable --now ferrodock-engine && sudo rm -rf /etc/systemd/system/ferrodock-engine.service /opt/ferrodock /var/lib/ferrodock`.

Before that, turn off **Use Ferrodock for the docker command** in
Settings, so the current context, the links and the system job are
undone. Then, on every platform, run `docker context rm ferrodock` and
delete Ferrodock's `bin` folder if it's still there.

This deletes every image, container and volume in Ferrodock's engine. You
can set it up again at any time.

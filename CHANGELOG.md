# Changelog

All notable changes to Ferrodock (called IronStack before 0.3.0) are documented
here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project
uses [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [1.47.0](https://github.com/manimovassagh/Ferrodock/compare/v1.46.5...v1.47.0) - 2026-12-13

### Added

- the docker command works with Ferrodock's engine ([#435](https://github.com/manimovassagh/Ferrodock/pull/435))

## [1.46.4](https://github.com/manimovassagh/Ferrodock/compare/v1.46.3...v1.46.4) - 2026-12-06

### Changed

- the cloud emulator moves to its own app, ferrocloud ([#428](https://github.com/manimovassagh/Ferrodock/pull/428))

## [1.46.0](https://github.com/manimovassagh/Ferrodock/compare/v1.45.0...v1.46.0) - 2026-11-14

### Added

- *(cloud)* SQS, and a console in TypeScript laid out like a cloud console ([#400](https://github.com/manimovassagh/Ferrodock/pull/400))

## [1.45.0](https://github.com/manimovassagh/Ferrodock/compare/v1.44.0...v1.45.0) - 2026-11-13

### Added

- *(cloud)* a redesigned web console, with the basics last ([#390](https://github.com/manimovassagh/Ferrodock/pull/390))

## [1.44.0](https://github.com/manimovassagh/Ferrodock/compare/v1.43.0...v1.44.0) - 2026-11-13

### Added

- *(cloud)* S3 in the emulator, with a bucket browser in the console ([#386](https://github.com/manimovassagh/Ferrodock/pull/386))

## [1.43.0](https://github.com/manimovassagh/Ferrodock/compare/v1.42.0...v1.43.0) - 2026-11-13

### Added

- *(cloud)* a web console in the browser, served by the emulator ([#382](https://github.com/manimovassagh/Ferrodock/pull/382))
- *(cloud)* the Cloud emulator page, a launcher with an AWS tag ([#381](https://github.com/manimovassagh/Ferrodock/pull/381))

## [1.42.0](https://github.com/manimovassagh/Ferrodock/compare/v1.41.0...v1.42.0) - 2026-11-13

### Added

- *(cloud)* the live request log ([#374](https://github.com/manimovassagh/Ferrodock/pull/374))
- *(cloud)* STS, IAM and the Cloud page ([#372](https://github.com/manimovassagh/Ferrodock/pull/372))

## [1.41.0](https://github.com/manimovassagh/Ferrodock/compare/v1.40.0...v1.41.0) - 2026-11-13

### Added

- *(cloud)* ferrocloud, the cloud emulator's foundation ([#371](https://github.com/manimovassagh/Ferrodock/pull/371))

## [1.40.0](https://github.com/manimovassagh/Ferrodock/compare/v1.39.0...v1.40.0) - 2026-11-12

### Added

- *(update)* verify a signature on the release checksums ([#351](https://github.com/manimovassagh/Ferrodock/pull/351))

## [1.39.0](https://github.com/manimovassagh/Ferrodock/compare/v1.38.0...v1.39.0) - 2026-11-09

### Added

- AppImage builds for Linux x64 and arm64 ([#343](https://github.com/manimovassagh/Ferrodock/pull/343))

### Performance

- *(build)* compile only the GPU backends each system uses ([#344](https://github.com/manimovassagh/Ferrodock/pull/344))

## [1.38.0](https://github.com/manimovassagh/Ferrodock/compare/v1.37.0...v1.38.0) - 2026-11-08

### Added

- .deb packages, Linux arm64 builds and a Scoop manifest ([#335](https://github.com/manimovassagh/Ferrodock/pull/335))
- CPU and memory overview on the Disk page ([#333](https://github.com/manimovassagh/Ferrodock/pull/333))

### Fixed

- roll back an update that won't start, verify the macOS app ([#330](https://github.com/manimovassagh/Ferrodock/pull/330))

## [1.37.0](https://github.com/manimovassagh/Ferrodock/compare/v1.36.2...v1.37.0) - 2026-11-07

### Added

- PowerShell and Docker in Local CI jobs, more runner tools ([#327](https://github.com/manimovassagh/Ferrodock/pull/327))

### Fixed

- bound the Windows mux's per-connection queue and pin the Rust toolchain ([#325](https://github.com/manimovassagh/Ferrodock/pull/325))

## [1.36.2](https://github.com/manimovassagh/Ferrodock/compare/v1.36.1...v1.36.2) - 2026-11-07

### Other

- UI polish: file permissions, grouped theme settings, copy on hover ([#323](https://github.com/manimovassagh/Ferrodock/pull/323))

## [1.36.1](https://github.com/manimovassagh/Ferrodock/compare/v1.36.0...v1.36.1) - 2026-11-05

### Fixed

- stop the engine when quitting while it boots; docs for registry sign-in ([#320](https://github.com/manimovassagh/Ferrodock/pull/320))

## [1.36.0](https://github.com/manimovassagh/Ferrodock/compare/v1.35.4...v1.36.0) - 2026-11-04

### Added

- detect local Podman engines ([#316](https://github.com/manimovassagh/Ferrodock/pull/316))

## [1.35.3](https://github.com/manimovassagh/Ferrodock/compare/v1.35.2...v1.35.3) - 2026-11-01

### Fixed

- *(ci)* runner image like GitHub's; skip matrix macOS/Windows jobs; macOS quit crash ([#311](https://github.com/manimovassagh/Ferrodock/pull/311))

## [1.35.2](https://github.com/manimovassagh/Ferrodock/compare/v1.35.1...v1.35.2) - 2026-11-01

### Documentation

- refresh the README demo, video and screenshots ([#307](https://github.com/manimovassagh/Ferrodock/pull/307))

## [1.35.1](https://github.com/manimovassagh/Ferrodock/compare/v1.35.0...v1.35.1) - 2026-11-01

### Fixed

- compact Local CI page; no crash report after updating on macOS ([#305](https://github.com/manimovassagh/Ferrodock/pull/305))

## [1.35.0](https://github.com/manimovassagh/Ferrodock/compare/v1.34.0...v1.35.0) - 2026-11-01

### Added

- *(ci)* actions from GitHub, composite actions and fdock ci run ([#302](https://github.com/manimovassagh/Ferrodock/pull/302))

## [1.34.0](https://github.com/manimovassagh/Ferrodock/compare/v1.33.0...v1.34.0) - 2026-11-01

### Added

- Local CI, run GitHub Actions workflows locally ([#299](https://github.com/manimovassagh/Ferrodock/pull/299))

## [1.33.0](https://github.com/manimovassagh/Ferrodock/compare/v1.32.1...v1.33.0) - 2026-10-31

### Added

- AlmaLinux, openSUSE Leap and Amazon Linux machines ([#295](https://github.com/manimovassagh/Ferrodock/pull/295))

## [1.32.0](https://github.com/manimovassagh/Ferrodock/compare/v1.31.1...v1.32.0) - 2026-10-31

### Added

- Kubernetes clusters, only when you want one ([#286](https://github.com/manimovassagh/Ferrodock/pull/286))

## [1.31.1](https://github.com/manimovassagh/Ferrodock/compare/v1.31.0...v1.31.1) - 2026-10-31

### Documentation

- show Linux machines in the README, docs and website, with a demo video ([#282](https://github.com/manimovassagh/Ferrodock/pull/282))

## [1.31.0](https://github.com/manimovassagh/Ferrodock/compare/v1.30.1...v1.31.0) - 2026-10-31

### Added

- Linux machines, small Linux computers to work in ([#279](https://github.com/manimovassagh/Ferrodock/pull/279))

## [1.30.1](https://github.com/manimovassagh/Ferrodock/compare/v1.30.0...v1.30.1) - 2026-10-28

### Fixed

- check the app on X11, and work without a file picker ([#274](https://github.com/manimovassagh/Ferrodock/pull/274))

## [1.30.0](https://github.com/manimovassagh/Ferrodock/compare/v1.29.3...v1.30.0) - 2026-10-27

### Added

- *(networks)* list your own networks, Docker's built-in ones on request ([#271](https://github.com/manimovassagh/Ferrodock/pull/271))
- *(quick-start)* the card shows how a run goes ([#270](https://github.com/manimovassagh/Ferrodock/pull/270))

## [1.29.1](https://github.com/manimovassagh/Ferrodock/compare/v1.29.0...v1.29.1) - 2026-10-25

### Fixed

- package the engine checksums with the crate ([#259](https://github.com/manimovassagh/Ferrodock/pull/259))

## [1.29.0](https://github.com/manimovassagh/Ferrodock/compare/v1.28.9...v1.29.0) - 2026-10-25

### Added

- healthchecks, volume backup, image build and registry sign-in ([#255](https://github.com/manimovassagh/Ferrodock/pull/255))
- *(ui)* an activity log, so errors can be read again ([#253](https://github.com/manimovassagh/Ferrodock/pull/253))

### Fixed

- engine, UI, accessibility, docs, build size and tests ([#254](https://github.com/manimovassagh/Ferrodock/pull/254))
- *(ui)* data in the data colour, Disk options say what they free ([#241](https://github.com/manimovassagh/Ferrodock/pull/241))

### Security

- combined hardening and open-source setup ([#252](https://github.com/manimovassagh/Ferrodock/pull/252))

## [1.28.9](https://github.com/manimovassagh/Ferrodock/compare/v1.28.8...v1.28.9) - 2026-10-24

### Security

- *(linux)* own group for the engine socket, setup can't be swapped

## [1.28.8](https://github.com/manimovassagh/Ferrodock/compare/v1.28.7...v1.28.8) - 2026-10-21

### Fixed

- *(ui)* lists fit beside the details pane, smaller header search

## [1.28.7](https://github.com/manimovassagh/Ferrodock/compare/v1.28.6...v1.28.7) - 2026-10-21

### Documentation

- *(website)* remove the Compare page and the pricing row

## [1.28.6](https://github.com/manimovassagh/Ferrodock/compare/v1.28.5...v1.28.6) - 2026-10-21

### Fixed

- engine double boot, update handoff on Windows, CLI dialog stutter

### Other

- Merge pull request #222 from manimovassagh/release-plz-2026-10-21T13-02-38Z

## [1.28.5](https://github.com/manimovassagh/Ferrodock/compare/v1.28.4...v1.28.5) - 2026-10-21

### Fixed

- *(sidebar)* pages scroll instead of running under the bottom half

## [1.28.3](https://github.com/manimovassagh/Ferrodock/compare/v1.28.2...v1.28.3) - 2026-10-20

### Documentation

- AI skills to install Ferrodock and connect it to AI tools; a tighter landing hero

## [1.28.2](https://github.com/manimovassagh/Ferrodock/compare/v1.28.1...v1.28.2) - 2026-10-20

### Other

- Merge pull request #185 from manimovassagh/claude/demo-gif
- Add a demo animation of the real app to the README and site hero ([#166](https://github.com/manimovassagh/Ferrodock/pull/166))

## [1.28.1](https://github.com/manimovassagh/Ferrodock/compare/v1.28.0...v1.28.1) - 2026-10-20

### Documentation

- no full stops in headlines
- a comparison page with team pricing, download sizes and engine memory, plus the benchmark script

## [1.28.0](https://github.com/manimovassagh/Ferrodock/compare/v1.27.2...v1.28.0) - 2026-10-20

### Added

- *(engine)* engine 0.3.0, with Rosetta, Intel Macs and growing data disks

### Fixed

- keep dialogs within the window and scroll their bodies ([#162](https://github.com/manimovassagh/Ferrodock/pull/162))
- quit the old Ferrodock on Restart to update, and allow only one to run ([#163](https://github.com/manimovassagh/Ferrodock/pull/163))

## [1.27.2](https://github.com/manimovassagh/Ferrodock/compare/v1.27.1...v1.27.2) - 2026-10-20

### Documentation

- lead with the native, cross-platform, own-engine story and compare honestly

## [1.27.1](https://github.com/manimovassagh/Ferrodock/compare/v1.27.0...v1.27.1) - 2026-10-20

### Other

- Add six more editor themes: Dracula, One Dark/Light, GitHub Dark/Light, Solarized Light

## [1.27.0](https://github.com/manimovassagh/Ferrodock/compare/v1.26.0...v1.27.0) - 2026-10-20

### Added

- *(cli, mcp)* engine start, clean, reset and compose ([#116](https://github.com/manimovassagh/Ferrodock/pull/116))

### Other

- Merge pull request #172 from manimovassagh/claude/cli-engine-compose

## [1.26.0](https://github.com/manimovassagh/Ferrodock/compare/v1.25.0...v1.26.0) - 2026-10-20

### Added

- *(engine)* Ferrodock's own engine on Intel Macs
- *(engine)* run x86_64 images on Apple Silicon through Rosetta

### Other

- Merge pull request #165 from manimovassagh/claude/engine-mac-rosetta-intel
- Merge remote-tracking branch 'origin/main' into claude/engine-mac-rosetta-intel

## [1.25.0](https://github.com/manimovassagh/Ferrodock/compare/v1.24.0...v1.25.0) - 2026-10-20

### Added

- *(engine)* start, stop, reset and disk size in Settings ([#114](https://github.com/manimovassagh/Ferrodock/pull/114))

### Other

- Merge remote-tracking branch 'origin/main' into claude/engine-controls
- Merge remote-tracking branch 'origin/main' into claude/engine-controls

## [1.24.0](https://github.com/manimovassagh/Ferrodock/compare/v1.23.0...v1.24.0) - 2026-10-20

### Added

- engine image updates and a `ferrodock` Docker context

### Fixed

- count installs from before version records as engine 0.2.0

### Other

- Merge remote-tracking branch 'origin/main' into claude/engine-context-updates

## [1.23.0](https://github.com/manimovassagh/Ferrodock/compare/v1.22.0...v1.23.0) - 2026-10-20

### Added

- *(engine)* install WSL on Windows when setting up the engine

### Other

- Merge pull request #158 from manimovassagh/claude/engine-wsl-install

## [1.22.0](https://github.com/manimovassagh/Ferrodock/compare/v1.21.0...v1.22.0) - 2026-10-20

### Added

- put fdock and ferrodock-mcp on the PATH

## [1.21.0](https://github.com/manimovassagh/Ferrodock/compare/v1.20.0...v1.21.0) - 2026-10-20

### Added

- MCP setup for Claude Code, Codex, GitHub Copilot, Gemini CLI, Cursor, Windsurf and Claude Desktop
- editor themes: Tokyo Night, Catppuccin, Gruvbox, Nord and Rosé Pine

### Other

- Merge branch 'claude/sidebar-ai' into claude/themes

## [1.20.0](https://github.com/manimovassagh/Ferrodock/compare/v1.19.0...v1.20.0) - 2026-10-20

### Added

- CLI & MCP card in the sidebar, with a setup dialog
- Compose works without the docker command

## [1.19.0](https://github.com/manimovassagh/Ferrodock/compare/v1.18.0...v1.19.0) - 2026-10-20

### Added

- Settings → Ferrodock's engine: CPUs, memory, restart and log
- published ports on localhost with Ferrodock's engine on macOS

### Other

- Merge remote-tracking branch 'origin/main' into claude/mac-localhost-ports
- Merge pull request #146 from manimovassagh/claude/engine-settings

## [1.18.0](https://github.com/manimovassagh/Ferrodock/compare/v1.17.0...v1.18.0) - 2026-10-20

### Added

- Compose Open… button with the system file picker

## [1.17.0](https://github.com/manimovassagh/Ferrodock/compare/v1.16.0...v1.17.0) - 2026-10-20

### Added

- ship fdock and ferrodock-mcp with every download
- ferrodock-mcp, an MCP server for AI tools

### Other

- Merge remote-tracking branch 'origin/main' into claude/mcp-server

## [1.16.0](https://github.com/manimovassagh/Ferrodock/compare/v1.15.1...v1.16.0) - 2026-10-20

### Added

- fdock, Ferrodock on the command line

### Other

- Merge pull request #141 from manimovassagh/claude/elegant-hopper-qhtyv6

## [1.15.1](https://github.com/manimovassagh/Ferrodock/compare/v1.15.0...v1.15.1) - 2026-10-20

### Changed

- move the Docker layer into the ferrodock-core crate

## [1.15.0](https://github.com/manimovassagh/Ferrodock/compare/v1.14.0...v1.15.0) - 2026-10-19

### Added

- Ferrodock's own engine on Linux

### Documentation

- Ferrodock's own engine on Linux
- refresh the README and rewrite the docs site as user documentation

## [1.14.0](https://github.com/manimovassagh/Ferrodock/compare/v1.13.2...v1.14.0) - 2026-10-19

### Added

- the Windows engine trusts what Windows trusts
- Ferrodock's own engine on Windows, in a WSL distro

### Fixed

- use as_chunks for wsl.exe's UTF-16 output (newer clippy)

## [1.13.1](https://github.com/manimovassagh/Ferrodock/compare/v1.13.0...v1.13.1) - 2026-10-19

### Fixed

- ship engine/VERSION in the crate so crates.io publishing works

## [1.13.0](https://github.com/manimovassagh/Ferrodock/compare/v1.12.0...v1.13.0) - 2026-10-19

### Added

- Ferrodock's own engine on Apple Silicon Macs

### Documentation

- no other engine products named; lead with Ferrodock's own engine

### Fixed

- never name other products in the app; share the home folder on a read-only root

## [1.12.0](https://github.com/manimovassagh/Ferrodock/compare/v1.11.1...v1.12.0) - 2026-10-19

### Added

- ferrodock-agent and the engine image for Apple Silicon

### Fixed

- build the VM agent as its own crate so releases work again

## [1.11.1](https://github.com/manimovassagh/Ferrodock/compare/v1.11.0...v1.11.1) - 2026-10-18

### Fixed

- no other products named; find the engine's app from the engine

## [1.11.0](https://github.com/manimovassagh/Ferrodock/compare/v1.10.1...v1.11.0) - 2026-10-18

### Added

- Quick start templates, Run from Docker Hub, menu bar sections

## [1.10.0](https://github.com/manimovassagh/Ferrodock/compare/v1.9.0...v1.10.0) - 2026-10-18

### Added

- start the Docker engine when it isn't running
- select all, bulk remove and Reset Docker

## [1.9.0](https://github.com/manimovassagh/Ferrodock/compare/v1.8.0...v1.9.0) - 2026-10-18

### Added

- search Docker Hub as you type in the Pull box

## [1.8.0](https://github.com/manimovassagh/Ferrodock/compare/v1.7.0...v1.8.0) - 2026-10-18

### Added

- group the container list by Compose project
- system notifications when a container crashes

## [1.7.0](https://github.com/manimovassagh/Ferrodock/compare/v1.6.0...v1.7.0) - 2026-10-17

### Added

- open Ferrodock at login
- Compose dev loop: up from a file, rebuild services, merged logs
- switch between Docker engines and contexts from the sidebar
- tag, push, save and load images, and search Docker Hub
- debug shell for containers without a shell

## [1.6.0](https://github.com/manimovassagh/Ferrodock/compare/v1.5.0...v1.6.0) - 2026-10-17

### Added

- menu bar and notification area icon with a container menu

### Other

- Merge pull request #104 from manimovassagh/claude/elegant-hopper-qhtyv6

## [1.5.0](https://github.com/manimovassagh/Ferrodock/compare/v1.4.0...v1.5.0) - 2026-10-17

### Added

- browse a volume's files, read-only ([#103](https://github.com/manimovassagh/Ferrodock/pull/103))
- open a shell inside a container in the Terminal tab ([#101](https://github.com/manimovassagh/Ferrodock/pull/101))

## [1.4.0](https://github.com/manimovassagh/Ferrodock/compare/v1.3.0...v1.4.0) - 2026-10-17

### Added

- browse a container's files, preview them, and copy files in and out ([#98](https://github.com/manimovassagh/Ferrodock/pull/98))

## [1.3.0](https://github.com/manimovassagh/Ferrodock/compare/v1.2.0...v1.3.0) - 2026-10-17

### Added

- copy values with a click, read charts on hover, and a more actions menu ([#95](https://github.com/manimovassagh/Ferrodock/pull/95))

## [1.2.0](https://github.com/manimovassagh/Ferrodock/compare/v1.1.1...v1.2.0) - 2026-10-17

### Added

- edit and recreate containers, and change their CPU and memory limits ([#92](https://github.com/manimovassagh/Ferrodock/pull/92))

## [1.1.1](https://github.com/manimovassagh/Ferrodock/compare/v1.1.0...v1.1.1) - 2026-10-17

### Documentation

- download buttons for macOS, Windows and Linux on the landing page ([#89](https://github.com/manimovassagh/Ferrodock/pull/89))

## [1.1.0](https://github.com/manimovassagh/Ferrodock/compare/v1.0.0...v1.1.0) - 2026-10-17

### Added

- rename, duplicate and change the restart policy of containers ([#88](https://github.com/manimovassagh/Ferrodock/pull/88))
- link related items and label chart scales ([#87](https://github.com/manimovassagh/Ferrodock/pull/87))
- live CPU and memory for every container in the list ([#86](https://github.com/manimovassagh/Ferrodock/pull/86))
- select several containers and act on them at once ([#84](https://github.com/manimovassagh/Ferrodock/pull/84))

## [1.0.0](https://github.com/manimovassagh/Ferrodock/compare/v0.5.0...v1.0.0) - 2026-10-17

The first stable release. Ferrodock gets a new look, keeps itself up to
date, reacts to Docker the moment something changes, and can now pull and
run images, inspect anything, and manage volumes and networks.

### Added

- create volumes and networks, connect containers to networks ([#82](https://github.com/manimovassagh/Ferrodock/pull/82))
- processes tab and image history ([#81](https://github.com/manimovassagh/Ferrodock/pull/81))
- friendly empty, loading and no-Docker states ([#80](https://github.com/manimovassagh/Ferrodock/pull/80))
- colourful, searchable logs with timestamps and save ([#79](https://github.com/manimovassagh/Ferrodock/pull/79))
- instant updates from Docker events, with crash alerts ([#78](https://github.com/manimovassagh/Ferrodock/pull/78))
- update Ferrodock from inside the app ([#77](https://github.com/manimovassagh/Ferrodock/pull/77))
- pull images and run them as containers ([#76](https://github.com/manimovassagh/Ferrodock/pull/76))
- modern look with vector icons and the Inter typeface ([#75](https://github.com/manimovassagh/Ferrodock/pull/75))
- settings for theme, density and interface size ([#74](https://github.com/manimovassagh/Ferrodock/pull/74))
- inspect containers, images, volumes and networks ([#66](https://github.com/manimovassagh/Ferrodock/pull/66))

### Fixed

- icons showed as empty boxes, because egui no longer bundles symbol fonts ([#75](https://github.com/manimovassagh/Ferrodock/pull/75))
- publish the Homebrew cask and allow the app on install ([#65](https://github.com/manimovassagh/Ferrodock/pull/65))

### Documentation

- explain how to open the app on macOS 15 and newer ([#64](https://github.com/manimovassagh/Ferrodock/pull/64))
- move the roadmap out of the README into issues ([#63](https://github.com/manimovassagh/Ferrodock/pull/63))
- add a landing page for the website ([#61](https://github.com/manimovassagh/Ferrodock/pull/61))

## [0.5.0](https://github.com/manimovassagh/Ferrodock/compare/v0.4.1...v0.5.0) - 2026-10-17

### Added

- disk usage and clean-up page ([#60](https://github.com/manimovassagh/Ferrodock/pull/60))
- command palette and keyboard shortcuts ([#58](https://github.com/manimovassagh/Ferrodock/pull/58))
- open published ports in the browser, pause and resume ([#57](https://github.com/manimovassagh/Ferrodock/pull/57))
- DMG and Homebrew install for macOS ([#38](https://github.com/manimovassagh/Ferrodock/pull/38))

### Documentation

- mention the DMG and Homebrew in release notes ([#59](https://github.com/manimovassagh/Ferrodock/pull/59))

## [0.4.1](https://github.com/manimovassagh/Ferrodock/compare/v0.4.0...v0.4.1) - 2026-10-17

### Documentation

- refresh the README intro and roadmap ([#36](https://github.com/manimovassagh/Ferrodock/pull/36))

## [0.4.0](https://github.com/manimovassagh/Ferrodock/compare/v0.3.0...v0.4.0) - 2026-10-17

### Added

- new app icon ([#33](https://github.com/manimovassagh/Ferrodock/pull/33))

### Documentation

- document releases and release notes ([#34](https://github.com/manimovassagh/Ferrodock/pull/34))

## [0.3.0](https://github.com/manimovassagh/Ferrodock/compare/v0.2.1...v0.3.0) - 2026-10-17

### Changed

- [**breaking**] Renamed from IronStack to **Ferrodock**: the app, the binary
  (`ferrodock`), `Ferrodock.exe`, `Ferrodock.app` and the download files
  ([#31](https://github.com/manimovassagh/Ferrodock/pull/31))
- Releases are automated: every release has its changelog as release notes,
  downloads for all platforms and a `SHA256SUMS.txt` file
  ([#30](https://github.com/manimovassagh/Ferrodock/pull/30))

## [0.2.1] - 2026-10-17

### Added
- Documentation website (Docusaurus), published to GitHub Pages.

### Changed
- Ferrodock now uses no CPU while idle. The background worker checks
  Docker on its own timer and only wakes the UI when something actually
  changed, instead of the UI redrawing every few seconds.

## [0.2.0] - 2026-10-17

### Added
- **Compose** page: containers grouped by Docker Compose project, with
  start, stop, restart and remove for the whole project.
- **Logs** tab for containers: the last 500 lines, then live output, with a
  filter and copy.
- **Stats** tab for containers: live CPU and memory charts, network and disk
  totals.

### Changed
- Source tree reorganised: `src/` holds only `main.rs` plus the `app`,
  `docker`, `theme` and `worker` modules.

## [0.1.0] - 2026-10-17

### Added
- Containers page: list, filter (All / Running / Stopped), search, start,
  stop, restart and remove.
- Images, Volumes and Networks pages with "in use" information and
  removal, including "Remove unused".
- Details pane for every item, with copyable IDs.
- Confirmation dialog before anything is deleted.
- Light and dark themes that follow the system setting.
- Automatic reconnection when Docker starts after Ferrodock.
- App icon, and release builds for Windows, macOS (universal) and Linux.

[Unreleased]: https://github.com/manimovassagh/Ferrodock/compare/v0.2.1...HEAD
[0.2.1]: https://github.com/manimovassagh/Ferrodock/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/manimovassagh/Ferrodock/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/manimovassagh/Ferrodock/releases/tag/v0.1.0

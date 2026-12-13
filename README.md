# Jagged Alliance 2 v1.13 Hades Edition

This project ports the [JA2 v1.13 engine](https://github.com/1dot13/source) to
native Linux. Current development focuses on porting engine components to Rust
on Linux x86-64. RISC-V development is paused.

## Can I play it now?

**Development builds can run the game on Linux x86-64, but this repository does
not yet offer a ready-to-run public game download.**

The [v0.1.0-alpha.2 source prerelease](https://github.com/silasthegoldenwizard/ja2-1.13-hades/releases/tag/v0.1.0-alpha.2)
contains the native C++ snapshot for developers and experienced testers.
A prebuilt player package is on hold while we resolve its redistribution terms.

| Item | Current state |
| --- | --- |
| Native Linux x86-64 | Runs in development |
| Ready-to-run public package | Not available yet |
| Single-player | Main development target |
| Multiplayer | Disabled in the current source package |
| RISC-V64 | Development paused |
| Original JA2 game data | Not included |

## What do players need?

- A legally obtained copy of Jagged Alliance 2 with the required v1.13 data.
- A recent x86-64 Linux system with X11 or XWayland.
- Patience with an alpha port. Crashes and gameplay defects are still possible.

Keep your game data, profiles, and saved games private. This repository does
not contain or redistribute them.

## Where do I start?

If you want a simple installation, wait for a player-package release and watch
the [Releases](https://github.com/silasthegoldenwizard/ja2-1.13-hades/releases)
page.

If you can build C++ software:

1. Download the attached `p710-player-source-and-relink-v0.1.0-alpha.2.tar.zst`
   from the [v0.1.0-alpha.2 release](https://github.com/silasthegoldenwizard/ja2-1.13-hades/releases/tag/v0.1.0-alpha.2).
2. Verify the archive with the attached `SHA256SUMS` file.
3. Extract the archive.
4. Follow its `BUILD-AND-RELINK.md` instructions.
5. Supply your own JA2 v1.13 game data when you run the built engine.

The alpha.2 source packet is single-player and excludes RakNet. It pins the
tested dependency versions and includes the license, provenance, integrity, and
relinking material needed for that snapshot.

## What works today?

The native port has reached real Linux gameplay testing. Development work has
covered startup, rendering, input, audio, saves, sector transitions, tactical
combat, strategic inventory, and several crash families. This does not mean
that the full campaign is complete or stable.

Automated native and sanitizer tests cover selected engine boundaries. They do
not replace normal gameplay testing.

## Help test the port

Useful reports include:

- The exact action that caused a crash or visual defect.
- The game screen and sector.
- The selected game options.
- Whether the problem occurs again after loading the same save.
- A screenshot or [local crash report](docs/CRASH-REPORTING.md), when available.

Do not upload proprietary game data. Share a minimal saved game privately only
if a maintainer requests it and you agree.

## Technical information

- [Current development status](docs/STATUS.md)
- [Change history](docs/CHANGELOG.md)
- [Native Linux crash reports](docs/CRASH-REPORTING.md)
- [Continuous-integration scope](docs/CI.md)
- [Alpha.1 component terms and distribution limits](docs/PUBLICATION-LIMITS.md)
- [Third-party notices](notices/)

The original engine and all third-party components keep their own license
terms. Read the included notices before reuse or redistribution.

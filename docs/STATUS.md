# Can I play Hades Core?

**Linux x86-64 · Single-player · Alpha · December 16, 2026**

There’s no ready-to-play download yet. If you want to build the game,
download the `.tar.zst` from the [C++ alpha.2 release](https://github.com/silasthegoldenwizard/ja2-1.13-hc/releases/tag/v0.1.0-alpha.2)
and follow `BUILD-AND-RELINK.md` inside. You’ll need JA2, the v1.13 data and
X11 or XWayland.

## How far have we played?

In the development builds we hired mercs, entered sector A9 and checked
laptop mail. We also loaded C++ saves in a fresh Rust-enabled game and Rust
saves in a fresh C++ game.

**Back up your saves.** We haven’t tested a full campaign or every mod.
RISC-V development is paused.

## Source changes

The [Rust work](RUST-PORT.md) is in progress. You can run the Rust tests
from this repo. Building the development game still requires a separate
C++ source tree.

[What changed](CHANGELOG.md) · [Report a crash](CRASH-REPORTING.md) · [Detailed test results](STATUS-20261216.md)

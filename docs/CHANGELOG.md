# What’s new in Hades Core?

## December 16, 2026 · Rust development snapshot

You can now [run the Rust tests](RUST-PORT.md#run-the-rust-tests)
without owning the game. The latest lighting tests follow light across
map tiles as doors open and close.

In the development builds we hired mercs, reached sector A9 and checked
laptop mail. We loaded saves from each build in the other one after a
restart. A full campaign is still untested.

The [C++ alpha.2 download](https://github.com/silasthegoldenwizard/ja2-1.13-hc/releases/tag/v0.1.0-alpha.2)
is unchanged. It contains source code. There’s no ready-to-play download yet.

<a name="november-21-transactional-save-loader-checkpoint"></a>
<a name="november-21-save-load-and-crash-report-checkpoint"></a>

## November 21 · Saves and crash reports

- Loading now stops when the game finds certain broken records, including
  shipments, strategic events and vehicle movements. Some changes from
  earlier in the load can still remain. **Keep a backup of your saves.**
- Linux builds can write a [crash report](CRASH-REPORTING.md) in your
  profile. It stays on your computer unless you choose to share it.

## November 19 · Your squad

The game now checks the last slot on your team when looking for available mercs
or waking them before battle. Empty slots no longer cause the game to
skip other mercs during the end-of-battle update.

<a name="november-18-native-checkpoint"></a>

## November 18 · Inventory and dialogue

Fixed problems with kit use, removing attachments and some dialogue and
save actions.

## November 17 · Save slots

If one save fails the initial check, the game marks that slot as invalid
and redraws the list without restarting the campaign.

[Full changelog, earlier changes and test results](CHANGELOG-20261216.md) · [Current status](STATUS.md)

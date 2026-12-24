<div align="center">

<img src="icon.png" width="96" alt="Better Ping Display icon">

# Better Ping Display

[![Horizon](https://img.shields.io/badge/Horizon-26.4.1-2cc4d6?style=flat-square)](https://github.com/horizon-rust/horizon)
[![Minecraft](https://img.shields.io/badge/Minecraft-Java%2026.4.1-62b47a?style=flat-square)](https://www.minecraft.net)
[![Nightly](https://img.shields.io/badge/nightly-2026--12--23%204d72ee1-8957e5?style=flat-square)](#install)
[![Version](https://img.shields.io/badge/version-1.0.2-2cc4d6?style=flat-square)](https://github.com/Xileon-exe/Better-Ping-Display_horizon/releases)
[![Licence](https://img.shields.io/badge/licence-MIT-blue?style=flat-square)](LICENSE)

**Shows each player's ping in milliseconds on the player list, not just the connection bars.**
[What it is](#what-it-is) | [What it does](#what-it-does) | [Why this port](#why-this-port) | [Install](#install) | [Settings](#settings) | [Development](#development) | [Contributors](#contributors) | [Credits](#credits) | [Licence](#licence)

</div>

## What it is

Better Ping Display is a client mod for Horizon, the Minecraft: Java Edition 26.4.1 client written in Rust. It is a port of [Better Ping Display](https://github.com/vladmarica/better-ping-display) by vladmarica (Quintinity).

The player list shows five bars for every player and nothing more: a player with 60 ms and a player with 180 ms can look the same. The mod writes the number of milliseconds in each player's own ping cell, coloured by the original's ladder. It is for players on a server who want to see who is lagging, and by how much.

## What it does

### On the player list

Hold the player list key and each player's row shows the ping as a number, right-aligned in that player's own ping cell, inside the row. The number is drawn only while the list is displayed, and it follows the list's own rules: the F1 hidden HUD, the game setting that hides the list in a single-player world, and the list key people rebind.

### Colours and format

Unless the automatic colours are off, the number follows the original's ladder: green at 0 ms, yellow at 150 ms, red at 300 ms and above, grey when the client does not know the latency. The text's colour and its format are read from the original's config file, so `%dms` can become `%d ms` or `ping: %d`.

### The text size

The game's font has one size, so the mod draws the number under a GUI scale of its own, snapped to whole device pixels: that keeps the digits sharp instead of blurring them on a fraction of a pixel. **Ping Text Size** offers 50, 75, 100, 125 and 150 percent; 100 is the default. A smaller size leaves more room for long player names.

### The switch and the binding

One switch on the mod's page in **Options → Mods** turns the numbers off and on. A binding in **Options → Controls** flips the same switch in game; it has no default key, so it does nothing until you choose one. Both write the same setting, so the page, the key and the next session cannot disagree.

## Why this port

- **The game's own cell.** The number sits in the ping cell the list already reserves for that player, so it lines up with the rows and never floats over a name. The row's geometry is copied from the game's own layout code, not invented.
- **One cell per player.** Past 20 players the list grows a second column, and each column of players gets its own column of pings; the number never lands on another player's row.
- **The original's config file, kept as it is.** `config/betterpingdisplay-client.toml` keeps the original's four keys, their names and their comments. The mod's own page adds the switch and the text size, which the original kept in a NeoForge screen that does not exist on Horizon.
- **The original's `Math.round`.** The colour rounding follows Java's rule, not Rust's `f32::round`, which differs on negative values.
- **17 language files, 33 unit tests.** The tests cover the colours, the format string, the config parsing, the row geometry and the text snap; they need no game.

What the platform cannot do is written down in [`PARITY.md`](PARITY.md): the newer builds' dedicated ping-icon hook does not exist in this one, so the game's own ping icon stays drawn under the number, and `renderPingBars` has no effect here.

## Install

1. Download `betterpingdisplay.hmod` from the [releases page](https://github.com/Xileon-exe/Better-Ping-Display_horizon/releases).
2. Put it in `%APPDATA%\horizon\horizon-mods\`.
3. Enable **Better Ping Display** in **Options → Mods** if it is not already on.
4. Press **Play**.

The package is compiled against the pinned Nightly, Horizon build `4d72ee1` (Nightly 2026-12-23). A package built for another build is refused at load time: install the version that names the build you play.

## Settings

| Setting | Default | What it does |
| --- | --- | --- |
| Enable Better Ping Display | On | Draws the ping numbers on the player list. Off leaves the game's bars alone. |
| Ping Text Size | 100% | The number's size: 50, 75, 100, 125 or 150 percent. |

The rest is in `config/betterpingdisplay-client.toml`, the original's file:

| Key | Default | What it does |
| --- | --- | --- |
| `textColor` | `#A0A0A0` | The number's colour. No effect while `autoColorText` is on. |
| `textFormatString` | `%dms` | The text's format; `%d` is replaced by the ping. |
| `renderPingBars` | `false` | Draws the ping bars too in the original; on this build the game's icon stays drawn, so the option has no effect. |
| `autoColorText` | `true` | Colours the number by the latency, green to red. |

The toggle binding is in **Options → Controls**, under **Toggle ping numbers**. It has no default key.

## Development

```sh
cargo horizon-mod build --wasm
```

This writes `target/horizon-mod/betterpingdisplay.hmod`. `cargo horizon-mod check` builds it for the host and for `wasm32` and reports what it uses of the API. `cargo test` runs the 33 unit tests; they need no game and no host.

The build is pinned to Horizon `4d72ee1`. To follow a newer Nightly, update the SDK pin in `Cargo.toml` (`[package.metadata.horizon]`) and the `sha512` in `horizon-mod.toml` after the rebuild, then run `cargo horizon-mod check` again.

### Project layout

```text
src/lib.rs     the hooks: the player list, the binding and the settings
src/logic.rs   pure rules: colours, the format string, the config and the list geometry
assets/betterpingdisplay/lang/  the original's text and the settings labels (17 files)
horizon-mod.toml  mod manifest and the package pin
Cargo.toml        Rust crate and pinned SDK build
```

## Contributors

- **[Xileon-exe](https://github.com/Xileon-exe)**: the Horizon port, its settings, its text size and its documentation.
- **[vladmarica](https://github.com/vladmarica)** (Quintinity): the original Better Ping Display.

## Credits

- **Original mod:** Better Ping Display by [vladmarica](https://github.com/vladmarica), [vladmarica/better-ping-display](https://github.com/vladmarica/better-ping-display), released under the **MIT License**, Copyright (c) 2018 Vlad Marica. The port keeps the original's licence text and copyright notice, ships the original's language files and icon under that licence, and credits the original in `NOTICE.md`.

See [`NOTICE.md`](NOTICE.md) and [`PARITY.md`](PARITY.md) for the full attribution and the parity ledger.

## Licence

**MIT**. See [`LICENSE`](LICENSE).

Not affiliated with or endorsed by Mojang Studios, Microsoft, vladmarica or the Horizon team.

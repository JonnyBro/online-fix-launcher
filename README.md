# OnlineFix Launcher

[![CI](https://github.com/JonnyBro/online-fix-launcher/actions/workflows/ci.yml/badge.svg)](https://github.com/JonnyBro/online-fix-launcher/actions/workflows/ci.yml)
[![GitHub Release](https://img.shields.io/github/v/release/JonnyBro/online-fix-launcher)](https://github.com/JonnyBro/online-fix-launcher/releases/latest)

Linux launcher for Windows games with OnlineFix and FreeTP multiplayer fixes.
Runs them through Proton. Available in English and Russian.

Written in Rust with [gpui](https://gpui.rs) and
[GPUI Kit](https://gpui-kit.com).

## Features

- Add games from a folder, an archive (RAR, 7z, ZIP) or an .exe. FreeTP
  installers work too.
- Find the fix and set it up for Proton: DLL overrides, Steam app ids, Photon
  launchers.
- Download GE-Proton and Proton-CachyOS, or use the builds you already have.
- Change the Proton build, prefix, arguments and environment variables for each
  game, turn on MangoHud, GameMode, gamescope, NVAPI or FSR.
- Install the runtimes that came with the game (Visual C++, DirectX, .NET and
  others) into its prefix with one button.
- Back up and restore saves.
- Show the game's log while it runs.
- Open winecfg, winetricks, the registry editor and other tools in the prefix.
- Get covers from Steam and SteamGridDB, or use your own pictures.

## Requirements

- Steam from your distribution's packages, not Flatpak. Proton needs its Linux
  Runtime, and some fixes talk to Steam itself
- `7z` (the `7zip` package) to add games from archives. For RAR `unrar` works
  too

## Installing

1. Download `onlinefix-launcher-<version>-linux-x86_64.tar.gz` from the
   [latest release](https://github.com/JonnyBro/online-fix-launcher/releases/latest).
1. Unpack it anywhere and run `onlinefix-launcher`.
1. Open **Settings**, **Games** and press **Check everything** to see if
   something is missing.
1. If you don't have Proton yet, download a build on the **Proton** page.

To add the launcher to the application menu, open **Settings**, **Application**
and press **Add to menu**.

## Adding a game

1. Drop its folder, archive or .exe on the window, or press **Add game**.
1. Choose the program that starts the game. If it's obvious, the launcher picks
   it for you.
1. Press **Play**.

Notes:

- Archives from OnlineFix open with their usual password. For others the
  launcher asks you.
- Archives unpack into `~/Games`, you can change that in the settings.
- If Steam isn't running, the launcher starts it before the game.
- The game doesn't start? Open its log and turn on **Launch with debugging**
  there, then try again.
- Saves are usually inside the prefix, so back them up before deleting it!
- If you don't have `winetricks`, the launcher downloads it when you first need
  it.
- SteamGridDB needs an API key, you can get one in your profile there.

## Where things are

- `~/.config/onlinefix-launcher` - settings and the game list.
- `~/.local/share/onlinefix-launcher` - prefixes, Proton builds, covers, logs.
- `~/.cache/onlinefix-launcher` - SteamGridDB previews and downloads.

To keep everything in one folder, put an empty `portable.txt` next to the
launcher. It'll use `portable-data` beside it and won't add itself to the
application menu.

## Building

You'll need:

- [Git](https://git-scm.com)
- [Rust](https://rustup.rs) 1.95+
- `clang`, [mold](https://github.com/rui314/mold) and the dev packages for
  fontconfig, freetype, Wayland, xkbcommon, xcb and Vulkan

1. Clone the repository -
   `git clone https://github.com/JonnyBro/online-fix-launcher.git`.
1. Open its folder - `cd online-fix-launcher`.
1. Build the launcher - `cargo build --release`.
1. Start it - `./target/release/onlinefix-launcher`.

Notes:

- `cargo run -p onlinefix-launcher` starts a debug build. It's always portable,
  so it won't touch your installed copy's games and settings.
- Run the tests with `cargo test`.
- You can check how a game would start without starting it -
  `cargo run -p onlinefix-launcher-core --example run_game -- /path/to/Game.exe --dry-run`.
- To list the Proton builds the launcher finds -
  `cargo run -p onlinefix-launcher-core --example proton_list`.

## Thanks

To [ZzEdovec/onlinefix-linux](https://github.com/ZzEdovec/onlinefix-linux) for
working out how to run these fixes under Proton. This launcher doesn't use its
code.

## License

GPL-3.0-only, see [LICENSE](LICENSE).

# appimage-integrator

Integrates AppImages into the desktop by using a watcher and/or a GUI.
Inspired by AppImageLauncher and go-appimage.

![Main window](docs/screenshot-main.png)
![Settings](docs/screenshot-settings.png)

## Install

- Arch: PKGBUILDs in [dist/arch](dist/arch) or via the [AUR](https://aur.archlinux.org/packages/appimage-integrator)
- or grab the static binary from the [releases](https://github.com/sh4nks/appimage-integrator/releases)


## Build

```sh
cargo build --release                             # CLI
cargo build --release -p appimage-integrator-gui  # GUI, needs Qt 6
```

## Usage

```sh
appimage-integrator integrate Foo.AppImage  # move to ~/Applications and add to the launcher
appimage-integrator integrate --replace Foo.AppImage  # same, and take the place of an integrated version of the app
appimage-integrator list
appimage-integrator remove <id>             # --keep-file leaves the AppImage in place
appimage-integrator sync                    # integrate new, drop deleted
appimage-integrator watch                   # sync, then keep watching
appimage-integrator update <id>             # or --all, --check
appimage-integrator info Foo.AppImage
```

## Background services

```sh
systemctl --user enable --now appimage-integrator.service       # watch folders
systemctl --user enable --now appimage-integrator-update.timer  # daily update check
```

Both can also be switched on and off under Settings in the GUI.

## Configuration

Optional, in `~/.config/appimage-integrator/config.toml`. See [dist/config.example.toml](dist/config.example.toml).
The GUI edits the same file under Settings and rewrites it without comments.

```toml
appimage_dir = "~/Applications"
extra_appimage_dirs = ["~/Games/AppImages"]
watch_dirs = ["~/Downloads"]
```

- `appimage_dir`: the applications folder. Integrating an AppImage moves it here.
- `extra_appimage_dirs`: other application folders. AppImages in them are integrated where they are. Optional.
- `watch_dirs`: watched folders. AppImages dropped into them are moved to `appimage_dir` and integrated. Optional.

`sync`, `watch` and the background service cover all three. Deleting an integrated AppImage removes its launcher
entry. A second version of an integrated app is left where it is and reported.

Up to v0.3.0, `watch_dirs` listed folders whose AppImages stayed in place. Rename the key to
`extra_appimage_dirs` to keep that behaviour.

## License

MIT

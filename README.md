# Underlix Linux

An Arch Linux-based distro, rebranded and simplified for everyday use and testing.

## Features
- `ud` — user-facing package manager command (wraps pacman)
- `udinstall` — safer installer with explicit disk confirmation before any destructive action
- Official desktop support: Hyprland, LXQt, i3wm, plus a custom DE in progress
- Custom package repo: [udpkg](https://github.com/kangbao15/udpkg), runs alongside the official Arch repositories

## Build
```bash
sudo mkarchiso -v -w /tmp/archiso-work -o build/ profiles_underlix
```

## License
MIT — see [LICENSE](LICENSE)

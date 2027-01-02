# Underlix Linux

**Underlix Linux** is an Arch Linux-based distro, rebranded and simplified for everyday use. It keeps the real Arch Linux kernel and package ecosystem underneath — this is not a from-scratch OS — but renames and re-skins the user-facing parts, and ships a safer installer.

> Status: active development, boots and runs in QEMU. Not yet recommended for daily use on real hardware.

## Features

- **`ud`** — the command end users type instead of `pacman`. Internally it's still pacman; AUR helpers, hooks, and scripts keep working exactly as they do on Arch.
- **`udinstall`** — a safety wrapper around `archinstall`. Before anything destructive happens, it shows the disk layout, asks which device you intend to use, and requires typing `ERASE <device>` to confirm. No surprise wipes.
- **Official desktop support**: Hyprland (optionally themed, e.g. Caelestia), LXQt, and i3wm. A custom desktop environment built specifically for Underlix is also in progress. No other DE/WM is offered out of the box.
- **Custom package repo — [udpkg](https://github.com/kangbao15/udpkg)**: runs alongside the official Arch repositories (`core`/`extra`), hosted on GitHub Pages. Used for packages that aren't in Arch/AUR, like apps built specifically for Underlix.
- Full rebrand: no leftover Arch Linux branding, boot splash, or installer naming anywhere in the ISO.

## Build

Built with [archiso](https://wiki.archlinux.org/title/Archiso), from a profile based on the stock `releng` config.

```bash
sudo mkarchiso -v -w /tmp/archiso-work -o build/ profiles_underlix
```

Developed entirely inside [GitHub Codespaces](https://github.com/features/codespaces) — the devcontainer (`.devcontainer/`) is built `FROM archlinux:base-devel`, so the container itself is Arch Linux.

## Hardware tested

- QEMU (development/testing)
- Real hardware testing planned once the distro is stable (Dell Inspiron 3543 — Wi-Fi via Dell Wireless 1705, wired via Realtek PCIe FE)

## Roadmap

- [x] Rebrand identity (os-release, GRUB menu, motd, boot splash)
- [x] Trim default package set
- [x] Custom package repo (udpkg)
- [ ] `ud` repo integration testing
- [ ] Custom desktop environment
- [ ] Real hardware testing

## Credits

Built and maintained by [kangbao15](https://github.com/kangbao15). Based on [Arch Linux](https://archlinux.org).

## License

MIT — see [LICENSE](LICENSE)

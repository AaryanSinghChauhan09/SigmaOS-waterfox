# SigmaOS-waterfox

Waterfox hardened profile manager in Rust for SigmaOS.

## Testing

```bash
cargo test
```

## License

GPL-3.0-or-later


## Commands

```sh
usage: sigmaos-waterfox <command> [args]
commands:
  list                                     list profiles
  add <name> <path> <privacy>             add profile (standard|enhanced|strict)
  pref <profile> <key> <value>            set a preference
  prefs <profile>                         render user.js
  ini                                      render profiles.ini
```

Run `sigmaos-waterfox --help` (or with no arguments) for usage.

## See Also

Related SigmaOS **browser** repositories:

- [SigmaOS-brave](../SigmaOS-brave/README.md) — Brave browser integration and launcher profile manager in Rust
- [SigmaOS-chromium](../SigmaOS-chromium/README.md) — Chromium browser profile and policy management for SigmaOS
- [SigmaOS-firefox](../SigmaOS-firefox/README.md) — Firefox profile and extension manager in Rust
- [SigmaOS-librewolf](../SigmaOS-librewolf/README.md) — LibreWolf hardened Firefox profile manager and policy auditor in Rust
- [SigmaOS-zen-browser](../SigmaOS-zen-browser/README.md) — Zen Browser workspace, theme, and profile integration in Rust

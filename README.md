# kiniffel

[![Rust](https://github.com/bmilcke/kiniffel/actions/workflows/rust.yml/badge.svg)](https://github.com/bmilcke/kiniffel/actions/workflows/rust.yml)
[![Latest release](https://img.shields.io/github/release/bmilcke/kiniffel.svg)](https://github.com/bmilcke/kiniffel/releases/latest)

KI-generiertes Kniffel (AI-generated Yahzee)

This app was generated with [craft-anything](https://github.com/storytold/craft-anything) using OpenCode with a DeepSeek V4.1 Flash 1017 model.

## Downloads

- **Linux (x86_64):** [kniffel-linux-x86_64.tar.gz](https://github.com/bmilcke/kiniffel/releases/latest/download/kniffel-linux-x86_64.tar.gz) · [SHA-256](https://github.com/bmilcke/kiniffel/releases/latest/download/kniffel-linux-x86_64.tar.gz.sha256)
- **macOS:** [Kniffel.dmg](https://github.com/bmilcke/kiniffel/releases/latest/download/Kniffel.dmg) · [SHA-256](https://github.com/bmilcke/kiniffel/releases/latest/download/Kniffel.dmg.sha256)

Die Prüfsummen lassen sich mit `sha256sum -c` (Linux) bzw.
`shasum -a 256 -c` (macOS) kontrollieren.

### Linux

```sh
tar -xzf kniffel-linux-x86_64.tar.gz
cd kniffel-linux-x86_64

# direkt starten
./kniffel

# oder für das Anwendungsmenü installieren
./install.sh
```

Das Spiel wird mit `./uninstall.sh` wieder entfernt. Voraussetzung ist ein
64-Bit-Linux mit glibc 2.35 oder neuer (z. B. Ubuntu 22.04+, Debian 12+,
Linux Mint 21+) und einer grafischen Oberfläche mit OpenGL (X11/Wayland).

### macOS

1. `Kniffel.dmg` öffnen.
2. `Kniffel` auf den Ordner `Programme` (bzw. `Applications`) ziehen.
3. Das DMG-Laufwerk auswerfen und Kniffel aus `Programme` starten.

Beim ersten Start blockiert macOS die nicht notarisierten App möglicherweise.
Dann einfach mit Rechtsklick (oder Ctrl-Klick) auf `Kniffel` > `Öffnen` >
`Öffnen` starten. Das ist nur einmal nötig.

Alternativ liegt im DMG ein `install.command`, das die App nach `Programme`
kopiert, sowie ein `uninstall.command`. Deinstallieren geht aber auch einfach,
indem `Kniffel.app` in den Papierkorb gezogen wird. Voraussetzung ist macOS 11
(Big Sur) oder neuer. Die Release-DMG wird für Apple Silicon (arm64) gebaut;
auf einem Intel-Mac lässt sie sich mit `bash package-macos.sh` selbst erstellen.

## Selbst bauen

```sh
cargo build --release
./target/release/kniffel
```

Release-Pakete:

```sh
bash package-linux.sh   # dist/kniffel-linux-x86_64.tar.gz + SHA-256
bash package-macos.sh   # dist/Kniffel.dmg + SHA-256 (nur macOS)
```

Die paketspezifischen Dateien liegen in `linux/` bzw. `macos/` (Installer,
LIESMICH und Info.plist).

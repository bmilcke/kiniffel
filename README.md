# kiniffel

[![Rust](https://github.com/bmilcke/kiniffel/actions/workflows/rust.yml/badge.svg)](https://github.com/bmilcke/kiniffel/actions/workflows/rust.yml)
[![Latest release](https://img.shields.io/github/release/bmilcke/kiniffel.svg)](https://github.com/bmilcke/kiniffel/releases/latest)

KI-generiertes Kniffel (AI-generated Yahzee)

This app was generated with [craft-anything](https://github.com/storytold/craft-anything) using OpenCode with a DeepSeek V4.1 Flash 1017 model.

## Downloads

- **Linux (x86_64):** [kniffel-linux-x86_64.tar.gz](https://github.com/bmilcke/kiniffel/releases/latest/download/kniffel-linux-x86_64.tar.gz) · [SHA-256](https://github.com/bmilcke/kiniffel/releases/latest/download/kniffel-linux-x86_64.tar.gz.sha256)
- **macOS:** [Kniffel.dmg](https://github.com/bmilcke/kiniffel/releases/latest/download/Kniffel.dmg)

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

## Selbst bauen

```sh
cargo build --release
./target/release/kniffel
```

Release-Pakete:

```sh
bash package-linux.sh   # dist/kniffel-linux-x86_64.tar.gz
bash package-macos.sh   # dist/Kniffel.dmg (nur macOS)
```

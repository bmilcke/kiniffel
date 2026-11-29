# kiniffel

[![Rust](https://github.com/bmilcke/kiniffel/actions/workflows/rust.yml/badge.svg)](https://github.com/bmilcke/kiniffel/actions/workflows/rust.yml)
[![Latest release](https://img.shields.io/github/release/bmilcke/kiniffel.svg)](https://github.com/bmilcke/kiniffel/releases/latest)

KI-generiertes Kniffel (AI-generated Yahzee)

This app was generated with [craft-anything](https://github.com/storytold/craft-anything) using OpenCode with a DeepSeek V4.1 Flash 1017 model.

## Downloads

- **Windows (x86_64):** [Kniffel-Setup.exe](https://github.com/bmilcke/kiniffel/releases/latest/download/Kniffel-Setup.exe) · [ZIP](https://github.com/bmilcke/kiniffel/releases/latest/download/kniffel-windows-x86_64.zip) · [SHA-256 Installer](https://github.com/bmilcke/kiniffel/releases/latest/download/Kniffel-Setup.exe.sha256) · [SHA-256 ZIP](https://github.com/bmilcke/kiniffel/releases/latest/download/kniffel-windows-x86_64.zip.sha256)
- **Linux (x86_64):** [kniffel-linux-x86_64.tar.gz](https://github.com/bmilcke/kiniffel/releases/latest/download/kniffel-linux-x86_64.tar.gz) · [SHA-256](https://github.com/bmilcke/kiniffel/releases/latest/download/kniffel-linux-x86_64.tar.gz.sha256)
- **macOS:** [Kniffel.dmg](https://github.com/bmilcke/kiniffel/releases/latest/download/Kniffel.dmg) · [SHA-256](https://github.com/bmilcke/kiniffel/releases/latest/download/Kniffel.dmg.sha256)

Die Prüfsummen lassen sich mit `sha256sum -c` (Linux), `shasum -a 256 -c`
(macOS) bzw. `Get-FileHash` (Windows PowerShell) kontrollieren.

### Windows

1. `Kniffel-Setup.exe` herunterladen und starten.
2. Dem Installationsassistenten folgen. Die Installation erfolgt ohne
   Administratorrechte nur für den aktuellen Benutzer.
3. Kniffel anschließend über das Startmenü starten.

Alternativ gibt es `kniffel-windows-x86_64.zip` als portable Variante:
entpacken und `kniffel.exe` starten. Installer und EXE sind nicht digital
signiert; Windows SmartScreen kann beim ersten Start warnen. Dann
`Weitere Informationen` > `Trotzdem ausführen` wählen.

Voraussetzung ist Windows 10 oder Windows 11 (64-Bit) mit einer grafischen
Oberfläche und OpenGL-Unterstützung.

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
bash package-windows.sh # dist/kniffel-windows-x86_64.zip + dist/Kniffel-Setup.exe (Git Bash, Inno Setup 6/7)
```

Die paketspezifischen Dateien liegen in `linux/`, `macos/` bzw. `windows/`
(Installer, LIESMICH und Info.plist bzw. Inno-Setup-Skript).

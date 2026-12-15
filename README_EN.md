# Veltora

**Veltora** keeps your audio devices — speakers, soundbars, headsets, whether they are connected over AUX, USB or wirelessly — awake when your computer is quiet and they would otherwise fall asleep or power off.

It is a small Windows tray application. It sends nothing while audio is playing; once silence passes the configured threshold, it drops a few seconds of an inaudible 22 kHz ultrasonic tone into the virtual audio mixer's input line. The mixer fans that out to its active outputs and the connected devices' sleep timers are reset.

## Features

- System tray + small fixed-size window (never maximised or fullscreen)
- 5-second ultrasonic "pulse" during silence; completely silent while audio plays
- Configurable silence threshold, pulse duration and signal level
- Optional start with Windows
- Turkish / English UI
- Version check against GitHub Releases
- MIT licensed, open source

## Run

```powershell
cargo build --release
.target\release\veltora.exe
```

Start in the tray: `veltora.exe --hidden`

## Requirement

A virtual audio mixer such as Voicemeeter, with an active output chain.

## Install (Windows)

```powershell
irm https://raw.githubusercontent.com/burkimen/veltora/main/scripts/install/install.ps1 | iex
```

## Author

Burak Sağlık — GitHub: [@burkimen](https://github.com/burkimen)

## License

MIT — see [LICENSE](LICENSE)

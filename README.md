<h1 align="center">Wirecast Studio 16 - Live Production and Streaming on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat&labelColor=24292e" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-0969da?style=flat&labelColor=24292e" alt="Release v1.0"></p>

<p align="center"><i>Wirecast Studio 16 - live video production, multi-source switching, encoder presets, broadcast streaming</i></p>

<p align="center"><img src="./assets/cover.png" alt="Wirecast Studio 16 on Windows, reference page banner" width="100%"></p>

<h2 align="center">⚙️ Windows 10/11 Setup Guide</h2>

<p align="center">
  <a href="https://albertchauhan.github.io/wirecast-studio-16/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## What's new in the latest release

* Added per-source audio sync offset control in the Source Properties panel for HDMI capture inputs.
* Fixed a crash when loading playlists containing H.265 clips on machines without hardware decode support.
* Improved encoder startup time for RTMP and SRT outputs by roughly 40 percent on multi-core systems.
* Added SRT caller mode with passphrase authentication to the Output Settings dialog.
* Removed the legacy Flash-based RTMP fallback so all RTMP outputs now use the native encoder path.
​
## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 16.4.2 | 2026-02-18 | SRT caller mode, audio sync offsets, RTMP fallback removed |
| 16.4.1 | 2026-01-27 | H.265 playlist crash fix, faster encoder startup |
| 16.3.0 | 2025-12-09 | NDI 6 routing, virtual camera refresh, ISO recording presets |
| 16.2.1 | 2025-11-04 | Overlay editor fixes, decklink stability, audio meter scaling |
| 16.2.0 | 2025-10-15 | New switcher layouts, source hotkeys, GPU compositing |

## Core features

* Switch between unlimited live and file sources from the main switcher canvas.
* Encode and push to RTMP, SRT, and HLS destinations with built-in presets.
* Record ISO feeds per source alongside the program output.
* Import NDI, DeckLink, and webcam inputs directly as live sources.
* Composite layers, titles, and lower thirds in the layered shot editor.
* Route audio from multiple inputs through the built-in mixer with per-bus sends.
* Export recorded sessions to MP4, MOV, and MXF containers.
​
## Migration from previous versions

Version 16 stores settings, shot collections, and encoder presets in a new profile format under the user documents folder. Existing version 15 shot files load on first launch and are converted in place, but version 15 no longer reads files saved after that conversion. The Flash RTMP fallback path has been removed, so any output destination configured to use it must be pointed at the native RTMP encoder instead.

Before upgrading, open Preferences and run Export Settings to save a backup of your version 15 profile. Install version 16 over the existing installation, then launch it once with administrator rights so the profile import runs to completion. Verify your shot collections and output destinations in the configuration dialogs before going live.

## FAQ

### Can Wirecast Studio 16 open shot files created in Wirecast Studio 15?
Yes. Shot files from version 15 are detected and converted automatically on first open, and the originals remain on disk as backups with a `.v15` suffix.

### Does Wirecast Studio 16 support SRT output with passphrase encryption?
Yes. SRT caller and listener modes both accept a passphrase in the Output Settings dialog, with AES encryption applied to the stream.

### Where are Wirecast Studio 16 profiles stored on Windows?
Profiles live under the Wirecast folder in your user documents directory. The Preferences window shows the exact path and includes a button to open it in File Explorer.

### Can I record ISO feeds and stream at the same time?
Yes. ISO recording runs on a separate pipeline from the encoder, so you can capture per-source files while pushing the program output to a destination.

## Notes
​
Wirecast and Wirecast Studio are trademarks of Telestream, LLC. Windows is a trademark of Microsoft Corporation. Feature availability and encoder behavior can differ between builds, so check the release notes for your specific version.

<!-- m:9b7f48238a -->


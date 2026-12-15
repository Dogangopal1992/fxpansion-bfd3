<h1 align="center">Fxpansion Bfd3 - Acoustic Drum Production Suite on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-6f42c1?style=flat" alt="Release v1.0"></p>

<p align="center"><i>Fxpansion Bfd3 - drum sample library, multi-mic drum kits, groove library, drum mixer processing</i></p>

<p align="center"><img src="./assets/cover.png" alt="Fxpansion Bfd3 on Windows, reference page banner" width="100%"></p>

<h2 align="center">✅ Start the Installer</h2>

<p align="center">
  <a href="https://dogangopal1992.github.io/fxpansion-bfd3/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a per-piece bleed editor to the Mixer tab so cross-talk between kick, snare, and overhead mics can be trimmed without reloading the kit.
* Fixed a crash when auditioning grooves from the Groove Browser while the audio engine was set to 96 kHz on ASIO drivers.
* Improved kit load times by roughly 30 percent for libraries stored on slower mechanical drives through lazy sample streaming.
* Removed the legacy 32-bit VST2 wrapper, leaving VST3, AAX, and standalone builds as the supported plugin formats.
* Updated the bundled groove and fill library with 120 new patterns in 5/4 and 7/8, mapped to the default kit presets.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 3.5.2 | 2026-02-11 | Bleed editor in Mixer, 96 kHz ASIO crash fix, faster kit loading |
| 3.5.1 | 2025-11-04 | Groove Browser preview fix, VST3 preset recall, installer cleanup |
| 3.5.0 | 2025-08-19 | New 5/4 and 7/8 grooves, lazy sample streaming, AAX stability |
| 3.4.6 | 2025-05-27 | Hi-hat articulation fix, MIDI map import, reduced memory use |
| 3.4.5 | 2025-02-13 | Snare rimshot velocity fix, mixer preset export, dark theme tweaks |
​
## Core features

* Multi-mic drum kits with independent close, room, and overhead channels per piece.
* Per-piece mixer with compression, EQ, transient shaping, and bleed controls.
* Groove and fill library browser with drag and drop into the host timeline.
* MIDI map editor for remapping electronic kits and pad controllers.
* Humanization controls for timing, velocity, and hi-hat articulation variation.
* Standalone, VST3, and AAX builds sharing one kit and preset library.
* Kit preset export and import with sample paths preserved for external drives.

## Migration from previous versions
​
Version 3.5 changes how kit presets are stored: presets are now written as a single `.bfdkit` bundle instead of a folder of XML and sample references, and the legacy 32-bit VST2 wrapper has been removed. Projects that relied on the VST2 build will not reopen automatically, and any groove mappings saved with the old flat XML format are converted on first load but the originals are not overwritten.

Before upgrading, back up `C:\ProgramData\FXpansion\BFD3\` and your user preset folder under `Documents\FXpansion\BFD3\`. Install 3.5 over the existing version, then open the Groove Browser once so the old groove index is rebuilt and converted. Re-scan plugins in your host and replace VST2 instances with the VST3 equivalent in existing projects.

## FAQ
​
### Can I keep using my BFD2 libraries after upgrading to 3.5?

Yes. Legacy BFD2 kits are still read through the built-in library converter, and converted kits land in the BFD3 library folder as `.bfdkit` bundles.

### Does the new bleed editor affect rendered audio or only playback?

It affects both. Bleed levels are applied before the plugin outputs audio, so stems and full mixes rendered from the standalone or plugin carry the same bleed settings you hear during playback.

### Where are groove and fill patterns stored on disk?

Bundled grooves live in the FXpansion program data folder, and any grooves you import are copied to the user groove folder under Documents so they survive an uninstall of the program files.

### Can I move a kit to another Windows machine without reinstalling the library?

Yes, export the kit as a `.bfdkit` bundle, copy it along with the sample folder, then import it on the target machine and point the sample path at the copied folder when prompted.

## Notes

BFD3 and FXpansion are trademarks of FXpansion Audio UK Ltd. Windows is a trademark of Microsoft Corporation. All other product names and libraries referenced belong to their respective owners.

<!-- m:efe8f7b522 -->

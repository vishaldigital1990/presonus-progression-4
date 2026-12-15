<h1 align="center">Presonus Progression 4 - Multitrack MIDI Recording and Mixing on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-0969da?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>Presonus Progression 4 - multitrack recording, MIDI sequencing, virtual instrument support, Windows DAW, audio mixing</i></p>

<p align="center"><img src="./assets/cover.png" alt="Presonus Progression 4 on Windows, reference page banner" width="100%"></p>

<h2 align="center">Open Install Guide</h2>

<p align="center">
  <a href="https://vishaldigital1990.github.io/presonus-progression-4/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## What's new in the latest release

* Added per-track input monitoring toggle in the Mix Console so armed MIDI and audio tracks can be auditioned without stopping playback.
* Fixed a crash that occurred when dragging a multi-channel virtual instrument output onto a new track group while recording was armed.
* Improved Wave file export speed for projects over 40 tracks by writing stems in parallel.
* Removed the legacy DirectX instrument wrapper from the plug-in scanner, which caused repeated scan prompts on Windows 11.
* Updated the bundled tempo detection routine to read the first bar of imported MIDI files and set the project tempo accordingly.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-09 | Per-track input monitoring, faster stem export, scan prompt fix |
| 2026.1 | 2025-12-03 | Tempo detection on MIDI import, Mix Console layout update |
| 2025.4 | 2025-09-22 | VST3 plug-in scan rewrite, loop recording cutoff fix |
| 2025.3 | 2025-07-14 | Track group velocity editing, Wave file render accuracy |
| 2025.2 | 2025-05-06 | Audio device switch without restart, undo history expansion |

## Core features

* Records and edits multitrack audio and MIDI in a single arrangement window.
* Sequences MIDI across multiple instruments with per-track channel and velocity lanes.
* Hosts virtual instruments and effects through VST3 and Audio Units wrappers.
* Mixes with insert chains, sends, and grouped faders in the Mix Console.
* Detects tempo and time signature from imported MIDI and audio clips.
* Bounces individual tracks and full sessions to stereo or per-track stems.
* Saves projects in the native Progression song format with version history.
* Supports ASIO, WASAPI, and Windows audio drivers for input and output.

## Migration from previous versions

Projects saved in 2024 and earlier open in read only mode until they are re-saved under the current song format, and the old Wave file cache is no longer used. The plug-in scanner now ignores the DirectX wrapper path, so any instrument that was only available through that wrapper must be reinstalled as VST3. Keyboard shortcuts stored in the previous settings folder are not carried forward automatically.

Before upgrading, copy the `Presonus\Progression 4` folder from `%APPDATA%` to a backup location, then run the current installer over the old version. After first launch, use the Import Settings command in the Options menu to bring across shortcuts, audio device presets, and color schemes. Re-save any opened songs so they write in the current format.

## FAQ

### Can projects from the 2024 release still be opened?

Yes, they open in read only mode. Use Save As to convert them to the current song format, after which they can be edited normally.

### How do I change the audio driver without restarting the application?

Open Options, go to the Audio Setup page, and pick the device from the Driver list. The engine restarts internally and playback resumes after a short pause.

### Why does the plug-in scan ask about instruments I already installed?

The scanner no longer follows the legacy DirectX wrapper path. Reinstall affected instruments as VST3 and rescan from the Options menu.

### Where are keyboard shortcuts stored after upgrading?
​
They live in the current settings folder under `%APPDATA%`. Use Import Settings in the Options menu to load the previous shortcut file.

## Notes

PreSonus and Progression are trademarks of PreSonus Audio Electronics, Inc. This page describes the Windows release and is not affiliated with the vendor. Version numbers and dates reflect the distribution listed here.

<!-- m:efdf2fff4f -->


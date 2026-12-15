<h1 align="center">Reason Studios Mimic - Slice Sampler Instrument on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat&labelColor=555" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-3178c6?style=flat&labelColor=555" alt="Version 2026.1"></p>

<p align="center"><i>Reason Studios Mimic - slice sampler, transient detection, loop mangling, pitch independent slicing</i></p>

<p align="center"><img src="./assets/cover.png" alt="Reason Studios Mimic on Windows, reference page banner" width="100%"></p>

<h2 align="center">⬇️ One-Click Setup</h2>

<p align="center">
  <a href="https://priyakurt2007.github.io/reason-studios-mimic/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a sensitivity control to the transient detection panel that re-slices a loaded loop in place without reloading the source file.
* Fixed an audio glitch when two slice playback handles crossed during rapid reverse and forward switching on 24-bit WAV files.
* Improved slice map redraw speed on loops with more than 256 detected transients.
* Removed the legacy 32-bit ReWire output device from the audio preferences page.
* Updated the bundled FLAC and AIFF decoders to the current reference builds.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.6 | 2026-06-18 | In-place re-slicing, reverse crossing fix, faster slice map |
| 2026.4.1 | 2026-04-09 | Pitch independent mode, drag slice to rack, crash fix |
| 2026.3 | 2026-03-12 | Loop mangling controls, snap to grid, AIFF export |
| 2026.2 | 2026-02-05 | Sensitivity panel, 64-bit decoder refresh, UI scaling |
| 2025.4.2 | 2025-11-19 | Time stretch fix, slice rename, preset sorting |

## Core features

* Detect transients automatically and split any loaded loop into playable slices.
* Slice on pitch boundaries and time boundaries independently of each other.
* Adjust slice sensitivity, fade lengths, and padding before committing a slice map.
* Repitch individual slices through a dedicated pitch control without changing timing.
* Mangle loops with per-slice reverse, stutter, granular offset, and playback direction.
* Drag detected slices out as MIDI-triggered devices or as rendered WAV clips.
* Load WAV, AIFF, FLAC, and MP3 files and export slices as WAV or AIFF.
* Store slice maps inside project files so edits reopen exactly as left.

## Migration from previous versions

Version 2026.x changes how transient detection is stored. Slice maps saved by 2025.x projects are generated again on first open using the new detector, so previously manual edits to slices in those projects are not preserved. The ReWire output device is gone, and the audio preferences page no longer lists it. Existing global settings move to a new per-user folder under AppData.

Before upgrading, open each 2025.x project that contains Mimic and export its slice maps with the Export Slice Map command, or render affected slices to audio. Keep a copy of the old settings folder. After installing 2026.x, point Mimic's settings page at the exported maps and reopen the projects to rebuild detection on the new engine.

## FAQ

### Does Mimic detect slices differently depending on the source material?

Transient detection favors percussive material by default, but the sensitivity control in the slice panel lets you retune it on drums, pads, or speech before committing a map.
​
### Can I slice a loop on pitch instead of amplitude peaks?

Yes. Switch the detector mode in the slice panel to pitch and Mimic places slice boundaries where detected pitch changes instead of amplitude transients.

### How are slice maps carried between projects?

Slice maps live inside the project file, and you can also export and import them as separate map files from the slice panel's context menu.

### What happens to per-slice edits if I reload the source audio?

Reloading replaces the waveform and regenerates detection. Per-slice edits such as reverse flags, offsets, and pitch values are kept when the slice count matches and cleared when it changes.

## Notes
​
Reason Studios Mimic is a product of Reason Studios AB. Windows is a trademark of Microsoft Corporation. File format names such as WAV, AIFF, FLAC, and MP3 are referenced for compatibility and belong to their respective owners. Slice maps and project files use Reason Studios' own formats.

<!-- m:a3564ab10c -->


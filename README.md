# Alex Kuu Media Viewer

**A fast, stable media viewer for Windows: image viewer, video player and music
player in one native app. Free.**

- **Download:** [latest release](https://github.com/eXProfi/Alex-Kuu-Media-Viewer-Download/releases/latest)
  (Windows 10 and 11, 64-bit; no administrator rights needed)
- **Program page:** https://exprofi.github.io/Alex-Kuu-Media-Viewer-Download/

I built this program for myself, for everyday work with high-resolution graphics
and video, where stability and speed matter most. It is very stable, and because
it prepares and caches neighbouring files ahead of time it opens them almost
instantly. It keeps growing around what designers actually need in their daily
work, so ideas and bug reports are welcome in [Issues](../../issues).

![Media Explorer with a dense photo mosaic](images/screens/gallery.jpg)

| Image viewer | Video player | Music player |
|---|---|---|
| ![Full-resolution photo in the viewer](images/screens/image-viewer.jpg) | ![Video playback with transport controls](images/screens/video-player.jpg) | ![Music playback with the Northern lights visualizer](images/screens/music-player.jpg) |

## Why it is fast

- **Preloading.** While you look at one file, the neighbouring images, videos
  and audio tracks are decoded and prepared in the background. Moving to the
  next file usually takes no visible time.
- **Persistent thumbnail cache.** Thumbnails are stored in a local catalog. A
  folder you have opened before shows up immediately, even with thousands of
  files.
- **GPU rendering.** The interface and media are drawn through Direct3D 11.
  Very large images are displayed in tiles, so huge scans and renders stay
  responsive.
- **Bounded memory.** Decoding, caches and previews have explicit memory limits.
  A broken or oversized file is reported and skipped; it never takes the app
  down.

## Features

### Image viewer

- JPEG, PNG, WebP, TIFF, BMP, HEIC, AVIF, JPEG XL and SVG, plus animated GIF,
  APNG, animated WebP and AVIF sequences.
- Camera RAW files: NEF, NRW, CR2, CR3, CRW, ARW, DNG, RAF, ORF, RW2, PEF, SRW
  and other formats of the [dnglab](https://github.com/dnglab/dnglab) decoder.
- Media Explorer with a folder tree and several layouts: dense mosaic without
  gaps, tiles, tiles with info or table, icons, list and a details table with
  resizable columns.
- Folder cards show sample images from each folder; folders and files share
  one listing in every layout, and a toolbar button shows or hides the folders.
- Sort by name, date, size or a stable random order. Filter by name or by type
  (images, video, audio, text, archives), and view a folder recursively with
  all of its subfolders: files appear as each subfolder is read, so even a huge
  tree can be browsed at once.
- Fit to window, 1:1 pixels, smooth zoom and pan. Wheel and arrow-key navigation
  through the folder.
- Inspector with dimensions, colour depth, alpha channel, an RGB/luminance
  histogram and embedded EXIF, XMP and ICC metadata.
- Transparency shown on a checkerboard or on a canvas colour of your choice.
- Quick edits in the Viewer and in full screen: crop (**C**, drag a frame,
  **Enter**), rotate, mirror and resize. **Ctrl+S** saves the result as a new
  numbered file or over the original, and replacing the original can be undone.
  Moving to another file asks before an unsaved edit is lost.

### Video player

- MP4, MKV, WebM, MOV, AVI, M4V, MPEG, WMV, FLV, TS, M2TS, OGV, 3GP, VOB, MXF
  and more, through Windows Media Foundation, with FFmpeg for formats Windows
  cannot open.
- Video with transparency is shown over the checkerboard or canvas colour.
- Crop and resize video the same way as images: the result is re-encoded with
  its sound kept (MP4, MOV and MKV as H.264, WebM as VP9).
- Seek bar, volume, play orders (single file, folder in order, repeat, shuffle)
  and full screen with a blurred backdrop from the current frame.
- Video thumbnails can play silently in the grid, or start when you hover over
  them, with sound only for the clip under the pointer.

### Music player

- MP3, FLAC, WAV, OGG, Opus, M4A/AAC and WMA, played through WASAPI.
- Waveform seek bar, play orders for whole folders, and listening presets
  (Uncoloured, Gentle softening, Soft, Warm, More detail, Soft detail) for quick
  A/B comparison.
- Real-time visualizers: spectrum, radial spectrum, waves over water, two
  northern-lights scenes, a HUD with adjustable bokeh optics and a Christmas tree
  HUD. Each can also serve as a blurred backdrop for the whole window.

### Files and conversion

- Rename, copy, move and create folders with explicit conflict handling.
  Nothing is overwritten without confirmation.
- Copy, cut and paste files with **Ctrl+C**, **Ctrl+X** and **Ctrl+V** through
  the Windows clipboard, so files move between the viewer and Explorer. Each
  action asks for confirmation; the confirmations can be turned off in Settings.
- **Delete** moves the selected files to the Recycle Bin, **Shift+Delete**
  deletes them permanently. Both ask for confirmation: **Enter** confirms,
  **Esc** cancels.
- Conversion queue to JPEG, PNG, WebP (lossless), AVIF, GIF, APNG, PNG
  sequences, MP4 (H.264) and WebM (VP9/VP8), with control over quality,
  transparency and animation. Results are written next to the originals; the
  originals are never modified.

### Interface

- Frosted-glass interface that takes its colours from the current media, with a
  panel to tune refraction, blur and highlights. It can be turned off.
- Resizable panels, workspace layout presets, customizable keyboard shortcuts and
  a reduced-motion mode.
- The playback controls stand above the Preview and Properties tabs of the left
  panel and stay there in both, for music, video, photos and GIFs: a file keeps
  playing, and can be paused, rewound or skipped, while you read its properties.
- Nine interface languages: English, Русский, Українська, Deutsch, Français,
  Español, Português (Brasil), 日本語 and 한국어. The seven newer translations were
  machine-assisted, so corrections from native speakers are especially welcome.

![The interface in Japanese](images/screens/localized-japanese.jpg)

### Automation for AI agents

A built-in [MCP](https://modelcontextprotocol.io) server lets AI assistants and
scripts control the same running application: open folders, select files,
switch modes, convert, capture the window and read the full UI state. It uses
the same state as the visible window; there is no separate hidden copy.

## Installing and updating

- Run `Alex-Kuu-Media-Viewer-Modular-<version>-x64-Setup.exe` from the
  [latest release](https://github.com/eXProfi/Alex-Kuu-Media-Viewer-Download/releases/latest).
  It installs for the current user and shows the license agreement first.
- FFmpeg, needed for video, part of the audio formats and conversions, is
  downloaded during installation or by the program itself (see below).
- The program checks this page for new versions. From version 0.3.1 an
  installed copy updates itself with one click on **Update**: it downloads the
  new installer from this page, checks that it is the published file, runs it
  and opens again. Your settings stay.
- Settings, the thumbnail cache, the conversion queue and temporary files are
  kept in the `data` folder next to the program, on the drive you installed it
  to. Versions up to 0.3.3 kept them in
  `%LOCALAPPDATA%\AlexKuu\MediaViewerModular`: the first start of a newer version
  brings the settings and the conversion queue over and removes that folder.
  Uninstalling the program leaves `data` in place.

## About this repository

This repository holds the program page, the installers and the source of the
program's open-source part. The program itself is free to use; its code is
closed (see [License](#license)).

## Open-source parts

- **Alex Kuu RAW Helper** ([raw-helper](raw-helper)) reads camera RAW files
  for the viewer with [rawler](https://crates.io/crates/rawler), the decoder of
  [dnglab](https://github.com/dnglab/dnglab). It is a separate program that
  the viewer starts like any other tool, licensed under the GNU LGPL 2.1. Its
  folder here is its complete source, and every release carries
  `Alex-Kuu-RAW-Helper-<version>-source.zip` with the source of that release
  and the exact rawler package it was built with. The helper's
  [README](raw-helper/README.md) explains how to build it and how to use a
  modified helper or rawler with the viewer.
- **FFmpeg** is not part of the download. During installation, Setup offers to
  download the FFmpeg "essentials" build from
  [gyan.dev](https://www.gyan.dev/ffmpeg/builds/), the Windows build site named
  on [ffmpeg.org](https://ffmpeg.org/download.html). When FFmpeg is still
  missing (a portable copy, a skipped or failed download), the program
  downloads the same build itself when it starts. Either way the file is
  checked to be the expected one and placed in the `ffmpeg` folder of the
  program.
  FFmpeg is licensed under the GNU GPL 3 by its authors; its license and build
  notes are installed beside it.

## License

Alex Kuu Media Viewer is free, closed-source software. From version 0.3.2 it
comes with a freeware license agreement (English and Russian), which Setup
shows before installing and installs as `LICENSE` beside the program: free use
on any number of devices, for personal and commercial purposes; the unchanged
installer may be shared free of charge. Versions up to 0.3.1 were released
under the GNU GPL 3, and copies of those versions keep that license.

The open-source parts above keep their own licenses: the
[raw-helper](raw-helper) folder is under the GNU LGPL 2.1.

## Copyright

© Alex Kuu 2026 · © Oleksii Akhrimenko 2026 · Contact: https://github.com/eXProfi

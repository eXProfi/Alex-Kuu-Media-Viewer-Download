# Alex Kuu Media Viewer

A fast photo, video and music viewer for Windows: camera RAW files, video with
transparency, clean sound, and neighbouring files prepared ahead of time.

- **Program page:** https://exprofi.github.io/Alex-Kuu-Media-Viewer-Download/
- **Download:** [latest release](https://github.com/eXProfi/Alex-Kuu-Media-Viewer-Download/releases/latest)
  (Windows 10 and 11, 64-bit)

This repository holds the program page, the installers and the source of the
program's open-source part. The program itself is free to use; its code is
closed (see [License](#license)). The program checks the latest release here and
tells you when a newer version is out. From version 0.3.1 an installed copy
updates itself with one click: it downloads the new installer from this page,
checks that it is the published file and runs it.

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

# Alex Kuu RAW Helper

A small command-line program that reads camera RAW files (NEF, CR2, CR3, ARW,
DNG, RAF, ORF, RW2, PEF and more) with [rawler](https://crates.io/crates/rawler),
the decoder of [dnglab](https://github.com/dnglab/dnglab). Alex Kuu Media Viewer
starts it as a separate process and talks to it over its standard input and
output, the same way it runs `ffmpeg.exe`.

This folder is the complete source of the helper. It holds only the
connection between the viewer and rawler; no code of the viewer itself is
here, and rawler is not linked into the viewer.

## License

The helper is licensed under the **GNU Lesser General Public License, version
2.1** (see [LICENSE](LICENSE)), like rawler. It comes with no warranty.

- © Alex Kuu 2026
- © Oleksii Akhrimenko 2026
- Contact: https://github.com/eXProfi

Each release of the viewer has a source archive beside its download,
`Alex-Kuu-RAW-Helper-<version>-source.zip`. It holds this folder as it was
built for that release, and in `third-party/` the exact crates.io package of
rawler (its SHA-256 equals the checksum in `Cargo.lock`).

## Building

Rust 1.99 or newer:

```
cargo build --release --locked
```

The program is `target/release/alex-kuu-raw-helper` (`.exe` on Windows). The
Windows release is built with the static C runtime, so it needs no Visual C++
Redistributable:

```
set RUSTFLAGS=-Ctarget-feature=+crt-static
cargo build --release --locked --target x86_64-pc-windows-msvc
```

## Using a modified helper or a modified rawler

You may change the helper or rawler and use your build with the viewer:

1. To change rawler, put its source in a folder and add to `Cargo.toml`:

   ```toml
   [patch.crates-io]
   rawler = { path = "../rawler" }
   ```

2. Build as above.
3. Replace `alex-kuu-raw-helper.exe` in the viewer's program folder with your
   build, or start the viewer with the environment variable `AKMV_RAW_HELPER`
   set to the full path of your build.

The viewer works with any helper that speaks the protocol below.

## Protocol (version 1)

Every message starts with one line of JSON. On start the helper writes:

```json
{"helper":"alex-kuu-raw-helper","version":"0.3.2","protocol":1}
```

Requests, one at a time:

| Request | Answer |
|---|---|
| `{"op":"open","path":"…"}` | Reads that RAW file and replaces the file opened before. `{"ok":true,"info":{…}}`: camera, orientation, sensor size, picture area, EXIF values and the positions of embedded JPEG pictures. |
| `{"op":"open","bytes":N}` followed by N bytes | The same, for a file sent through the pipe. A path is faster. |
| `{"op":"thumbnail"}`, `{"op":"preview"}`, `{"op":"develop"}` | A picture of the open file: the camera's thumbnail, its preview, or the sensor data developed by rawler. `{"ok":true,"image":{"width":W,"height":H,"color":C,"bytes":N}}` followed by N bytes of pixels (rows top to bottom, samples in native byte order), or `{"ok":true,"image":null}` when the file has no such picture. `C` is one of `l8`, `la8`, `rgb8`, `rgba8`, `l16`, `la16`, `rgb16`, `rgba16`, `rgb32f`, `rgba32f`. |
| `{"op":"close"}` | Forgets the open file. `{"ok":true}` |

A request that fails answers `{"ok":false,"kind":K,"error":"…"}`, where `K` is
`unsupported`, `corrupt` or `limit`. The helper ends when its input ends or
when it receives a request it cannot read.

The helper only reads files; it never writes any. Files larger than 2 GiB are
refused.

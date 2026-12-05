// © Alex Kuu 2026
// © Oleksii Akhrimenko 2026
//
// Alex Kuu RAW Helper is free software: you can redistribute it and/or modify
// it under the terms of the GNU Lesser General Public License version 2.1 as
// published by the Free Software Foundation. It comes WITHOUT ANY WARRANTY;
// see the LICENSE file.
//
//! Alex Kuu RAW Helper reads camera RAW files with rawler (dnglab) for Alex
//! Kuu Media Viewer. It is a separate program: the viewer starts it and talks
//! to it over its standard input and output, one request at a time.
//!
//! The viewer names one RAW file (or sends its bytes); the helper answers what
//! rawler finds in it (camera, orientation, sensor size, picture area, EXIF
//! values, embedded JPEG positions) and, on request, the pictures rawler
//! makes: the camera's thumbnail, its preview, or the sensor data developed.
//! The helper only reads files; it never writes any.
//!
//! Protocol (version 1). Every message starts with one line of JSON.
//!
//! On start the helper writes `{"helper":"alex-kuu-raw-helper","version":"…","protocol":1}`.
//!
//! Requests:
//! - `{"op":"open","path":"…"}` reads that RAW file, or `{"op":"open","bytes":N}`
//!   followed by N bytes of one. Replaces the file opened before. Answer:
//!   `{"ok":true,"info":{…}}` (see [`Info`]). A path is faster: a pipe moves
//!   bytes at about half a gigabyte per second, the file cache much faster.
//! - `{"op":"thumbnail"}`, `{"op":"preview"}`, `{"op":"develop"}` for the open
//!   file. Answer: `{"ok":true,"image":{"width":W,"height":H,"color":C,"bytes":N}}`
//!   followed by N bytes of pixels, rows top to bottom, samples in native byte
//!   order; or `{"ok":true,"image":null}` when the file has no such picture.
//!   `C` is one of l8, la8, rgb8, rgba8, l16, la16, rgb16, rgba16, rgb32f, rgba32f.
//! - `{"op":"close"}` forgets the open file. Answer: `{"ok":true}`.
//!
//! A failed request answers `{"ok":false,"kind":K,"error":"…"}` with `K` one of
//! unsupported, corrupt, limit. The helper exits when its input ends or on a
//! request it cannot read; the viewer then starts a new one.
use image::{ColorType, DynamicImage};
use rawler::decoders::{Decoder, RawDecodeParams};
use rawler::formats::tiff::reader::TiffReader;
use rawler::formats::tiff::{GenericTiffReader, IFD};
use rawler::imgop::develop::RawDevelop;
use rawler::rawsource::RawSource;
use rawler::tags::{ExifTag, TiffCommonTag};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::io::{self, BufRead, BufWriter, Read, Write};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

const PROTOCOL: u32 = 1;
/// The largest RAW file accepted. Medium-format 150 MP files are about 300 MB.
const MAX_FILE_BYTES: u64 = 2 << 30;
/// A request line holds at most one path; Windows paths reach 32 767 characters.
const MAX_REQUEST_LINE: u64 = 256 * 1024;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
enum Request {
    Open {
        #[serde(default)]
        path: Option<String>,
        #[serde(default)]
        bytes: Option<u64>,
    },
    Thumbnail,
    Preview,
    Develop,
    Close,
}

/// What rawler finds in a file.
#[derive(Serialize, Default)]
struct Info {
    /// rawler recognised the camera: its sensor data can be developed.
    decoder: bool,
    /// Why rawler did not recognise the file.
    refused: Option<String>,
    make: String,
    model: String,
    /// EXIF orientation, 1–8.
    orientation: Option<u16>,
    /// Width and height of the sensor data.
    sensor: Option<[u32; 2]>,
    /// The camera's picture area on the sensor: left, top, width, height.
    picture_area: Option<[u32; 4]>,
    /// Offset and length of every JPEG a TIFF image directory points to.
    tiff_jpegs: Vec<[u64; 2]>,
    exif: Option<Exif>,
}

/// EXIF values as stored; rationals as [numerator, denominator].
#[derive(Serialize)]
struct Exif {
    /// Lens make and model from rawler's lens database.
    lens: Option<[String; 2]>,
    lens_model: Option<String>,
    date_time_original: Option<String>,
    exposure_time: Option<[u32; 2]>,
    fnumber: Option<[u32; 2]>,
    iso: Option<u32>,
    exposure_bias: Option<[i32; 2]>,
    focal_length: Option<[u32; 2]>,
    artist: Option<String>,
    copyright: Option<String>,
    serial_number: Option<String>,
}

struct Failure {
    kind: &'static str,
    message: String,
}

fn failure(kind: &'static str, message: impl Into<String>) -> Failure {
    Failure {
        kind,
        message: message.into(),
    }
}

/// Run one call into rawler; a panic in it becomes an error message. The
/// files are untrusted, so a broken one must never end the helper.
fn contained<T, E: std::fmt::Display>(
    what: &str,
    work: impl FnOnce() -> Result<T, E>,
) -> Result<T, String> {
    match catch_unwind(AssertUnwindSafe(work)) {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(error)) => Err(error.to_string()),
        Err(_) => Err(format!("the RAW decoder stopped while reading the {what}")),
    }
}

struct Opened {
    source: RawSource,
    decoder: Option<Box<dyn Decoder>>,
}

fn open(bytes: Vec<u8>) -> (Opened, Info) {
    let source = RawSource::new_from_shared_vec(Arc::new(bytes));
    let params = RawDecodeParams::default();
    let (decoder, refused) = match contained("file header", || rawler::get_decoder(&source)) {
        Ok(decoder) => (Some(decoder), None),
        Err(error) => (None, Some(error)),
    };
    let metadata = decoder.as_ref().and_then(|decoder| {
        contained("metadata", || decoder.raw_metadata(&source, &params)).ok()
    });
    // A dummy decode reads the sensor size and picture area without
    // unpacking the data.
    let dummy = decoder.as_ref().and_then(|decoder| {
        contained("sensor size", || decoder.raw_image(&source, &params, true)).ok()
    });
    let sensor = dummy
        .as_ref()
        .map(|raw| [raw.width as u32, raw.height as u32])
        .filter(|[width, height]| *width > 0 && *height > 0);
    let picture_area = dummy.as_ref().and_then(|raw| {
        let area = raw.crop_area.or(raw.active_area)?;
        let rect = [area.p.x, area.p.y, area.d.w, area.d.h].map(|value| value as u32);
        let [x, y, w, h] = rect.map(u64::from);
        (w > 0 && h > 0 && x + w <= raw.width as u64 && y + h <= raw.height as u64)
            .then_some(rect)
    });
    let tiff = contained("TIFF header", || {
        GenericTiffReader::new_with_buffer(source.buf(), 0, 0, None)
    })
    .ok();
    let tag_text = |tag: TiffCommonTag| {
        tiff.as_ref()
            .and_then(|tiff| tiff.get_entry(tag))
            .and_then(|entry| entry.value.as_string().map(|text| text.trim().to_owned()))
            .unwrap_or_default()
    };
    let len = source.buf().len() as u64;
    let tiff_jpegs = tiff
        .as_ref()
        .and_then(|tiff| {
            contained("TIFF directories", || {
                Ok::<_, String>(
                    tiff.find_ifds_with_filter(|_| true)
                        .into_iter()
                        .filter_map(jpeg_stream)
                        .filter(|[offset, length]| {
                            offset.checked_add(*length).is_some_and(|end| end <= len)
                        })
                        .collect::<Vec<_>>(),
                )
            })
            .ok()
        })
        .unwrap_or_default();
    let mut info = Info {
        decoder: decoder.is_some(),
        refused,
        sensor,
        picture_area,
        tiff_jpegs,
        ..Info::default()
    };
    match &metadata {
        Some(metadata) => {
            let exif = &metadata.exif;
            info.make = metadata.make.clone();
            info.model = metadata.model.clone();
            info.orientation = exif.orientation;
            info.exif = Some(Exif {
                lens: metadata
                    .lens
                    .as_ref()
                    .map(|lens| [lens.lens_make.clone(), lens.lens_model.clone()]),
                lens_model: exif.lens_model.clone(),
                date_time_original: exif.date_time_original.clone(),
                exposure_time: exif.exposure_time.map(|v| [v.n, v.d]),
                fnumber: exif.fnumber.map(|v| [v.n, v.d]),
                iso: exif
                    .iso_speed_ratings
                    .map(u32::from)
                    .or(exif.iso_speed)
                    .or(exif.recommended_exposure_index),
                exposure_bias: exif.exposure_bias.map(|v| [v.n, v.d]),
                focal_length: exif.focal_length.map(|v| [v.n, v.d]),
                artist: exif.artist.clone(),
                copyright: exif.copyright.clone(),
                serial_number: exif.serial_number.clone(),
            });
        }
        // A camera rawler does not know: what its TIFF directory says.
        None => {
            info.make = tag_text(TiffCommonTag::Make);
            info.model = tag_text(TiffCommonTag::Model);
            info.orientation = tiff
                .as_ref()
                .and_then(|tiff| tiff.get_entry(TiffCommonTag::Orientation))
                .map(|entry| entry.force_u16(0));
        }
    }
    (Opened { source, decoder }, info)
}

/// Offset and length of the JPEG stream an image directory points to.
fn jpeg_stream(ifd: &IFD) -> Option<[u64; 2]> {
    let offset = ifd.get_entry(ExifTag::JPEGInterchangeFormat)?.force_usize(0);
    let length = ifd
        .get_entry(ExifTag::JPEGInterchangeFormatLength)?
        .force_usize(0);
    (length > 2).then_some([offset as u64, length as u64])
}

fn picture(opened: &Opened, op: &Request) -> Result<Option<DynamicImage>, Failure> {
    let params = RawDecodeParams::default();
    let Some(decoder) = opened.decoder.as_ref() else {
        return match op {
            Request::Develop => Err(failure("unsupported", "the camera is not supported")),
            _ => Ok(None),
        };
    };
    match op {
        Request::Thumbnail => Ok(contained("thumbnail", || {
            decoder.thumbnail_image(&opened.source, &params)
        })
        .ok()
        .flatten()),
        Request::Preview => Ok(contained("preview", || {
            decoder.preview_image(&opened.source, &params)
        })
        .ok()
        .flatten()),
        Request::Develop => {
            let raw = contained("sensor data", || {
                decoder.raw_image(&opened.source, &params, false)
            })
            .map_err(|error| failure("unsupported", error))?;
            let developed = contained("development", || {
                RawDevelop::default().develop_intermediate(&raw)
            })
            .map_err(|error| failure("corrupt", error))?;
            drop(raw);
            let image = catch_unwind(AssertUnwindSafe(|| developed.to_dynamic_image()))
                .ok()
                .flatten()
                .ok_or_else(|| failure("corrupt", "the developed picture has an invalid size"))?;
            Ok(Some(image))
        }
        Request::Open { .. } | Request::Close => Ok(None),
    }
}

/// The colour name and the image in one of the layouts the protocol names.
fn layout(image: DynamicImage) -> (&'static str, DynamicImage) {
    let name = match image.color() {
        ColorType::L8 => "l8",
        ColorType::La8 => "la8",
        ColorType::Rgb8 => "rgb8",
        ColorType::Rgba8 => "rgba8",
        ColorType::L16 => "l16",
        ColorType::La16 => "la16",
        ColorType::Rgb16 => "rgb16",
        ColorType::Rgba16 => "rgba16",
        ColorType::Rgb32F => "rgb32f",
        ColorType::Rgba32F => "rgba32f",
        _ => return ("rgba16", DynamicImage::ImageRgba16(image.to_rgba16())),
    };
    (name, image)
}

fn answer(out: &mut impl Write, value: serde_json::Value) -> io::Result<()> {
    serde_json::to_writer(&mut *out, &value)?;
    out.write_all(b"\n")
}

fn answer_failure(out: &mut impl Write, failure: Failure) -> io::Result<()> {
    answer(
        out,
        json!({"ok": false, "kind": failure.kind, "error": failure.message}),
    )
}

fn answer_image(out: &mut impl Write, image: Option<DynamicImage>) -> io::Result<()> {
    let Some(image) = image else {
        return answer(out, json!({"ok": true, "image": null}));
    };
    let (color, image) = layout(image);
    let bytes = image.as_bytes();
    answer(
        out,
        json!({"ok": true, "image": {"width": image.width(), "height": image.height(),
            "color": color, "bytes": bytes.len()}}),
    )?;
    out.write_all(bytes)
}

/// Read the RAW file an `open` request names. The file is opened for reading
/// only, shared, and closed at once: the viewer may rename or delete it.
fn read_path(path: &str) -> Result<Vec<u8>, Failure> {
    let unreadable = |error: io::Error| failure("corrupt", format!("the RAW file cannot be read: {error}"));
    let file = std::fs::File::open(path).map_err(unreadable)?;
    let length = file.metadata().map_err(unreadable)?.len();
    if length > MAX_FILE_BYTES {
        return Err(failure("limit", format!("the RAW file is larger than {} GiB", MAX_FILE_BYTES >> 30)));
    }
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(length as usize)
        .map_err(|_| failure("limit", "not enough memory for the RAW file"))?;
    file.take(MAX_FILE_BYTES + 1).read_to_end(&mut bytes).map_err(unreadable)?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err(failure("limit", "the RAW file grew while it was read"));
    }
    Ok(bytes)
}
/// Read the RAW file that follows an `open` request. Memory the system
/// cannot give is an error answer, not an abort; the bytes are still read so
/// the next request starts where the viewer expects it.
fn read_file(input: &mut impl Read, length: u64) -> io::Result<Result<Vec<u8>, Failure>> {
    let mut bytes = Vec::new();
    if bytes.try_reserve_exact(length as usize).is_err() {
        io::copy(&mut input.by_ref().take(length), &mut io::sink())?;
        return Ok(Err(failure("limit", "not enough memory for the RAW file")));
    }
    input.by_ref().take(length).read_to_end(&mut bytes)?;
    if bytes.len() as u64 != length {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    Ok(Ok(bytes))
}

fn serve(input: &mut impl BufRead, out: &mut impl Write) -> io::Result<()> {
    answer(
        out,
        json!({"helper": env!("CARGO_PKG_NAME"), "version": env!("CARGO_PKG_VERSION"),
            "protocol": PROTOCOL}),
    )?;
    out.flush()?;
    let mut opened: Option<Opened> = None;
    let mut line = Vec::new();
    loop {
        line.clear();
        if input
            .by_ref()
            .take(MAX_REQUEST_LINE)
            .read_until(b'\n', &mut line)?
            == 0
        {
            return Ok(());
        }
        let request: Request = serde_json::from_slice(&line)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        match &request {
            Request::Open { path, bytes } => {
                // Free the previous file before reading the next one.
                opened = None;
                let read = match (path, bytes) {
                    (Some(path), None) => read_path(path),
                    (None, Some(bytes)) if *bytes <= MAX_FILE_BYTES => read_file(input, *bytes)?,
                    // The viewer never sends this; the stream cannot be trusted.
                    _ => return Err(io::ErrorKind::InvalidData.into()),
                };
                match read {
                    Ok(bytes) => {
                        let (file, info) = open(bytes);
                        opened = Some(file);
                        answer(out, json!({"ok": true, "info": info}))?;
                    }
                    Err(failure) => answer_failure(out, failure)?,
                }
            }
            Request::Close => {
                opened = None;
                answer(out, json!({"ok": true}))?;
            }
            op => match opened.as_ref() {
                None => answer_failure(out, failure("corrupt", "no RAW file is open"))?,
                Some(file) => match picture(file, op) {
                    Ok(image) => answer_image(out, image)?,
                    Err(failure) => answer_failure(out, failure)?,
                },
            },
        }
        out.flush()?;
    }
}

fn main() {
    // Panics inside rawler are contained and answered as errors; keep their
    // messages off the console.
    std::panic::set_hook(Box::new(|_| {}));
    // rawler reads its camera database on first use, about 0.2 s. Start that
    // now, beside the first request, so a helper started ahead is ready.
    std::thread::spawn(|| {
        let _ = catch_unwind(rawler::force_initialization);
    });
    let mut input = io::stdin().lock();
    let mut out = BufWriter::with_capacity(1 << 20, io::stdout().lock());
    if serve(&mut input, &mut out).is_err() {
        std::process::exit(2);
    }
}

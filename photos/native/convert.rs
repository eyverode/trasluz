//! From one kind of file to another, next to the original, which is never touched. Pictures are written here and
//! the rest by ffmpeg, which copies what already fits in the new file instead of packing it again.
use super::{
    file,
    formats::{Format, Kind, PICTURES},
    Result,
};
use image::ImageFormat;
use serde_json::Value as V;
use std::{
    fs::{self, OpenOptions},
    io::{BufRead, BufReader, ErrorKind, Read},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        Mutex,
    },
};

/// How much of all is done, from 0 to 1, and the file it is at.
pub type Progress<'a> = &'a (dyn Fn(f64, &Path) + Sync);

pub fn picture_format(name: &str) -> Option<(ImageFormat, &'static Format)> {
    let format = PICTURES
        .iter()
        .find(|f| f.name.eq_ignore_ascii_case(name))?;
    Some((ImageFormat::from_extension(format.ends[0])?, format))
}

fn has_end(path: &Path, format: &Format) -> bool {
    let end = path.extension().and_then(|e| e.to_str());
    end.is_some_and(|end| format.ends.iter().any(|e| end.eq_ignore_ascii_case(e)))
}

/// Takes the first free name next to the original: "a.jpg", "a (2).jpg"…
pub fn reserve(from: &Path, end: &str) -> Result<PathBuf> {
    let stem = from.file_stem().unwrap_or_default();
    for n in 1.. {
        let mut name = stem.to_owned(); // it may not be text
        if n > 1 {
            name.push(format!(" ({n})"));
        }
        name.push(format!(".{end}"));
        let path = from.with_file_name(name);
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(_) => return Ok(path),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e.into()),
        }
    }
    unreachable!()
}

/// Puts the finished file in a free name. What was half done never has that name.
fn finish(new: &Path, from: &Path, end: &str) -> Result<PathBuf> {
    let to = reserve(from, end)?;
    if let Err(e) = fs::rename(new, &to) {
        let _ = fs::remove_file(&to);
        return Err(e.into());
    }
    Ok(to)
}

fn picture(from: &Path, format: &Format) -> Result<PathBuf> {
    let (kind, _) = picture_format(format.name).ok_or("Unknown format.")?;
    let mut loaded = file::load(&fs::read(from)?)?;
    if !file::holds_clear(kind) {
        loaded.picture.over_white();
    }
    let data = file::encode(&loaded.picture, kind, &loaded)?;
    let new = hidden(from);
    let done = fs::write(&new, &data).map_err(Into::into);
    let done = done.and_then(|()| finish(&new, from, format.ends[0]));
    if done.is_err() {
        let _ = fs::remove_file(&new);
    }
    done
}

fn hidden(from: &Path) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    from.with_file_name(format!(".macos27-{}-{n}.new", std::process::id()))
}

/// What is inside, as ffprobe tells it.
struct Inside {
    seconds: f64,
    streams: Vec<V>,
}

impl Inside {
    fn of(path: &Path) -> Result<Self> {
        let out = Command::new("ffprobe")
            .args([
                "-v",
                "error",
                "-show_streams",
                "-show_format",
                "-of",
                "json",
            ])
            .arg("-i")
            .arg(input(path))
            .output()
            .map_err(missing)?;
        let all: V = serde_json::from_slice(&out.stdout).unwrap_or_default();
        let streams = all["streams"].as_array().cloned().unwrap_or_default();
        if !out.status.success() || streams.is_empty() {
            return Err(last_line(&String::from_utf8_lossy(&out.stderr)).into());
        }
        let seconds = all["format"]["duration"].as_str().unwrap_or("0");
        Ok(Self {
            seconds: seconds.parse().unwrap_or(0.),
            streams,
        })
    }
    /// The codec of the first stream of a kind. The cover of a song is not a video.
    fn codec(&self, kind: &str) -> Option<&str> {
        let cover = |s: &V| s["disposition"]["attached_pic"] == 1;
        let found = |s: &&V| s["codec_type"] == kind && !cover(s);
        self.streams.iter().find(found)?["codec_name"].as_str()
    }
    fn covered(&self) -> bool {
        let cover = |s: &V| s["disposition"]["attached_pic"] == 1;
        self.streams.iter().any(cover)
    }
    fn deep(&self) -> bool {
        let bits = |s: &V| s["bits_per_raw_sample"].as_str()?.parse::<u32>().ok();
        let sound = |s: &&V| s["codec_type"] == "audio";
        let first = self.streams.iter().find(sound);
        first.and_then(bits).is_some_and(|bits| bits > 16)
    }
    /// Subtitles that are text, by their place in the file. The others are pictures, which only MKV holds.
    fn subtitles(&self, pictures: bool) -> Vec<String> {
        let text = ["subrip", "ass", "ssa", "webvtt", "mov_text"];
        let wanted = |s: &&V| {
            let codec = s["codec_name"].as_str().unwrap_or_default();
            s["codec_type"] == "subtitle" && (pictures || text.contains(&codec))
        };
        let all = self.streams.iter().filter(wanted);
        all.map(|s| format!("0:{}", s["index"])).collect()
    }
}

/// A name that starts with "-" or looks like an address is still a file.
fn input(path: &Path) -> std::ffi::OsString {
    let mut name = std::ffi::OsString::from("file:");
    name.push(path);
    name
}

fn missing(e: std::io::Error) -> Box<dyn std::error::Error + Send + Sync> {
    if e.kind() == ErrorKind::NotFound {
        "no-ffmpeg".into()
    } else {
        e.into()
    }
}

/// The reason, without the name of the file, which is said apart.
fn last_line(said: &str) -> String {
    let line = said.lines().rev().find(|l| !l.trim().is_empty());
    let line = line.unwrap_or("This file could not be read.").trim();
    let named = line.starts_with("file:");
    let why = line.rsplit_once(": ").filter(|_| named);
    why.map_or(line, |w| w.1).into()
}

/// How ffmpeg makes it. With `copy`, what fits goes as it is: it takes seconds, whatever it lasts, and loses nothing.
fn recipe(kind: Kind, name: &str, inside: &Inside, copy: bool) -> Result<Vec<String>> {
    let mut a: Vec<String> = vec![];
    let mut add = |all: &[&str]| a.extend(all.iter().map(|s| s.to_string()));
    let sound = inside.codec("audio");
    let is = |codec: Option<&str>, fits: &[&str]| copy && codec.is_some_and(|c| fits.contains(&c));
    let sounds = |fits: &[&str]| {
        let mut all = inside.streams.iter().filter(|s| s["codec_type"] == "audio");
        copy && all.all(|s| fits.iter().any(|c| s["codec_name"] == *c))
    };
    match name {
        "MP4" | "MOV" | "MKV" | "WebM" => {
            let video = inside.codec("video").ok_or("no-video")?;
            add(&["-map", "0:V:0", "-map", "0:a?"]);
            let words = inside.subtitles(name == "MKV" && copy);
            words.iter().for_each(|s| add(&["-map", s]));
            let h264 = [
                "-c:v",
                "libx264",
                "-preset",
                "veryfast",
                "-crf",
                "18",
                "-pix_fmt",
                "yuv420p",
                "-vf",
                "scale=trunc(iw/2)*2:trunc(ih/2)*2",
            ];
            match name {
                "MKV" if copy => {
                    add(&["-c", "copy"]);
                    if inside.codec("subtitle") == Some("mov_text") {
                        add(&["-c:s", "srt"]);
                    }
                }
                "WebM" => {
                    if is(Some(video), &["vp8", "vp9", "av1"]) {
                        add(&["-c:v", "copy"]);
                    } else {
                        add(&[
                            "-c:v",
                            "libvpx-vp9",
                            "-crf",
                            "30",
                            "-b:v",
                            "0",
                            "-deadline",
                            "realtime",
                        ]);
                        add(&["-cpu-used", "8", "-row-mt", "1", "-pix_fmt", "yuv420p"]);
                    }
                    if sounds(&["opus", "vorbis"]) {
                        add(&["-c:a", "copy"]);
                    } else {
                        // libopus refuses the "side" order of 5.1 that most films have.
                        add(&["-c:a", "libopus", "-b:a", "160k", "-ac", "2"]);
                    }
                    add(&["-c:s", "webvtt"]);
                }
                _ => {
                    let fits = is(Some(video), &["h264", "hevc", "mpeg4"]);
                    if fits || (name == "MP4" && is(Some(video), &["av1"])) {
                        add(&["-c:v", "copy"]);
                        if video == "hevc" {
                            add(&["-tag:v", "hvc1"]); // the one that Apple reads
                        }
                    } else {
                        add(&h264);
                    }
                    if sounds(&["aac", "mp3", "alac", "ac3"]) {
                        add(&["-c:a", "copy"]);
                    } else {
                        add(&["-c:a", "aac", "-b:a", "256k"]);
                    }
                    if name == "MKV" {
                        add(&["-c:s", "srt"]);
                    } else {
                        add(&["-c:s", "mov_text", "-movflags", "+faststart"]);
                    }
                }
            }
        }
        _ => {
            sound.ok_or("no-sound")?;
            add(&["-map", "0:a:0"]);
            if kind == Kind::Audio && inside.covered() && ["MP3", "M4A", "FLAC"].contains(&name) {
                add(&[
                    "-map",
                    "0:v:0",
                    "-c:v",
                    "copy",
                    "-disposition:v:0",
                    "attached_pic",
                ]);
            }
            match name {
                "MP3" if is(sound, &["mp3"]) => add(&["-c:a", "copy"]),
                "MP3" => add(&["-c:a", "libmp3lame", "-q:a", "0"]),
                "M4A" if is(sound, &["aac", "alac"]) => add(&["-c:a", "copy"]),
                "M4A" => add(&["-c:a", "aac", "-b:a", "256k"]),
                "WAV" if inside.deep() => add(&["-c:a", "pcm_s24le"]),
                "WAV" => add(&["-c:a", "pcm_s16le"]),
                "FLAC" => add(&["-c:a", "flac"]),
                "OGG" if is(sound, &["opus", "vorbis", "flac"]) => add(&["-c:a", "copy"]),
                "OGG" => add(&["-c:a", "libopus", "-b:a", "192k", "-ac", "2"]),
                _ => return Err("Unknown format.".into()),
            }
        }
    }
    let muxer = match name {
        "MKV" => "matroska".into(),
        "M4A" => "ipod".into(),
        _ => name.to_lowercase(),
    };
    add(&["-f", &muxer]);
    Ok(a)
}

fn media(
    from: &Path,
    kind: Kind,
    format: &Format,
    progress: &dyn Fn(f64),
    cancel: &AtomicBool,
) -> Result<PathBuf> {
    let inside = Inside::of(from)?;
    let quick = recipe(kind, format.name, &inside, true)?;
    let whole = recipe(kind, format.name, &inside, false)?;
    let new = hidden(from);
    let make = |recipe: &[String]| -> Result<PathBuf> {
        let mut child = Command::new("ffmpeg")
            .args(["-nostdin", "-hide_banner", "-v", "error", "-y"])
            .args(["-progress", "pipe:1", "-stats_period", "0.2", "-i"])
            .arg(input(from))
            .args(recipe)
            .arg(input(&new))
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(missing)?;
        // Read apart: a damaged file has a lot to say, and ffmpeg would wait for somebody to hear it.
        let mut errors = child.stderr.take().ok_or("ffmpeg does not answer.")?;
        let errors = std::thread::spawn(move || {
            let mut said = vec![];
            let _ = errors.read_to_end(&mut said);
            last_line(&String::from_utf8_lossy(&said))
        });
        let said = child.stdout.take().ok_or("ffmpeg does not answer.")?;
        for line in BufReader::new(said).lines().map_while(|l| l.ok()) {
            if cancel.load(Ordering::Relaxed) {
                let _ = child.kill();
                break;
            }
            let time = line.strip_prefix("out_time_us=");
            if let Some(time) = time.and_then(|t| t.parse::<f64>().ok()) {
                if inside.seconds > 0. {
                    progress((time / 1e6 / inside.seconds).clamp(0., 1.));
                }
            }
        }
        let good = child.wait()?.success();
        let why = errors.join().unwrap_or_default();
        if cancel.load(Ordering::Relaxed) {
            return Err("cancelled".into());
        }
        if !good {
            return Err(why.into());
        }
        finish(&new, from, format.ends[0])
    };
    let mut done = make(&quick);
    // Old AVI files, for one, do not say when each image goes, and cannot be copied.
    if done.is_err() && quick != whole && !cancel.load(Ordering::Relaxed) {
        done = make(&whole);
    }
    if done.is_err() {
        let _ = fs::remove_file(&new);
    }
    done
}

/// Every file that did not have that format already, with what came out of it.
pub fn run(
    kind: Kind,
    format: &Format,
    files: &[PathBuf],
    progress: Progress,
    cancel: &AtomicBool,
) -> Vec<(PathBuf, Result<PathBuf>)> {
    let files: Vec<_> = files.iter().filter(|f| !has_end(f, format)).collect();
    // Pictures by several hands, and few: a large one takes a lot of memory. ffmpeg already uses the whole processor.
    let hands = match kind {
        Kind::Picture => std::thread::available_parallelism().map_or(1, |n| n.get().min(4)),
        _ => 1,
    };
    let (next, ready) = (AtomicUsize::new(0), AtomicUsize::new(0));
    let results = Mutex::new(vec![]);
    std::thread::scope(|scope| {
        for _ in 0..hands.min(files.len()) {
            scope.spawn(|| loop {
                let n = next.fetch_add(1, Ordering::Relaxed);
                let Some(&from) = files.get(n) else { break };
                if cancel.load(Ordering::Relaxed) {
                    break;
                }
                let all = files.len() as f64;
                let tell = |part: f64| {
                    progress((ready.load(Ordering::Relaxed) as f64 + part) / all, from);
                };
                tell(0.);
                let done = match kind {
                    Kind::Picture => picture(from, format),
                    _ => media(from, kind, format, &tell, cancel),
                };
                ready.fetch_add(1, Ordering::Relaxed);
                tell(0.);
                results.lock().unwrap().push((from.clone(), done));
            });
        }
    });
    results.into_inner().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formats::{SOUNDS, VIDEOS};
    use serde_json::json;

    fn inside(streams: &[(&str, &str)]) -> Inside {
        let stream = |(n, (kind, codec)): (usize, &(&str, &str))| json!({"index": n, "codec_type": kind, "codec_name": codec});
        Inside {
            seconds: 1.,
            streams: streams.iter().enumerate().map(stream).collect(),
        }
    }
    fn made(name: &str, inside: &Inside, copy: bool) -> String {
        recipe(Kind::Video, name, inside, copy).unwrap().join(" ")
    }

    #[test]
    fn what_fits_is_copied() {
        let film = inside(&[
            ("video", "h264"),
            ("audio", "aac"),
            ("subtitle", "subrip"),
            ("subtitle", "hdmv_pgs_subtitle"),
        ]);
        let mp4 = made("MP4", &film, true);
        assert!(mp4.contains("-c:v copy -c:a copy -c:s mov_text"), "{mp4}");
        assert!(mp4.contains("-map 0:2") && !mp4.contains("0:3"), "{mp4}");
        assert!(made("MKV", &film, true).contains("-map 0:3 -c copy"));
        assert!(made("MP4", &film, false).contains("libx264"));
        let web = made("WebM", &film, true);
        assert!(web.contains("libvpx-vp9") && web.contains("libopus"));
        let web = made(
            "WebM",
            &inside(&[("video", "vp9"), ("audio", "opus")]),
            true,
        );
        assert!(web.contains("-c:v copy -c:a copy"));
        assert!(made("MOV", &inside(&[("video", "hevc")]), true).contains("hvc1"));
        assert!(made("MP3", &film, true).contains("libmp3lame"));
    }

    #[test]
    fn what_is_not_there_is_said() {
        let error = |name, inside: &Inside| {
            let error = recipe(Kind::Video, name, inside, true).unwrap_err();
            error.to_string()
        };
        assert_eq!(error("MP3", &inside(&[("video", "h264")])), "no-sound");
        let mut song = inside(&[("audio", "mp3"), ("video", "mjpeg")]);
        song.streams[1]["disposition"] = json!({"attached_pic": 1});
        assert_eq!(error("MP4", &song), "no-video", "a cover is not one");
    }

    struct Folder(PathBuf);
    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn folder(name: &str) -> Folder {
        let name = format!("macos27-convert-{name}-{}", std::process::id());
        let path = std::env::temp_dir().join(name);
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Folder(path)
    }
    fn count(folder: &Folder) -> usize {
        fs::read_dir(&folder.0).unwrap().count()
    }

    #[test]
    fn many_pictures_at_once() {
        let folder = folder("pictures");
        let mut files = vec![];
        for n in 0..6 {
            // The clear part is white in a JPEG, and not black.
            let image = image::RgbaImage::from_fn(60, 40, |x, _| {
                image::Rgba([200, 0, 0, if x < 30 { 0 } else { 255 }])
            });
            let name = if n < 3 {
                format!("{n}.png")
            } else {
                format!("{}.webp", n - 3)
            };
            image.save(folder.0.join(&name)).unwrap();
            files.push(folder.0.join(name));
        }
        let damaged = folder.0.join("-damaged.png");
        fs::write(&damaged, "nothing").unwrap();
        files.push(damaged.clone());
        let (_, jpeg) = picture_format("JPEG").unwrap();
        let last = Mutex::new(0.);
        let progress = |part: f64, _: &Path| *last.lock().unwrap() = part;
        let go = AtomicBool::new(false);
        let done = run(Kind::Picture, jpeg, &files, &progress, &go);
        let bad: Vec<_> = done.iter().filter(|d| d.1.is_err()).map(|d| &d.0).collect();
        assert_eq!((bad, count(&folder)), (vec![&damaged], 7 + 6));
        assert_eq!(*last.lock().unwrap(), 1.);
        for name in ["0.jpg", "0 (2).jpg", "2 (2).jpg"] {
            let image = image::open(folder.0.join(name)).unwrap().into_rgb8();
            assert!(image.get_pixel(5, 20).0.iter().all(|v| *v > 245));
            assert!(image.get_pixel(50, 20).0[0] > 180);
        }
        let again = [folder.0.join("0.jpg")];
        assert!(run(Kind::Picture, jpeg, &again, &progress, &go).is_empty());
        let stop = AtomicBool::new(true);
        assert!(run(Kind::Picture, jpeg, &files, &progress, &stop).is_empty());
    }

    /// With the real one, where there is one. test/photos.py always has it.
    #[test]
    fn films_and_songs() {
        let folder = folder("films");
        let from = folder.0.join("-a film 100%.mkv");
        let made = Command::new("ffmpeg")
            .args([
                "-v",
                "error",
                "-f",
                "lavfi",
                "-i",
                "testsrc=s=161x91:d=2:r=25",
            ])
            .args([
                "-f", "lavfi", "-i", "sine=d=2", "-c:v", "libx264", "-pix_fmt", "yuv444p",
            ])
            .args(["-c:a", "flac", "-shortest"])
            .arg(input(&from))
            .status();
        if !made.is_ok_and(|s| s.success()) {
            return eprintln!("There is no ffmpeg here.");
        }
        let first = fs::read(&from).unwrap();
        let go = AtomicBool::new(false);
        let nothing = |_: f64, _: &Path| {};
        let to = |kind, format: &'static Format, from: &Path| {
            let done = run(kind, format, &[from.into()], &nothing, &go).pop();
            let path = done.unwrap().1.unwrap();
            let inside = Inside::of(&path).unwrap();
            assert!(
                (inside.seconds - 2.).abs() < 0.2,
                "{} {}",
                format.name,
                inside.seconds
            );
            path
        };
        for format in VIDEOS.iter().filter(|f| f.name != "MKV") {
            to(Kind::Video, format, &from);
        }
        let song = to(Kind::Audio, &SOUNDS[2], &folder.0.join("-a film 100%.mp3"));
        for format in SOUNDS.iter().filter(|f| f.name != "WAV") {
            to(Kind::Audio, format, &song);
        }
        assert_eq!(count(&folder), 5 + 1 + 4);
        assert_eq!(fs::read(&from).unwrap(), first);
        fs::write(folder.0.join("bad.mp4"), "nothing").unwrap();
        let bad = [folder.0.join("bad.mp4")];
        assert!(run(Kind::Video, &VIDEOS[1], &bad, &nothing, &go)[0]
            .1
            .is_err());
        assert_eq!(count(&folder), 11, "nothing is left behind");
    }
}

//! What each kind of file can become. The menu of Files (files/menu.rs) and the converter read the same table.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Picture,
    Video,
    Audio,
}

pub struct Format {
    pub name: &'static str,
    /// The first one is given to new files.
    #[allow(dead_code)] // the menu does not look at them
    pub ends: &'static [&'static str],
    pub mimes: &'static [&'static str],
}

const fn format(
    name: &'static str,
    ends: &'static [&'static str],
    mimes: &'static [&'static str],
) -> Format {
    Format { name, ends, mimes }
}

const MP3: Format = format("MP3", &["mp3"], &["audio/mpeg"]);

pub static PICTURES: [Format; 5] = [
    format("JPEG", &["jpg", "jpeg", "jpe"], &["image/jpeg"]),
    format("PNG", &["png"], &["image/png"]),
    format("WebP", &["webp"], &["image/webp"]),
    format("TIFF", &["tiff", "tif"], &["image/tiff"]),
    format("BMP", &["bmp"], &["image/bmp"]),
];
/// MP3 is only their sound.
pub static VIDEOS: [Format; 5] = [
    format("MP4", &["mp4", "m4v"], &["video/mp4", "video/x-m4v"]),
    format("MOV", &["mov"], &["video/quicktime"]),
    format("MKV", &["mkv"], &["video/x-matroska", "video/matroska"]),
    format("WebM", &["webm"], &["video/webm"]),
    MP3,
];
pub static SOUNDS: [Format; 5] = [
    MP3,
    format("M4A", &["m4a"], &["audio/mp4", "audio/x-m4a"]),
    format(
        "WAV",
        &["wav"],
        &["audio/x-wav", "audio/wav", "audio/vnd.wave"],
    ),
    format("FLAC", &["flac"], &["audio/flac", "audio/x-flac"]),
    format(
        "OGG",
        &["ogg", "oga", "opus"],
        &["audio/ogg", "audio/x-vorbis+ogg", "audio/x-opus+ogg"],
    ),
];

impl Kind {
    pub fn of(mime: &str) -> Option<Self> {
        let list = ["mpegurl", "scpls", "midi"]
            .iter()
            .any(|w| mime.contains(w));
        if mime == "image/gif" || PICTURES.iter().any(|f| f.mimes.contains(&mime)) {
            Some(Self::Picture)
        } else if mime.starts_with("video/") && !list {
            Some(Self::Video)
        } else if mime.starts_with("audio/") && !list {
            Some(Self::Audio)
        } else {
            None
        }
    }
    pub fn formats(self) -> &'static [Format] {
        match self {
            Self::Picture => &PICTURES,
            Self::Video => &VIDEOS,
            Self::Audio => &SOUNDS,
        }
    }
}

#[test]
fn kinds() {
    for (mime, kind) in [
        ("image/webp", Some(Kind::Picture)),
        ("image/gif", Some(Kind::Picture)),
        ("video/x-msvideo", Some(Kind::Video)),
        ("audio/x-opus+ogg", Some(Kind::Audio)),
        ("audio/x-mpegurl", None),
        ("audio/midi", None),
        ("image/svg+xml", None),
        ("text/plain", None),
    ] {
        assert_eq!(Kind::of(mime), kind, "{mime}");
    }
}

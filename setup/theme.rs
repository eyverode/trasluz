//! Puts the icons and folders of macOS 27 in the MacTahoe icon theme, which knows what every program calls its own.
use crate::{
    art::{self, Picture},
    Result,
};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    fs,
    os::unix::fs::symlink,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
    thread,
};

const VERSION: &str = "1"; // of the drawings: another one makes the next update draw them again
const FINISHED: &str = "zagnut531/macOS-27-Icons/6f1daf321e14b09245fc95f1c15b87dc0b2b1143";
const FOLDER: &str = "lgarron/folderify/4487760b3ac91ce3e13f018eb80b3c1bdb7302b6/src/resources/folders/GenericFolderIcon.non-empty.Tahoe.iconset/icon_512x512.png";

fn apps() -> Result<BTreeMap<String, Vec<Option<String>>>> {
    Ok(serde_json::from_str(include_str!("theme.json"))?)
}
/// What to download, for curl, unless it is already drawn in OUT.
pub fn list(out: &Path) -> Result<()> {
    if fs::read_to_string(out.join("version")).is_ok_and(|v| v == VERSION) {
        return Ok(());
    }
    let raw = "https://raw.githubusercontent.com";
    for (name, of) in apps()? {
        let page = of[0].as_deref().ok_or("No picture")?;
        println!(
            "url = \"{}\"\noutput = \"light/{name}.png\"",
            format!("{raw}/{FINISHED}/{page}{name}.png").replace(' ', "%20")
        );
    }
    println!("url = \"{raw}/{FOLDER}\"\noutput = \"folder.png\"");
    Ok(())
}
/// The same work for all of them, a few at a time.
fn each<T: Sync>(all: &[T], work: impl Fn(&T) -> Result<()> + Sync) -> Result<()> {
    let next = AtomicUsize::new(0);
    let threads = thread::available_parallelism()
        .map_or(2, usize::from)
        .min(4);
    let run = || loop {
        let Some(item) = all.get(next.fetch_add(1, Ordering::Relaxed)) else {
            return Ok(());
        };
        work(item).map_err(|e| e.to_string())?;
    };
    thread::scope(|scope| {
        let all: Vec<_> = (0..threads).map(|_| scope.spawn(run)).collect();
        all.into_iter()
            .try_for_each(|t| t.join().map_err(|_| "Drawing stopped".to_string())?)
    })
    .map_err(|e: String| e.into())
}
/// FROM has the finished icons in light/ and the folder; layers/ has those of Icon Composer.
pub fn draw(from: &Path, out: &Path) -> Result<()> {
    let _ = fs::remove_dir_all(out);
    for style in ["light", "dark"] {
        fs::create_dir_all(out.join(style))?;
    }
    let frame = art::load(&from.join("light/Terminal.png"), art::N as i32)?;
    let apps: Vec<_> = apps()?.into_iter().collect();
    each(&apps, |(name, of)| {
        let file = format!("{name}.png");
        let mut light = art::light(&from.join("light").join(&file))?;
        let mut dark = light.clone(); // without a tile, it is the same in both
        if let Some(folder) = &of[1] {
            let layers = format!(
                "layers/{folder}{}.icon",
                name.replace("Voice Memos", "VoiceMemos")
            );
            dark = art::closer(&art::draw(&from.join(layers), &frame, true)?);
            light = art::closer(&light);
        }
        art::save(&light, &out.join("light").join(&file))?;
        art::save(&dark, &out.join("dark").join(&file))
    })?;
    fs::copy(from.join("folder.png"), out.join("folder.png"))?;
    fs::write(out.join("version"), VERSION)?; // the last one: without it, it is not finished
    Ok(())
}

fn names(dir: &Path) -> Result<Vec<String>> {
    Ok(fs::read_dir(dir)?
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .collect())
}
/// A picture instead of each drawing in NEW, and all the other names of that drawing with it.
fn replace(dir: &Path, new: &BTreeSet<String>) -> Result<()> {
    let dir = dir.canonicalize()?;
    let mut links = vec![]; // first all of them: some go through others
    for name in names(&dir)? {
        let (path, Some(other)) = (dir.join(&name), name.strip_suffix(".svg")) else {
            continue;
        };
        if !path.is_symlink() {
            continue;
        }
        let Ok(real) = path.canonicalize() else {
            continue;
        };
        let Some(real) = real
            .strip_prefix(&dir)
            .ok()
            .and_then(Path::to_str)
            .and_then(|p| p.strip_suffix(".svg"))
        else {
            continue;
        };
        if new.contains(other) || !new.contains(real) {
            continue;
        }
        links.push((other.to_string(), format!("{real}.png")));
    }
    for (name, real) in links {
        fs::remove_file(dir.join(format!("{name}.svg")))?;
        let link = dir.join(format!("{name}.png"));
        let _ = fs::remove_file(&link);
        symlink(real, link)?;
    }
    for name in new {
        let _ = fs::remove_file(dir.join(format!("{name}.svg")));
    }
    Ok(())
}
pub fn apply(art: &Path) -> Result<()> {
    let root = glib::user_data_dir().join("icons");
    let (base, dark) = (root.join("MacTahoe"), root.join("MacTahoe-dark"));
    let mut icons = HashMap::new();
    for (name, of) in apps()? {
        for to in of.into_iter().skip(2).flatten() {
            icons.insert(to, format!("{name}.png"));
        }
    }
    let programs = base.join("apps/scalable");
    replace(&programs, &icons.keys().cloned().collect())?;
    for (to, name) in &icons {
        fs::copy(
            art.join("light").join(name),
            programs.join(format!("{to}.png")),
        )?;
    }
    // The dark theme borrows the programs of the light one: now it borrows all but these.
    let night = dark.join("apps/scalable");
    if night.is_symlink() {
        fs::remove_file(&night)?;
    } else {
        fs::remove_dir_all(&night)?;
    }
    fs::create_dir(&night)?;
    for name in names(&programs)? {
        let link = fs::read_link(programs.join(&name)).ok();
        let real = link
            .as_deref()
            .unwrap_or(Path::new(&name))
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        match (icons.get(real), &link) {
            (Some(icon), None) => {
                fs::copy(art.join("dark").join(icon), night.join(&name))?;
            }
            (Some(_), Some(link)) => symlink(link, night.join(&name))?,
            _ => symlink(
                Path::new("../../../MacTahoe/apps/scalable").join(&name),
                night.join(&name),
            )?,
        }
    }
    folders(
        art,
        &base.join("places/scalable"),
        &dark.join("places/scalable"),
    )?;
    for theme in ["MacTahoe", "MacTahoe-light", "MacTahoe-dark"] {
        let _ = Command::new("gtk-update-icon-cache")
            .args(["-q", "-f", "-t"])
            .arg(root.join(theme))
            .output();
    }
    println!("{} icons of macOS 27", icons.len());
    Ok(())
}

/// In macOS 27 the folders are the same in both styles.
fn folders(art: &Path, light: &Path, dark: &Path) -> Result<()> {
    let ours = |name: &str| {
        ["folder", "user-desktop", "user-home"]
            .iter()
            .any(|part| name.contains(part))
    };
    let real: Vec<PathBuf> = names(light)?
        .iter()
        .filter(|n| n.ends_with(".svg") && ours(n))
        .map(|n| light.join(n))
        .filter(|p| !p.is_symlink())
        .collect();
    let empty = art::load(&art.join("folder.png"), 512)?;
    let arrow = light.join("pink-folder-download.svg"); // the only one of the theme with the full disc of macOS
    each(&real, |path| {
        let theme = art::load(path, 512)?;
        let symbol = if path.to_string_lossy().ends_with("-download.svg") && arrow.exists() {
            Some(art::load(&arrow, 512)?)
        } else {
            None
        };
        art::save(
            &folder(&empty, &theme, symbol.as_ref().unwrap_or(&theme)),
            &path.with_extension("png"),
        )
    })?;
    let new: BTreeSet<String> = real
        .iter()
        .filter_map(|p| Some(p.file_stem()?.to_str()?.to_string()))
        .collect();
    replace(light, &new)?;
    replace(dark, &new)?;
    for name in new {
        let to = dark.join(format!("{name}.png"));
        let _ = fs::remove_file(&to);
        symlink(format!("../../../MacTahoe/places/scalable/{name}.png"), to)?;
    }
    Ok(())
}
/// The folder of macOS with the colour of one of the theme and the symbol of one, which are read from the picture:
/// its front is even from side to side, so what is darker than its left edge is the symbol.
fn folder(empty: &Picture, theme: &Picture, symbol: &Picture) -> Picture {
    let n = 512;
    let grey = |p: &art::Pixel| (p[0] + p[1] + p[2]) / 3.;
    let mut mask = vec![0f32; n * n];
    for y in n * 31 / 100..n * 84 / 100 {
        let edge = grey(&symbol[y * n + n * 17 / 100]);
        for x in n * 20 / 100..n * 80 / 100 {
            mask[y * n + x] = (edge - grey(&symbol[y * n + x])).max(0.);
        }
    }
    let mut found: Vec<f32> = mask.iter().copied().filter(|v| *v > 0.025).collect();
    if found.len() > 300 {
        found.sort_by(f32::total_cmp);
        let full = found[found.len() / 2] * 0.9;
        for v in &mut mask {
            *v = ((*v / full - 0.25) / 0.75).clamp(0., 1.);
        }
    } else {
        mask.fill(0.);
    }
    let own = hsv(&empty[n * 60 / 100 * n + n * 17 / 100]);
    let new = hsv(&theme[n * 60 / 100 * n + n * 17 / 100]);
    let usual = (190. ..209.).contains(&new[0]) && new[2] > 0.75;
    let at = |i: usize, down: i32| {
        let from = i as i32 - down * n as i32;
        if (0..(n * n) as i32).contains(&from) {
            mask[from as usize]
        } else {
            0.
        }
    };
    empty
        .iter()
        .enumerate()
        .map(|(i, pixel)| {
            let mut out = *pixel;
            // As folderify does it: a light under the symbol, its own darker colour, and a shade from its upper edge.
            for (colour, alpha) in [
                ([174., 225., 253.], at(i, 2) * (1. - mask[i]) * 0.75),
                ([74., 141., 172.], mask[i] * 0.5),
                ([58., 152., 208.], mask[i] * (1. - at(i, 2)) * 0.5),
            ] {
                for c in 0..3 {
                    out[c] += (colour[c] / 255. - out[c]) * alpha;
                }
            }
            if !usual {
                let [_, s, v] = hsv(&out);
                let much = (s / own[1]).min(1.); // the paper inside stays white
                let rgb = rgb([
                    new[0],
                    (s * new[1] / own[1]).min(1.),
                    v * (1. + (new[2] / own[2] - 1.) * much),
                ]);
                out = [rgb[0], rgb[1], rgb[2], out[3]];
            }
            out
        })
        .collect()
}
fn hsv([r, g, b, _]: &art::Pixel) -> [f32; 3] {
    let (max, min) = (r.max(*g).max(*b), r.min(*g).min(*b));
    let d = max - min;
    let h = if d == 0. {
        0.
    } else if max == *r {
        (g - b) / d
    } else if max == *g {
        (b - r) / d + 2.
    } else {
        (r - g) / d + 4.
    };
    [
        (h * 60.).rem_euclid(360.),
        if max == 0. { 0. } else { d / max },
        max,
    ]
}
fn rgb([h, s, v]: [f32; 3]) -> [f32; 3] {
    [5., 3., 1.].map(|n| {
        let k = (n + h / 60.) % 6.;
        v - v * s * k.min(4. - k).clamp(0., 1.)
    })
}

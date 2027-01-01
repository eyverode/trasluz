//! Draws the icons of macOS 27 on this computer, from files the installer gets from their own pages: nothing of Apple is kept here.
//! The light ones are pictures of the finished icon. The dark ones come only as the layers and colours of Icon Composer.
use crate::Result;
use gdk_pixbuf::{Colorspace, InterpType, Pixbuf};
use serde_json::Value;
use std::path::Path;

pub const N: usize = 1024; // what the layers are drawn for
const TILE: f32 = 824. / 1024.;
const OUT: i32 = 512;
pub type Pixel = [f32; 4]; // red, green, blue and alpha, not multiplied
pub type Picture = Vec<Pixel>;
const DARK: [Pixel; 2] = [[0.1227, 0.1227, 0.1227, 1.], [0.0478, 0.0478, 0.0478, 1.]];

fn encode(v: f32) -> f32 {
    let a = v.abs();
    v.signum()
        * if a <= 0.0031308 {
            a * 12.92
        } else {
            1.055 * a.powf(1. / 2.4) - 0.055
        }
}
fn decode(v: f32) -> f32 {
    let a = v.abs();
    v.signum()
        * if a <= 0.04045 {
            a / 12.92
        } else {
            ((a + 0.055) / 1.055).powf(2.4)
        }
}
/// Display P3, which every colour of these icons is in, to the sRGB of the rest of the desktop.
fn srgb([r, g, b, a]: Pixel) -> Pixel {
    let [r, g, b] = [decode(r), decode(g), decode(b)];
    [
        encode(1.22494 * r - 0.22494 * g),
        encode(-0.04206 * r + 1.04206 * g),
        encode(-0.01964 * r - 0.07864 * g + 1.09827 * b),
        a,
    ]
}
pub fn load(path: &Path, size: i32) -> Result<Picture> {
    let image = Pixbuf::from_file_at_scale(path, size, size, true)?;
    Ok(pixels(&image))
}
pub fn pixels(image: &Pixbuf) -> Picture {
    let (bytes, row, n) = (
        image.read_pixel_bytes(),
        image.rowstride() as usize,
        image.n_channels() as usize,
    );
    let (w, h) = (image.width() as usize, image.height() as usize);
    let at = |i: usize| bytes[i] as f32 / 255.;
    (0..w * h)
        .map(|i| i / w * row + i % w * n)
        .map(|i| {
            [
                at(i),
                at(i + 1),
                at(i + 2),
                if n == 4 { at(i + 3) } else { 1. },
            ]
        })
        .collect()
}
pub fn save(picture: &Picture, path: &Path) -> Result<()> {
    let size = (picture.len() as f64).sqrt() as i32;
    let bytes: Vec<u8> = picture
        .iter()
        .flatten()
        .map(|v| (v.clamp(0., 1.) * 255.).round() as u8)
        .collect();
    let image = Pixbuf::from_bytes(
        &glib::Bytes::from_owned(bytes),
        Colorspace::Rgb,
        true,
        8,
        size,
        size,
        size * 4,
    );
    let image = if size > OUT {
        image
            .scale_simple(OUT, OUT, InterpType::Hyper)
            .ok_or("Out of memory")?
    } else {
        image
    };
    image.savev(path, "png", &[])?;
    Ok(())
}
/// Less room around the tile: that of macOS leaves more than the theme, and next to its icons these would look small.
pub fn closer(picture: &Picture) -> Picture {
    let cut = 41;
    (cut..N - cut)
        .flat_map(|y| picture[y * N + cut..(y + 1) * N - cut].iter().copied())
        .collect()
}
/// The finished icon, which only needs the colours of this desktop.
pub fn light(path: &Path) -> Result<Picture> {
    Ok(load(path, N as i32)?.into_iter().map(srgb).collect())
}

fn blur(mask: &[f32], radius: usize) -> Vec<f32> {
    // three boxes: as good as a Gaussian
    let mut a = mask.to_vec();
    if radius == 0 {
        return a;
    }
    let size = (mask.len() as f64).sqrt() as usize;
    let mut b = vec![0.; a.len()];
    for _ in 0..3 {
        for _ in 0..2 {
            // along the rows, and turned over: twice is both ways
            for y in 0..size {
                let row = &a[y * size..(y + 1) * size];
                let mut sum = row[0] * radius as f32 + row[..=radius].iter().sum::<f32>();
                for x in 0..size {
                    b[x * size + y] = sum / (2 * radius + 1) as f32;
                    sum += row[(x + radius + 1).min(size - 1)] - row[x.saturating_sub(radius)];
                }
            }
            std::mem::swap(&mut a, &mut b);
        }
    }
    a
}
fn moved(mask: &[f32], down: i32) -> impl Fn(usize) -> f32 + '_ {
    let size = (mask.len() as f64).sqrt() as i32;
    move |i| {
        let from = i as i32 - down * size;
        if from < 0 || from >= size * size {
            0.
        } else {
            mask[from as usize]
        }
    }
}

/// The value of KEY for this appearance, or the one for all of them.
fn of<'a>(thing: &'a Value, key: &str, dark: bool) -> &'a Value {
    let own = &thing[key];
    let list = [
        &thing[format!("{key}-specializations")],
        &own["fill-specializations"],
    ]
    .into_iter()
    .find_map(Value::as_array);
    let find = |name: Option<&str>| {
        list?
            .iter()
            .find(|v| v["appearance"].as_str() == name)
            .map(|v| &v["value"])
    };
    dark.then(|| find(Some("dark")))
        .flatten()
        .or_else(|| find(None))
        .unwrap_or(own)
}
fn number(value: &Value, or: f32) -> f32 {
    value.as_f64().map_or(or, |v| v as f32)
}
fn colour(value: &Value) -> Result<Pixel> {
    let (space, numbers) = value
        .as_str()
        .and_then(|v| v.split_once(':'))
        .ok_or("Unknown colour")?;
    let v = numbers
        .split(',')
        .map(str::parse)
        .collect::<std::result::Result<Vec<f32>, _>>()?;
    Ok(match (space, &v[..]) {
        ("display-p3", &[r, g, b, a]) => srgb([r, g, b, a]),
        ("srgb" | "extended-srgb", &[r, g, b, a]) => [r, g, b, a],
        ("gray" | "extended-gray", &[g, a]) => [g, g, g, a],
        _ => return Err(format!("Unknown colour {value}").into()),
    })
}
/// A colour, or two from START to STOP, by the height within TOP and BOTTOM.
fn fill(value: &Value, top: f32, bottom: f32) -> Result<Option<impl Fn(usize) -> Pixel>> {
    let (first, last) = if let Some(all) = value["linear-gradient"].as_array() {
        // The two tiles of the system, as they are seen in the finished icons.
        let own = |from: &str, to: &str| all[0] == from && all.last().is_some_and(|v| v == to);
        if own("gray:0.19200,1.00000", "gray:0.07800,1.00000") {
            (DARK[0], DARK[1])
        } else if own("gray:1.00000,1.00000", "gray:0.92500,1.00000") {
            ([1.; 4], [0.96, 0.96, 0.96, 1.])
        } else {
            (
                colour(&all[0])?,
                colour(all.last().ok_or("Empty gradient")?)?,
            )
        }
    } else if value["solid"].is_string() {
        (colour(&value["solid"])?, colour(&value["solid"])?)
    } else if value["automatic-gradient"].is_string() {
        let own = colour(&value["automatic-gradient"])?;
        (
            [
                own[0] + (1. - own[0]) * 0.22,
                own[1] + (1. - own[1]) * 0.22,
                own[2] + (1. - own[2]) * 0.22,
                own[3],
            ],
            own,
        )
    } else {
        return Ok(None);
    };
    let line = |name: &str, axis: &str, or| number(&value["orientation"][name][axis], or);
    let (x0, y0, x1, y1) = (
        line("start", "x", 0.5),
        line("start", "y", 0.),
        line("stop", "x", 0.5),
        line("stop", "y", 1.),
    );
    let (dx, dy) = (x1 - x0, y1 - y0);
    Ok(Some(move |i: usize| {
        let (x, y) = (
            (i % N) as f32 / N as f32,
            ((i / N) as f32 - top) / (bottom - top).max(1.),
        );
        let t = (((x - x0) * dx + (y - y0) * dy) / (dx * dx + dy * dy).max(1e-6)).clamp(0., 1.);
        std::array::from_fn(|c| first[c] + (last[c] - first[c]) * t)
    }))
}
fn put(under: &mut Pixel, over: Pixel, mode: &str) {
    let (a, b) = (over[3], under[3]);
    let all = a + b - a * b;
    if a <= 0. {
        return;
    }
    for c in 0..3 {
        let (s, d) = (over[c], under[c]);
        under[c] = if mode == "plus-lighter" {
            (s * a + d * b).min(1f32.max(d)) / all
        } else {
            let hard = |s: f32, d: f32| {
                if s <= 0.5 {
                    2. * s * d
                } else {
                    1. - 2. * (1. - s) * (1. - d)
                }
            };
            let mixed = match mode {
                "multiply" => s * d,
                "screen" => s + d - s * d,
                "lighten" => s.max(d),
                "darken" => s.min(d),
                "overlay" => hard(d, s),
                "hard-light" => hard(s, d),
                "plus-darker" => (s + d - 1.).max(0.),
                _ => s,
            };
            (d * b * (1. - a) + s * a * (1. - b) + mixed * a * b) / all
        };
    }
    under[3] = all;
}

/// One layer in its place: a picture of the size of the icon.
fn layer(assets: &Path, layer: &Value, dark: bool) -> Result<Option<Picture>> {
    let opacity = number(of(layer, "opacity", dark), 1.);
    if opacity == 0. || of(layer, "hidden", dark) == &Value::Bool(true) {
        return Ok(None);
    }
    let path = assets.join(
        of(layer, "image-name", dark)
            .as_str()
            .ok_or("A layer without a picture")?,
    );
    let (_, w, h) = Pixbuf::file_info(&path).ok_or("Unknown picture")?;
    let place = of(layer, "position", dark);
    // The whole canvas is what is seen inside of the tile, which leaves room around it.
    let scale = number(&place["scale"], 1.) * TILE;
    let by = |axis: usize| number(&place["translation-in-points"][axis], 0.) * TILE;
    let (w, h) = (
        (w as f32 * scale).round() as i32,
        (h as f32 * scale).round() as i32,
    );
    let image = Pixbuf::from_file_at_scale(&path, w, h, false)?;
    let art = pixels(&image);
    let half = N as f32 / 2.;
    let (left, top) = (
        (half + by(0) - w as f32 / 2.).round() as i32,
        (half + by(1) - h as f32 / 2.).round() as i32,
    );
    let mut picture = vec![[0.; 4]; N * N];
    let (mut first, mut last) = (N, 0);
    for y in 0..h {
        for x in 0..w {
            let (to_x, to_y) = (x + left, y + top);
            if to_x < 0 || to_y < 0 || to_x >= N as i32 || to_y >= N as i32 {
                continue;
            }
            let pixel = art[(y * w + x) as usize];
            if pixel[3] > 0. {
                first = first.min(to_y as usize);
                last = last.max(to_y as usize);
            }
            picture[to_y as usize * N + to_x as usize] = pixel;
        }
    }
    let paint = fill(of(layer, "fill", dark), first as f32, last as f32)?;
    for (i, pixel) in picture.iter_mut().enumerate() {
        if let (Some(paint), true) = (&paint, pixel[3] > 0.) {
            let own = paint(i);
            *pixel = [own[0], own[1], own[2], own[3] * pixel[3]];
        }
        pixel[3] *= opacity;
    }
    Ok(Some(picture))
}

/// The icon from its layers. FRAME is one finished by Apple with a plain dark tile: its outline, shadow and shine are those of all.
pub fn draw(icon: &Path, frame: &Picture, dark: bool) -> Result<Picture> {
    let json = crate::json(&icon.join("icon.json"))?;
    let tile = fill(of(&json, "fill", dark), 100., 924.)?.ok_or("Unknown tile")?;
    let mut canvas: Picture = (0..N * N).map(tile).collect();
    for group in json["groups"].as_array().ok_or("No groups")?.iter().rev() {
        // the first one is on top
        if of(group, "hidden", dark) == &Value::Bool(true) {
            continue;
        }
        let (mode, opacity) = (
            of(group, "blend-mode", dark).as_str().unwrap_or("normal"),
            number(of(group, "opacity", dark), 1.),
        );
        let shadow = of(group, "shadow", dark);
        let shadow = if shadow["kind"] == "none" {
            0.
        } else {
            number(&shadow["opacity"], 0.5)
        };
        let clear = of(group, "translucency", dark);
        let clear = if clear["enabled"] == true {
            number(&clear["value"], 0.)
        } else {
            0.
        };
        let shine = of(group, "specular", dark);
        let shine = if shine == &Value::Bool(false) { 0. } else { 1. };
        let melt = number(of(group, "blur-material", dark), 0.);
        let apart = mode != "normal" || opacity < 1.;
        let mut own = if apart { vec![[0.; 4]; N * N] } else { vec![] };
        for item in group["layers"].as_array().ok_or("No layers")?.iter().rev() {
            let Some(picture) = layer(&icon.join("Assets"), item, dark)? else {
                continue;
            };
            let blend = of(item, "blend-mode", dark).as_str().unwrap_or("normal");
            let glass = of(item, "glass", dark) == &Value::Bool(true);
            let mask: Vec<f32> = picture.iter().map(|p| p[3]).collect();
            let to = if apart { &mut own } else { &mut canvas };
            if glass && shadow > 0. {
                let soft = blur(&mask, 14);
                let soft = moved(&soft, 14);
                for (i, pixel) in to.iter_mut().enumerate() {
                    put(pixel, [0., 0., 0., soft(i) * shadow * 0.4], "normal");
                }
            }
            if glass && melt > 0. && !apart {
                // what is behind the glass, out of focus
                let planes: Vec<_> = (0..3)
                    .map(|c| {
                        blur(
                            &to.iter().map(|p| p[c]).collect::<Vec<_>>(),
                            (melt * 40.) as usize,
                        )
                    })
                    .collect();
                for (i, pixel) in to.iter_mut().enumerate() {
                    for c in 0..3 {
                        pixel[c] += (planes[c][i] - pixel[c]) * mask[i];
                    }
                }
            }
            let seen = |i: usize| mask[i * N..(i + 1) * N].iter().any(|a| *a > 0.);
            let (first, last) = (
                (0..N).find(|y| seen(*y)).unwrap_or(0),
                (0..N).rfind(|y| seen(*y)).unwrap_or(N),
            );
            let (light, shade) = if glass {
                (moved(&mask, 3), moved(&mask, -3))
            } else {
                (moved(&mask, 0), moved(&mask, 0))
            };
            for (i, pixel) in to.iter_mut().enumerate() {
                let mut over = picture[i];
                if over[3] == 0. {
                    continue;
                }
                if glass {
                    // clearer the lower, as measured in the finished ones
                    let low = (i / N - first) as f32 / (last - first).max(1) as f32;
                    over[3] *= 1. - clear * 0.58 * low * low;
                }
                put(pixel, over, blend);
                if glass {
                    let edge =
                        (mask[i] - light(i)).max(0.) * 0.5 + (mask[i] - shade(i)).max(0.) * 0.3;
                    put(pixel, [1., 1., 1., edge * shine], "normal");
                }
            }
        }
        if apart {
            for (pixel, mut over) in canvas.iter_mut().zip(own) {
                over[3] *= opacity;
                put(pixel, over, mode);
            }
        }
    }
    // The tile of the frame goes from this grey to that one: what is over it is the shine of the edge.
    Ok(canvas
        .iter()
        .zip(frame)
        .enumerate()
        .map(|(i, (own, frame))| {
            let (x, y) = ((i % N) as f32, (i / N) as f32);
            let edge = x.min(y).min(N as f32 - 1. - x).min(N as f32 - 1. - y);
            let base = DARK[0][0] + (DARK[1][0] - DARK[0][0]) * ((y - 100.) / 824.).clamp(0., 1.);
            let shine = if edge > 128. && !corner(x, y) {
                0.
            } else {
                ((frame[1] - base) / (1. - base)).clamp(0., 1.)
            };
            let tile = ((frame[3] - 0.35) / 0.65).clamp(0., 1.); // under it there is only the shadow
            let lit: [f32; 3] =
                std::array::from_fn(|c| (own[c].clamp(0., 1.) * (1. - shine) + shine) * tile);
            [lit[0], lit[1], lit[2], frame[3]]
        })
        .collect())
}
fn corner(x: f32, y: f32) -> bool {
    let from = |v: f32| (v.min(N as f32 - v) - 100.).max(0.);
    let (x, y) = (from(x), from(y));
    x < 190. && y < 190. && (190. - x).hypot(190. - y) > 150.
}

#[cfg(test)]
#[test]
fn colours() {
    let white = colour(&"display-p3:1.0,1.0,1.0,0.5".into()).unwrap();
    assert!(white
        .iter()
        .zip([1., 1., 1., 0.5])
        .all(|(a, b)| (a - b).abs() < 0.001));
    let icon = serde_json::json!({ "fill": { "solid": "gray:1.0,1.0" }, "fill-specializations": [{ "appearance": "dark", "value": 2 }, { "value": 1 }], "glass": true });
    assert_eq!(
        [of(&icon, "fill", true), of(&icon, "fill", false)],
        [&Value::from(2), &Value::from(1)]
    );
    assert_eq!(of(&icon, "glass", true), &Value::Bool(true));
}

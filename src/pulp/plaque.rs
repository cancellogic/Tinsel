// pulp::plaque — the planting sign: "Marcy's Patch", a logo, a photo.
//
// One picture, one place: plaque.png beside the seeds file. We never browse;
// we read that file and nothing else. It is untrusted input, so it is read
// with a byte cap, its dimensions are checked before decoding, and any failure
// just means no plaque. The picture is shrunk once to a mosaic of at most
// MOSAIC_W x MOSAIC_H squares and drawn as plain coloured quads: no textures,
// so the renderer's one trusted pipeline is all it needs.
//
// The sign is a little stake-and-board planted in the snow like a tree (user,
// session 3): the scene stands it in the world among the pines, sized by its
// distance and drawn in depth with everything else (Green::draw_sign). Here:
// the picture, and when it's replanted. Every PLAQUE_EVERY seconds it fades
// out, re-reads the file (so edits appear), and is planted somewhere new,
// usually nearly straight, sometimes with a proper tip.

use crate::sim::Rng;
use std::io::Read;
use std::rc::Rc;
use std::path::{Path, PathBuf};

pub const FILE_NAME: &str = "plaque.png";
const READ_CAP: u64 = 8 * 1024 * 1024; // bytes: a plaque has no business being bigger
const MAX_SIDE: u32 = 4096;            // refused before decoding, so a crafted header can't ask for gigabytes
const MOSAIC_W: usize = 96;
const MOSAIC_H: usize = 64;
const PLAQUE_EVERY: f32 = 120.0; // seconds between replantings (wall time): the patch changes fast, so does the sign's spot
const PLAQUE_FADE: f32 = 1.2;    // fade out and back in around a replanting (s)
const TIP_CHANCE: f32 = 0.33;    // share of plantings with a proper tip
pub const C_STAKE: [f32; 3] = [0.45, 0.31, 0.17];
pub const C_RIM: [f32; 3] = [0.55, 0.39, 0.22];
pub const C_BACK: [f32; 3] = [0.61, 0.56, 0.43]; // (paper's ceiling: 0.61)

/// plaque.png beside the seeds file, or None when there is nowhere to keep it.
pub fn default_path() -> Option<PathBuf> {
    Some(super::seeds::default_path()?.with_file_name(FILE_NAME))
}

/// The picture, shrunk: linear-light RGBA, row 0 at the top.
pub struct Mosaic {
    pub w: usize,
    pub h: usize,
    pub px: Vec<[f32; 4]>, // linear rgba, row by row from the top
}

fn to_linear(c: u8) -> f32 { (c as f32 / 255.0).powf(2.2) } // the surface is sRGB: undo the file's encoding

// roadmap: only an ordinary file (not a pipe or a device); read at most READ_CAP bytes (a bigger file is refused, not
// truncated); read the PNG header and refuse sides over MAX_SIDE before
// decoding a single pixel; let the decoder expand palettes and strip 16-bit
// down to 8; convert whatever colour type arrives to RGBA8.
pub fn load(path: &Path) -> Option<Mosaic> {
    if !super::seeds::ordinary(path).ok()? { return None; } // a named pipe would hang the saver at every replanting
    let f = std::fs::File::open(path).ok()?;
    let mut bytes = Vec::new();
    f.take(READ_CAP + 1).read_to_end(&mut bytes).ok()?;
    if bytes.len() as u64 > READ_CAP { return None; }
    let (w, h, rgba) = decode(&bytes)?;
    Some(shrink(w, h, &rgba))
}

fn decode(bytes: &[u8]) -> Option<(usize, usize, Vec<u8>)> {
    let mut dec = png::Decoder::new(bytes);
    dec.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = dec.read_info().ok()?;
    let (w, h) = (reader.info().width, reader.info().height);
    if w == 0 || h == 0 || w > MAX_SIDE || h > MAX_SIDE { return None; }
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let frame = reader.next_frame(&mut buf).ok()?;
    let data = &buf[..frame.buffer_size()];
    let (w, h) = (frame.width as usize, frame.height as usize);
    let rgba: Vec<u8> = match frame.color_type {
        png::ColorType::Rgba => data.to_vec(),
        png::ColorType::Rgb => data.chunks(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect(),
        png::ColorType::GrayscaleAlpha => data.chunks(2).flat_map(|p| [p[0], p[0], p[0], p[1]]).collect(),
        png::ColorType::Grayscale => data.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::Indexed => return None, // normalize_to_color8 expands palettes; refuse anything else
    };
    if rgba.len() != w * h * 4 { return None; }
    Some((w, h, rgba))
}

// roadmap: pick the mosaic size that keeps the picture's aspect inside
// MOSAIC_W x MOSAIC_H (never upscaling a small picture), then box-average each
// cell in linear light, weighting colour by alpha so transparent pixels don't
// darken an edge.
fn shrink(w: usize, h: usize, rgba: &[u8]) -> Mosaic {
    let k = (MOSAIC_W as f32 / w as f32).min(MOSAIC_H as f32 / h as f32).min(1.0);
    let (mw, mh) = (((w as f32 * k).round() as usize).max(1), ((h as f32 * k).round() as usize).max(1));
    let mut px = Vec::with_capacity(mw * mh);
    for my in 0..mh {
        let (y0, y1) = (my * h / mh, ((my + 1) * h / mh).max(my * h / mh + 1));
        for mx in 0..mw {
            let (x0, x1) = (mx * w / mw, ((mx + 1) * w / mw).max(mx * w / mw + 1));
            let (mut c, mut a, mut n) = ([0.0f32; 3], 0.0f32, 0.0f32);
            for y in y0..y1 {
                for x in x0..x1 {
                    let p = &rgba[(y * w + x) * 4..(y * w + x) * 4 + 4];
                    let al = p[3] as f32 / 255.0;
                    for i in 0..3 { c[i] += to_linear(p[i]) * al; }
                    a += al;
                    n += 1.0;
                }
            }
            let rgb = if a > 1e-6 { [c[0] / a, c[1] / a, c[2] / a] } else { [0.0; 3] };
            px.push([rgb[0], rgb[1], rgb[2], a / n.max(1.0)]);
        }
    }
    Mosaic { w: mw, h: mh, px }
}

// roadmap: the starter picture (user, session 3: "tinsel the bear's right
// front paw, cute sitting tinsel face and paintbrush with red dripping
// paint"): Tinsel's own sitting bear, drawn by the game and cut out, a
// paintbrush in its right front paw (our left), its bristles red, the red
// running off them in drips to a puddle, a dab on the paw. Made once, off
// line (the bear rendered by mirror_starter_bear, the brush laid over in a
// small script) and kept as a PNG; written out as the file to change.
const STARTER: &[u8] = include_bytes!("plaque_starter.png");
pub fn write_starter(path: &Path) -> std::io::Result<()> {
    if let Some(dir) = path.parent() { std::fs::create_dir_all(dir)?; }
    let tmp = path.with_extension("png.tmp");
    std::fs::write(&tmp, STARTER)?;
    std::fs::rename(&tmp, path)
}

/// Show the one folder the plaque lives in, with plaque.png itself selected, so
/// the eye lands on the file to change (settings screen only; never from the running saver).
pub fn open_folder(path: &Path) {
    #[cfg(windows)]
    {
        // raw: explorer reads `/select,"path"` itself; std's quoting of the whole argument (a path with a space,
        // C:\Users\First Last\...) made it open Documents instead
        use std::os::windows::process::CommandExt;
        let mut select = std::ffi::OsString::from("/select,\"");
        select.push(path.as_os_str());
        select.push("\"");
        let _ = std::process::Command::new("explorer").raw_arg(select).spawn();
    }
    #[cfg(target_os = "macos")]
    { let _ = std::process::Command::new("/usr/bin/open").arg("-R").arg(path).spawn(); } // Finder, the file selected
    #[cfg(target_os = "linux")]
    { if let Some(dir) = path.parent() { let _ = std::process::Command::new("xdg-open").arg(dir).spawn(); } } // file managers differ on "select": the folder
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    let _ = path;
}

/// Write `text` to `path` and open it in the reader this computer uses for text (Pip's credits).
pub fn open_to_read(path: &Path, text: &str) {
    if let Some(dir) = path.parent() { if std::fs::create_dir_all(dir).is_err() { return; } }
    if std::fs::write(path, text).is_err() { return; }
    #[cfg(windows)]
    { let _ = std::process::Command::new("notepad").arg(path).spawn(); }
    #[cfg(target_os = "macos")]
    { let _ = std::process::Command::new("/usr/bin/open").arg("-t").arg(path).spawn(); } // TextEdit, or the default text editor
    #[cfg(target_os = "linux")]
    { let _ = std::process::Command::new("xdg-open").arg(path).spawn(); }
}

/// This planting: when, and how it leans (the scene picks the spot when `count` moves on).
#[derive(Clone, Copy)]
struct Planting { tilt: f32, since: f32, count: u32 }

/// What the scene needs to stand the sign: the picture, its size, which planting this is, its lean and fade.
#[derive(Clone)]
pub struct Sign { pub mosaic: Rc<Mosaic>, pub size: f32, pub count: u32, pub tilt: f32, pub fade: f32 }

pub struct Plaque {
    mosaic: Option<Rc<Mosaic>>,
    tried: bool, // a load was attempted for the current planting (missing or bad file: don't retry every frame)
    planting: Option<Planting>,
    count: u32,
    rng: Rng,
}

impl Plaque {
    pub fn new(seed: u64) -> Plaque {
        Plaque { mosaic: None, tried: false, planting: None, count: 0, rng: Rng::new(seed ^ 0x9_1A9E) }
    }

    /// Pull the sign up and plant it somewhere new at the next tick (switching it on
    /// always does this), re-reading the picture as it goes.
    pub fn replant(&mut self) {
        self.planting = None;
        self.reload();
    }

    /// Forget the picture so the next tick re-reads it (after the starter is written, or on switch-on).
    pub fn reload(&mut self) {
        self.mosaic = None;
        self.tried = false;
    }

    // roadmap: while the plaque is on, load the picture once per planting;
    // when a planting has stood PLAQUE_EVERY seconds, replant: re-read the
    // file, count a new planting (the scene finds it a new spot), nearly
    // straight most times, tipped about a third of the time.
    pub fn tick(&mut self, path: Option<&Path>, on: bool, t: f32) {
        if !on { return; }
        let due = self.planting.is_none_or(|p| t - p.since >= PLAQUE_EVERY);
        if due {
            self.reload();
            self.count += 1;
            let r = &mut self.rng;
            let tip = if r.unit() < TIP_CHANCE { 0.20 } else { 0.05 };
            self.planting = Some(Planting { tilt: tip * r.signed(), since: t, count: self.count });
        }
        if !self.tried {
            self.tried = true;
            self.mosaic = path.and_then(load).map(Rc::new);
        }
    }

    /// The sign as it stands now (None: off, no picture, or faded right out between plantings).
    pub fn sign(&self, on: bool, t: f32, size: f32) -> Option<Sign> {
        let (Some(m), Some(p)) = (&self.mosaic, self.planting) else { return None };
        if !on { return None; }
        let age = t - p.since;
        let fade = (age / PLAQUE_FADE).clamp(0.0, 1.0) * ((PLAQUE_EVERY - age) / PLAQUE_FADE).clamp(0.0, 1.0);
        (fade > 0.0).then(|| Sign { mosaic: m.clone(), size, count: p.count, tilt: p.tilt, fade })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmpdir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("plaque_{}_{}", tag, std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn starter_round_trips_and_keeps_its_shape() {
        let p = tmpdir("starter").join(FILE_NAME);
        write_starter(&p).unwrap();
        let m = load(&p).expect("starter loads");
        assert_eq!((m.w, m.h), (58, 64)); // Tinsel the bear, taller than wide, shrunk to the mosaic keeping its shape
        assert!(m.px.iter().any(|q| q[3] > 0.9) && m.px.iter().any(|q| q[3] < 0.01)); // opaque art on clear ground
        // the red of the paint is there (the brush's bristles, the drips)
        assert!(m.px.iter().any(|q| q[3] > 0.9 && q[0] > 4.0 * q[1].max(0.02) && q[0] > 0.2), "red paint");
    }

    #[test]
    fn junk_missing_and_oversize_files_mean_no_plaque() {
        let d = tmpdir("junk");
        assert!(load(&d.join("nope.png")).is_none());
        std::fs::write(d.join("junk.png"), b"not a png at all").unwrap();
        assert!(load(&d.join("junk.png")).is_none());
        std::fs::write(d.join("big.png"), vec![0u8; READ_CAP as usize + 1]).unwrap();
        assert!(load(&d.join("big.png")).is_none());
        // a real PNG whose header claims a side over MAX_SIDE: refused before any pixel is decoded
        let wide = d.join("wide.png");
        {
            let f = std::fs::File::create(&wide).unwrap();
            let mut e = png::Encoder::new(f, MAX_SIDE + 1, 1);
            e.set_color(png::ColorType::Grayscale);
            e.write_header().unwrap().write_image_data(&vec![0u8; (MAX_SIDE + 1) as usize]).unwrap();
        }
        assert!(load(&wide).is_none());
    }

    #[test]
    fn big_pictures_shrink_to_the_mosaic_keeping_aspect() {
        let (w, h) = (1000usize, 250usize);
        let m = shrink(w, h, &vec![200u8; w * h * 4]);
        assert_eq!((m.w, m.h), (96, 24));
        let tall = shrink(100, 400, &vec![200u8; 100 * 400 * 4]);
        assert_eq!((tall.w, tall.h), (16, 64));
    }

    #[test]
    fn switching_on_always_replants_and_two_minutes_moves_it_too() {
        let mut pl = Plaque::new(3);
        pl.tick(None, true, 10.0);
        let first = pl.planting.unwrap();
        pl.tick(None, true, 10.0 + PLAQUE_EVERY - 1.0);
        assert_eq!(pl.planting.unwrap().since, first.since); // still standing just before its time
        pl.replant();
        pl.tick(None, true, 20.0);
        let second = pl.planting.unwrap();
        assert!(second.since == 20.0 && second.count == first.count + 1, "a new planting (the scene moves it)");
        pl.tick(None, true, 20.0 + PLAQUE_EVERY);
        assert_eq!(pl.planting.unwrap().count, first.count + 2, "and two minutes on, another");
        assert!(pl.planting.unwrap().tilt.abs() <= 0.2);
        assert_eq!(PLAQUE_EVERY, 120.0);
    }
}

// fuzz — PULP shaken hard (user, session 3: sweeps #4 and #5 before the long
// soak). Tests only.
//
// Key-mash: thousands of random presses, clicks, releases and drags on the
// keyboard (the designer, Pip's note, peeks, toggles mid-flicker), drawn now
// and then, at several window shapes. After every step every setting is still
// in its range, and the settings survive a write and a read unchanged.
//
// Hostile files: the settings file as junk, as every value at both ends and
// past them, as half-lines, duplicates, odd bytes and a byte-order mark: it
// always reads to settings in range, and those settings drive a minute of
// every yard, drawn, without trouble.

use super::keybox::{Action, Cap, Keybox, Live};
use super::{clamp_val, seeds, Settings, KNOBS};
use crate::draw::{GpuVertex, VertexBuffers};
use crate::sim::{Rng, Vec2};

fn in_range(s: &Settings) -> Result<(), String> {
    for (i, k) in KNOBS.iter().enumerate() {
        let v = s.get(i);
        if clamp_val(&k.scale, v) != Some(v) { return Err(format!("{} = {:?} out of its range", k.name, v)); }
    }
    Ok(())
}

// (the file keeps four decimals, so a stepped ratio like 0.2962963 comes back 0.2963: the same step, a hair off; picks
// come back exactly)
fn round_trips(s: &Settings) -> Result<(), String> {
    let back = seeds::parse(&seeds::render(None, s));
    for (i, k) in KNOBS.iter().enumerate() {
        let same = match (s.get(i), back.get(i)) {
            (super::Val::Ratio(a), super::Val::Ratio(b)) => (a - b).abs() <= 1e-4 * a.abs().max(1.0),
            (a, b) => a == b,
        };
        if !same { return Err(format!("{}: {:?} written and read back as {:?}", k.name, s.get(i), back.get(i))); }
    }
    Ok(())
}

#[test]
fn mashing_every_key_and_clicking_everywhere_keeps_every_setting_in_range() {
    for (run, aspect) in [0.5f32, 1.0, 4.0 / 3.0, 16.0 / 9.0, 32.0 / 9.0, 1.0 / 1.0e-3].into_iter().enumerate() {
        let mut rng = Rng::new(1000 + run as u64);
        let mut kb = Keybox::new(aspect);
        let mut s = Settings::home();
        let mut cast: Vec<Option<crate::design::ElfDesign>> = (0..10).map(|k| if k % 3 == 0 { Some(crate::design::ElfDesign::roll(k as u64, 0.6)) } else { None }).collect();
        let mut now = 1.0f32;
        let mut held: Option<Cap> = None;
        let mut log: Vec<String> = Vec::new();
        for step in 0..6000 {
            now += 0.5 * rng.unit() * rng.unit();
            let r = rng.unit();
            let cap = if r < 0.55 {
                Some(kb.caps[rng.below(kb.caps.len() as u32) as usize].cap)
            } else if r < 0.85 {
                let p = Vec2::new(aspect.min(8.0) * rng.signed(), rng.signed());
                kb.hit(p, now)
            } else if r < 0.93 {
                if let Some(c) = held.take() { kb.release(c); }
                None
            } else {
                let p = Vec2::new(aspect.min(8.0) * rng.signed(), rng.signed());
                kb.drag(p, now, &cast);
                None
            };
            if let Some(cap) = cap {
                log.push(format!("{step}: {cap:?}"));
                if log.len() > 12 { log.remove(0); }
                match kb.press(cap, &mut s, now) {
                    // as the app does: an empty slot gets an elf when it's cast or designed; a closed PULP opens again
                    Action::Cast(i) | Action::Edit(i) => { if cast[i as usize].is_none() { cast[i as usize] = Some(crate::design::ElfDesign::roll(step as u64, 0.6)); } }
                    Action::SaveElf(i) => { if let Some(d) = kb.take_draft(i) { cast[i as usize] = Some(d); } }
                    Action::Close { .. } => { kb = Keybox::new(aspect); }
                    Action::Restart | Action::Stay => {}
                }
                held = Some(cap);
                let _ = kb.take_credits();
            }
            if let Err(e) = in_range(&s).and_then(|_| round_trips(&s)) { panic!("aspect {aspect}, step {step}: {e}\nlast presses: {log:?}"); }
            if step % 50 == 0 {
                let mut geo: VertexBuffers<GpuVertex, u32> = VertexBuffers::new();
                kb.draw(&mut geo, &s, now, Live { load: rng.unit(), cast: Default::default(), unsaved: kb.wet() }, &cast);
                assert!(geo.vertices.iter().all(|v| v.pos.iter().all(|x| x.is_finite())), "aspect {aspect}, step {step}: a non-finite vertex\nlast presses: {log:?}");
                assert!(geo.indices.iter().all(|i| (*i as usize) < geo.vertices.len()));
            }
        }
    }
}

#[test]
fn any_settings_file_reads_to_settings_in_range_that_run_every_yard() {
    let mut rng = Rng::new(77);
    let mut files: Vec<String> = vec![
        String::new(),
        "\u{feff}".into(),
        "not a settings file at all\n\x00\x01\x02 ===== \n".into(),
        "zoom = \nzoom\n= 3\n = \n#zoom = 9\n".into(),
        "zoom = NaN\npan = inf\ncrowd = -inf\nvariety = 1e40\nskill = -0\n".into(),
        "yard = dragons\ngreat_bear = maybe\nbulb = 11\nlook = shine shine\n".into(),
        "zoom = 1\nzoom = 99\nzoom = 0.0001\n".into(),
        "\u{feff}zoom = 2\r\npan = 0.5\r\n".into(),
        format!("crowd = {}\n", "9".repeat(400)),
        "plaque_size = 1.5\n\u{fffd}\u{fffd}\n".into(),
    ];
    // every knob at the ends of its range, past them, and in its own words
    for k in KNOBS.iter() {
        for v in ["0", "-1", "1e9", "-1e9", "0.5", "1", "2", "999", "off", "on", "x", "", "1.0.0", "½"] { files.push(format!("{} = {v}\n", k.name)); }
        if let super::Scale::Pick(names) = k.scale { for n in names.iter() { files.push(format!("{} = {n}\n", k.name)); } }
    }
    // random soups of real names and junk values
    for _ in 0..300 {
        let mut f = String::new();
        for _ in 0..rng.below(20) {
            let k = &KNOBS[rng.below(KNOBS.len() as u32) as usize];
            let v = match rng.below(5) { 0 => format!("{}", rng.signed() * 1e6), 1 => format!("{}", rng.below(10)), 2 => "on".into(), 3 => "  ".into(), _ => format!("{}", rng.unit()) };
            f.push_str(&format!("{}{}={}{}\n", k.name, if rng.unit() < 0.5 { " " } else { "" }, v, if rng.unit() < 0.2 { " # note" } else { "" }));
        }
        files.push(f);
    }
    let mut ran = 0;
    for (n, f) in files.iter().enumerate() {
        let s = seeds::parse(f);
        if let Err(e) = in_range(&s).and_then(|_| round_trips(&s)) { panic!("file {n} {f:?}: {e}"); }
        // a sample of them drive a minute of their yard, drawn
        if n % 23 == 0 {
            let p = s.prefs(1 + n % 3);
            let mut g = crate::green::Green::new(16.0 / 9.0, n as u64);
            crate::scene::Scene::set_prefs(&mut g, &p);
            crate::scene::Scene::set_yard(&mut g, s.yard());
            let mut t = 0.0;
            for _ in 0..1200 { t += 0.05; crate::scene::Scene::update(&mut g, t, 0.05); }
            let mut geo = VertexBuffers::new();
            crate::scene::Scene::draw(&mut g, t, 16.0 / 9.0, &mut geo);
            assert!(geo.vertices.iter().all(|v| v.pos.iter().all(|x| x.is_finite())), "file {n}: a non-finite vertex");
            ran += 1;
        }
    }
    assert!(files.len() > 500 && ran > 20, "{} files, {ran} run", files.len());
}

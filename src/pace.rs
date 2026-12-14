// pace — how evenly frames reach the screen, for measuring on a slow machine
// (Dustan, 12-10: the Pi 5 manages 20 fps with paper snow, 12 with glitter,
// and a stutter there breeds more stutter). On when TINSEL_PACE is set: every
// PACE_EVERY seconds one line to stderr and to pace_log.txt in Tinsel's folder,
// with the setup (noise, MSAA, surface) and the gaps between presents.
// Plain std: the mirror tests it.

use std::path::PathBuf;
use std::time::Instant;

pub const FILE_NAME: &str = "pace_log.txt";
pub const PACE_EVERY: f32 = 10.0;

pub struct Pace { born: Instant, last: Option<Instant>, since: Instant, gaps: Vec<(f32, u32)>, setup: String, path: Option<PathBuf> }

impl Pace {
    /// A pace log if TINSEL_PACE is set; `setup` heads each line (the GPU's description).
    pub fn from_env(setup: String) -> Option<Pace> {
        std::env::var_os("TINSEL_PACE")?;
        let path = crate::pulp::seeds::data_dir().map(|d| d.join(FILE_NAME));
        if let Some(p) = &path { let _ = std::fs::create_dir_all(p.parent()?); }
        let now = Instant::now();
        Some(Pace { born: now, last: None, since: now, gaps: Vec::new(), setup, path })
    }

    /// One frame presented under a cap of `cap` frames a second: note its gap, and every PACE_EVERY seconds tell.
    pub fn presented(&mut self, cap: u32) {
        let now = Instant::now();
        if let Some(l) = self.last { self.gaps.push((now.duration_since(l).as_secs_f32(), cap)); }
        self.last = Some(now);
        let span = now.duration_since(self.since).as_secs_f32();
        if span >= PACE_EVERY {
            let at = now.duration_since(self.born).as_secs_f32();
            let line = format!("{at:7.1} s  {}  |  {}", line(&self.gaps, span), self.setup);
            eprintln!("pace: {line}");
            if let Some(p) = &self.path {
                use std::io::Write;
                if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(p) { let _ = writeln!(f, "{line}"); }
            }
            self.gaps.clear();
            self.since = now;
        }
    }
}

// roadmap: the gaps (seconds) as a line: frames a second over the span
// against the cap, the median gap, the 90th and 99th percentiles and the
// worst (ms); then how many gaps missed the beat of the rate in force when
// each came (over 1.25 beats: a frame late; the beat keeper may change the
// rate mid-span, 12-12: judged against the span's last rate, a rest at 20
// read as 187 late frames of 30; the line names each rate's seconds when
// there were several); Dustan's Pi at a cap of 30 ran 33 and 54 ms by turns, which the
// median alone hid, 12-10), and how many ran over 1.5x the median (stutters
// even against the machine's own pace).
pub fn line(gaps: &[(f32, u32)], span: f32) -> String {
    if gaps.is_empty() { return "no frames".to_string(); }
    let cap = gaps[gaps.len() - 1].1;
    let mut rates: Vec<(u32, f32)> = Vec::new();
    for (g, r) in gaps { match rates.iter_mut().find(|(q, _)| q == r) { Some((_, t)) => *t += g, None => rates.push((*r, *g)) } }
    rates.sort_by(|a, b| b.0.cmp(&a.0));
    let mixed = if rates.len() > 1 { format!(" ({})", rates.iter().map(|(r, t)| format!("{t:.0} s at {r}")).collect::<Vec<_>>().join(", ")) } else { String::new() };
    let late = gaps.iter().filter(|(g, r)| *g > 1.25 / (*r).max(1) as f32).count();
    let gaps: Vec<f32> = gaps.iter().map(|(g, _)| *g).collect();
    let mut g = gaps.clone();
    g.sort_by(f32::total_cmp);
    let at = |q: f32| g[((g.len() - 1) as f32 * q).round() as usize] * 1000.0;
    let med = at(0.5);
    let long = g.iter().filter(|x| **x * 1000.0 > 1.5 * med).count();
    format!("{:.1} of {cap} fps{mixed}; gaps median {med:.0} ms, 90% {:.0}, 99% {:.0}, worst {:.0}; off the beat {late}, stutters {long}, of {}", gaps.len() as f32 / span.max(1e-3), at(0.9), at(0.99), at(1.0), g.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_pace_line_counts_the_stutters() {
        let mut gaps = vec![0.05; 196];
        gaps.extend([0.1, 0.1, 0.067, 0.2]);
        let gaps: Vec<(f32, u32)> = gaps.into_iter().map(|g| (g, 20)).collect();
        let l = line(&gaps, 10.4);
        assert!(l.starts_with("19.2 of 20 fps"), "{l}");
        assert!(l.contains("median 50 ms") && l.contains("worst 200") && l.contains("off the beat 4, stutters 3, of 200"), "{l}");
        // the Pi at a cap of 30: 33 and 54 ms by turns; half the frames late, though none long against the median
        let turns: Vec<(f32, u32)> = (0..100).map(|k| (if k % 2 == 0 { 0.033 } else { 0.054 }, 30)).collect();
        let l = line(&turns, 4.35);
        assert!(l.contains("off the beat 50, stutters 0, of 100"), "{l}");
        // a rest at 20 then back to 30: each gap judged by its own rate
        let mut rest: Vec<(f32, u32)> = vec![(0.05, 20); 150];
        rest.extend(vec![(1.0 / 30.0, 30); 75]);
        let l = line(&rest, 10.0);
        assert!(l.starts_with("22.5 of 30 fps (2 s at 30, 8 s at 20)") && l.contains("off the beat 0,"), "{l}");
        assert_eq!(line(&[], 10.0), "no frames");
    }
}

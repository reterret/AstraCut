use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    io::Write,
    path::{Path, PathBuf},
};

pub const VIDEO: usize = 0;
pub const OVERLAY: usize = 1;
pub const TEXT: usize = 2;
pub const AUDIO: usize = 3;
pub const ASPECTS: [(&str, f32); 3] = [("16:9", 16. / 9.), ("9:16", 9. / 16.), ("1:1", 1.)];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Source {
    Demo(usize),
    File(PathBuf),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Clip {
    pub asset: Option<usize>,
    pub lane: usize,
    pub start: f32,
    pub len: f32,
    pub offset: f32,
    #[serde(default)]
    pub boxed: bool,
    #[serde(default)]
    pub mono: bool,
    pub text: String,
    pub color: [u8; 3],
    pub size: f32,
    pub x: f32,
    pub y: f32,
    pub scale: f32,
    pub rotate: f32,
    pub opacity: f32,
    pub mirror: bool,
    pub brightness: f32,
    pub contrast: f32,
    pub saturation: f32,
    pub warmth: f32,
    pub speed: f32,
    pub volume: f32,
    pub fade_in: f32,
    pub fade_out: f32,
    pub motion: f32,
    pub vignette: f32,
    pub filter: usize,
    pub strength: f32,
}
impl Clip {
    pub fn new(asset: Option<usize>, lane: usize, start: f32, len: f32) -> Self {
        Self {
            asset,
            lane,
            start,
            len,
            offset: 0.,
            boxed: false,
            mono: false,
            text: String::new(),
            color: [255; 3],
            size: 8.,
            x: 0.,
            y: 0.,
            scale: 100.,
            rotate: 0.,
            opacity: 100.,
            mirror: false,
            brightness: 0.,
            contrast: 0.,
            saturation: 0.,
            warmth: 0.,
            speed: 1.,
            volume: 100.,
            fade_in: 0.,
            fade_out: 0.,
            motion: 0.,
            vignette: 0.,
            filter: 0,
            strength: 100.,
        }
    }
    pub fn title(text: &str, start: f32, len: f32) -> Self {
        Self {
            text: text.into(),
            y: 34.,
            ..Self::new(None, TEXT, start, len)
        }
    }
    pub fn end(&self) -> f32 {
        self.start + self.len
    }
    pub fn active(&self, t: f32) -> bool {
        t >= self.start && t < self.end()
    }
    pub fn source_time(&self, t: f32) -> f32 {
        self.offset + (t - self.start) * self.speed
    }
    pub fn gain(&self, t: f32) -> f32 {
        let mut gain = 1.0f32;
        if self.fade_in > 0. {
            gain = gain.min((t - self.start) / self.fade_in)
        }
        if self.fade_out > 0. {
            gain = gain.min((self.end() - t) / self.fade_out)
        }
        gain.max(0.)
    }
    pub fn trim_left(&mut self, t: f32) {
        let earliest = if self.asset.is_some() {
            (self.start - self.offset / self.speed).max(0.)
        } else {
            0.
        };
        let delta = t.min(self.end() - 0.04).max(earliest) - self.start;
        self.offset = (self.offset + delta * self.speed).max(0.);
        self.start += delta;
        self.len -= delta;
    }
    pub fn set_speed(&mut self, speed: f32) {
        self.len *= self.speed / speed;
        self.speed = speed;
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Project {
    pub name: String,
    pub sources: Vec<Source>,
    pub clips: Vec<Clip>,
    pub aspect: usize,
    pub hidden: [bool; 4],
    pub muted: [bool; 4],
}
impl Default for Project {
    fn default() -> Self {
        Self {
            name: "Untitled".into(),
            sources: vec![],
            clips: vec![],
            aspect: 0,
            hidden: [false; 4],
            muted: [false; 4],
        }
    }
}
impl Project {
    pub fn demo() -> Self {
        let mut p = Self {
            name: "Pacific Drift".into(),
            sources: (0..5).map(Source::Demo).collect(),
            ..Self::default()
        };
        for (id, start, len, motion) in [
            (1, 0., 4., 10.),
            (0, 4., 7., 8.),
            (2, 11., 4., -8.),
            (3, 15., 5., 12.),
        ] {
            let mut c = Clip::new(Some(id), VIDEO, start, len);
            c.motion = motion;
            c.fade_in = 0.28;
            c.fade_out = 0.28;
            if id == 0 {
                c.filter = 1;
                c.strength = 48.;
            }
            p.clips.push(c);
        }
        for (text, start, len) in [
            ("PACIFIC DRIFT", 0.5, 3.),
            ("North Shore, O‘ahu", 11.5, 3.),
            ("Until the next swell", 16., 3.5),
        ] {
            let mut c = Clip::title(text, start, len);
            c.fade_in = 0.4;
            c.fade_out = 0.4;
            if start < 1. {
                c.y = 0.;
                c.size = 14.;
            }
            p.clips.push(c);
        }
        p.clips.push(Clip {
            lane: OVERLAY,
            text: egui_phosphor::regular::SUN_HORIZON.into(),
            size: 17.,
            x: 0.,
            y: -17.,
            fade_in: 0.4,
            fade_out: 0.4,
            color: [255, 222, 138],
            ..Clip::title("", 0.5, 3.)
        });
        p.clips.push(Clip {
            fade_in: 1.,
            fade_out: 2.,
            ..Clip::new(Some(4), AUDIO, 0., 20.)
        });
        p
    }
    pub fn end(&self) -> f32 {
        self.clips.iter().map(Clip::end).fold(0., f32::max)
    }
    pub fn split(&mut self, i: usize, t: f32) -> bool {
        let Some(c) = self.clips.get_mut(i) else {
            return false;
        };
        if t - c.start < 0.04 || c.end() - t < 0.04 {
            return false;
        }
        let mut right = c.clone();
        right.trim_left(t);
        right.fade_in = 0.;
        c.fade_out = 0.;
        c.len = t - c.start;
        self.clips.insert(i + 1, right);
        true
    }
    pub fn load(file: &Path) -> Result<Self> {
        let p: Self = serde_json::from_reader(std::fs::File::open(file)?)?;
        ensure!(
            p.aspect < ASPECTS.len()
                && p.sources
                    .iter()
                    .all(|s| !matches!(s,Source::Demo(id) if *id>=5)),
            "Unknown project format"
        );
        for c in &p.clips {
            ensure!(
                c.lane < 4
                    && c.start >= 0.
                    && c.len > 0.
                    && c.end() <= 172800.
                    && c.offset >= 0.
                    && (0.1..=8.).contains(&c.speed)
                    && c.asset.is_none_or(|i| i < p.sources.len())
                    && c.filter < 6
                    && (1.0..=500.).contains(&c.scale)
                    && (1.0..=100.).contains(&c.size),
                "Invalid timeline data"
            );
        }
        Ok(p)
    }
    pub fn verify_output(&self, file: &Path) -> Result<()> {
        if file.exists() {
            let target = file.canonicalize()?;
            ensure!(
                !self.sources.iter().any(
                    |s| matches!(s,Source::File(f) if f.canonicalize().ok().as_ref()==Some(&target))
                ),
                "Choose a different file to protect the original media"
            );
        }
        Ok(())
    }
    pub fn save(&self, file: &Path) -> Result<()> {
        self.verify_output(file)?;
        let mut tmp = tempfile::NamedTempFile::new_in(file.parent().unwrap_or(Path::new(".")))?;
        tmp.write_all(&serde_json::to_vec_pretty(self)?)?;
        tmp.persist(file)?;
        Ok(())
    }
}

pub fn captions(input: &str) -> Result<Vec<Clip>> {
    fn stamp(s: &str) -> Option<f32> {
        let s = s.trim().replace(',', ".");
        let mut parts = s.split(':');
        Some(
            parts.next()?.parse::<f32>().ok()? * 3600.
                + parts.next()?.parse::<f32>().ok()? * 60.
                + parts.next()?.parse::<f32>().ok()?,
        )
    }
    let mut out = vec![];
    for block in input.replace("\r\n", "\n").split("\n\n") {
        let mut lines = block.lines();
        if let Some((a, b)) = lines.find_map(|s| s.split_once("-->"))
            && let (Some(start), Some(end)) = (stamp(a), stamp(b))
            && start >= 0.
            && end > start
            && end <= 86400.
        {
            out.push(Clip::title(
                &lines.collect::<Vec<_>>().join("\n"),
                start,
                end - start,
            ))
        }
    }
    ensure!(!out.is_empty(), "No timed captions found");
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn split_preserves_source_time() {
        let mut p = Project::demo();
        p.clips[1].set_speed(2.);
        let t = p.clips[1].source_time(6.5);
        assert!(p.split(1, 6.));
        assert_eq!(t, p.clips[2].source_time(6.5));
        assert_eq!(p.clips[1].end(), p.clips[2].start);
    }
    #[test]
    fn srt() {
        let c = captions("1\r\n00:00:01,400 --> 00:00:02,900\r\nhello\r\nworld\r\n").unwrap();
        assert!((c[0].len - 1.5).abs() < 0.00001);
        assert_eq!(c[0].text, "hello\nworld");
    }
    #[test]
    fn roundtrip() {
        let d = tempfile::tempdir().unwrap();
        let file = d.path().join("demo.astra");
        let p = Project::demo();
        p.save(&file).unwrap();
        assert_eq!(Project::load(&file).unwrap(), p);
    }
}

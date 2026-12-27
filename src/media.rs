use crate::model::*;
use anyhow::{Context, Result, bail, ensure};
use image::{Rgb, RgbImage};
use rodio::source::UniformSourceIterator;
use rust_h264::{
    decoder::{Frame, OrderedDecoder},
    nal::{parse_annex_b, parse_avcc},
};
use std::{
    collections::VecDeque,
    fs::File,
    io::BufReader,
    path::{Path, PathBuf},
    sync::{Arc, OnceLock},
};

pub const RATE: u32 = 48000;
pub type Bank = Vec<Arc<Asset>>;
pub struct Asset {
    pub name: String,
    pub len: f32,
    pub still: Option<RgbImage>,
    pub movie: Option<PathBuf>,
    pub thumb: Option<RgbImage>,
    pub pcm: Vec<f32>,
    pub peaks: Vec<f32>,
}
impl Asset {
    pub fn audio_only(&self) -> bool {
        self.thumb.is_none()
    }
    pub fn load(src: &Source) -> Result<Arc<Self>> {
        let mut a = Asset {
            name: String::new(),
            len: 5.,
            still: None,
            movie: None,
            thumb: None,
            pcm: vec![],
            peaks: vec![],
        };
        match src {
            Source::Demo(id) => {
                a.name = [
                    "Barrel.png",
                    "Coastline.png",
                    "Beach.png",
                    "Sunset.png",
                    "Ocean surf",
                ][*id]
                    .into();
                if *id == 4 {
                    a.pcm = surf();
                } else {
                    static PHOTOS: OnceLock<RgbImage> = OnceLock::new();
                    let photos = PHOTOS.get_or_init(|| {
                        image::load_from_memory(include_bytes!("../assets/surf.png"))
                            .unwrap()
                            .to_rgb8()
                    });
                    let (w, h) = (photos.width() / 2, photos.height() / 2);
                    a.still = Some(
                        image::imageops::crop_imm(
                            photos,
                            (*id % 2) as u32 * w + 3,
                            (*id / 2) as u32 * h + 3,
                            w - 6,
                            h - 6,
                        )
                        .to_image(),
                    );
                    a.len = [7., 4., 4., 5.][*id];
                }
            }
            Source::File(path) => {
                a.name = path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                match path
                    .extension()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_lowercase()
                    .as_str()
                {
                    "jpg" | "jpeg" | "png" | "webp" | "bmp" => {
                        a.still = Some(image::open(path)?.to_rgb8())
                    }
                    "mp4" | "mov" | "m4v" => {
                        let mut movie = Movie::open(path)?;
                        a.len = movie.duration;
                        let first = movie.frame(0.)?;
                        a.thumb = Some(thumbnail(&first));
                        a.movie = Some(path.clone());
                        a.pcm = movie.audio()?;
                    }
                    _ => {
                        let audio = rodio::Decoder::new(BufReader::new(File::open(path)?))?;
                        a.pcm = UniformSourceIterator::<_, f32>::new(audio, 2, RATE).collect();
                        ensure!(!a.pcm.is_empty(), "No audio samples");
                    }
                }
            }
        }
        if let Some(still) = &a.still {
            a.thumb = Some(thumbnail(still))
        }
        if a.audio_only() {
            a.len = a.pcm.len() as f32 / (RATE * 2) as f32
        }
        a.peaks = a
            .pcm
            .chunks(960)
            .map(|chunk| chunk.iter().fold(0.0f32, |p, v| p.max(v.abs())))
            .collect();
        ensure!(a.len > 0. && a.len.is_finite(), "Invalid duration");
        Ok(Arc::new(a))
    }
}
fn thumbnail(im: &RgbImage) -> RgbImage {
    let scale = (300. / im.width() as f32).min(200. / im.height() as f32);
    image::imageops::thumbnail(
        im,
        (im.width() as f32 * scale).max(1.) as u32,
        (im.height() as f32 * scale).max(1.) as u32,
    )
}

// Filtered noise with a slowly varying envelope for the demo's breaking waves.
fn surf() -> Vec<f32> {
    let mut seed = 123u32;
    let mut low = [0f32; 2];
    let mut deep = [0f32; 2];
    (0..RATE * 40)
        .map(|i| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let n = (seed as i32) as f32 / i32::MAX as f32;
            let j = i as usize % 2;
            let t = i as f32 / (RATE * 2) as f32;
            low[j] += 0.14 * (n - low[j]);
            deep[j] += 0.009 * (n - deep[j]);
            let env = (0.55 + 0.32 * (t * 1.55).sin() + 0.12 * (t * 3.8).cos())
                * (1. + 0.1 * (t * 12.).sin());
            (0.38 * low[j] + 2.8 * deep[j] + 0.04 * n) * env
        })
        .collect()
}

pub fn mix(project: &Project, bank: &Bank, t: f64) -> [f32; 2] {
    let mut lr = [0.; 2];
    for c in &project.clips {
        if project.muted[c.lane] || !c.active(t as f32) || c.volume == 0. {
            continue;
        }
        let Some(id) = c.asset else { continue };
        let samples = &bank[id].pcm;
        let pos = (c.offset as f64 + (t - c.start as f64) * c.speed as f64) * RATE as f64;
        let i = pos as usize * 2;
        if i + 1 >= samples.len() {
            continue;
        }
        let a = pos.fract() as f32;
        let gain = c.gain(t as f32) * c.volume * 0.01;
        for ch in 0..2 {
            let v = samples[i + ch];
            let w = samples.get(i + ch + 2).copied().unwrap_or(v);
            lr[ch] += gain * (v + (w - v) * a);
        }
    }
    lr.map(|v| v.clamp(-1., 1.))
}

type Reader = mp4::Mp4Reader<BufReader<File>>;
pub struct Movie {
    reader: Reader,
    track: u32,
    duration: f32,
    headers: Vec<u8>,
    length_size: usize,
    times: Vec<f32>,
    sync: Vec<(f32, u32)>,
    decoder: OrderedDecoder<f32>,
    next: u32,
    queue: VecDeque<(Frame, f32)>,
    current: Option<(Arc<RgbImage>, f32)>,
}
impl Movie {
    pub fn open(path: &Path) -> Result<Self> {
        let file = File::open(path)?;
        let len = file.metadata()?.len();
        let reader = Reader::read_header(BufReader::new(file), len)?;
        let track = reader
            .tracks()
            .values()
            .find(|tr| tr.sequence_parameter_set().is_ok())
            .context("Use H.264/AVC video in MP4 or MOV")?;
        let id = track.track_id();
        let st = &track.trak.mdia.minf.stbl;
        let avcc = &st
            .stsd
            .avc1
            .as_ref()
            .context("Missing AVC configuration")?
            .avcc;
        let length_size = (avcc.length_size_minus_one + 1) as usize;
        let mut headers = vec![];
        for n in avcc
            .sequence_parameter_sets
            .iter()
            .chain(&avcc.picture_parameter_sets)
        {
            headers.extend([0, 0, 0, 1]);
            headers.extend(&n.bytes);
        }
        let count = track.sample_count() as usize;
        ensure!(
            count > 0 && count < 10_000_000 && track.timescale() > 0,
            "Unsupported or empty video track"
        );
        let mut ticks = 0i64;
        let mut pts = Vec::with_capacity(count);
        let mut offsets = st
            .ctts
            .iter()
            .flat_map(|b| &b.entries)
            .flat_map(|e| std::iter::repeat_n(e.sample_offset, e.sample_count as usize));
        for e in &st.stts.entries {
            ensure!(
                pts.len() + e.sample_count as usize <= count,
                "Invalid MP4 timestamps"
            );
            for _ in 0..e.sample_count {
                pts.push(ticks + offsets.next().unwrap_or(0) as i64);
                ticks += e.sample_delta as i64;
            }
        }
        ensure!(pts.len() == count, "Fragmented MP4 is unsupported");
        let origin = *pts.iter().min().unwrap();
        let rate = track.timescale() as f32;
        let times: Vec<f32> = pts.iter().map(|p| (p - origin) as f32 / rate).collect();
        let mut sync = vec![(0., 1)];
        if let Some(s) = &st.stss {
            for &i in &s.entries {
                if i > 1 && i <= count as u32 {
                    sync.push((times[i as usize - 1], i))
                }
            }
        }
        Ok(Self {
            reader,
            track: id,
            duration: ticks as f32 / rate,
            headers,
            length_size,
            times,
            sync,
            decoder: OrderedDecoder::new(),
            next: 0,
            queue: VecDeque::new(),
            current: None,
        })
    }
    fn audio(&mut self) -> Result<Vec<f32>> {
        let Some(track) = self
            .reader
            .tracks()
            .values()
            .find(|tr| tr.track_type().ok() == Some(mp4::TrackType::Audio))
        else {
            return Ok(vec![]);
        };
        let id = track.track_id();
        let count = track.sample_count();
        let freq = track
            .sample_freq_index()
            .context("Video audio must be AAC-LC")?;
        let config =
            ruaac::AudioSpecificConfig::from_adts(1, freq as u8, track.channel_config()? as u8)?;
        let mut decoder = ruaac::AacDecoder::new(&config)?;
        let channels = decoder.channels();
        let mut buf = vec![0.; channels * 1024];
        let mut out = vec![];
        for i in 1..=count {
            let s = self
                .reader
                .read_sample(id, i)?
                .context("Missing AAC sample")?;
            decoder.decode(&s.bytes, &mut buf)?;
            for j in 0..1024 {
                out.push(buf[j]);
                out.push(buf[if channels == 1 { j } else { j + 1024 }])
            }
        }
        if freq.freq() == RATE {
            return Ok(out);
        }
        let samples = rodio::buffer::SamplesBuffer::new(2, freq.freq(), out);
        Ok(UniformSourceIterator::<_, f32>::new(samples, 2, RATE).collect())
    }
    pub fn frame(&mut self, t: f32) -> Result<Arc<RgbImage>> {
        let t = t + 0.00001;
        let key = self
            .sync
            .iter()
            .rev()
            .find(|(ts, _)| *ts <= t)
            .map_or(1, |e| e.1);
        if self.next == 0
            || self.current.as_ref().is_some_and(|(_, ts)| *ts > t)
            || key > self.next + 12
        {
            self.decoder = OrderedDecoder::new();
            self.next = key;
            self.queue.clear();
            self.current = None;
            for n in parse_annex_b(&self.headers) {
                self.decoder.decode_nal_with_meta(&n, 0.)?;
            }
        }
        let mut chosen = None;
        loop {
            if let Some((_, ts)) = self.queue.front() {
                if *ts > t && (self.current.is_some() || chosen.is_some()) {
                    break;
                }
                chosen = self.queue.pop_front();
                continue;
            }
            let count = self.times.len() as u32;
            if self.next > count + 1 {
                break;
            }
            if self.next == count + 1 {
                self.queue.extend(self.decoder.flush_with_meta());
            } else {
                let s = self
                    .reader
                    .read_sample(self.track, self.next)?
                    .context("Missing video packet")?;
                for n in parse_avcc(&s.bytes, self.length_size) {
                    self.queue.extend(
                        self.decoder
                            .decode_nal_with_meta(&n, self.times[self.next as usize - 1])?,
                    );
                }
            }
            self.next += 1;
        }
        if let Some((f, ts)) = chosen {
            self.current = Some((Arc::new(rgb(&f)), ts))
        }
        if let Some((img, _)) = &self.current {
            Ok(img.clone())
        } else {
            bail!("No decodable frames")
        }
    }
}

fn rgb(f: &Frame) -> RgbImage {
    let shift = f.bit_depth - 8;
    let cw = f.chroma_width();
    let ch = f.chroma_height();
    RgbImage::from_fn(f.width, f.height, |x, y| {
        let i = ((y * ch / f.height) * cw + x * cw / f.width) as usize;
        let l = ((f.sample(&f.y, (y * f.width + x) as usize) >> shift) as f32 - 16.) * 1.164;
        let u = (f.sample(&f.u, i) >> shift) as f32 - 128.;
        let v = (f.sample(&f.v, i) >> shift) as f32 - 128.;
        Rgb([
            (l + 1.596 * v) as u8,
            (l - 0.392 * u - 0.813 * v) as u8,
            (l + 2.017 * u) as u8,
        ])
    })
}

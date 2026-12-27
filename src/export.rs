use crate::{media::*, model::*, render::*};
use anyhow::{Context, Result, ensure};
use image::RgbImage;
use mp4::{AacConfig, AvcConfig, Mp4Config, Mp4Sample, Mp4Writer, TrackConfig};
use rusty_h264_common::YuvFrame;
use rusty_h264_encoder::{Encoder, EncoderConfig, Preset};
use std::{
    io::{BufWriter, Write},
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};

fn i420(im: &RgbImage) -> YuvFrame {
    let (w, h) = (im.width() as usize, im.height() as usize);
    let mut f = YuvFrame::black(w, h);
    for y in (0..h).step_by(2) {
        for x in (0..w).step_by(2) {
            let (mut r, mut g, mut b) = (0, 0, 0);
            for j in y..y + 2 {
                for i in x..x + 2 {
                    let [rr, gg, bb] = im[(i as u32, j as u32)].0.map(i32::from);
                    f.y[j * w + i] = (16 + ((66 * rr + 129 * gg + 25 * bb + 128) >> 8)) as u8;
                    r += rr;
                    g += gg;
                    b += bb;
                }
            }
            let k = (y / 2) * (w / 2) + x / 2;
            f.u[k] = (128 + ((-38 * r - 74 * g + 112 * b + 512) >> 10)) as u8;
            f.v[k] = (128 + ((112 * r - 94 * g - 18 * b + 512) >> 10)) as u8;
        }
    }
    f
}

// MP4 stores length-prefixed escaped NALs. Keep the emulation prevention bytes.
fn nals(data: &[u8]) -> Vec<&[u8]> {
    let mut units = vec![];
    let mut start = 0;
    for (i, w) in data.windows(3).enumerate() {
        if w == [0, 0, 1] {
            let end = if i > 0 && data[i - 1] == 0 { i - 1 } else { i };
            if start > 0 && end > start {
                units.push(&data[start..end])
            }
            start = i + 3;
        }
    }
    if start > 0 && start < data.len() {
        units.push(&data[start..])
    }
    units
}
pub struct Settings {
    pub short: u32,
    pub fps: u32,
    pub qp: u8,
}
pub fn export(
    p: &Project,
    bank: &Bank,
    path: &Path,
    s: &Settings,
    cancel: &AtomicBool,
    progress: impl Fn(f32),
) -> Result<()> {
    ensure!(p.end() > 0., "Timeline is empty");
    p.verify_output(path)?;
    let (w, h) = dimensions(p.aspect, s.short);
    let mut cfg = EncoderConfig::new(w as usize, h as usize);
    cfg.qp = s.qp;
    cfg.framerate = s.fps as f32;
    cfg.preset = Preset::Fast;
    cfg.gop_size = s.fps * 2;
    cfg.level_idc = 42;
    cfg.mbtree = false;
    cfg.lookahead = 0;
    cfg.scenecut = 0;
    cfg.num_ref_frames = 1;
    cfg.bframes = 0;
    cfg.weightp = false;
    let mut enc = Encoder::new(cfg).map_err(|e| anyhow::anyhow!("{e:?}"))?;
    let mut renderer = Renderer::default();
    let mut file = tempfile::NamedTempFile::new_in(path.parent().unwrap_or(Path::new(".")))?;
    let mut mp4 = Mp4Writer::write_start(
        BufWriter::new(&mut file),
        &Mp4Config {
            major_brand: "isom".parse()?,
            minor_version: 512,
            compatible_brands: vec!["isom".parse()?, "avc1".parse()?, "mp41".parse()?],
            timescale: RATE,
        },
    )?;
    let frames = (p.end() * s.fps as f32).ceil() as u32;
    let audio = p
        .clips
        .iter()
        .any(|c| !p.muted[c.lane] && c.asset.is_some_and(|id| !bank[id].pcm.is_empty()));
    let mut aac = ruaac::AacEncoder::new(&ruaac::EncoderOptions::new(RATE, 2).bitrate(160000))?;
    let mut au = vec![];
    let mut samples = 0u64;
    let mut written = 0u64;
    let target = (p.end() as f64 * RATE as f64).round() as u64;
    let mut write_audio = |mux: &mut Mp4Writer<_>, bytes: &[u8]| -> Result<()> {
        if written < target {
            let duration = (target - written).min(1024) as u32;
            mux.write_sample(
                2,
                &Mp4Sample {
                    start_time: written,
                    duration,
                    rendering_offset: 0,
                    is_sync: true,
                    bytes: bytes.to_vec().into(),
                },
            )?;
            written += duration as u64;
        }
        Ok(())
    };
    for i in 0..frames {
        ensure!(!cancel.load(Ordering::Relaxed), "Export cancelled");
        let frame = renderer.render(p, bank, i as f32 / s.fps as f32, s.short)?;
        let bytes = enc.encode(&i420(&frame));
        let units = nals(&bytes);
        if i == 0 {
            let param = |kind: u8| {
                units
                    .iter()
                    .find(|u| u[0] & 31 == kind)
                    .map(|u| u.to_vec())
                    .context("Missing encoder header")
            };
            let mut tr = TrackConfig::from(AvcConfig {
                width: w as u16,
                height: h as u16,
                seq_param_set: param(7)?,
                pic_param_set: param(8)?,
            });
            tr.timescale = s.fps;
            mp4.add_track(&tr)?;
            if audio {
                let mut sound = TrackConfig::from(AacConfig {
                    bitrate: 160000,
                    ..Default::default()
                });
                sound.timescale = RATE;
                mp4.add_track(&sound)?;
            }
        }
        let mut data = vec![];
        let mut key = false;
        for unit in units {
            let ty = unit[0] & 31;
            if ty == 7 || ty == 8 {
                continue;
            }
            key |= ty == 5;
            data.extend((unit.len() as u32).to_be_bytes());
            data.extend(unit);
        }
        ensure!(!data.is_empty(), "Encoder did not emit a frame");
        mp4.write_sample(
            1,
            &Mp4Sample {
                start_time: i as u64,
                duration: 1,
                rendering_offset: 0,
                is_sync: key,
                bytes: data.into(),
            },
        )?;
        while audio && samples < target.min((i as u64 + 1) * RATE as u64 / s.fps as u64) {
            let mut block = [0.; 2048];
            for j in 0..1024 {
                let [l, r] = mix(p, bank, (samples + j as u64) as f64 / RATE as f64);
                block[j] = l;
                block[1024 + j] = r;
            }
            if aac.encode(&block, &mut au)? {
                write_audio(&mut mp4, &au)?
            }
            samples += 1024;
        }
        progress((i + 1) as f32 / frames as f32);
    }
    ensure!(enc.flush().is_empty(), "Unexpected buffered video");
    if audio {
        while aac.finish(&mut au)? {
            write_audio(&mut mp4, &au)?
        }
    }
    mp4.write_end()?;
    mp4.into_writer().flush()?;
    ensure!(!cancel.load(Ordering::Relaxed), "Export cancelled");
    file.persist(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip_mp4() -> Result<()> {
        let d = tempfile::tempdir()?;
        let path = d.path().join("test.mp4");
        let mut p = Project::demo();
        p.clips.retain(|c| c.start == 0.);
        for c in &mut p.clips {
            c.len = 0.5;
            c.fade_in = 0.;
            c.fade_out = 0.
        }
        let bank = p
            .sources
            .iter()
            .map(Asset::load)
            .collect::<Result<Bank>>()?;
        let settings = Settings {
            short: 180,
            fps: 24,
            qp: 23,
        };
        export(&p, &bank, &path, &settings, &AtomicBool::new(false), |_| {})?;
        let a = Asset::load(&Source::File(path.clone()))?;
        assert!((a.len - 0.5).abs() < 0.001);
        assert!(a.peaks.iter().any(|v| *v > 0.02));
        let mut movie = Movie::open(&path)?;
        let end = movie.frame(0.45)?;
        let start = movie.frame(0.)?;
        assert_ne!(end, start);
        assert_eq!(start.dimensions(), (320, 180));
        assert!(export(&p, &bank, &path, &settings, &AtomicBool::new(true), |_| {}).is_err());
        assert!(Movie::open(&path).is_ok());
        Ok(())
    }
}

#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
mod export;
mod media;
mod model;
mod render;
mod ui;
use anyhow::Result;
use eframe::egui::*;
use media::*;
use model::*;
use render::*;
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};

fn load(p: &Project) -> Result<Bank> {
    p.sources.iter().map(Asset::load).collect()
}
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() == 3 && args[0] == "--render" {
        let path = PathBuf::from(&args[1]);
        let (p, bank) = if args[1] == "demo" {
            let p = Project::demo();
            let b = load(&p)?;
            (p, b)
        } else if path.extension().is_some_and(|s| s == "astra") {
            let p = Project::load(&path)?;
            let b = load(&p)?;
            (p, b)
        } else {
            let src = Source::File(path.canonicalize()?);
            let a = Asset::load(&src)?;
            (
                Project {
                    sources: vec![src],
                    clips: vec![Clip::new(Some(0), VIDEO, 0., a.len)],
                    ..Default::default()
                },
                vec![a],
            )
        };
        return export::export(
            &p,
            &bank,
            &PathBuf::from(&args[2]),
            &export::Settings {
                short: 360,
                fps: 30,
                qp: 23,
            },
            &AtomicBool::new(false),
            |_| {},
        );
    }
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_title("AstraCut")
            .with_inner_size([1520., 900.])
            .with_min_inner_size([1080., 680.])
            .with_decorations(false)
            .with_icon(ui::app_icon()),
        ..Default::default()
    };
    eframe::run_native(
        "AstraCut",
        options,
        Box::new(move |cc| {
            ui::style(&cc.egui_ctx);
            let mut app = Studio::new();
            if let Some(file) = args.first() {
                app.open(file.into());
            }
            Ok(Box::new(app))
        }),
    )
    .map_err(|e| anyhow::anyhow!("{e}"))
}

struct AudioStream {
    p: Project,
    bank: Bank,
    start: f64,
    n: u64,
    pair: [f32; 2],
}
impl Iterator for AudioStream {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        let ch = self.n as usize % 2;
        if ch == 0 {
            let t = self.start + (self.n / 2) as f64 / RATE as f64;
            if t >= self.p.end() as f64 {
                return None;
            }
            self.pair = mix(&self.p, &self.bank, t);
        }
        self.n += 1;
        Some(self.pair[ch])
    }
}
impl rodio::Source for AudioStream {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> u16 {
        2
    }
    fn sample_rate(&self) -> u32 {
        RATE
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Dialog {
    None,
    Shortcuts,
    Export,
    New,
    Open,
    Demo,
    Close,
    Message,
    Restore,
}
enum EventMsg {
    Progress(f32),
    Done(Result<PathBuf, String>),
    Imported(Source, Result<Arc<Asset>, String>),
}
type Snapshot = (Project, Bank);
struct Studio {
    p: Project,
    bank: Bank,
    saved: Project,
    file: Option<PathBuf>,
    selected: Option<usize>,
    replaced: bool,
    history: Vec<Snapshot>,
    future: Vec<Snapshot>,
    checkpoint: Option<Snapshot>,
    dirty_at: Option<Instant>,
    autosaved: bool,
    t: f32,
    clock: Option<(Instant, f32)>,
    audio: Option<(rodio::OutputStream, rodio::OutputStreamHandle)>,
    sink: Option<rodio::Sink>,
    silent: bool,
    tab: usize,
    prop: usize,
    rail: usize,
    list: bool,
    expanded: bool,
    snap: bool,
    zoom: f32,
    scroll: f32,
    drag: Option<(Clip, i32)>,
    tiles: std::collections::HashMap<(usize, usize, usize), TextureHandle>,
    thumbs: Vec<Option<TextureHandle>>,
    preview: Option<TextureHandle>,
    renderer: Renderer,
    rendered: Option<(Project, f32)>,
    dialog: Dialog,
    msg: String,
    settings: export::Settings,
    progress: Option<f32>,
    cancel: Arc<AtomicBool>,
    tx: mpsc::Sender<EventMsg>,
    rx: mpsc::Receiver<EventMsg>,
    pending: usize,
}
impl Studio {
    fn new() -> Self {
        let p = Project::demo();
        let bank = load(&p).unwrap();
        let (tx, rx) = mpsc::channel();
        Self {
            saved: p.clone(),
            p,
            bank,
            file: None,
            selected: Some(1),
            replaced: false,
            history: vec![],
            future: vec![],
            checkpoint: None,
            dirty_at: None,
            autosaved: false,
            t: 6.4,
            clock: None,
            audio: None,
            sink: None,
            silent: false,
            tab: 0,
            prop: 0,
            rail: 0,
            list: false,
            expanded: false,
            snap: true,
            zoom: 1.,
            scroll: 0.,
            drag: None,
            tiles: Default::default(),
            thumbs: vec![],
            preview: None,
            renderer: Renderer::default(),
            rendered: None,
            dialog: Dialog::None,
            msg: String::new(),
            settings: export::Settings {
                short: 720,
                fps: 30,
                qp: 23,
            },
            progress: None,
            cancel: Arc::default(),
            tx,
            rx,
            pending: 0,
        }
    }
    fn alert(&mut self, msg: impl ToString) {
        self.msg = msg.to_string();
        self.dialog = Dialog::Message;
    }
    fn reset(&mut self, p: Project, bank: Bank, file: Option<PathBuf>) {
        self.pause();
        self.t = 0.;
        self.file = file;
        self.saved = p.clone();
        self.p = p;
        self.bank = bank;
        self.selected = None;
        self.replaced = true;
        self.history.clear();
        self.future.clear();
        self.checkpoint = None;
        self.thumbs.clear();
        self.tiles.clear();
        self.renderer = Renderer::default();
        self.rendered = None;
        self.scroll = 0.;
        self.zoom = 1.;
        self.tab = 0;
        self.prop = 0;
        self.rail = 0;
        self.autosaved = false;
        self.dirty_at = None;
    }
    fn undo(&mut self, redo: bool) {
        let (from, to) = if redo {
            (&mut self.future, &mut self.history)
        } else {
            (&mut self.history, &mut self.future)
        };
        if let Some((p, b)) = from.pop() {
            self.replaced = true;
            to.push((
                std::mem::replace(&mut self.p, p),
                std::mem::replace(&mut self.bank, b),
            ));
            self.thumbs.clear();
            self.tiles.clear();
            self.rendered = None;
            self.selected = None;
            self.pause();
            self.checkpoint = None;
            self.changed();
        }
    }
    fn changed(&mut self) {
        self.dirty_at = Some(Instant::now());
        self.autosaved = false;
        self.t = self.t.min(self.p.end());
    }
    fn autosave_file() -> PathBuf {
        let root = std::env::var_os("LOCALAPPDATA")
            .or_else(|| std::env::var_os("HOME"))
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        root.join("AstraCut").join("Recovery.astra")
    }
    fn save(&mut self, save_as: bool) -> bool {
        self.pause();
        let path = if save_as { None } else { self.file.clone() }.or_else(|| {
            rfd::FileDialog::new()
                .add_filter("AstraCut", &["astra"])
                .set_file_name(format!("{}.astra", self.p.name))
                .save_file()
        });
        let Some(path) = path else { return false };
        if let Err(e) = self.p.save(&path) {
            self.alert(e);
            return false;
        }
        self.saved = self.p.clone();
        self.file = Some(path);
        self.dirty_at = None;
        self.autosaved = false;
        true
    }
    fn open(&mut self, path: PathBuf) {
        match Project::load(&path).and_then(|p| Ok((load(&p)?, p))) {
            Ok((b, p)) => self.reset(p, b, Some(path)),
            Err(e) => self.alert(format!("Could not open project. Check source paths. {e}")),
        }
    }
    fn request(&mut self, action: Dialog, ctx: &Context) {
        self.pause();
        if self.progress.is_some() {
            return;
        }
        if self.pending > 0 {
            self.alert("Finish the current import or export first.");
            return;
        }
        if self.saved != self.p {
            self.dialog = action
        } else {
            self.proceed(action, ctx)
        }
    }
    fn proceed(&mut self, action: Dialog, ctx: &Context) {
        self.dialog = Dialog::None;
        match action {
            Dialog::New => self.reset(Project::default(), vec![], None),
            Dialog::Demo => {
                let p = Project::demo();
                let b = load(&p).unwrap();
                self.reset(p, b, None);
                self.selected = Some(1);
                self.t = 6.4;
            }
            Dialog::Open => {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("AstraCut", &["astra"])
                    .pick_file()
                {
                    self.open(path)
                }
            }
            Dialog::Restore => {
                let path = Self::autosave_file();
                self.open(path.clone());
                if self.file.as_ref() == Some(&path) {
                    self.file = None;
                    self.saved.name.clear();
                }
            }
            Dialog::Close => {
                self.saved = self.p.clone();
                ctx.send_viewport_cmd(ViewportCommand::Close)
            }
            _ => {}
        }
    }
    fn import(&mut self, paths: Vec<PathBuf>) {
        self.pause();
        let tx = self.tx.clone();
        self.pending += paths.len();
        std::thread::spawn(move || {
            for path in paths {
                let src = Source::File(path.clone());
                let result = std::panic::catch_unwind(|| Asset::load(&src))
                    .unwrap_or_else(|_| Err(anyhow::anyhow!("Decoder failed")))
                    .map_err(|e| format!("{}\n{e}", path.display()));
                let _ = tx.send(EventMsg::Imported(src, result));
            }
        });
    }
    fn browse(&mut self) {
        self.pause();
        let dialog = rfd::FileDialog::new();
        let dialog = if self.tab == 1 {
            dialog.add_filter("Audio", &["mp3", "wav", "flac", "ogg", "m4a", "aac"])
        } else {
            dialog.add_filter(
                "Media",
                &[
                    "mp4", "mov", "m4v", "png", "jpg", "jpeg", "webp", "bmp", "wav", "mp3", "flac",
                    "ogg", "m4a", "aac",
                ],
            )
        };
        if let Some(files) = dialog.pick_files() {
            self.rail = 0;
            self.import(files)
        }
    }
    fn add(&mut self, mut c: Clip) {
        self.pause();
        c.start = c.start.max(0.);
        self.t = c.start;
        self.selected = Some(self.p.clips.len());
        self.prop = if c.lane == AUDIO { 1 } else { 0 };
        self.p.clips.push(c);
    }
    fn add_asset(&mut self, id: usize, overlay: bool) {
        let asset = &self.bank[id];
        let lane = if asset.audio_only() {
            AUDIO
        } else if overlay {
            OVERLAY
        } else {
            VIDEO
        };
        let start = if lane == VIDEO {
            self.p
                .clips
                .iter()
                .filter(|c| c.lane == lane)
                .map(Clip::end)
                .fold(0., f32::max)
        } else {
            self.t
        };
        let mut c = Clip::new(Some(id), lane, start, asset.len);
        if lane == OVERLAY {
            c.scale = 42.;
            c.x = 25.;
            c.y = 22.;
        }
        self.add(c);
    }
    fn split(&mut self) {
        self.pause();
        let target = self
            .selected
            .filter(|&i| self.p.clips[i].active(self.t))
            .or_else(|| {
                self.p
                    .clips
                    .iter()
                    .position(|c| c.lane == VIDEO && c.active(self.t))
            });
        if let Some(i) = target
            && self.p.split(i, self.t)
        {
            self.selected = Some(i + 1)
        }
    }
    fn duplicate(&mut self) {
        if let Some(i) = self.selected {
            let mut c = self.p.clips[i].clone();
            c.start = c.end();
            self.add(c)
        }
    }
    fn remove(&mut self) {
        if let Some(i) = self.selected.take() {
            self.pause();
            self.p.clips.remove(i);
        }
    }
    fn pause(&mut self) {
        self.clock = None;
        self.sink = None;
    }
    fn play(&mut self) {
        if self.clock.is_some() {
            self.pause();
            return;
        }
        if self.p.end() == 0. {
            return;
        }
        if self.t >= self.p.end() {
            self.t = 0.
        }
        if !self.silent {
            if self.audio.is_none() {
                self.audio = rodio::OutputStream::try_default().ok()
            }
            if let Some((_, h)) = &self.audio
                && let Ok(sink) = rodio::Sink::try_new(h)
            {
                sink.append(AudioStream {
                    p: self.p.clone(),
                    bank: self.bank.clone(),
                    start: self.t as f64,
                    n: 0,
                    pair: [0.; 2],
                });
                self.sink = Some(sink);
            }
        }
        self.clock = Some((Instant::now(), self.t));
    }
    fn seek(&mut self, t: f32) {
        self.pause();
        self.t = t.clamp(0., self.p.end())
    }
    fn start_export(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("MP4", &["mp4"])
            .set_file_name(format!("{}.mp4", self.p.name))
            .save_file()
        {
            let p = self.p.clone();
            let b = self.bank.clone();
            let tx = self.tx.clone();
            self.progress = Some(0.);
            self.cancel = Arc::default();
            let cancel = self.cancel.clone();
            let s = export::Settings {
                short: self.settings.short,
                fps: self.settings.fps,
                qp: self.settings.qp,
            };
            std::thread::spawn(move || {
                let result = std::panic::catch_unwind(|| {
                    export::export(&p, &b, &path, &s, &cancel, |f| {
                        let _ = tx.send(EventMsg::Progress(f));
                    })
                })
                .unwrap_or_else(|_| Err(anyhow::anyhow!("Encoder failed")));
                let _ = tx.send(EventMsg::Done(
                    result.map(|_| path).map_err(|e| e.to_string()),
                ));
            });
        }
    }
    fn hotkeys(&mut self, ctx: &Context) {
        if ctx.wants_keyboard_input() {
            return;
        }
        let key = |k| ctx.input(|i| i.key_pressed(k));
        if key(Key::Escape) {
            self.expanded = false
        }
        if ctx.input(|i| i.modifiers.command) {
            if key(Key::Z) {
                self.undo(ctx.input(|i| i.modifiers.shift))
            }
            if key(Key::Y) {
                self.undo(true)
            }
            if key(Key::S) {
                self.save(ctx.input(|i| i.modifiers.shift));
            }
            if key(Key::O) {
                self.request(Dialog::Open, ctx)
            }
            if key(Key::N) {
                self.request(Dialog::New, ctx)
            }
            if key(Key::I) {
                self.browse()
            }
            if key(Key::B) {
                self.split()
            }
            if key(Key::D) {
                self.duplicate()
            }
            if key(Key::E) {
                self.pause();
                self.dialog = Dialog::Export
            }
        } else {
            if key(Key::Space) {
                self.play()
            }
            if key(Key::Delete) || key(Key::Backspace) {
                self.remove()
            }
            if key(Key::ArrowLeft) {
                self.seek(self.t - 1. / 30.)
            }
            if key(Key::ArrowRight) {
                self.seek(self.t + 1. / 30.)
            }
            if key(Key::Home) {
                self.seek(0.)
            }
            if key(Key::End) {
                self.seek(self.p.end())
            }
            if key(Key::F) {
                self.expanded = !self.expanded
            }
        }
    }
}
impl eframe::App for Studio {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        let logical = ctx.screen_rect().size() * ctx.zoom_factor();
        let zoom = (logical.x / 1560.).min(logical.y / 890.).clamp(1., 2.);
        if (zoom - ctx.zoom_factor()).abs() > 0.015 {
            ctx.set_zoom_factor(zoom);
        }
        if ctx.input(|i| i.viewport().close_requested())
            && (self.saved != self.p || self.progress.is_some() || self.pending > 0)
        {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            if self.progress.is_none() {
                self.request(Dialog::Close, ctx)
            }
        }
        self.replaced = false;
        let before = (self.p.clone(), self.bank.clone());
        if self.dialog == Dialog::None {
            self.hotkeys(ctx)
        }
        while let Ok(e) = self.rx.try_recv() {
            match e {
                EventMsg::Progress(f) => self.progress = Some(f),
                EventMsg::Done(r) => {
                    self.progress = None;
                    self.alert(match r {
                        Ok(path) => format!("Export complete\n{}", path.display()),
                        Err(e) => e,
                    });
                }
                EventMsg::Imported(src, result) => {
                    self.pending -= 1;
                    match result {
                        Ok(a) => {
                            self.bank.push(a);
                            self.p.sources.push(src);
                            if self.p.clips.is_empty() {
                                self.add_asset(self.bank.len() - 1, false)
                            }
                        }
                        Err(e) => self.alert(e),
                    }
                }
            }
        }
        if self.dialog == Dialog::None {
            let paths: Vec<_> = ctx.input(|i| {
                i.raw
                    .dropped_files
                    .iter()
                    .filter_map(|f| f.path.clone())
                    .collect()
            });
            if !paths.is_empty() {
                self.tab = 0;
                self.rail = 0;
                self.import(paths)
            }
        }
        if let Some((instant, start)) = self.clock {
            self.t = start + instant.elapsed().as_secs_f32();
            if self.t >= self.p.end() {
                self.seek(self.p.end())
            }
            ctx.request_repaint_after(Duration::from_millis(12));
        }
        if self.pending > 0 || self.progress.is_some() {
            ctx.request_repaint_after(Duration::from_millis(50))
        }
        CentralPanel::default()
            .frame(Frame::none().fill(Color32::from_rgb(9, 9, 11)))
            .show(ctx, |ui| {
                if self.dialog != Dialog::None {
                    ui.disable()
                }
                self.workspace(ui);
            });
        self.dialogs(ctx);
        if !self.replaced && self.p != before.0 {
            if self.checkpoint.is_none() {
                self.checkpoint = Some(before)
            }
            self.changed();
            self.pause();
            ctx.request_repaint();
        }
        if !ctx.input(|i| i.pointer.primary_down())
            && let Some(s) = self.checkpoint.take()
        {
            if self.history.len() >= 80 {
                self.history.remove(0);
            }
            self.history.push(s);
            self.future.clear();
        }
        if let Some(last) = self.dirty_at {
            if last.elapsed() > Duration::from_secs(2) {
                let file = Self::autosave_file();
                let _ = std::fs::create_dir_all(file.parent().unwrap());
                self.autosaved = self.p.save(&file).is_ok();
                self.dirty_at = None;
                ctx.request_repaint();
            } else {
                ctx.request_repaint_after(Duration::from_secs(2))
            }
        }
    }
}

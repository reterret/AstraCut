use super::*;
use Color32 as C;
use egui_phosphor::regular as ic;
const CC: Align2 = Align2::CENTER_CENTER;
const LC: Align2 = Align2::LEFT_CENTER;
mod inspector;
mod library;
mod timeline;

const CYAN: C = C::from_rgb(0, 220, 228);
const FG: C = C::from_rgb(238, 238, 241);
const DIM: C = C::from_rgb(160, 161, 169);
const PANEL: C = C::from_rgb(29, 29, 31);
const HEADER: C = C::from_rgb(41, 41, 45);
const BUTTON: C = C::from_rgb(53, 53, 58);
const LINE: C = C::from_rgb(56, 56, 60);
const CLEAR: C = C::TRANSPARENT;
fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}
fn center(p: Pos2, w: f32, h: f32) -> Rect {
    Rect::from_center_size(p, vec2(w, h))
}
fn label(ui: &Ui, pos: Pos2, align: Align2, text: impl ToString, size: f32, color: C) {
    ui.painter()
        .text(pos, align, text, FontId::proportional(size), color);
}
fn bold(ui: &Ui, pos: Pos2, align: Align2, text: impl ToString, size: f32, color: C) {
    ui.painter().text(
        pos,
        align,
        text,
        FontId::new(size, FontFamily::Name("heading".into())),
        color,
    );
}
fn fill(ui: &Ui, r: Rect, rad: f32, c: C) {
    ui.painter().rect_filled(r, rad, c);
}
fn line(ui: &Ui, a: Pos2, b: Pos2, c: C) {
    ui.painter().line_segment([a, b], (1., c));
}
fn hit(ui: &Ui, r: Rect, tip: &str) -> Response {
    ui.interact(
        r,
        ui.id().with((r.left().to_bits(), r.top().to_bits(), tip)),
        Sense::click(),
    )
    .on_hover_cursor(CursorIcon::PointingHand)
}
fn btn(ui: &Ui, r: Rect, name: &str, size: f32, fg: C, bg: C, tip: &str) -> bool {
    let resp = hit(ui, r, name);
    fill(
        ui,
        r,
        5.,
        if resp.hovered() {
            if bg == CYAN {
                C::from_rgb(63, 240, 243)
            } else {
                C::from_rgb(72, 72, 78)
            }
        } else {
            bg
        },
    );
    label(ui, r.center(), CC, name, size, fg);
    let clicked = resp.clicked();
    if !tip.is_empty() {
        resp.on_hover_text(tip);
    }
    clicked
}
fn icon(ui: &Ui, x: f32, y: f32, s: &str, tip: &str) -> bool {
    btn(ui, center(pos2(x, y), 30., 29.), s, 19., FG, CLEAR, tip)
}
fn pane(ui: &Ui, r: Rect, h: f32) {
    fill(ui, r, 9., PANEL);
    ui.painter().rect_filled(
        rect(r.left(), r.top(), r.width(), h),
        Rounding {
            nw: 9.,
            ne: 9.,
            sw: 0.,
            se: 0.,
        },
        HEADER,
    );
    line(
        ui,
        r.min + vec2(0., h),
        r.right_top() + vec2(0., h),
        C::BLACK,
    );
}
fn sub(ui: &mut Ui, r: Rect, id: &str) -> Ui {
    let mut u = ui.new_child(
        UiBuilder::new()
            .id_salt(id)
            .max_rect(r)
            .layout(Layout::top_down(Align::Min)),
    );
    u.set_clip_rect(r.intersect(ui.clip_rect()));
    u
}
fn time(t: f32) -> String {
    let s = t.max(0.) as u32;
    format!("{:02}:{:02}", s / 60, s % 60)
}
fn tc(t: f32) -> String {
    format!("{}:{:02}", time(t), (t * 30.) as u32 % 30)
}
fn logo(x: f32, y: f32) -> bool {
    let l = 0.5 + (y - 0.09) * 0.47;
    ((x - 0.5).abs() < (l - 0.5) && ((x - 0.5).abs() > l - 0.69 || y < 0.43) && y < 0.88)
        || (y > 0.59 && y < 0.74 && x > 0.28 && x < 0.67)
}
pub fn app_icon() -> IconData {
    let rgba = (0..64 * 64)
        .flat_map(|i| {
            if logo((i % 64) as f32 / 64., (i / 64) as f32 / 64.) {
                CYAN.to_array()
            } else {
                [20, 20, 23, 255]
            }
        })
        .collect();
    IconData {
        width: 64,
        height: 64,
        rgba,
    }
}
pub fn style(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
    if let Ok(bytes) = std::fs::read("C:/Windows/Fonts/segoeui.ttf") {
        fonts
            .font_data
            .insert("Segoe".into(), FontData::from_owned(bytes));
        fonts
            .families
            .get_mut(&FontFamily::Proportional)
            .unwrap()
            .insert(0, "Segoe".into());
    }
    if let Ok(data) = std::fs::read("C:/Windows/Fonts/seguisb.ttf") {
        fonts
            .font_data
            .insert("Semibold".into(), FontData::from_owned(data));
        let mut family = fonts.families[&FontFamily::Proportional].clone();
        family.insert(0, "Semibold".into());
        fonts
            .families
            .insert(FontFamily::Name("heading".into()), family);
    } else {
        fonts.families.insert(
            FontFamily::Name("heading".into()),
            fonts.families[&FontFamily::Proportional].clone(),
        );
    }
    ctx.set_fonts(fonts);
    ctx.set_theme(ThemePreference::Dark);
    let mut v = Visuals::dark();
    v.panel_fill = PANEL;
    v.window_fill = PANEL;
    v.override_text_color = Some(FG);
    v.widgets.inactive.bg_fill = BUTTON;
    v.widgets.inactive.weak_bg_fill = BUTTON;
    v.widgets.active.bg_fill = CYAN;
    v.selection.bg_fill = C::from_rgb(0, 120, 130);
    v.selection.stroke = Stroke::new(1.0f32, FG);
    v.extreme_bg_color = C::from_rgb(18, 18, 20);
    v.window_rounding = 10.0f32.into();
    v.window_stroke = Stroke::new(1.0f32, LINE);
    v.window_highlight_topmost = false;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0f32, LINE);
    v.widgets.hovered.bg_fill = C::from_gray(68);
    v.widgets.hovered.weak_bg_fill = C::from_gray(68);
    for w in [
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
    ] {
        w.bg_stroke = Stroke::NONE;
        w.rounding = Rounding::same(5.);
        w.expansion = 0.;
    }
    ctx.all_styles_mut(|s| {
        s.visuals = v.clone();
        s.spacing.interact_size.y = 25.;
        s.spacing.window_margin = Margin::same(18.);
        s.text_styles
            .insert(TextStyle::Body, FontId::proportional(13.5));
        s.spacing.button_padding = vec2(10., 6.);
        s.spacing.item_spacing = vec2(7., 8.);
        s.text_styles
            .insert(TextStyle::Button, FontId::proportional(14.));
    });
}
impl Studio {
    pub(super) fn workspace(&mut self, ui: &mut Ui) {
        let full = ui.max_rect();
        let w = full.width();
        let h = full.height();
        self.top(ui, w);
        while self.thumbs.len() < self.bank.len() {
            let a = &self.bank[self.thumbs.len()];
            self.thumbs.push(a.thumb.as_ref().map(|im| {
                ui.ctx().load_texture(
                    &a.name,
                    ColorImage::from_rgb([im.width() as usize, im.height() as usize], im),
                    TextureOptions::LINEAR,
                )
            }));
        }
        let top = 44.;
        let bottom = (h * 0.37).clamp(258., h.max(680.) * 0.44);
        if self.expanded {
            self.monitor(ui, rect(7., top, w - 14., h - top - 7.));
            return;
        }
        let ph = h - top - bottom - 14.;
        let lib = (w * 0.343).max(390.);
        let ins = (w * 0.228).max(263.);
        self.library(ui, rect(7., top, lib, ph));
        self.inspect(ui, rect(w - 7. - ins, top, ins, ph));
        self.timeline(ui, rect(7., h - bottom - 7., w - 14., bottom));
        self.monitor(ui, rect(14. + lib, top, w - lib - ins - 28., ph));
    }
    fn top(&mut self, ui: &mut Ui, w: f32) {
        let ctx = ui.ctx().clone();
        let y = 22.;
        let max = || {
            let m = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
            ctx.send_viewport_cmd(ViewportCommand::Maximized(!m))
        };
        let drag = ui.interact(
            rect(0., 0., w, 43.),
            Id::new("titlebar"),
            Sense::click_and_drag(),
        );
        if drag.drag_started() {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag)
        }
        if drag.double_clicked() {
            max()
        }
        let painter = ui.painter();
        painter.add(Shape::line(
            vec![pos2(14., 31.), pos2(24., 12.), pos2(34., 31.)],
            Stroke::new(4.0f32, CYAN),
        ));
        line(ui, pos2(18., 26.), pos2(28., 26.), CYAN);
        line(ui, pos2(18., 27.), pos2(28., 27.), CYAN);
        bold(ui, pos2(41., 21.), LC, "AstraCut", 18., FG);
        let mut menu = sub(ui, rect(128., 8., 86., 30.), "menu");
        menu.spacing_mut().button_padding = vec2(10., 4.);
        menu.menu_button(format!("Menu  {}", ic::CARET_DOWN), |ui| {
            ui.set_min_width(196.);
            for (index, s) in [
                "New project         Ctrl+N",
                "Open project       Ctrl+O",
                "Save                     Ctrl+S",
                "Save as…",
                "Import media      Ctrl+I",
                "Open demo",
                "Recover autosave",
            ]
            .iter()
            .enumerate()
            {
                if ui.button(*s).clicked() {
                    ui.close_menu();
                    match index {
                        0 => self.request(Dialog::New, &ctx),
                        1 => self.request(Dialog::Open, &ctx),
                        2 | 3 => {
                            self.save(index == 3);
                        }
                        4 => self.browse(),
                        5 => self.request(Dialog::Demo, &ctx),
                        _ => self.request(Dialog::Restore, &ctx),
                    }
                }
            }
        });
        let status = if self.pending > 0 {
            "Importing…"
        } else if self.autosaved {
            "Autosaved locally"
        } else if self.saved != self.p {
            "Unsaved edits"
        } else if self.file.is_some() {
            "Saved locally"
        } else {
            "Local project"
        };
        label(
            ui,
            pos2(219., y),
            LC,
            if self.dirty_at.is_some() {
                ic::CLOCK
            } else {
                ic::CHECK_CIRCLE
            },
            18.,
            CYAN,
        );
        label(ui, pos2(242., y), LC, status, 13., DIM);
        let name_rect = center(pos2(w / 2., y), 196., 30.);
        let mut name = sub(ui, name_rect, "name");
        name.add_sized(
            name_rect.size(),
            TextEdit::singleline(&mut self.p.name)
                .frame(false)
                .horizontal_align(Align::Center)
                .vertical_align(Align::Center)
                .font(FontId::proportional(15.))
                .hint_text("Untitled"),
        )
        .on_hover_text("Rename project");
        if btn(
            ui,
            rect(w - 350., 8., 100., 28.),
            &format!("{}  Shortcut", ic::KEYBOARD),
            14.,
            FG,
            BUTTON,
            "Keyboard shortcuts",
        ) {
            self.dialog = Dialog::Shortcuts
        }
        if btn(
            ui,
            rect(w - 232., 8., 95., 28.),
            &format!("{}  Export", ic::EXPORT),
            14.,
            C::BLACK,
            CYAN,
            "Export MP4   Ctrl+E",
        ) {
            self.pause();
            self.dialog = Dialog::Export
        }
        if icon(ui, w - 103., y, ic::MINUS, "Minimize") {
            ctx.send_viewport_cmd(ViewportCommand::Minimized(true))
        }
        if icon(ui, w - 63., y, ic::SQUARE, "Maximize or restore") {
            max()
        }
        if icon(ui, w - 23., y, ic::X, "Close") {
            self.request(Dialog::Close, &ctx)
        }
    }
    fn monitor(&mut self, ui: &mut Ui, r: Rect) {
        pane(ui, r, 49.);
        bold(ui, r.min + vec2(15., 24.), LC, "Monitor", 15., FG);
        let x = r.center().x;
        let y = r.bottom() - 24.;
        if icon(
            ui,
            r.right() - 24.,
            r.top() + 24.,
            if self.silent {
                ic::SPEAKER_SLASH
            } else {
                ic::SPEAKER_HIGH
            },
            "Toggle preview sound",
        ) {
            self.silent = !self.silent;
            if self.clock.is_some() {
                self.pause();
                self.play()
            }
        }
        let view = rect(
            r.left() + 7.,
            r.top() + 51.,
            r.width() - 14.,
            r.height() - 117.,
        );
        let ratio = ASPECTS[self.p.aspect].1;
        let w = view.width().min(view.height() * ratio);
        let frame = center(view.center(), w, w / ratio);
        fill(ui, frame, 0., C::BLACK);
        let seek = rect(r.left() + 12., r.bottom() - 64., r.width() - 24., 16.);
        let bar = ui
            .interact(seek, Id::new("seek"), Sense::click_and_drag())
            .on_hover_cursor(CursorIcon::PointingHand);
        if (bar.clicked() || bar.dragged())
            && let Some(pt) = bar.interact_pointer_pos()
        {
            self.seek((pt.x - seek.left()) / seek.width() * self.p.end())
        }
        let a = seek.left_center();
        let b = seek.right_center();
        let knob = a.lerp(b, self.t / self.p.end().max(0.01));
        ui.painter().line_segment([a, b], (2., BUTTON));
        ui.painter().line_segment([a, knob], (2., CYAN));
        ui.painter().circle_filled(knob, 4., FG);
        let compact = r.width() < 485.;
        label(ui, pos2(r.left() + 12., y), LC, tc(self.t), 13., CYAN);
        if !compact {
            label(
                ui,
                pos2(r.left() + 78., y),
                LC,
                format!("/  {}", tc(self.p.end())),
                13.,
                DIM,
            )
        }
        if icon(ui, x - 39., y, ic::SKIP_BACK, "Previous edit") {
            self.seek(
                self.p
                    .clips
                    .iter()
                    .filter(|c| c.lane == VIDEO && c.start < self.t - 0.05)
                    .map(|c| c.start)
                    .fold(0., f32::max),
            )
        }
        if btn(
            ui,
            center(pos2(x, y), 34., 34.),
            if self.clock.is_some() {
                ic::PAUSE
            } else {
                ic::PLAY
            },
            24.,
            FG,
            CLEAR,
            "Play / pause   Space",
        ) {
            self.play()
        }
        if icon(ui, x + 39., y, ic::SKIP_FORWARD, "Next edit") {
            self.seek(
                self.p
                    .clips
                    .iter()
                    .filter(|c| c.lane == VIDEO && c.start > self.t + 0.05)
                    .map(|c| c.start)
                    .fold(self.p.end(), f32::min),
            )
        }
        let ratio_button = center(pos2(r.right() - 70., y), 44., 22.);
        ui.painter().rect_stroke(ratio_button, 4., (1., DIM));
        if btn(
            ui,
            ratio_button,
            ASPECTS[self.p.aspect].0,
            12.,
            FG,
            CLEAR,
            "Cycle canvas aspect ratio",
        ) {
            self.p.aspect = (self.p.aspect + 1) % 3
        }
        if icon(
            ui,
            r.right() - 23.,
            y,
            if self.expanded {
                ic::CORNERS_IN
            } else {
                ic::CORNERS_OUT
            },
            "Expand monitor   F",
        ) {
            self.expanded = !self.expanded;
            self.rendered = None;
        }
        if self.p.clips.is_empty() {
            label(
                ui,
                frame.center(),
                CC,
                "Add media to the timeline",
                15.,
                DIM,
            );
            return;
        }
        let t = self.t.min((self.p.end() - 0.001).max(0.));
        if self
            .rendered
            .as_ref()
            .is_none_or(|(p, old)| *old != t || *p != self.p)
        {
            self.rendered = Some((self.p.clone(), t));
            match self.renderer.render(
                &self.p,
                &self.bank,
                t,
                if self.expanded { 720 } else { 432 },
            ) {
                Ok(im) => {
                    let img =
                        ColorImage::from_rgb([im.width() as usize, im.height() as usize], &im);
                    if let Some(tex) = &mut self.preview {
                        tex.set(img, TextureOptions::LINEAR)
                    } else {
                        self.preview = Some(ui.ctx().load_texture(
                            "preview",
                            img,
                            TextureOptions::LINEAR,
                        ))
                    }
                }
                Err(e) => {
                    self.pause();
                    self.preview = None;
                    self.alert(e)
                }
            }
        }
        if let Some(tex) = &self.preview {
            ui.painter()
                .image(tex.id(), frame, rect(0., 0., 1., 1.), C::WHITE);
        }
        if let Some(i) = self.selected {
            let c = &mut self.p.clips[i];
            if c.active(t) && c.lane != AUDIO {
                let drag = ui
                    .interact(frame, Id::new("position"), Sense::drag())
                    .on_hover_cursor(CursorIcon::Grab);
                if drag.dragged() {
                    c.x = (c.x + drag.drag_delta().x / w * 100.).clamp(-100., 100.);
                    c.y = (c.y + drag.drag_delta().y / frame.height() * 100.).clamp(-100., 100.)
                }
            }
        }
    }
}
fn choose<T: Copy + PartialEq>(
    ui: &mut Ui,
    row: Rect,
    name: &str,
    choices: &[(T, &str)],
    value: &mut T,
) {
    label(ui, row.left_center(), LC, name, 13.5, DIM);
    let area = rect(row.left() + 95., row.top(), row.width() - 95., row.height());
    fill(ui, area, 6., C::from_rgb(19, 19, 22));
    let w = area.width() / choices.len() as f32;
    for (i, (v, title)) in choices.iter().enumerate() {
        let b = rect(area.left() + i as f32 * w, area.top(), w, area.height()).shrink(3.);
        let selected = *v == *value;
        if btn(
            ui,
            b,
            title,
            13.,
            if selected { CYAN } else { FG },
            if selected {
                C::from_rgb(34, 66, 71)
            } else {
                CLEAR
            },
            "",
        ) {
            *value = *v
        }
    }
}
impl Studio {
    fn export_dialog(&mut self, ui: &mut Ui) {
        let (r, _) = ui.allocate_exact_size(vec2(698., 212.), Sense::hover());
        let poster = rect(r.left(), r.top() + 7., 269., 151.);
        fill(ui, poster, 7., C::BLACK);
        if let Some(tex) = &self.preview
            && !self.p.clips.is_empty()
        {
            let a = tex.aspect_ratio();
            let w = poster.width().min(a * poster.height());
            Image::new(tex)
                .rounding(7.)
                .paint_at(ui, center(poster.center(), w, w / a));
        }
        let (w, h) = dimensions(self.p.aspect, self.settings.short);
        let left = poster.left_bottom() + vec2(0., 18.);
        bold(
            ui,
            left,
            LC,
            self.p.name.chars().take(29).collect::<String>(),
            14.5,
            FG,
        );
        label(
            ui,
            left + vec2(0., 22.),
            LC,
            format!(
                "{} × {}    •    {}    •    {}",
                w,
                h,
                ASPECTS[self.p.aspect].0,
                tc(self.p.end())
            ),
            13.,
            DIM,
        );
        let x = r.left() + 300.;
        let row = |k: f32| rect(x, r.top() + k * 44., r.right() - x, 36.);
        label(ui, row(0.).left_center(), LC, "Format", 13.5, DIM);
        bold(
            ui,
            row(0.).left_center() + vec2(98., 0.),
            LC,
            "MP4    /    H.264",
            14.,
            FG,
        );
        let sound = self.p.clips.iter().any(|c| {
            !self.p.muted[c.lane] && c.asset.is_some_and(|id| !self.bank[id].pcm.is_empty())
        });
        label(
            ui,
            row(0.).right_center(),
            Align2::RIGHT_CENTER,
            if sound { "AAC stereo" } else { "Video only" },
            13.,
            DIM,
        );
        choose(
            ui,
            row(1.),
            "Resolution",
            &[(360, "360p"), (540, "540p"), (720, "720p"), (1080, "1080p")],
            &mut self.settings.short,
        );
        choose(
            ui,
            row(2.),
            "Frame rate",
            &[
                (24, "24 fps"),
                (25, "25 fps"),
                (30, "30 fps"),
                (60, "60 fps"),
            ],
            &mut self.settings.fps,
        );
        choose(
            ui,
            row(3.),
            "Quality",
            &[(28, "Compact"), (23, "Standard"), (18, "High")],
            &mut self.settings.qp,
        );
        let note = if self.p.clips.is_empty() {
            "Add a clip before exporting."
        } else {
            "Choose the file location in the next step."
        };
        label(ui, row(4.).left_center(), LC, note, 13., DIM);
    }
    pub(super) fn dialogs(&mut self, ctx: &Context) {
        if self.dialog == Dialog::None {
            return;
        }
        let (title, logo, width) = match self.dialog {
            Dialog::Shortcuts => ("Keyboard shortcuts", ic::KEYBOARD, 435.),
            Dialog::Export => ("Export video", ic::EXPORT, 698.),
            Dialog::Message => ("AstraCut", ic::INFO, 410.),
            _ => ("Save changes?", ic::FLOPPY_DISK, 390.),
        };
        let busy = self.progress.is_some();
        if !busy && ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.dialog = Dialog::None;
            return;
        }
        Window::new(title)
            .title_bar(false)
            .id(Id::new(("dialog", title)))
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .resizable(false)
            .collapsible(false)
            .fixed_size(vec2(width, 0.))
            .show(ctx, |ui| {
                ui.set_width(width);
                let (head, _) = ui.allocate_exact_size(vec2(width, 30.), Sense::hover());
                label(ui, head.left_center(), LC, logo, 21., CYAN);
                bold(ui, head.left_center() + vec2(31., 0.), LC, title, 18., FG);
                if !busy && icon(ui, head.right() - 14., head.center().y, ic::X, "Close") {
                    self.dialog = Dialog::None;
                    return;
                }
                ui.separator();
                match self.dialog {
                    Dialog::Message => {
                        ui.add_space(6.);
                        ui.label(&self.msg);
                        ui.add_space(10.);
                    }
                    Dialog::Shortcuts => {
                        for (s, k) in [
                            ("New / open / save", "Ctrl + N / O / S"),
                            ("Import media", "Ctrl + I"),
                            ("Play or pause", "Space"),
                            ("Step backward / forward", "Left / Right"),
                            ("Jump to ends", "Home / End"),
                            ("Split at playhead", "Ctrl + B"),
                            ("Duplicate clip", "Ctrl + D"),
                            ("Remove clip", "Delete"),
                            ("Undo / redo", "Ctrl + Z / Y"),
                            ("Expand monitor", "F"),
                            ("Export", "Ctrl + E"),
                        ] {
                            let (row, _) = ui.allocate_exact_size(vec2(width, 24.), Sense::hover());
                            label(ui, row.left_center(), LC, s, 14., FG);
                            let w = k.len() as f32 * 7.1 + 20.;
                            let badge = rect(row.right() - w, row.top(), w, 24.);
                            fill(ui, badge, 4., BUTTON);
                            label(ui, badge.center(), CC, k, 12.5, FG);
                        }
                        ui.separator();
                        ui.colored_label(
                            DIM,
                            "Drag clip edges to trim. Drag the preview to reposition a layer.",
                        );
                    }
                    Dialog::Export => {
                        if let Some(f) = self.progress {
                            ui.add_space(12.);
                            ui.label(format!(
                                "Rendering {}     •     {:.0}%",
                                self.p.name,
                                f * 100.
                            ));
                            ui.add(ProgressBar::new(f).desired_height(7.).fill(CYAN));
                            ui.add_space(12.);
                        } else {
                            self.export_dialog(ui)
                        }
                    }
                    _ => {
                        ui.add_space(8.);
                        ui.label(format!("Save edits to {} before continuing?", self.p.name));
                        ui.add_space(10.);
                    }
                }
                ui.separator();
                let (foot, _) = ui.allocate_exact_size(vec2(width, 34.), Sense::hover());
                let right = foot.right();
                let action = self.dialog;
                if busy {
                    if btn(
                        ui,
                        rect(right - 135., foot.top(), 135., 34.),
                        "Cancel export",
                        14.,
                        FG,
                        BUTTON,
                        "",
                    ) {
                        self.cancel.store(true, Ordering::Relaxed)
                    }
                } else {
                    let text = match action {
                        Dialog::Export => "Export MP4",
                        Dialog::Message => "OK",
                        Dialog::Shortcuts => "Done",
                        _ => "Save",
                    };
                    if action != Dialog::Message && action != Dialog::Shortcuts {
                        if btn(
                            ui,
                            rect(right - 220., foot.top(), 93., 34.),
                            "Cancel",
                            14.,
                            FG,
                            BUTTON,
                            "",
                        ) {
                            self.dialog = Dialog::None
                        }
                        if action != Dialog::Export
                            && btn(
                                ui,
                                rect(foot.left(), foot.top(), 80., 34.),
                                "Discard",
                                14.,
                                DIM,
                                CLEAR,
                                "",
                            )
                        {
                            self.proceed(action, ctx)
                        }
                    }
                    let enabled = action != Dialog::Export || !self.p.clips.is_empty();
                    if btn(
                        ui,
                        rect(right - 116., foot.top(), 116., 34.),
                        text,
                        14.,
                        C::BLACK,
                        if enabled { CYAN } else { DIM },
                        "",
                    ) && enabled
                    {
                        match action {
                            Dialog::Message | Dialog::Shortcuts => self.dialog = Dialog::None,
                            Dialog::Export => self.start_export(),
                            _ => {
                                if self.save(false) {
                                    self.proceed(action, ctx)
                                }
                            }
                        }
                    }
                }
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn frame(ctx: &Context, app: &mut Studio, events: Vec<Event>) {
        let input = RawInput {
            screen_rect: Some(rect(0., 0., 1520., 900.)),
            events,
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            CentralPanel::default()
                .frame(Frame::none())
                .show(ctx, |ui| app.workspace(ui));
            app.dialogs(ctx);
        });
    }
    fn click(ctx: &Context, app: &mut Studio, x: f32, y: f32) {
        let pos = pos2(x, y);
        for pressed in [true, false] {
            frame(
                ctx,
                app,
                vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    },
                ],
            );
        }
        frame(ctx, app, vec![]);
    }
    #[test]
    fn editor_controls() {
        let ctx = Context::default();
        style(&ctx);
        let mut app = Studio::new();
        frame(&ctx, &mut app, vec![]);
        frame(&ctx, &mut app, vec![]);
        let n = app.p.clips.len();
        click(&ctx, &mut app, 170., 66.);
        assert_eq!(app.tab, 2);
        click(&ctx, &mut app, 202., 182.);
        assert_eq!(app.p.clips.len(), n + 1);
        assert_eq!(app.p.clips[n].text, "Default text");
        click(&ctx, &mut app, 703., 752.);
        assert_eq!(app.selected, Some(1));
        click(&ctx, &mut app, 154., 579.);
        assert_eq!(app.p.clips.len(), n + 2);
        click(&ctx, &mut app, 1341., 21.);
        assert!(app.dialog == Dialog::Export);
    }
    #[test]
    fn drag_to_overlay() {
        let ctx = Context::default();
        style(&ctx);
        let mut app = Studio::new();
        frame(&ctx, &mut app, vec![]);
        frame(&ctx, &mut app, vec![]);
        let pos = pos2(187., 190.);
        frame(
            &ctx,
            &mut app,
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed: true,
                    modifiers: Modifiers::NONE,
                },
            ],
        );
        frame(&ctx, &mut app, vec![Event::PointerMoved(pos2(223., 222.))]);
        let pos = pos2(607., 647.);
        frame(&ctx, &mut app, vec![Event::PointerMoved(pos)]);
        frame(
            &ctx,
            &mut app,
            vec![Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::NONE,
            }],
        );
        let c = app.p.clips.last().unwrap();
        assert_eq!(c.asset, Some(0));
        assert_eq!(c.lane, OVERLAY);
    }
}

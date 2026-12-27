use super::*;
fn heading(ui: &mut Ui, name: &str) -> bool {
    ui.add_space(3.);
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 24.), Sense::hover());
    let symbol = match name {
        "Position & size" => ic::CORNERS_OUT,
        "Filters" => ic::CIRCLES_THREE,
        "Effects" => ic::SPARKLE,
        "Color" => ic::SLIDERS_HORIZONTAL,
        "Volume" => ic::SPEAKER_HIGH,
        "Fades" => ic::GRADIENT,
        _ => ic::TIMER,
    };
    label(ui, r.left_center(), LC, symbol, 17., CYAN);
    bold(ui, r.left_center() + vec2(24., 0.), LC, name, 14., FG);
    icon(
        ui,
        r.right() - 15.,
        r.center().y,
        ic::ARROW_COUNTER_CLOCKWISE,
        "Reset section",
    )
}
fn slider(ui: &mut Ui, name: &str, v: &mut f32, lo: f32, hi: f32, unit: &str) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 28.), Sense::hover());
    let x = r.left();
    let y = r.center().y;
    label(ui, pos2(x, y), LC, name, 13., FG);
    let track = rect(x + 76., y - 11., r.width() - 147., 22.);
    let response = ui
        .interact(track, ui.id().with(name), Sense::click_and_drag())
        .on_hover_cursor(CursorIcon::PointingHand);
    if (response.clicked() || response.dragged())
        && let Some(pt) = response.interact_pointer_pos()
    {
        let f = ((pt.x - track.left()) / track.width()).clamp(0., 1.);
        let step = if hi <= 10. { 0.05 } else { 1. };
        *v = ((lo + f * (hi - lo)) / step).round() * step;
    }
    let p = track
        .left_center()
        .lerp(track.right_center(), ((*v - lo) / (hi - lo)).clamp(0., 1.));
    ui.painter()
        .line_segment([track.left_center(), track.right_center()], (3., BUTTON));
    ui.painter()
        .line_segment([track.left_center(), p], (2., FG));
    fill(
        ui,
        center(p, 8., 14.),
        3.,
        if response.hovered() { CYAN } else { FG },
    );
    ui.put(
        rect(r.right() - 60., y - 12., 60., 24.),
        DragValue::new(v)
            .range(lo..=hi)
            .speed(if hi <= 10. { 0.05 } else { 1. })
            .max_decimals(if hi <= 10. { 2 } else { 0 })
            .suffix(unit),
    );
}
impl Studio {
    pub(super) fn inspect(&mut self, ui: &mut Ui, r: Rect) {
        pane(ui, r, 49.);
        let text = self
            .selected
            .is_some_and(|i| self.p.clips[i].asset.is_none());
        let sound = self.selected.is_some_and(|i| self.p.clips[i].lane == AUDIO);
        let tabs = if text {
            ["Edit", "Timing", "", "Animate", ""]
        } else if sound {
            ["", "Audio", "Speed", "Fade", ""]
        } else {
            ["Visual", "Audio", "Speed", "Animate", "Adjust"]
        };
        if tabs[self.prop].is_empty() {
            self.prop = if sound { 1 } else { 0 }
        }
        let width = (r.width() - 12.) / tabs.iter().filter(|s| !s.is_empty()).count() as f32;
        let mut x = r.left() + 6.;
        for (i, name) in tabs.iter().enumerate() {
            if name.is_empty() {
                continue;
            }
            let b = rect(x, r.top() + 8., width, 33.);
            if btn(
                ui,
                b,
                name,
                if width < 56. { 12. } else { 14. },
                if self.prop == i { CYAN } else { FG },
                CLEAR,
                "",
            ) {
                self.prop = i
            }
            if self.prop == i {
                fill(
                    ui,
                    rect(b.center().x - 12., r.top() + 46., 24., 2.),
                    1.,
                    CYAN,
                )
            }
            x += width;
        }
        let body = Rect::from_min_max(r.min + vec2(15., 64.), r.max - vec2(12., 10.));
        let mut u = sub(ui, body, "inspector");
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .id_salt((self.prop, text, sound))
            .show(&mut u, |ui| {
                ui.set_max_width(body.width() - 6.);
                let Some(i) = self.selected else {
                    let (header, _) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 43.), Sense::hover());
                    label(ui, header.left_center(), LC, ic::FILM_SLATE, 22., CYAN);
                    bold(
                        ui,
                        header.left_center() + vec2(31., 0.),
                        LC,
                        "Project details",
                        16.,
                        FG,
                    );
                    ui.separator();
                    for (name, value) in [
                        ("Name", self.p.name.clone()),
                        ("Ratio", ASPECTS[self.p.aspect].0.into()),
                        ("Duration", tc(self.p.end())),
                        ("Media", self.bank.len().to_string()),
                        ("Clips", self.p.clips.len().to_string()),
                    ] {
                        ui.horizontal(|ui| {
                            ui.add_sized([82., 22.], Label::new(RichText::new(name).color(DIM)));
                            ui.label(value);
                        });
                    }
                    ui.separator();
                    ui.colored_label(DIM, "Select a timeline clip to edit its properties.");
                    return;
                };
                let c = &mut self.p.clips[i];
                let a = c.asset.map(|id| &self.bank[id]);
                let max_len = if let Some(a) = a
                    && a.still.is_none()
                {
                    ((a.len - c.offset) / c.speed).max(0.04)
                } else {
                    3600.
                };
                match self.prop {
                    0 => {
                        if text {
                            if c.lane == TEXT {
                                ui.add_sized(
                                    [ui.available_width(), 72.],
                                    TextEdit::multiline(&mut c.text)
                                        .font(FontId::proportional(16.)),
                                );
                            }
                            ui.horizontal(|ui| {
                                ui.label("Color");
                                ui.color_edit_button_srgb(&mut c.color);
                                if c.lane == TEXT {
                                    ui.toggle_value(&mut c.boxed, "Backdrop");
                                    ui.toggle_value(&mut c.mono, "Mono");
                                }
                            });
                            slider(ui, "Size", &mut c.size, 2., 65., "%");
                            ui.separator();
                        } else {
                            let (bar, _) = ui.allocate_exact_size(
                                vec2(ui.available_width(), 29.),
                                Sense::hover(),
                            );
                            fill(ui, bar, 5., HEADER);
                            for (k, name) in [
                                format!("{}  Fit", ic::FRAME_CORNERS),
                                format!("{}  Mirror", ic::SPLIT_HORIZONTAL),
                                format!("{}  Rotate", ic::ARROW_CLOCKWISE),
                            ]
                            .iter()
                            .enumerate()
                            {
                                let w = bar.width() / 3.;
                                let b = rect(bar.left() + k as f32 * w, bar.top(), w, bar.height());
                                if btn(
                                    ui,
                                    b,
                                    name,
                                    12.5,
                                    FG,
                                    if k == 0
                                        && c.scale == 100.
                                        && c.rotate == 0.
                                        && c.x == 0.
                                        && c.y == 0.
                                        || k == 1 && c.mirror
                                    {
                                        C::from_rgb(76, 76, 82)
                                    } else {
                                        CLEAR
                                    },
                                    ["Reset transform", "Flip horizontally", "Rotate 90 degrees"]
                                        [k],
                                ) {
                                    match k {
                                        0 => {
                                            c.scale = 100.;
                                            c.x = 0.;
                                            c.y = 0.;
                                            c.rotate = 0.;
                                            c.mirror = false
                                        }
                                        1 => c.mirror = !c.mirror,
                                        _ => {
                                            c.rotate =
                                                (c.rotate + 90. + 180.).rem_euclid(360.) - 180.
                                        }
                                    }
                                }
                            }
                        }
                        if heading(ui, "Position & size") {
                            c.scale = 100.;
                            c.x = 0.;
                            c.y = 0.;
                            c.rotate = 0.;
                            c.opacity = 100.
                        }
                        if !text {
                            slider(ui, "Scale", &mut c.scale, 5., 350., "%");
                        }
                        let (row, _) =
                            ui.allocate_exact_size(vec2(ui.available_width(), 28.), Sense::hover());
                        label(ui, row.left_center(), LC, "Position", 13., FG);
                        let w = (row.width() - 84.) / 2.;
                        for (j, (prefix, v)) in
                            [("X", &mut c.x), ("Y", &mut c.y)].into_iter().enumerate()
                        {
                            let b = rect(row.left() + 76. + j as f32 * (w + 8.), row.top(), w, 27.);
                            ui.put(
                                b,
                                DragValue::new(v)
                                    .prefix(format!("{prefix}  "))
                                    .suffix("%")
                                    .speed(0.2)
                                    .max_decimals(1)
                                    .range(-100.0..=100.0),
                            );
                        }
                        if !text {
                            slider(ui, "Rotation", &mut c.rotate, -180., 180., "°")
                        }
                        slider(ui, "Opacity", &mut c.opacity, 0., 100., "%");
                        ui.separator();
                        if !text {
                            if heading(ui, "Filters") {
                                c.filter = 0;
                                c.strength = 100.
                            }
                            ui.horizontal(|ui| {
                                ui.add_sized([69., 28.], Label::new("Name").halign(Align::Min));
                                ComboBox::from_id_salt("filter")
                                    .selected_text(FILTERS[c.filter])
                                    .width(ui.available_width() - 3.)
                                    .show_ui(ui, |ui| {
                                        for (i, label) in FILTERS.iter().enumerate() {
                                            ui.selectable_value(&mut c.filter, i, *label);
                                        }
                                    });
                            });
                            slider(ui, "Strength", &mut c.strength, 0., 100., "%");
                            ui.separator();
                            if heading(ui, "Effects") {
                                c.vignette = 0.;
                                c.motion = 0.;
                            }
                            slider(ui, "Vignette", &mut c.vignette, 0., 100., "%");
                            slider(ui, "Zoom", &mut c.motion, -60., 60., "%");
                        }
                    }
                    1 if !text => {
                        if a.is_some_and(|a| !a.pcm.is_empty()) {
                            if heading(ui, "Volume") {
                                c.volume = 100.
                            }
                            slider(ui, "Volume", &mut c.volume, 0., 200., "%");
                            if ui
                                .button(if c.volume == 0. {
                                    "Unmute"
                                } else {
                                    "Mute clip"
                                })
                                .clicked()
                            {
                                c.volume = if c.volume == 0. { 100. } else { 0. }
                            }
                        } else {
                            let (zone, _) = ui.allocate_exact_size(
                                vec2(ui.available_width(), 108.),
                                Sense::hover(),
                            );
                            fill(ui, zone, 7., HEADER);
                            label(
                                ui,
                                zone.center() - vec2(0., 15.),
                                CC,
                                ic::SPEAKER_SLASH,
                                27.,
                                DIM,
                            );
                            label(
                                ui,
                                zone.center() + vec2(0., 17.),
                                CC,
                                "This clip has no audio",
                                13.,
                                DIM,
                            );
                        }
                    }
                    2 => {
                        let mut speed = c.speed;
                        if heading(ui, "Playback speed") {
                            speed = 1.
                        }
                        slider(ui, "Speed", &mut speed, 0.25, 4., "×");
                        if c.speed != speed {
                            c.set_speed(speed)
                        }
                        ui.label("Speed changes duration and audio pitch.");
                    }
                    3 => {
                        if heading(ui, "Fades") {
                            c.fade_in = 0.;
                            c.fade_out = 0.;
                        }
                        slider(ui, "Fade in", &mut c.fade_in, 0., 10., " s");
                        slider(ui, "Fade out", &mut c.fade_out, 0., 10., " s");
                        if !text && !sound {
                            slider(ui, "Zoom", &mut c.motion, -60., 60., "%");
                        }
                    }
                    4 => {
                        if heading(ui, "Color") {
                            c.brightness = 0.;
                            c.contrast = 0.;
                            c.saturation = 0.;
                            c.warmth = 0.
                        }
                        slider(ui, "Brightness", &mut c.brightness, -100., 100., "");
                        slider(ui, "Contrast", &mut c.contrast, -100., 100., "");
                        slider(ui, "Saturation", &mut c.saturation, -100., 100., "");
                        slider(ui, "Warmth", &mut c.warmth, -100., 100., "");
                    }
                    _ => {}
                }
                if !(text && self.prop == 1) {
                    ui.separator();
                }
                let (section, _) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 28.), Sense::hover());
                label(ui, section.left_center(), LC, ic::CLOCK, 17., CYAN);
                bold(
                    ui,
                    section.left_center() + vec2(24., 0.),
                    LC,
                    "Timing",
                    14.,
                    FG,
                );
                for (name, v, max) in [
                    ("Start", &mut c.start, 86400.),
                    ("Duration", &mut c.len, max_len),
                ] {
                    let (row, _) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 28.), Sense::hover());
                    label(ui, row.left_center(), LC, name, 13., FG);
                    ui.put(
                        rect(row.left() + 76., row.top(), row.width() - 76., 27.),
                        DragValue::new(v)
                            .suffix(" s")
                            .speed(0.05)
                            .fixed_decimals(2)
                            .range((if name == "Start" { 0. } else { 0.04 })..=max),
                    );
                }
            });
    }
}

use super::*;
const TABS: [(&str, &str); 8] = [
    (ic::MONITOR_PLAY, "Media"),
    (ic::MUSIC_NOTES, "Audio"),
    (ic::TEXT_T, "Text"),
    (ic::STICKER, "Stickers"),
    (ic::SPARKLE, "Effects"),
    (ic::SPLIT_HORIZONTAL, "Transition"),
    (ic::CIRCLES_THREE, "Filters"),
    (ic::SLIDERS_HORIZONTAL, "Adjust"),
];
pub(super) fn wave(ui: &Ui, r: Rect, a: &Asset, start: f32, len: f32, color: C) {
    let count = (r.width() / 2.5).ceil() as usize;
    for j in 0..count {
        let t = start + len * j as f32 / count as f32;
        let k = (t * 100.) as usize;
        let Some(&v) = a.peaks.get(k) else { continue };
        let h = (r.height() * v.sqrt() * 1.12).clamp(1., r.height());
        let x = r.left() + j as f32 * 2.5;
        ui.painter()
            .line_segment([pos2(x, r.bottom()), pos2(x, r.bottom() - h)], (1.5, color));
    }
}
pub(super) fn cover(ui: &Ui, r: Rect, tex: &TextureHandle, radius: f32) {
    let aspect = tex.aspect_ratio();
    let dst = r.aspect_ratio();
    let uv = center(
        pos2(0.5, 0.5),
        (dst / aspect).min(1.),
        (aspect / dst).min(1.),
    );
    Image::new(tex).uv(uv).rounding(radius).paint_at(ui, r);
}
impl Studio {
    pub(super) fn library(&mut self, ui: &mut Ui, r: Rect) {
        pane(ui, r, 49.);
        let cell = r.width() / 8.;
        for (i, (symbol, title)) in TABS.iter().enumerate() {
            let zone = rect(r.left() + cell * i as f32, r.top(), cell, 48.);
            let resp = hit(ui, zone, title);
            let c = if i == self.tab {
                CYAN
            } else if resp.hovered() {
                C::WHITE
            } else {
                FG
            };
            label(ui, zone.center() - vec2(0., 8.), CC, symbol, 21., c);
            label(
                ui,
                zone.center() + vec2(0., 11.),
                CC,
                title,
                if cell < 57. { 10.5 } else { 12. },
                c,
            );
            if self.tab == i {
                fill(
                    ui,
                    rect(zone.center().x - 12., zone.bottom() - 2., 24., 2.),
                    1.,
                    CYAN,
                )
            }
            if resp.clicked() {
                self.tab = i;
                self.rail = 0;
                if i == 7 {
                    self.prop = 4
                }
            }
        }
        let y = r.top() + 50.;
        let rw = (r.width() * 0.207).max(85.);
        fill(
            ui,
            rect(r.left(), y, rw, r.bottom() - y - 1.),
            0.,
            C::from_rgb(36, 36, 39),
        );
        line(
            ui,
            pos2(r.left() + rw, y),
            pos2(r.left() + rw, r.bottom()),
            C::BLACK,
        );
        let rails: &[&str] = match self.tab {
            0 => &["Local", "In use", "Unused"],
            1 => &["Local", "In use"],
            2 => &["Add text", "Captions"],
            3 => &["Shapes"],
            4 => &["Visual"],
            5 => &["Basic"],
            6 => &["Color"],
            _ => &["Presets"],
        };
        for (i, name) in rails.iter().enumerate() {
            if btn(
                ui,
                rect(r.left() + 9., y + 16. + i as f32 * 41., rw - 18., 31.),
                name,
                13.,
                if self.rail == i { CYAN } else { FG },
                if self.rail == i { BUTTON } else { CLEAR },
                "",
            ) {
                self.rail = i
            }
        }
        let mut content =
            Rect::from_min_max(pos2(r.left() + rw + 13., y + 15.), r.max - vec2(12., 8.));
        if self.tab < 2 {
            let import = rect(content.left(), content.top(), 91., 29.);
            if btn(
                ui,
                import,
                "     Import",
                14.,
                FG,
                BUTTON,
                "Import media   Ctrl+I",
            ) {
                self.browse()
            }
            label(
                ui,
                import.left_center() + vec2(16., 0.),
                CC,
                ic::PLUS_CIRCLE,
                18.,
                CYAN,
            );
            if self.tab == 0 {
                for (i, glyph) in [ic::ROWS, ic::GRID_FOUR].iter().enumerate() {
                    if btn(
                        ui,
                        rect(
                            content.right() - 60. + i as f32 * 30.,
                            content.top(),
                            29.,
                            28.,
                        ),
                        glyph,
                        18.,
                        FG,
                        if self.list == (i == 0) {
                            C::from_gray(72)
                        } else {
                            HEADER
                        },
                        "",
                    ) {
                        self.list = i == 0
                    }
                }
            }
            content.min.y += 43.;
        }
        let mut body = sub(ui, content, "library");
        ScrollArea::vertical()
            .id_salt((self.tab, self.rail))
            .auto_shrink([false, false])
            .show(&mut body, |ui| {
                if self.tab < 2 {
                    self.media_grid(ui)
                } else {
                    self.presets(ui)
                }
            });
    }
    fn media_grid(&mut self, ui: &mut Ui) {
        let width = ui.available_width() - 5.;
        let cols = if self.list {
            1
        } else {
            (width / 115.).floor().clamp(2., 4.) as usize
        };
        let gap = 13.;
        let w = (width + gap) / cols as f32 - gap;
        let h = if self.list { 50. } else { (w * 0.63).min(120.) };
        let origin = ui.cursor().min;
        let mut n = 0;
        let mut add = None;
        for (id, a) in self.bank.iter().enumerate() {
            let used = self.p.clips.iter().any(|c| c.asset == Some(id));
            if self.tab == 1 && !a.audio_only() || self.rail == 1 && !used || self.rail == 2 && used
            {
                continue;
            }
            if self.tab == 1 {
                let row = rect(origin.x, origin.y + 87. * n as f32, width, 77.);
                fill(ui, row, 7., HEADER);
                let audio = ui.interact(row, ui.id().with(("sound", id)), Sense::drag());
                audio.dnd_set_drag_payload(id);
                let plus = center(row.right_center() - vec2(24., 0.), 28., 28.);
                label(ui, row.min + vec2(12., 18.), LC, ic::WAVEFORM, 18., CYAN);
                ui.painter()
                    .with_clip_rect(
                        rect(row.left() + 38., row.top(), width - 135., 36.)
                            .intersect(ui.clip_rect()),
                    )
                    .text(
                        row.min + vec2(38., 18.),
                        LC,
                        &a.name,
                        FontId::proportional(14.),
                        FG,
                    );
                label(
                    ui,
                    row.right_top() + vec2(-56., 18.),
                    Align2::RIGHT_CENTER,
                    time(a.len),
                    12.,
                    DIM,
                );
                wave(
                    ui,
                    rect(row.left() + 13., row.top() + 34., width - 69., 31.),
                    a,
                    0.,
                    a.len,
                    C::from_rgb(52, 182, 226),
                );
                if btn(ui, plus, ic::PLUS, 18., CYAN, BUTTON, "Add at playhead") {
                    add = Some((id, false))
                }
                n += 1;
                continue;
            }
            let b = rect(
                origin.x + (n % cols) as f32 * (w + gap),
                origin.y + (n / cols) as f32 * (h + if self.list { 9. } else { 35. }),
                w,
                h,
            );
            let mut pic = b;
            if self.list {
                pic.max.x = pic.min.x + 80.;
                fill(ui, b, 5., HEADER)
            }
            let resp = ui
                .interact(b, ui.id().with(id), Sense::click_and_drag())
                .on_hover_cursor(CursorIcon::PointingHand);
            resp.dnd_set_drag_payload(id);
            if let Some(tex) = &self.thumbs[id] {
                cover(ui, pic, tex, 7.);
            } else {
                fill(ui, pic, 6., C::from_rgb(18, 46, 71));
                wave(ui, pic.shrink(7.), a, 0., a.len, C::from_rgb(33, 162, 218));
            }
            if !self.list {
                let tag = rect(pic.right() - 43., pic.top() + 4., 39., 17.);
                fill(ui, tag, 3., C::from_black_alpha(155));
                label(ui, tag.center(), CC, time(a.len), 11., FG);
                if used && pic.width() > 101. {
                    let badge = rect(pic.left() + 4., pic.top() + 4., 42., 17.);
                    fill(ui, badge, 3., C::from_black_alpha(165));
                    label(ui, badge.center(), CC, "Added", 11., FG);
                }
            }
            let text_rect = if self.list {
                rect(pic.right() + 10., b.top(), b.width() - 95., h)
            } else {
                rect(b.left(), b.bottom() + 2., w, 20.)
            };
            let name = ui
                .painter()
                .with_clip_rect(text_rect.intersect(ui.clip_rect()));
            name.text(
                text_rect.left_center(),
                LC,
                &a.name,
                FontId::proportional(12.5),
                if resp.hovered() { FG } else { DIM },
            );
            if resp.hovered() {
                ui.painter().rect_stroke(pic, 6., (1.5, CYAN));
                let pos = pic.right_bottom() - vec2(14., 14.);
                ui.painter().circle_filled(pos, 10., CYAN);
                label(ui, pos, CC, ic::PLUS, 15., C::BLACK);
            }
            if resp.clicked() {
                add = Some((id, false))
            }
            resp.context_menu(|ui| {
                if ui.button("Add to timeline").clicked() {
                    add = Some((id, false));
                    ui.close_menu();
                }
                if !a.audio_only() && ui.button("Overlay at playhead").clicked() {
                    add = Some((id, true));
                    ui.close_menu();
                }
            });
            resp.on_hover_text(format!(
                "{}   •   {}\nClick to add or drag to the timeline",
                a.name,
                tc(a.len)
            ));
            n += 1;
        }
        if n == 0 {
            let (zone, resp) = ui.allocate_exact_size(vec2(width, 188.), Sense::click());
            fill(ui, zone, 8., HEADER);
            ui.painter().rect_stroke(
                zone.shrink(0.5),
                8.,
                (1., if resp.hovered() { CYAN } else { LINE }),
            );
            label(
                ui,
                zone.center() - vec2(0., 27.),
                CC,
                if self.tab == 1 {
                    ic::WAVEFORM
                } else {
                    ic::FOLDER_PLUS
                },
                36.,
                CYAN,
            );
            bold(
                ui,
                zone.center() + vec2(0., 12.),
                CC,
                if self.rail == 0 {
                    "Drop files or click to import"
                } else {
                    "No matching media"
                },
                15.,
                FG,
            );
            label(
                ui,
                zone.center() + vec2(0., 38.),
                CC,
                if self.tab == 1 {
                    "MP3, WAV, FLAC, AAC"
                } else {
                    "Video, audio and images"
                },
                13.,
                DIM,
            );
            if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                self.browse()
            }
        } else if self.tab == 1 {
            ui.allocate_space(vec2(width, n as f32 * 87.));
        } else {
            ui.allocate_space(vec2(
                width,
                n.div_ceil(cols) as f32 * (h + if self.list { 9. } else { 35. }),
            ));
        }
        if let Some((id, overlay)) = add {
            self.add_asset(id, overlay)
        }
    }
    fn presets(&mut self, ui: &mut Ui) {
        if self.tab == 2 && self.rail == 1 {
            {
                if ui
                    .add_sized(
                        [ui.available_width() - 6., 34.],
                        Button::new(format!("{}   Import captions (.srt)", ic::SUBTITLES)),
                    )
                    .clicked()
                    && let Some(path) = rfd::FileDialog::new()
                        .add_filter("SubRip", &["srt"])
                        .pick_file()
                {
                    match std::fs::read_to_string(path)
                        .map_err(anyhow::Error::from)
                        .and_then(|s| captions(&s))
                    {
                        Ok(list) => {
                            self.selected = Some(self.p.clips.len());
                            self.seek(list[0].start);
                            self.p.clips.extend(list);
                            self.prop = 0;
                        }
                        Err(e) => self.alert(e),
                    }
                }
                if !self.p.clips.iter().any(|c| c.lane == TEXT) {
                    ui.add_space(18.);
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new(ic::SUBTITLES).size(38.).color(DIM));
                        ui.label("No captions yet");
                        ui.colored_label(DIM, "Import an SRT file or add text.");
                    });
                }
                let mut jump = None;
                for (i, c) in self
                    .p
                    .clips
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| c.lane == TEXT)
                {
                    if ui
                        .selectable_label(
                            self.selected == Some(i),
                            format!("{}    {}", time(c.start), c.text),
                        )
                        .clicked()
                    {
                        jump = Some((i, c.start))
                    }
                }
                if let Some((i, t)) = jump {
                    self.selected = Some(i);
                    self.seek(t);
                    self.prop = 0;
                }
            }
            return;
        }

        let items: &[&str] = match self.tab {
            2 => &[
                "Default text",
                "Headline",
                "Subtitle",
                "Neon",
                "Timecode",
                "Chapter",
            ],
            3 => &[
                "Sunrise", "Heart", "Star", "Bolt", "Smile", "Shine", "Arrow", "Music", "Waves",
                "Moon", "Flower", "Flame",
            ],
            4 => &["Vignette", "Zoom in", "Zoom out", "Mirror", "Reset"],
            5 => &["Fade in", "Fade out", "Fade both", "Clear fades"],
            6 => &FILTERS,
            _ => &["Bright", "Contrast", "Warm", "Cool", "Reset"],
        };
        let symbols = [
            ic::SUN_HORIZON,
            ic::HEART,
            ic::STAR,
            ic::LIGHTNING,
            ic::SMILEY,
            ic::SPARKLE,
            ic::ARROW_UP_RIGHT,
            ic::MUSIC_NOTES,
            ic::WAVES,
            ic::MOON_STARS,
            ic::FLOWER,
            ic::FIRE,
        ];
        let colors = [
            0xffc45b, 0xff7483, 0xffdf76, 0xa98aff, 0xffd667, 0x70ece2, 0xffffff, 0xf199da,
            0x58c3fc, 0xa89aff, 0xff9276, 0xffa558,
        ];
        let width = ui.available_width() - 5.;
        let columns = if self.tab == 3 {
            (width / 88.).floor().max(3.) as usize
        } else if self.tab == 2 || self.tab == 5 {
            2
        } else {
            (width / 119.).floor().max(2.) as usize
        };
        let target = self
            .selected
            .filter(|&i| self.p.clips[i].asset.is_some() && self.p.clips[i].lane != AUDIO);
        let media = target
            .and_then(|i| self.p.clips[i].asset)
            .or_else(|| self.bank.iter().position(|a| !a.audio_only()));
        let (heading, _) = ui.allocate_exact_size(vec2(width, 26.), Sense::hover());
        bold(
            ui,
            heading.left_center(),
            LC,
            match self.tab {
                2 => "Text presets",
                3 => "Stickers",
                4 => "Video effects",
                5 => "Fade transitions",
                6 => "Color filters",
                _ => "Adjustments",
            },
            15.,
            FG,
        );
        label(
            ui,
            heading.right_center(),
            Align2::RIGHT_CENTER,
            format!("{} styles", items.len()),
            12.,
            DIM,
        );
        if self.tab > 3 && target.is_none() {
            ui.colored_label(DIM, "Select a visual clip to apply a preset.");
        }
        let gap = 12.;
        let w = (width + gap) / columns as f32 - gap;
        let h = if self.tab == 3 {
            w.min(81.)
        } else if self.tab == 2 {
            (w * 0.49).min(88.)
        } else {
            (w * 0.63).clamp(68., 106.)
        };
        let origin = ui.cursor().min;
        for (k, name) in items.iter().enumerate() {
            let r = rect(
                origin.x + (k % columns) as f32 * (w + gap),
                origin.y + (k / columns) as f32 * (h + 36.),
                w,
                h,
            );
            let resp = ui
                .interact(r, ui.id().with(k), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            let chosen = self.tab == 6 && target.is_some_and(|i| self.p.clips[i].filter == k);
            fill(ui, r, 7., C::from_rgb(44, 44, 49));
            let mut preset = Clip::title("", self.t, 3.);
            if self.tab == 2 {
                let sample = ["Text", "TITLE", "Subtitle", "Neon", "00:12", "01 / Intro"][k];
                preset.text = if k == 0 { "Default text" } else { sample }.into();
                preset.size = [9., 17., 7., 13., 8., 9.][k];
                preset.y = if k == 2 { 34. } else { 0. };
                preset.boxed = k == 2 || k == 4;
                preset.mono = k == 4 || k == 5;
                preset.color = match k {
                    1 => [255, 217, 99],
                    3 => [93, 255, 223],
                    5 => [255, 149, 117],
                    _ => [245; 3],
                };
                let sz =
                    (w * if k == 5 { 0.13 } else { 0.21 }).min([23., 34., 18., 30., 22., 19.][k]);
                if preset.boxed {
                    fill(
                        ui,
                        center(r.center(), (sz * 4.).min(w - 12.), sz * 1.42),
                        4.,
                        C::from_gray(13),
                    )
                }
                let font = if preset.mono {
                    FontId::monospace(sz)
                } else if k == 1 {
                    FontId::new(sz, FontFamily::Name("heading".into()))
                } else {
                    FontId::proportional(sz)
                };
                ui.painter().text(
                    r.center(),
                    CC,
                    sample,
                    font,
                    C::from_rgb(preset.color[0], preset.color[1], preset.color[2]),
                );
            } else if self.tab == 3 {
                let rgb = colors[k] as u32;
                preset.text = symbols[k].into();
                preset.lane = OVERLAY;
                preset.size = 22.;
                preset.y = 0.;
                preset.color = [(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8];
                label(
                    ui,
                    r.center(),
                    CC,
                    symbols[k],
                    42.,
                    C::from_rgb(preset.color[0], preset.color[1], preset.color[2]),
                );
            } else if let Some(id) = media {
                let tab = self.tab;
                let tex = self.tiles.entry((id, tab, k)).or_insert_with(|| {
                    let src = self.bank[id].thumb.as_ref().unwrap();
                    let mut out = image::RgbImage::new(224, 144);
                    let mut c = Clip::new(Some(id), VIDEO, 0., 2.);
                    c.scale = 100.
                        * (src.width() as f32 / src.height() as f32 / (224. / 144.))
                            .max(224. / 144. * src.height() as f32 / src.width() as f32);
                    apply_preset(&mut c, tab, k);
                    c.fade_in = 0.;
                    c.fade_out = 0.;
                    paint(&mut out, src, &c, 1.);
                    if tab == 5 {
                        for (x, _, px) in out.enumerate_pixels_mut() {
                            let t = x as f32 / 224.;
                            let v = match k {
                                0 => t,
                                1 => 1. - t,
                                2 => (1. - 2. * t).abs(),
                                _ => 1.,
                            };
                            for ch in &mut px.0 {
                                *ch = (*ch as f32 * v) as u8
                            }
                        }
                    }
                    ui.ctx().load_texture(
                        *name,
                        ColorImage::from_rgb([224, 144], &out),
                        TextureOptions::LINEAR,
                    )
                });
                cover(ui, r, tex, 7.);
                if self.tab == 4 && k > 0 || self.tab == 5 {
                    let glyph = if self.tab == 5 {
                        [
                            ic::ARROW_RIGHT,
                            ic::ARROW_LEFT,
                            ic::ARROWS_IN_LINE_HORIZONTAL,
                            ic::X,
                        ][k]
                    } else {
                        [
                            "",
                            ic::MAGNIFYING_GLASS_PLUS,
                            ic::MAGNIFYING_GLASS_MINUS,
                            ic::SPLIT_HORIZONTAL,
                            ic::ARROW_COUNTER_CLOCKWISE,
                        ][k]
                    };
                    ui.painter()
                        .circle_filled(r.center(), 18., C::from_black_alpha(145));
                    label(ui, r.center(), CC, glyph, 23., FG);
                }
            } else {
                label(ui, r.center(), CC, ic::IMAGE, 30., DIM);
            }
            if resp.hovered() || chosen {
                ui.painter().rect_stroke(r.shrink(0.5), 7., (1.5, CYAN));
            }
            label(
                ui,
                r.center_bottom() + vec2(0., 13.),
                CC,
                name,
                12.5,
                if chosen { CYAN } else { FG },
            );
            if resp.clicked() {
                if self.tab <= 3 {
                    self.add(preset)
                } else if let Some(i) = target {
                    apply_preset(&mut self.p.clips[i], self.tab, k);
                    self.prop = match self.tab {
                        5 => 3,
                        7 => 4,
                        _ => 0,
                    };
                }
            }
        }
        ui.allocate_space(vec2(
            width,
            items.len().div_ceil(columns) as f32 * (h + 36.),
        ));
    }
}
fn apply_preset(c: &mut Clip, tab: usize, k: usize) {
    match tab {
        4 => match k {
            0 => c.vignette = 80.,
            1 => c.motion = 24.,
            2 => c.motion = -24.,
            3 => c.mirror = !c.mirror,
            _ => {
                c.vignette = 0.;
                c.motion = 0.;
                c.mirror = false
            }
        },
        5 => {
            c.fade_in = if k == 0 || k == 2 { 0.6 } else { 0. };
            c.fade_out = if k == 1 || k == 2 { 0.6 } else { 0. };
        }
        6 => {
            c.filter = k;
            c.strength = 100.
        }
        _ => match k {
            0 => c.brightness = 16.,
            1 => c.contrast = 30.,
            2 => c.warmth = 40.,
            3 => c.warmth = -40.,
            _ => {
                c.brightness = 0.;
                c.contrast = 0.;
                c.warmth = 0.;
                c.saturation = 0.
            }
        },
    }
}

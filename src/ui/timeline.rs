use super::*;
use library::{cover, wave};
impl Studio {
    pub(super) fn timeline(&mut self, ui: &mut Ui, r: Rect) {
        pane(ui, r, 40.);
        let y = r.top() + 20.;
        let right = r.right();
        if btn(
            ui,
            center(pos2(r.left() + 24., y), 32., 28.),
            ic::CURSOR,
            19.,
            CYAN,
            BUTTON,
            "Clear selection",
        ) {
            self.selected = None
        }
        line(ui, r.min + vec2(49., 9.), r.min + vec2(49., 31.), LINE);
        for (k, (glyph, tip)) in [
            (ic::ARROW_COUNTER_CLOCKWISE, "Undo   Ctrl+Z"),
            (ic::ARROW_CLOCKWISE, "Redo   Ctrl+Y"),
            (ic::SCISSORS, "Split   Ctrl+B"),
            (ic::COPY_SIMPLE, "Duplicate   Ctrl+D"),
            (ic::TRASH, "Delete clip"),
        ]
        .iter()
        .enumerate()
        {
            let enabled = match k {
                0 => !self.history.is_empty(),
                1 => !self.future.is_empty(),
                2 => !self.p.clips.is_empty(),
                _ => self.selected.is_some(),
            };
            if btn(
                ui,
                center(pos2(r.left() + 72. + k as f32 * 38., y), 32., 30.),
                glyph,
                19.,
                if enabled { FG } else { DIM },
                CLEAR,
                tip,
            ) {
                match k {
                    0 | 1 => self.undo(k == 1),
                    2 => self.split(),
                    3 => self.duplicate(),
                    _ => self.remove(),
                }
            }
        }
        if btn(
            ui,
            center(pos2(right - 302., y), 31., 28.),
            ic::MAGNET,
            20.,
            if self.snap { CYAN } else { FG },
            if self.snap { PANEL } else { CLEAR },
            "Snap to playhead and clip edges",
        ) {
            self.snap = !self.snap
        }
        if icon(
            ui,
            right - 262.,
            y,
            ic::ARROWS_OUT_LINE_HORIZONTAL,
            "Fit timeline",
        ) {
            self.zoom = 1.;
            self.scroll = 0.;
        }
        line(
            ui,
            pos2(right - 238., y - 10.),
            pos2(right - 238., y + 10.),
            LINE,
        );
        if icon(ui, right - 215., y, ic::MAGNIFYING_GLASS_MINUS, "Zoom out") {
            self.zoom = (self.zoom / 1.5).max(0.3)
        }
        if icon(ui, right - 23., y, ic::MAGNIFYING_GLASS_PLUS, "Zoom in") {
            self.zoom = (self.zoom * 1.5).min(128.)
        }
        let zoom = rect(right - 188., y - 10., 139., 20.);
        let z = ui
            .interact(zoom, Id::new("zoom"), Sense::click_and_drag())
            .on_hover_cursor(CursorIcon::PointingHand);
        if (z.dragged() || z.clicked())
            && let Some(pt) = z.interact_pointer_pos()
        {
            self.zoom = 2f32.powf(((pt.x - zoom.left()) / zoom.width()).clamp(0., 1.) * 9. - 2.)
        }
        let knob = zoom
            .left_center()
            .lerp(zoom.right_center(), (self.zoom.log2() + 2.) / 9.);
        ui.painter()
            .line_segment([zoom.left_center(), zoom.right_center()], (3., LINE));
        ui.painter()
            .line_segment([zoom.left_center(), knob], (2., FG));
        ui.painter().circle_filled(knob, 5., FG);
        let body = Rect::from_min_max(r.min + vec2(0., 41.), r.max - vec2(8., 12.));
        let tracks = Rect::from_min_max(body.min + vec2(99., 0.), body.max);
        let mut length = self.p.end().max(8.);
        if let Some((original, _)) = &self.drag
            && let Some(i) = self.selected
        {
            length = self
                .p
                .clips
                .iter()
                .enumerate()
                .map(|(k, c)| if k == i { original.end() } else { c.end() })
                .fold(8., f32::max);
        }
        let px = (tracks.width() - 26.) / length * self.zoom;
        let visible = tracks.width() / px;
        let max_scroll = (length + 0.3 * visible - visible).max(0.);
        if ui.rect_contains_pointer(body) {
            let delta = ui.input(|i| i.smooth_scroll_delta);
            self.scroll -= (delta.x + delta.y) / px;
        }
        if self.clock.is_some() && (self.t < self.scroll || self.t > self.scroll + visible) {
            self.scroll = self.t;
        }
        self.scroll = self.scroll.clamp(0., max_scroll);
        let base = tracks.left() - self.scroll * px;
        let mut lanes = [Rect::NOTHING; 4];
        let usable = body.height() - 42.;
        let mut top = body.top() + 28.;
        for (lane, glyph, height) in [
            (OVERLAY, ic::STACK, 0.16),
            (TEXT, ic::TEXT_T, 0.16),
            (VIDEO, ic::FILM_STRIP, 0.39),
            (AUDIO, ic::MUSIC_NOTES, 0.29),
        ] {
            let b = rect(tracks.left(), top, tracks.width(), usable * height);
            lanes[lane] = b;
            top = b.bottom() + 4.;
            fill(ui, b, 4., C::from_rgb(35, 35, 38));
            let y = b.center().y;
            label(
                ui,
                pos2(r.left() + 19., y),
                CC,
                glyph,
                17.,
                if lane == VIDEO { CYAN } else { DIM },
            );
            if lane != AUDIO
                && btn(
                    ui,
                    center(pos2(r.left() + 49., y), 26., 24.),
                    if self.p.hidden[lane] {
                        ic::EYE_SLASH
                    } else {
                        ic::EYE
                    },
                    15.,
                    if self.p.hidden[lane] { CYAN } else { DIM },
                    CLEAR,
                    "Show / hide track",
                )
            {
                self.p.hidden[lane] = !self.p.hidden[lane]
            }
            if lane != TEXT
                && btn(
                    ui,
                    center(pos2(r.left() + 77., y), 26., 24.),
                    if self.p.muted[lane] {
                        ic::SPEAKER_SLASH
                    } else {
                        ic::SPEAKER_HIGH
                    },
                    16.,
                    if self.p.muted[lane] { CYAN } else { DIM },
                    CLEAR,
                    "Mute / unmute track",
                )
            {
                self.p.muted[lane] = !self.p.muted[lane]
            }
        }
        let scrollbar = rect(tracks.left(), r.bottom() - 10., tracks.width(), 6.);
        let slider = ui.interact(
            scrollbar.expand2(vec2(0., 3.)),
            Id::new("timeline-scroll"),
            Sense::click_and_drag(),
        );
        let handle = scrollbar.width() * visible / (visible + max_scroll);
        if slider.dragged() {
            self.scroll =
                (self.scroll + slider.drag_delta().x / handle * visible).clamp(0., max_scroll)
        }
        if max_scroll > 0. {
            fill(ui, scrollbar, 3., HEADER);
            fill(
                ui,
                rect(
                    scrollbar.left() + self.scroll / visible * handle,
                    scrollbar.top(),
                    handle,
                    6.,
                ),
                3.,
                C::from_gray(85),
            )
        }
        let mut u = sub(ui, tracks, "tracks");
        let ui = &mut u;
        let resp = ui.interact(tracks, Id::new("ruler"), Sense::click_and_drag());
        if (resp.clicked() || resp.dragged())
            && let Some(pt) = resp.interact_pointer_pos()
        {
            self.seek((pt.x - base) / px)
        }
        let step = [
            0.1, 0.2, 0.5, 1., 2., 5., 10., 15., 30., 60., 120., 300., 600., 1800., 3600., 7200.,
            14400.,
        ]
        .into_iter()
        .find(|s| s * px > 62.)
        .unwrap_or(36000.);
        let mut index = (self.scroll / step).floor() as i32;
        loop {
            let t = index as f32 * step;
            let x = base + t * px;
            if x > tracks.right() - 36. {
                break;
            }
            let a = pos2(x, tracks.top() + 1.);
            line(ui, a, a + vec2(0., 13.), DIM);
            label(
                ui,
                a + vec2(5., 8.),
                LC,
                if step < 1. {
                    format!("{t:.1}s")
                } else {
                    time(t)
                },
                11.5,
                DIM,
            );
            for j in 1..10 {
                let pt = a + vec2(j as f32 * px * step / 10., 0.);
                line(
                    ui,
                    pt,
                    pt + vec2(0., if j == 5 { 6. } else { 3. }),
                    C::from_gray(84),
                )
            }
            index += 1;
        }
        if self.p.clips.is_empty() {
            label(
                ui,
                lanes[VIDEO].center(),
                CC,
                "Drop media here to start editing",
                14.,
                DIM,
            );
        }
        let mut edits = None;
        for (i, c) in self.p.clips.iter().enumerate() {
            let lane = lanes[c.lane];
            let b = rect(
                base + c.start * px,
                lane.top(),
                (c.len * px - 2.).max(3.),
                lane.height(),
            );
            if !tracks.intersects(b) && self.selected != Some(i) {
                continue;
            }
            let vis = b.intersect(tracks);
            let id = ui.id().with(i);
            let resp = ui.interact(vis, id, Sense::click_and_drag());
            let edge = |x: f32| {
                if b.width() < 17. {
                    0
                } else if x < b.left() + 7. {
                    -1
                } else if x > b.right() - 7. {
                    1
                } else {
                    0
                }
            };
            if resp.hovered()
                && let Some(pt) = resp.hover_pos()
            {
                ui.ctx().set_cursor_icon(if edge(pt.x) == 0 {
                    CursorIcon::Grab
                } else {
                    CursorIcon::ResizeHorizontal
                })
            }
            if resp.clicked() || resp.drag_started() {
                self.selected = Some(i);
                self.prop = if c.lane == AUDIO { 1 } else { 0 };
                if resp.clicked()
                    && let Some(pt) = resp.interact_pointer_pos()
                {
                    self.t = ((pt.x - base) / px).max(c.start).min(c.end());
                    self.clock = None;
                    self.sink = None;
                }
            }
            if resp.drag_started()
                && let Some(pt) = ui.input(|i| i.pointer.press_origin())
            {
                self.drag = Some((c.clone(), edge(pt.x)))
            }
            if resp.dragged()
                && let Some((orig, side)) = &self.drag
            {
                let mut clip = orig.clone();
                let dt = ui.input(|i| {
                    i.pointer
                        .interact_pos()
                        .zip(i.pointer.press_origin())
                        .map_or(0., |(pos, orig)| pos.x - orig.x)
                }) / px;
                let snap = |t: f32| {
                    if !self.snap {
                        return t;
                    }
                    self.p
                        .clips
                        .iter()
                        .enumerate()
                        .filter(|(j, _)| i != *j)
                        .flat_map(|(_, c)| [c.start, c.end()])
                        .chain([self.t, 0.])
                        .filter(|v| (v - t).abs() * px < 7.)
                        .min_by(|a, b| (a - t).abs().total_cmp(&(b - t).abs()))
                        .unwrap_or(t)
                };
                match side {
                    -1 => clip.trim_left(snap(orig.start + dt)),
                    1 => {
                        let max = orig
                            .asset
                            .map(|i| &self.bank[i])
                            .filter(|a| a.still.is_none())
                            .map_or(3600., |a| ((a.len - orig.offset) / orig.speed).max(0.04));
                        clip.len = (snap(orig.end() + dt) - orig.start).clamp(0.04, max);
                    }
                    _ => {
                        let new = orig.start + dt;
                        let start = snap(new);
                        clip.start = if start == new {
                            snap(new + orig.len) - orig.len
                        } else {
                            start
                        }
                        .max(0.);
                    }
                }
                edits = Some((i, clip));
            }
            if !vis.is_positive() {
                continue;
            }
            let color = [
                C::from_rgb(0, 79, 84),
                C::from_rgb(73, 62, 138),
                C::from_rgb(154, 73, 53),
                C::from_rgb(17, 49, 83),
            ][c.lane];
            fill(ui, b, 5., color);
            let mut clipui = ui.new_child(UiBuilder::new().max_rect(b).id_salt(("clip", i)));
            clipui.set_clip_rect(vis);
            let a = c.asset.map(|id| &self.bank[id]);
            let name = if let Some(a) = a {
                a.name.as_str()
            } else {
                &c.text
            };
            let label_text = match c.lane {
                VIDEO => format!(
                    "{}  {}    {}    {}",
                    ic::FILM_STRIP,
                    name,
                    time(c.len),
                    if c.filter > 0 { FILTERS[c.filter] } else { "" }
                ),
                AUDIO => format!("{}  {}    {}", ic::MUSIC_NOTES, name, time(c.len)),
                TEXT => format!("{}   {}", ic::TEXT_T, name.lines().next().unwrap_or("")),
                _ if c.asset.is_none() => format!("{}   Sticker", name),
                _ => format!("{}   {}", ic::STACK, name),
            };
            label(
                &clipui,
                b.min
                    + vec2(
                        8.,
                        if c.lane == VIDEO || c.lane == AUDIO {
                            10.
                        } else {
                            b.height() / 2.
                        },
                    ),
                LC,
                label_text,
                12.,
                FG,
            );
            if let Some(a) = a {
                if c.lane == VIDEO
                    && let Some(tex) = &self.thumbs[c.asset.unwrap()]
                {
                    let h = b.height() - 20. - if a.pcm.is_empty() { 1. } else { 12. };
                    let width = h * 1.58;
                    let mut x = b.left() + ((vis.left() - b.left()) / width).floor() * width;
                    while x < vis.right() {
                        cover(&clipui, rect(x, b.top() + 20., width, h), tex, 0.);
                        x += width
                    }
                }
                if !a.pcm.is_empty() {
                    let h = if c.lane == AUDIO {
                        b.height() - 21.
                    } else {
                        11.
                    };
                    let area = rect(vis.left(), b.bottom() - h - 1., vis.width(), h);
                    wave(
                        &clipui,
                        area,
                        a,
                        c.offset + (vis.left() - b.left()) / px * c.speed,
                        vis.width() / px * c.speed,
                        if c.lane == AUDIO {
                            C::from_rgb(31, 167, 229)
                        } else {
                            C::from_rgb(12, 179, 172)
                        },
                    );
                }
            }
            if self.selected == Some(i) {
                ui.painter().rect_stroke(b.shrink(0.8), 4., (1.8, FG));
                for x in [b.left() + 2.6, b.right() - 2.6] {
                    fill(
                        ui,
                        center(pos2(x, b.center().y), 4., b.height() - 5.),
                        1.,
                        FG,
                    );
                }
            }
        }
        if let Some((i, c)) = edits {
            self.p.clips[i] = c
        }
        if !ui.input(|i| i.pointer.primary_down()) {
            self.drag = None
        }
        if let Some(id) = DragAndDrop::payload::<usize>(ui.ctx())
            && let Some(pt) = ui.input(|i| i.pointer.interact_pos())
            && tracks.contains(pt)
            && let Some(a) = self.bank.get(*id)
        {
            let lane = if a.audio_only() {
                AUDIO
            } else if lanes[OVERLAY].contains(pt) {
                OVERLAY
            } else {
                VIDEO
            };
            let mut start = ((pt.x - base) / px).max(0.);
            if self.snap {
                for edge in self
                    .p
                    .clips
                    .iter()
                    .flat_map(|c| [c.start, c.end()])
                    .chain([self.t, 0.])
                {
                    if (start - edge).abs() * px < 9. {
                        start = edge;
                        break;
                    }
                }
            }
            let b = rect(
                base + start * px,
                lanes[lane].top(),
                (a.len * px).max(8.),
                lanes[lane].height(),
            );
            fill(ui, b, 5., C::from_rgba_unmultiplied(0, 129, 135, 191));
            ui.painter().rect_stroke(b, 5., (1., CYAN));
            label(ui, b.left_center() + vec2(6., 0.), LC, &a.name, 13., FG);
            if ui.input(|i| i.pointer.any_released()) {
                let mut c = Clip::new(Some(*id), lane, start, a.len);
                if lane == OVERLAY {
                    c.scale = 42.;
                    c.x = 25.;
                    c.y = 22.;
                }
                self.add(c);
                DragAndDrop::clear_payload(ui.ctx());
            }
        }
        let x = base + self.t * px;
        let y = tracks.top();
        if x >= tracks.left() && x <= tracks.right() {
            let painter = ui.painter().with_clip_rect(r);
            painter.line_segment([pos2(x, y + 9.), pos2(x, body.bottom())], (1.6, FG));
            painter.add(Shape::convex_polygon(
                vec![
                    pos2(x - 5., y),
                    pos2(x + 5., y),
                    pos2(x + 5., y + 10.),
                    pos2(x, y + 15.),
                    pos2(x - 5., y + 10.),
                ],
                PANEL,
                (2., FG),
            ));
        }
    }
}

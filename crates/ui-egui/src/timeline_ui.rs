//! Window › Timeline: a floating panel that creates and drives the document timeline. All actions
//! run the engine `timeline.*` commands, so the control channel drives it the same way.

use egui::{RichText, vec2};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::PhotocraftApp;
use crate::theme::Tokens;

/// Timeline panel view state.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TimelineUi {
    pub open: bool,
    #[serde(default)]
    pub onion: OnionSkin,
    #[serde(default)]
    pub export: FrameExport,
    /// Playing back (auto-advancing the playhead at the frame rate).
    #[serde(default)]
    pub playing: bool,
    /// egui time (seconds) of the last auto-advance.
    #[serde(default, skip)]
    pub last_time: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FrameExport {
    template: String,
    clip_only: bool,
}

impl Default for FrameExport {
    fn default() -> Self {
        Self { template: "frame_{index}.png".into(), clip_only: false }
    }
}

impl FrameExport {
    fn menu(&mut self, ui: &mut egui::Ui, tl: &photocraft_doc::Timeline) -> bool {
        let button = ui.add_enabled(!cfg!(target_arch = "wasm32"), egui::Button::new(tl!("Export Frames…")));
        let mut export = false;
        egui::Popup::menu(&button).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
            ui.set_width(300.0);
            ui.strong(tl!("Filename template"));
            ui.add(egui::TextEdit::singleline(&mut self.template).char_limit(240).desired_width(f32::INFINITY));
            ui.weak(tl!("Use {index} for 1 or {index:04} for 0001."));
            ui.weak(tl!("PNG, JPEG or WebP"));
            ui.checkbox(&mut self.clip_only, tl!("Export clip range only"));
            let (first, last) = if self.clip_only { (tl.work_start + 1, tl.work_end) } else { (1, tl.duration) };
            let preview = photocraft_engine::frame_filename(&self.template, first);
            let valid = preview.is_ok();
            match preview {
                Ok(name) => {
                    ui.monospace(name);
                    ui.label(format!("{}: {} – {}", tl!("Frames"), first, last));
                }
                Err(e) => {
                    ui.colored_label(Tokens::get(ui.ctx()).danger, e.to_string());
                }
            }
            ui.weak(tl!("Existing files will not be replaced."));
            if ui.add_enabled(valid, egui::Button::new(tl!("Choose Folder and Export…"))).clicked() {
                export = true;
                ui.close();
            }
        });
        export
    }
}

/// Canvas guides only. Colors are display RGB and transparency is a percentage.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OnionSkin {
    pub enabled: bool,
    pub frames: u8,
    pub before: [u8; 3],
    pub after: [u8; 3],
    pub transparency: u8,
}

impl Default for OnionSkin {
    fn default() -> Self {
        Self { enabled: false, frames: 1, before: [235, 75, 75], after: [50, 140, 245], transparency: 65 }
    }
}

impl OnionSkin {
    fn menus(&mut self, ui: &mut egui::Ui) {
        let toggle = ui.add(egui::Button::new(tl!("Onion Skin")).selected(self.enabled));
        egui::Popup::menu(&toggle).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
            ui.checkbox(&mut self.enabled, tl!("Enable Onion Skin"));
            ui.separator();
            ui.label(tl!("Frames on each side"));
            ui.add(egui::Slider::new(&mut self.frames, 1..=32));
        });
        let tint = ui.button(tl!("Tint"));
        // This is a persistent editor: swatches, tabs and the color field all need
        // to accept repeated clicks without dismissing the surrounding popup.
        let open_key = tint.id.with("tint-open");
        let mut open = ui.data(|d| d.get_temp::<bool>(open_key)).unwrap_or(false);
        if tint.clicked() {
            open = !open;
        }
        let picker = egui::Popup::from_response(&tint).open(open).close_behavior(egui::PopupCloseBehavior::IgnoreClicks).show(|ui| {
            let key = tint.id.with("edit-after");
            let mut after = ui.data(|d| d.get_temp::<bool>(key)).unwrap_or(false);
            ui.horizontal(|ui| {
                for (side, label, [r, g, b]) in [(false, tl!("Before"), self.before), (true, tl!("After"), self.after)] {
                    if crate::widgets::color_swatch_button(ui, egui::Color32::from_rgb(r, g, b), label).clicked() {
                        after = side;
                    }
                    ui.selectable_value(&mut after, side, label);
                }
            });
            ui.data_mut(|d| d.insert_temp(key, after));
            ui.separator();
            let rgb = if after { &mut self.after } else { &mut self.before };
            let [r, g, b] = *rgb;
            let mut color = egui::Color32::from_rgb(r, g, b);
            if egui::color_picker::color_picker_color32(ui, &mut color, egui::color_picker::Alpha::Opaque) {
                *rgb = [color.r(), color.g(), color.b()];
            }
        });
        if let Some(picker) = picker {
            open = !ui.input(|i| {
                i.key_pressed(egui::Key::Escape)
                    || (i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|p| !picker.response.rect.contains(p) && !tint.rect.contains(p)))
            });
        }
        ui.data_mut(|d| d.insert_temp(open_key, open));
        let transparency = ui.button(tl!("Transparency"));
        egui::Popup::menu(&transparency).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
            ui.label(tl!("Onion skin transparency"));
            ui.add(egui::Slider::new(&mut self.transparency, 0..=100).suffix("%"));
        });
    }
}

/// Menu checkmark for Window › Timeline.
pub fn checked(app: &PhotocraftApp, id: &str) -> Option<bool> {
    (id == "window.panel.timeline").then_some(app.ui.timeline.open)
}

/// Ids this module owns (for parity / enablement).
pub fn handles(id: &str) -> bool {
    id == "window.panel.timeline"
}

/// Toggle the Timeline panel.
pub fn menu(app: &mut PhotocraftApp, id: &str, _params: &Value) -> Option<Result<Value, String>> {
    if id == "window.panel.timeline" {
        app.ui.timeline.open = !app.ui.timeline.open;
        app.ui.timeline.playing = false;
        return Some(Ok(json!({ "open": app.ui.timeline.open })));
    }
    None
}

/// Render the Timeline panel.
pub fn windows(app: &mut PhotocraftApp, ctx: &egui::Context) {
    if !app.ui.timeline.open {
        return;
    }
    let mut tl = app.session.active().and_then(|d| d.doc.timeline.clone());
    if let Some(t) = &mut tl {
        t.duration = t.duration.min(1_000_000);
        t.clamp();
    }
    let have_doc = app.session.active().is_some();
    let mut act: Option<(&str, Value)> = None;
    let mut close = false;
    let mut toggle_play = false;
    let mut stop_play = false;
    let playing = app.ui.timeline.playing;
    let mut onion = app.ui.timeline.onion;
    let mut export = std::mem::take(&mut app.ui.timeline.export);
    let mut export_requested = false;
    let t = Tokens::get(ctx);

    let offset = (app.last_canvas_rect.height() - 210.0).max(8.0);
    crate::analysis_ui::panel_window(app, ctx, "timeline", tl!("Timeline"), vec2(0.0, offset), 660.0, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new(tl!("Animation")).strong().color(t.text));
            if have_doc {
                let mut start = tl.as_ref().map_or(1, |t| t.work_start + 1);
                let mut end = tl.as_ref().map_or(1, |t| t.work_end);
                let mut fps = tl.as_ref().map_or(30.0, |t| t.fps);
                ui.menu_button(tl!("Clip"), |ui| {
                    let mut changed = false;
                    egui::Grid::new("clip-settings").show(ui, |ui| {
                        ui.label(tl!("Clip start"));
                        changed |= ui.add(egui::DragValue::new(&mut start).range(1..=end)).changed();
                        ui.end_row();
                        ui.label(tl!("Clip end"));
                        changed |= ui.add(egui::DragValue::new(&mut end).range(start..=1_000_000)).changed();
                        ui.end_row();
                        ui.label(tl!("Frame rate"));
                        changed |= ui.add(egui::DragValue::new(&mut fps).speed(0.1).range(0.01..=1000.0).suffix(" fps")).changed();
                        ui.end_row();
                    });
                    if changed {
                        stop_play = true;
                        let duration = tl.as_ref().map_or(end, |t| t.duration.max(end));
                        let cmd = if tl.is_some() { "timeline.setProps" } else { "timeline.create" };
                        act = Some((cmd, json!({"duration":duration,"fps":fps,"workStart":start-1,"workEnd":end})));
                    }
                });
                onion.menus(ui);
                ui.weak(format!("{start} – {end}   ·   {fps} fps"));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if crate::icons::button(ui, "x", 20.0, false, tl!("Close")).clicked() {
                    close = true;
                }
            });
        });
        ui.separator();

        if !have_doc {
            ui.weak(tl!("Open a document to use the timeline."));
            return;
        }
        match &tl {
            None => {
                ui.horizontal(|ui| {
                    if crate::widgets::primary_button(ui, tl!("Add Frame"), 110.0).clicked() {
                        act = Some(("timeline.addFrame", json!({"frame":0})));
                    }
                    if crate::widgets::secondary_button(ui, tl!("Create Video Timeline"), 180.0).clicked() {
                        act = Some(("timeline.create", json!({ "duration": 30, "fps": 30.0 })));
                    }
                });
            }
            Some(tl) => {
                ui.horizontal(|ui| {
                    let play_icon = if playing { "pause" } else { "play" };
                    if crate::icons::button(ui, play_icon, 22.0, playing, if playing { tl!("Pause") } else { tl!("Play") }).clicked() {
                        toggle_play = true;
                    }
                    if crate::icons::button(ui, "square", 22.0, false, tl!("Stop")).clicked() {
                        if !playing {
                            act = Some(("timeline.setFrame", json!({ "frame": tl.work_start })));
                        }
                        stop_play = true;
                    }
                    if crate::icons::button(ui, "chevron-left", 22.0, false, tl!("Previous frame")).clicked() {
                        stop_play = true;
                        act = Some(("timeline.previousFrame", json!({})));
                    }
                    ui.label(
                        RichText::new(crate::i18n::fmt(
                            crate::i18n::t("Frame {current} / {total}"),
                            &[("current", &(tl.current + 1).to_string()), ("total", &tl.duration.to_string())],
                        ))
                        .color(t.text)
                        .monospace(),
                    );
                    if crate::icons::button(ui, "chevron-right", 22.0, false, tl!("Next frame")).clicked() {
                        stop_play = true;
                        act = Some(("timeline.nextFrame", json!({})));
                    }
                    ui.separator();
                    ui.label(RichText::new(format!("{:.2}s", tl.time())).color(t.text_dim).monospace());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if crate::icons::button(ui, "trash", 20.0, false, tl!("Delete Timeline")).clicked() {
                            stop_play = true;
                            act = Some(("timeline.delete", json!({})));
                        }
                        if ui.button(tl!("Add Frame")).clicked() {
                            act = Some(("timeline.addFrame", json!({"frame":tl.current})));
                            stop_play = true;
                        }
                        export_requested = export.menu(ui, tl);
                    });
                });
                ui.add_space(6.0);
                // Scrubber: frame playhead across the duration.
                {
                    ui.spacing_mut().slider_width = ui.available_width();
                    let mut frame = tl.current as f64;
                    let resp = ui.add(egui::Slider::new(&mut frame, 0.0..=(tl.duration - 1) as f64).integer().show_value(false));
                    if resp.changed() {
                        stop_play = true;
                        act = Some(("timeline.setFrame", json!({ "frame": frame as u64 })));
                    }
                }
            }
        }
        let (current, duration) = tl.as_ref().map_or((0, 1), |t| (t.current, t.duration));
        const STEP: f32 = 48.0;
        let key = ui.id().with(("frame-strip", app.session.active().map(|st| st.doc.id)));
        let previous = ui.data(|d| d.get_temp::<(usize, f32)>(key));
        let width = ui.available_width().max(STEP);
        let content_width = duration as f32 * STEP;
        let offset = previous.map_or(0.0, |(_, x)| x);
        let mut strip = egui::ScrollArea::horizontal().id_salt(key).max_height(58.0);
        // Reveal only the part of the selected cell outside the viewport. egui clamps
        // overscroll after painting, so bound the offset before drawing the last frames.
        if previous.is_none_or(|(frame, _)| frame != current) || offset + width > content_width {
            let left = current as f32 * STEP;
            let x = offset.max(left + STEP - width).min(left);
            strip = strip.horizontal_scroll_offset(x.clamp(0.0, (content_width - width).max(0.0)));
        }
        let output = strip.show_viewport(ui, |ui, viewport| {
            let origin = ui.cursor().min;
            ui.set_min_size(vec2(content_width, 46.0));
            let first = (viewport.left() / STEP) as usize;
            let last = ((viewport.right() / STEP).ceil() as usize).min(duration);
            for i in first..last {
                let rect = egui::Rect::from_min_size(origin + vec2(i as f32 * STEP, 2.0), vec2(44.0, 44.0));
                let in_clip = tl.as_ref().is_none_or(|t| (t.work_start..t.work_end).contains(&i));
                let text = RichText::new((i + 1).to_string()).monospace().color(if in_clip { t.text } else { t.text_faint });
                let mut cell = ui.new_child(egui::UiBuilder::new().id_salt(i).max_rect(rect));
                let r = cell.place(rect, egui::Button::new(text).selected(i == current));
                if r.clicked() {
                    stop_play = true;
                    act = Some((if tl.is_some() { "timeline.setFrame" } else { "timeline.addFrame" }, json!({"frame":i})));
                }
                if r.secondary_clicked() {
                    stop_play = true;
                }
                r.context_menu(|ui| {
                    for (label, command) in [
                        (tl!("Add Frame"), "timeline.addFrame"),
                        (tl!("Duplicate Frame"), "timeline.duplicateFrame"),
                        (tl!("Remove Frame"), "timeline.removeFrame"),
                    ] {
                        if ui.add_enabled(tl.is_some() || command == "timeline.addFrame", egui::Button::new(label)).clicked() {
                            act = Some((command, json!({"frame":i})));
                            stop_play = true;
                            ui.close();
                        }
                    }
                });
            }
        });
        ui.data_mut(|d| d.insert_temp(key, (current, output.state.offset.x)));
    });

    app.ui.timeline.export = export;
    if export_requested {
        stop_play = true;
        let settings = &app.ui.timeline.export;
        let params = json!({"template":settings.template, "workArea":settings.clip_only});
        if let Err(error) = crate::menus::invoke(app, ctx, "file.export.renderVideo", params) {
            crate::notices::error(app, error);
        }
    }
    if app.ui.timeline.onion != onion {
        app.ui.timeline.onion = onion;
        ctx.request_repaint();
    }
    if close {
        app.ui.timeline.open = false;
        app.ui.timeline.playing = false;
    }
    if stop_play {
        app.ui.timeline.playing = false;
    } else if toggle_play {
        app.ui.timeline.playing = !app.ui.timeline.playing;
        app.ui.timeline.last_time = ctx.input(|i| i.time);
    }
    if let Some((cmd, p)) = act {
        let _ = app.run(cmd, p);
    }
    // Playback: auto-advance the playhead at the frame rate (loops).
    if app.ui.timeline.playing {
        if let Some(t) = tl {
            let now = ctx.input(|i| i.time);
            let period = 1.0 / f64::from(t.fps.clamp(0.01, 1000.0));
            let steps = ((now - app.ui.timeline.last_time) / period).floor() as usize;
            if steps > 0 || !(t.work_start..t.work_end).contains(&t.current) {
                app.ui.timeline.last_time += steps as f64 * period;
                let len = t.work_end - t.work_start;
                let next =
                    if (t.work_start..t.work_end).contains(&t.current) { t.work_start + (t.current - t.work_start + steps % len) % len } else { t.work_start };
                let _ = app.run("timeline.setFrame", json!({ "frame": next as u64 }));
            }
            ctx.request_repaint();
        } else {
            app.ui.timeline.playing = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{Harness, kittest::Queryable};

    #[test]
    fn stop_step_and_scrub_pause_playback_and_second_stop_rewinds() {
        let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), crate::Services::default());
        app.run("file.new", json!({"width": 100, "height": 80})).unwrap();
        app.run("timeline.create", json!({"duration": 10, "fps": 30.0})).unwrap();
        app.ui.timeline.open = true;
        app.last_canvas_rect = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(1000.0, 700.0));

        let mut h = Harness::builder().with_size(vec2(1000.0, 700.0)).with_step_dt(0.001).build_ui_state(|ui, app| windows(app, ui.ctx()), app);
        h.run_steps(2);

        // Start playback via Play button.
        h.get_by_label("Play").click();
        h.run_steps(2);
        assert!(h.state().ui.timeline.playing);

        // Move to frame 5 while playing; first Stop pauses at the current frame without rewinding.
        h.state_mut().run("timeline.setFrame", json!({"frame": 5})).unwrap();
        h.get_by_label("Stop").click();
        h.run_steps(2);
        assert!(!h.state().ui.timeline.playing, "first Stop pauses playback");
        assert_eq!(h.state().session.active().unwrap().doc.timeline.as_ref().unwrap().current, 5);

        // Second Stop while already paused rewinds to frame 0.
        h.get_by_label("Stop").click();
        h.run_steps(2);
        assert!(!h.state().ui.timeline.playing);
        assert_eq!(h.state().session.active().unwrap().doc.timeline.as_ref().unwrap().current, 0);

        // Next frame and Previous frame pause playback.
        h.state_mut().ui.timeline.playing = true;
        h.run_steps(1);
        h.get_by_label("Next frame").click();
        h.run_steps(2);
        assert!(!h.state().ui.timeline.playing, "Next frame pauses playback");
        assert_eq!(h.state().session.active().unwrap().doc.timeline.as_ref().unwrap().current, 1);

        h.state_mut().ui.timeline.playing = true;
        h.run_steps(1);
        h.get_by_label("Previous frame").click();
        h.run_steps(2);
        assert!(!h.state().ui.timeline.playing, "Previous frame pauses playback");
        assert_eq!(h.state().session.active().unwrap().doc.timeline.as_ref().unwrap().current, 0);

        // Scrubbing the playhead slider pauses playback and updates the current frame.
        h.state_mut().ui.timeline.playing = true;
        h.run_steps(1);
        let slider = h.get_by_role(egui::accesskit::Role::Slider).rect();
        let target = egui::pos2(slider.right() - 8.0, slider.center().y);
        h.event(egui::Event::PointerMoved(target));
        h.event(egui::Event::PointerButton { pos: target, button: egui::PointerButton::Primary, pressed: true, modifiers: egui::Modifiers::NONE });
        h.step();
        h.event(egui::Event::PointerButton { pos: target, button: egui::PointerButton::Primary, pressed: false, modifiers: egui::Modifiers::NONE });
        h.run_steps(2);
        assert!(!h.state().ui.timeline.playing, "scrubbing pauses playback");
        assert!(h.state().session.active().unwrap().doc.timeline.as_ref().unwrap().current > 0);
    }
}

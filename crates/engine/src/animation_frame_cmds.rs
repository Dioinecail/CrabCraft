//! Paint layers exposed on individual animation frames.
use photocraft_doc::{Document, Layer, LayerId, Timeline};
use serde_json::{Value, json};

use crate::{CommandSpec, EngineError, Result, Session, timeline_cmds::MAX_DURATION, video_cmds};

pub(crate) fn target(doc: &Document) -> Option<LayerId> {
    let current = doc.timeline.as_ref()?.current;
    let mut pending = vec![doc.layers.as_slice()];
    let mut target = None;
    while let Some(layers) = pending.pop() {
        for l in layers {
            if l.animation_frame == Some(current) {
                target = Some(l.id);
            }
            if let Some(ch) = l.children() {
                pending.push(ch);
            }
        }
    }
    target
}

/// Keep the Layers panel's eye toggle and layer comps from exposing other drawings.
pub(crate) fn hide_other_frames(layers: &mut [Layer], current: usize) {
    let mut pending = vec![layers];
    while let Some(layers) = pending.pop() {
        for l in layers {
            if l.animation_frame.is_some_and(|f| f != current) {
                l.visible = false;
            }
            if let Some(ch) = l.children_mut() {
                pending.push(ch);
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Action {
    Add,
    Duplicate,
    Remove,
}

fn assign(l: &mut Layer, frame: usize) {
    // Renumber generated names without replacing a name the artist chose.
    if l.animation_frame.is_some_and(|old| l.name == format!("Frame {}", old.saturating_add(1))) {
        l.name = format!("Frame {}", frame.saturating_add(1));
    }
    l.animation_frame = Some(frame);
}

fn edit(s: &mut Session, p: &Value, action: Action) -> Result<Value> {
    let (cmd, label) = match action {
        Action::Add => ("timeline.addFrame", "Add Frame"),
        Action::Duplicate => ("timeline.duplicateFrame", "Duplicate Frame"),
        Action::Remove => ("timeline.removeFrame", "Remove Frame"),
    };
    let bad = |msg: &str| EngineError::BadParams { cmd: cmd.into(), msg: msg.into() };
    let at = p.get("frame").and_then(Value::as_u64).and_then(|n| usize::try_from(n).ok()).ok_or_else(|| bad("Expected a zero-based frame index"))?;
    s.edit(label, |doc, active| {
        let mut t = doc.timeline.clone().unwrap_or_else(|| Timeline::new(1, 30.0));
        t.clamp();
        if at >= t.duration || t.duration > MAX_DURATION {
            return Err(bad("Frame outside the timeline"));
        }
        video_cmds::store(doc);
        let frames: Vec<_> = doc.walk().into_iter().filter_map(|(path, _, l)| l.animation_frame.map(|f| (path, l.id, f))).collect();
        let occupied = frames.iter().any(|&(_, _, f)| f == at);
        if action == Action::Remove {
            if t.duration == 1 && !occupied {
                return Err(bad("No frame to remove"));
            }
            for (path, _, f) in &frames {
                if *f > at
                    && let Some(l) = doc.layer_at_mut(path)
                {
                    assign(l, f - 1);
                }
            }
            for (_, id, f) in frames {
                if f == at {
                    doc.remove(id);
                }
            }
            if doc.layers.is_empty() {
                doc.layers.push(Layer::raster("Layer 1", doc.pixel_format()));
            }
            t.duration -= 1;
            t.work_start -= usize::from(at < t.work_start);
            t.work_end -= usize::from(at < t.work_end);
            t.current = at;
            doc.timeline = (t.duration > 0).then(|| {
                t.clamp();
                t
            });
        } else {
            // Fill an empty slot, or insert after an existing drawing.
            let insert = occupied || action == Action::Duplicate;
            if insert && t.duration >= MAX_DURATION {
                return Err(bad("Timeline is at its frame limit"));
            }
            let dest = at + usize::from(insert);
            let mut layers = Vec::new();
            for (path, id, f) in frames {
                let Some(l) = doc.layer_at_mut(&path) else { continue };
                if f == at && action == Action::Duplicate {
                    layers.push((Some(id), l.duplicate()));
                } else if insert && f > at {
                    assign(l, f.saturating_add(1));
                }
            }
            if insert {
                t.duration += 1;
                t.work_start += usize::from(dest <= t.work_start);
                t.work_end += usize::from(dest <= t.work_end);
            }
            if layers.is_empty() {
                layers.push((None, Layer::raster(format!("Frame {}", dest + 1), doc.pixel_format())));
            }
            for (above, mut l) in layers {
                assign(&mut l, dest);
                doc.insert_above(above, l);
            }
            t.current = dest;
            doc.timeline = Some(t);
        }
        video_cmds::sync(doc);
        *active = target(doc).or_else(|| doc.walk().into_iter().rev().find(|(_, _, l)| l.visible).map(|(_, _, l)| l.id));
        Ok(json!({"frame": doc.timeline.as_ref().map(|t| t.current), "layer": *active}))
    })
}

pub fn specs() -> Vec<CommandSpec> {
    let spec = |id, label, run| CommandSpec {
        id,
        label,
        run,
        menu: &[],
        shortcut: None,
        journal: true,
        params: "{frame: zero-based index} → {frame, layer}",
        enabled: |s| s.active().map(|_| ()).ok_or_else(|| "no document".into()),
    };
    vec![
        spec("timeline.addFrame", "Add Frame", |s, p| edit(s, p, Action::Add)),
        spec("timeline.duplicateFrame", "Duplicate Frame", |s, p| edit(s, p, Action::Duplicate)),
        spec("timeline.removeFrame", "Remove Frame", |s, p| edit(s, p, Action::Remove)),
    ]
}

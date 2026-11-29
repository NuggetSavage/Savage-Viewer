//! (Savage Viewer) Aids for fluid motion in the animation editor, none of
//! them in upstream nor in the Legacy Viewer:
//!
//! - ghost poses (onion skin): the skeleton of the frames before and after
//!   the playhead, drawn faintly with the editor's own skeleton lines;
//! - the motion trail: the path a joint travels around the playhead;
//! - the in-between: a key at the playhead, blended between the key before
//!   and the key after on each track;
//! - the seamless loop: the pose of the loop's start written at its end;
//! - "New keys are smooth": the interpolation a track starts with.
//!
//! Ghosts, trails and the settings are this viewer's display only. The
//! in-between and the seamless loop write ordinary rotation and position
//! keys, as the Key button does: a saved `.anim` or `.bvh` holds nothing
//! else, and nothing here reaches the grid.
use super::*;
use aurora_assets::anim::{PosKey, RotKey};
use document::{Interpolation, author, frame_time, has_key_on, upsert_key};
use serde::{Deserialize, Serialize};

/// Ghosts on each side of the playhead.
pub(super) const GHOST_COUNT: std::ops::RangeInclusive<u32> = 1..=3;
/// Frames between two ghosts.
pub(super) const GHOST_STEP: std::ops::RangeInclusive<u32> = 1..=30;
/// Frames the trail shows on each side of the playhead.
pub(super) const TRAIL_FRAMES: std::ops::RangeInclusive<u32> = 2..=60;
/// Joints that can show a trail at once: the selection and the four limbs
/// fit, and a whole-body selection does not turn the view into a tangle.
const MAX_TRAILS: usize = 8;

/// What the user chose for the aids, saved with the viewer's settings
/// (`Settings::anim_fluid`): nothing of it is part of an animation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Ghost poses shown.
    pub ghosts: bool,
    /// Ghosts on each side of the playhead (`GHOST_COUNT`).
    pub ghost_count: u32,
    /// Frames between two ghosts (`GHOST_STEP`).
    pub ghost_step: u32,
    /// The selected joint's motion trail shown.
    pub trail: bool,
    /// Frames of trail on each side of the playhead (`TRAIL_FRAMES`).
    pub trail_frames: u32,
    /// The wrists and ankles (the limb handles' joints) get a trail too.
    pub trail_limbs: bool,
    /// A track created by a key starts Smooth instead of Linear.
    pub smooth_new_keys: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            ghosts: false,
            ghost_count: 2,
            ghost_step: 5,
            trail: false,
            trail_frames: 15,
            trail_limbs: false,
            smooth_new_keys: true,
        }
    }
}

impl Config {
    /// A settings file edited by hand cannot ask for a hundred ghosts.
    pub(super) fn sanitized(mut self) -> Self {
        self.ghost_count = self.ghost_count.clamp(*GHOST_COUNT.start(), *GHOST_COUNT.end());
        self.ghost_step = self.ghost_step.clamp(*GHOST_STEP.start(), *GHOST_STEP.end());
        self.trail_frames = self.trail_frames.clamp(*TRAIL_FRAMES.start(), *TRAIL_FRAMES.end());
        self
    }
}

/// One frame of a joint's trail, in the avatar's model space.
struct TrailPoint {
    frame: u32,
    at: Vec3,
    /// The joint's own track has a key the user set on this frame.
    keyed: bool,
}

/// What the guides were sampled for: sampled again only when one changes.
#[derive(Clone, PartialEq)]
struct GuideKey {
    /// The document sampled: couple mode swaps it without a new revision.
    document: usize,
    revision: u64,
    frame: u32,
    ghosts: Option<(u32, u32)>,
    trail: Option<u32>,
    trail_bones: Vec<usize>,
}

/// The sampled guides: every joint's place for each ghost, nearest the
/// playhead first, and each trail. Model space, so that the avatar and the
/// camera can move without a new sampling.
struct Guides {
    key: GuideKey,
    before: Vec<Vec<Vec3>>,
    after: Vec<Vec<Vec3>>,
    trails: Vec<Vec<TrailPoint>>,
}

/// What the Loop seamless action is about to do, kept while its question
/// is on screen.
#[derive(Clone, Copy)]
pub(super) struct SeamlessAsk {
    pub from: u32,
    pub to: u32,
    /// Keys at `to` that would get another value.
    pub replaced: usize,
}

pub(super) struct State {
    pub config: Config,
    /// The settings were read: until then nothing is written back, and new
    /// tracks keep upstream's Linear (the tests run without settings).
    settings_loaded: bool,
    /// How far from the key before (0) to the key after (1) an in-between
    /// lands.
    pub tween: f32,
    /// In-betweens go to every keyed bone instead of the selection.
    pub tween_all: bool,
    /// A drag of the in-between slider began: its first change is the
    /// drag's one undo step.
    tween_drag_started: bool,
    pub seamless_ask: Option<SeamlessAsk>,
    guides: Option<Guides>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            config: Config::default(),
            settings_loaded: false,
            tween: 0.5,
            tween_all: false,
            tween_drag_started: false,
            seamless_ask: None,
            guides: None,
        }
    }
}

impl State {
    /// The interpolation of the tracks to come, once the settings are known.
    pub(super) fn new_tracks(&self) -> Option<Interpolation> {
        self.settings_loaded.then_some(if self.config.smooth_new_keys {
            Interpolation::Smooth
        } else {
            Interpolation::Linear
        })
    }
}

/// The frames of the ghosts before and after `frame`, nearest first, inside
/// the clip's range: a ghost of a frame the clip does not play would show a
/// pose that is not part of the motion.
pub(super) fn ghost_frames(frame: u32, start: u32, end: u32, count: u32, step: u32) -> (Vec<u32>, Vec<u32>) {
    let step = step.max(1);
    let before = (1..=count)
        .filter_map(|n| frame.checked_sub(n.checked_mul(step)?))
        .filter(|f| *f >= start && *f <= end)
        .collect();
    let after = (1..=count)
        .filter_map(|n| frame.checked_add(n.checked_mul(step)?))
        .filter(|f| *f >= start && *f <= end)
        .collect();
    (before, after)
}

/// The frames a trail covers around `frame`, inside the clip's range; empty
/// when the playhead is outside it.
pub(super) fn trail_span(frame: u32, start: u32, end: u32, window: u32) -> std::ops::RangeInclusive<u32> {
    frame.saturating_sub(window).max(start)..=frame.saturating_add(window).min(end)
}

/// How strongly a ghost shows, by its rank from the playhead (0 nearest):
/// the farther in time, the fainter.
pub(super) fn ghost_strength(rank: usize) -> f32 {
    match rank {
        0 => 0.7,
        1 => 0.45,
        _ => 0.28,
    }
}

/// The key before and the key after `frame`: the last one of an earlier
/// frame and the first one of a later frame, by the frame each key is drawn
/// on (`document::key_on_frame`). A key on the frame itself is neither, so
/// that an in-between can be set again over its own key. The keys are in
/// time order, as every sampling of a track assumes: two binary searches,
/// since the toolbar asks every frame whether the button has work.
fn neighbours<K>(keys: &[K], frame: u32, fps: u32, time: impl Fn(&K) -> f32) -> Option<(&K, &K)> {
    let on = |key: &K| (time(key) * fps as f32).round();
    let frame = frame as f32;
    let before = keys.partition_point(|key| on(key) < frame).checked_sub(1)?;
    let after = keys.partition_point(|key| on(key) <= frame);
    Some((keys.get(before)?, keys.get(after)?))
}

impl Document {
    /// "New keys are smooth" on or off. The hidden rest tracks of a draft
    /// (one key each, never the user's) follow it, so that the first key set
    /// on one of them starts the track with the chosen interpolation. A
    /// track holding keys of the user's, an imported one or one read from a
    /// project is never touched.
    pub(super) fn set_new_tracks(&mut self, mode: Interpolation) {
        self.new_tracks = mode;
        for track in self
            .tracks
            .iter_mut()
            .filter(|track| !track.authored && track.motion.rot_keys.len() <= 1 && track.motion.pos_keys.len() <= 1)
        {
            track.interpolation = mode;
        }
    }

    /// Whether `track` takes an in-between: one of `bones`, or with `None`
    /// every enabled track of the user's.
    fn tweened(track: &document::Track, bones: Option<&[usize]>) -> bool {
        bones.map_or(track.authored && track.enabled, |bones| bones.contains(&track.bone))
    }

    /// Whether an in-between at `at` has something to write: a key before
    /// and a key after on a rotation or a position channel.
    pub(super) fn can_tween(&self, at: u32, bones: Option<&[usize]>) -> bool {
        let fps = self.fps;
        self.tracks.iter().filter(|track| Self::tweened(track, bones)).any(|track| {
            neighbours(&track.motion.rot_keys, at, fps, |key| key.time).is_some()
                || neighbours(&track.motion.pos_keys, at, fps, |key| key.time).is_some()
        })
    }

    /// Write at frame `at` a key between the key before and the key after
    /// of each channel: `amount` 0 is the key before, 1 the key after, the
    /// rotation along the shortest turn and the position on the straight
    /// line. The track's own interpolation is not used: the slider is the
    /// share asked for. A channel without both neighbours is left alone.
    /// Returns the number of keys written.
    pub(super) fn tween_keys(&mut self, at: u32, bones: Option<&[usize]>, amount: f32) -> usize {
        let amount = if amount.is_finite() { amount.clamp(0.0, 1.0) } else { 0.5 };
        let frame = at.min(self.max_frame());
        let fps = self.fps;
        let time = frame_time(frame, fps);
        let mut written = 0;
        for track in self.tracks.iter_mut().filter(|track| Self::tweened(track, bones)) {
            let rotation = neighbours(&track.motion.rot_keys, frame, fps, |key| key.time)
                .map(|(a, b)| a.rotation.slerp(b.rotation, amount).normalize())
                .filter(|rotation| rotation.is_finite());
            let position = neighbours(&track.motion.pos_keys, frame, fps, |key| key.time)
                .map(|(a, b)| a.position.lerp(b.position, amount))
                .filter(|position| position.is_finite());
            if rotation.is_none() && position.is_none() {
                continue;
            }
            author(track, rotation.is_some(), position.is_some());
            if let Some(rotation) = rotation {
                upsert_key(&mut track.motion.rot_keys, frame, fps, RotKey { time, rotation });
                written += 1;
            }
            if let Some(position) = position {
                upsert_key(&mut track.motion.pos_keys, frame, fps, PosKey { time, position });
                written += 1;
            }
        }
        written
    }

    /// The frames a seamless loop copies from and to: the clip's loop start
    /// and loop end (the Clip page's, in seconds from the clip's start).
    /// With `last_key_only`, the preview and the export stop one frame after
    /// the last key (`animation_for_export`), holding it: the loop closes on
    /// that key. `None` when the loop is not one frame long.
    pub(super) fn seamless_frames(&self, last_key_only: bool) -> Option<(u32, u32)> {
        let (loop_in, loop_out) = (self.meta.loop_in, self.meta.loop_out);
        if !loop_in.is_finite() || !loop_out.is_finite() {
            return None;
        }
        let frame = |seconds: f32| {
            let offset = (seconds.max(0.0) * self.fps as f32).round() as u32;
            self.start.saturating_add(offset).min(self.end)
        };
        let from = frame(loop_in);
        let mut to = frame(loop_out);
        if last_key_only && let Some(last) = self.last_authored_keyframe() {
            to = to.min(last);
        }
        (from < to).then_some((from, to))
    }

    /// The tracks a seamless loop writes on: the user's, with keys.
    fn loops(track: &document::Track) -> bool {
        track.authored && (!track.motion.rot_keys.is_empty() || !track.motion.pos_keys.is_empty())
    }

    /// Whether the seamless loop has a track to write on.
    pub(super) fn can_loop_seamless(&self) -> bool {
        self.tracks.iter().any(Self::loops)
    }

    /// The keys at frame `to` that a seamless loop from `from` would give
    /// another value: what the user is asked about first. A key that already
    /// holds the loop start's value is not counted.
    pub(super) fn seamless_replaced(&self, from: u32, to: u32) -> usize {
        let fps = self.fps;
        let time = frame_time(from, fps);
        let mut replaced = 0;
        for track in self.tracks.iter().filter(|track| Self::loops(track)) {
            if let Some(target) = track.rotation_at(time)
                && track
                    .motion
                    .rot_keys
                    .iter()
                    .any(|key| document::key_on_frame(key.time, to, fps) && key.rotation.dot(target).abs() < 1.0 - 1e-6)
            {
                replaced += 1;
            }
            if let Some(target) = track.position_at(time)
                && track
                    .motion
                    .pos_keys
                    .iter()
                    .any(|key| document::key_on_frame(key.time, to, fps) && key.position.distance_squared(target) > 1e-10)
            {
                replaced += 1;
            }
        }
        replaced
    }

    /// Give every track of the user's, at frame `to`, the value it has at
    /// frame `from`: the loop then jumps between two equal poses. Each
    /// channel keeps to itself (a track without position keys gets none).
    /// Returns the number of keys written.
    pub(super) fn make_loop_seamless(&mut self, from: u32, to: u32) -> usize {
        let fps = self.fps;
        let to = to.min(self.max_frame());
        let (source, time) = (frame_time(from, fps), frame_time(to, fps));
        let mut written = 0;
        for track in self.tracks.iter_mut().filter(|track| Self::loops(track)) {
            // both read before either is written: the two channels of a
            // track never depend on each other, but `to` may equal a key
            let rotation = track.rotation_at(source).filter(|rotation| rotation.is_finite());
            let position = track.position_at(source).filter(|position| position.is_finite());
            if let Some(rotation) = rotation {
                upsert_key(&mut track.motion.rot_keys, to, fps, RotKey { time, rotation });
                written += 1;
            }
            if let Some(position) = position {
                upsert_key(&mut track.motion.pos_keys, to, fps, PosKey { time, position });
                written += 1;
            }
        }
        written
    }

    /// The local pose the clip gives at `time`, on `rest` (the avatar's own
    /// joint positions): each enabled track's rotation, and its position
    /// from the key's origin as the scene applies it
    /// (`scene::ik::animations::apply`). The joints without a track keep
    /// the rest skeleton, which is what the editor shows around the clip.
    pub(super) fn local_pose_at(&self, rig: &Rig, time: f32, rest: &[Vec3]) -> (Vec<Quat>, Vec<Vec3>) {
        let mut rotations = rig.local_rot.clone();
        let mut positions = if rest.len() == rig.len() {
            rest.to_vec()
        } else {
            rig.local_pos.clone()
        };
        for track in self.tracks.iter().filter(|track| track.enabled && track.bone < rig.len()) {
            if let Some(rotation) = track.rotation_at(time).filter(|q| q.is_finite() && q.length_squared() > 0.00001) {
                rotations[track.bone] = rotation.normalize();
            }
            if let Some(position) = track.position_at(time).filter(|p| p.is_finite()) {
                positions[track.bone] = rig.key_origin(track.bone) + position;
            }
        }
        (rotations, positions)
    }

    /// Whether the user set a key of `bone` on `frame`.
    fn keyed_on(&self, bone: usize, frame: u32) -> bool {
        self.tracks.iter().any(|track| {
            track.bone == bone
                && track.authored
                && (has_key_on(&track.motion.rot_keys, frame, self.fps) || has_key_on(&track.motion.pos_keys, frame, self.fps))
        })
    }
}

/// Sample the ghosts and the trails of `key` on the avatar `frame` shows.
/// The avatar's own joint positions and scales come from the displayed
/// skeleton, so that the guides fit its shape; `None` when that skeleton
/// cannot be read.
fn sample_guides(document: &Document, rig: &Rig, frame: &Frame, key: GuideKey) -> Option<Guides> {
    let (shaped, scales) = authoring::local_pose(rig, frame)?;
    let fps = document.fps;
    let joints_at = |at: u32| -> Vec<Vec3> {
        let (rotations, positions) = document.local_pose_at(rig, frame_time(at, fps), &shaped.positions);
        rig.world_with(&rotations, Vec3::ZERO, &positions, &scales)
            .iter()
            .map(|joint| joint.w_axis.truncate())
            .collect()
    };
    let (mut before, mut after) = (Vec::new(), Vec::new());
    if let Some((count, step)) = key.ghosts {
        let (earlier, later) = ghost_frames(key.frame, document.start, document.end, count, step);
        before = earlier.into_iter().map(&joints_at).collect();
        after = later.into_iter().map(&joints_at).collect();
    }
    let mut trails: Vec<Vec<TrailPoint>> = key.trail_bones.iter().map(|_| Vec::new()).collect();
    if let Some(window) = key.trail {
        for at in trail_span(key.frame, document.start, document.end, window) {
            let joints = joints_at(at);
            for (trail, &bone) in trails.iter_mut().zip(&key.trail_bones) {
                if let Some(&point) = joints.get(bone).filter(|point| point.is_finite()) {
                    trail.push(TrailPoint {
                        frame: at,
                        at: point,
                        keyed: document.keyed_on(bone, at),
                    });
                }
            }
        }
    }
    Some(Guides {
        key,
        before,
        after,
        trails,
    })
}

impl Editor {
    /// Take the saved settings once, then report (true) a change made in the
    /// editor so that the caller saves it, as `sync_poser_settings` does.
    pub fn sync_anim_fluid_settings(&mut self, config: &mut Config) -> bool {
        let fluid = &mut self.clip.fluid;
        if !fluid.settings_loaded {
            fluid.config = config.clone().sanitized();
            fluid.settings_loaded = true;
        }
        if *config != fluid.config {
            *config = fluid.config.clone();
            true
        } else {
            false
        }
    }

    /// The joints that show a trail: the selected one, those selected with
    /// it, and the limb handles' joints when asked.
    fn trail_bones(&self, rig: &Rig) -> Vec<usize> {
        let mut bones: Vec<usize> = self.selected.into_iter().chain(self.clip_followers()).collect();
        if self.clip.fluid.config.trail_limbs {
            bones.extend(limbs(rig).into_iter().map(|limb| limb.end));
        }
        let mut seen = HashSet::new();
        bones.retain(|bone| *bone < rig.len() && seen.insert(*bone));
        bones.truncate(MAX_TRAILS);
        bones
    }

    /// Draw the ghost poses and the motion trails under the skeleton, in
    /// the editor's world overlay. The poses are sampled when the clip, the
    /// playhead, the selection or the settings change, not every frame:
    /// only their projection follows the camera.
    pub(in crate::ik_edit) fn fluid_overlay(
        &mut self,
        painter: &egui::Painter,
        palette: &Palette,
        world: &World,
        proj: &Projector,
        frame: &Frame,
    ) {
        let config = &self.clip.fluid.config;
        if !self.clip.active || self.clip.waiting_source() || !(config.ghosts || config.trail) {
            self.clip.fluid.guides = None;
            return;
        }
        let Some(document) = self.clip.document.clone() else {
            self.clip.fluid.guides = None;
            return;
        };
        let rig = &world.avatar_lib.rig;
        let key = GuideKey {
            document: Arc::as_ptr(&document) as usize,
            revision: self.clip.revision,
            frame: self.clip.frame,
            ghosts: config.ghosts.then_some((config.ghost_count, config.ghost_step)),
            trail: config.trail.then_some(config.trail_frames),
            trail_bones: if config.trail { self.trail_bones(rig) } else { Vec::new() },
        };
        if self.clip.fluid.guides.as_ref().is_none_or(|guides| guides.key != key) {
            self.clip.fluid.guides = sample_guides(&document, rig, frame, key);
        }
        let Some(guides) = &self.clip.fluid.guides else { return };
        let project = |point: Vec3| proj.project(frame.model.transform_point3(point)).map(|(at, _)| at);
        // the shafts the skeleton itself shows (`skeleton_segments`)
        let shafts: Vec<(usize, usize)> = rig
            .canonical_names
            .iter()
            .enumerate()
            .filter(|(_, name)| self.visibility.visible(name))
            .filter_map(|(joint, _)| Some((self.visibility.parent(rig, joint)?, joint)))
            .collect();
        // Earlier frames are dashed and amber, later frames solid and
        // violet: the dash tells them apart without the colors.
        for (poses, color, dashed) in [(&guides.before, palette.amber, true), (&guides.after, palette.violet_light, false)] {
            for (rank, joints) in poses.iter().enumerate().rev() {
                let stroke = Stroke::new(1.6, color.gamma_multiply(ghost_strength(rank)));
                for &(parent, joint) in &shafts {
                    let (Some(a), Some(b)) = (joints.get(parent).copied(), joints.get(joint).copied()) else {
                        continue;
                    };
                    let (Some(a), Some(b)) = (project(a), project(b)) else { continue };
                    if dashed {
                        painter.extend(egui::Shape::dashed_line(&[a, b], stroke, 5.0, 3.0));
                    } else {
                        painter.line_segment([a, b], stroke);
                    }
                }
            }
        }
        for trail in &guides.trails {
            let points: Vec<(egui::Pos2, &TrailPoint)> = trail.iter().filter_map(|point| Some((project(point.at)?, point))).collect();
            // a gap where a point leaves the view: never a line across it
            for pair in points.windows(2) {
                if pair[1].1.frame == pair[0].1.frame + 1 {
                    painter.line_segment([pair[0].0, pair[1].0], Stroke::new(1.4, palette.teal.gamma_multiply(0.75)));
                }
            }
            for (at, point) in &points {
                if point.keyed {
                    // a keyed frame: a ring around a dot, larger than a tick
                    painter.circle_filled(*at, 2.2, palette.teal);
                    painter.circle_stroke(*at, 4.5, Stroke::new(1.4, palette.teal));
                } else {
                    painter.circle_filled(*at, 1.4, palette.teal.gamma_multiply(0.9));
                }
            }
        }
    }

    /// The Display page's guides: the ghost poses and the motion trail.
    pub(super) fn fluid_display_ui(&mut self, ui: &mut egui::Ui, palette: &Palette) {
        let config = &mut self.clip.fluid.config;
        widgets::section_header(ui, palette, "ghost-3-filled", aurora_i18n::tr!("anim-fluid-guides"));
        widgets::switch_labeled(ui, palette, &mut config.ghosts, aurora_i18n::tr!("anim-fluid-ghosts"))
            .on_hover_text(aurora_i18n::tr!("anim-fluid-ghosts-tip"));
        if config.ghosts {
            egui::Grid::new("anim-fluid-ghost-settings").num_columns(2).show(ui, |ui| {
                ui.label(aurora_i18n::tr!("anim-fluid-ghost-count"));
                ui.add(egui::DragValue::new(&mut config.ghost_count).range(GHOST_COUNT).speed(0.05))
                    .on_hover_text(aurora_i18n::tr!("anim-fluid-ghost-count-tip"));
                ui.end_row();
                ui.label(aurora_i18n::tr!("anim-fluid-ghost-step"));
                ui.add(egui::DragValue::new(&mut config.ghost_step).range(GHOST_STEP).speed(0.1))
                    .on_hover_text(aurora_i18n::tr!("anim-fluid-ghost-step-tip"));
                ui.end_row();
            });
        }
        widgets::switch_labeled(ui, palette, &mut config.trail, aurora_i18n::tr!("anim-fluid-trail"))
            .on_hover_text(aurora_i18n::tr!("anim-fluid-trail-tip"));
        if config.trail {
            egui::Grid::new("anim-fluid-trail-settings").num_columns(2).show(ui, |ui| {
                ui.label(aurora_i18n::tr!("anim-fluid-trail-frames"));
                ui.add(egui::DragValue::new(&mut config.trail_frames).range(TRAIL_FRAMES).speed(0.2))
                    .on_hover_text(aurora_i18n::tr!("anim-fluid-trail-frames-tip"));
                ui.end_row();
            });
            widgets::checkbox(ui, palette, &mut config.trail_limbs, aurora_i18n::tr!("anim-fluid-trail-limbs"))
                .on_hover_text(aurora_i18n::tr!("anim-fluid-trail-limbs-tip"));
        }
        widgets::divider(ui, palette);
    }

    /// The timeline's View group: the two guides as switches, beside the
    /// zoom.
    pub(super) fn fluid_view_toggles(
        &mut self,
        ui: &mut egui::Ui,
        palette: &Palette,
        toggle: impl Fn(&mut egui::Ui, &Palette, &str, bool) -> egui::Response,
    ) {
        let config = &mut self.clip.fluid.config;
        if toggle(ui, palette, "ghost-3-filled", config.ghosts)
            .on_hover_ui(|ui| {
                ui.strong(aurora_i18n::tr!("anim-fluid-ghosts"));
                ui.label(aurora_i18n::tr!("anim-fluid-ghosts-tip"));
            })
            .clicked()
        {
            config.ghosts = !config.ghosts;
        }
        if toggle(ui, palette, "route", config.trail)
            .on_hover_ui(|ui| {
                ui.strong(aurora_i18n::tr!("anim-fluid-trail"));
                ui.label(aurora_i18n::tr!("anim-fluid-trail-tip"));
            })
            .clicked()
        {
            config.trail = !config.trail;
        }
    }

    /// The Tracks page's setting: what a new track's interpolation is.
    pub(super) fn fluid_smooth_ui(&mut self, ui: &mut egui::Ui, palette: &Palette) {
        widgets::switch_labeled(
            ui,
            palette,
            &mut self.clip.fluid.config.smooth_new_keys,
            aurora_i18n::tr!("anim-fluid-smooth-new-keys"),
        )
        .on_hover_text(aurora_i18n::tr!("anim-fluid-smooth-new-keys-tip"));
    }

    /// The bones an in-between is written on: `None` for every keyed bone.
    fn tween_bones(&self) -> Option<Vec<usize>> {
        (!self.clip.fluid.tween_all).then(|| self.selected.into_iter().chain(self.clip_followers()).collect())
    }

    /// Whether an in-between can be written at the playhead.
    pub(super) fn fluid_can_tween(&self) -> bool {
        let bones = self.tween_bones();
        !self.clip.waiting_source()
            && self
                .clip
                .document
                .as_ref()
                .is_some_and(|document| document.can_tween(self.clip.frame, bones.as_deref()))
    }

    /// Write the in-between at the playhead, `checkpoint` making it an undo
    /// step of its own (a slider drag is one step, begun at its first
    /// change).
    pub(super) fn fluid_tween(&mut self, checkpoint: bool) {
        if !self.fluid_can_tween() {
            return;
        }
        let bones = self.tween_bones();
        let (frame, amount) = (self.clip.frame, self.clip.fluid.tween);
        if checkpoint {
            self.clip.checkpoint();
        }
        if let Some(document) = self.clip.document.as_mut()
            && Arc::make_mut(document).tween_keys(frame, bones.as_deref(), amount) > 0
        {
            self.clip.changed();
        }
        // Drop the staged pose edits, as deleting a key does: the avatar
        // then shows the new key instead of the pose held over it.
        self.clip_seek(frame);
    }

    /// The Bone page's in-between: the share slider (it writes as it
    /// moves), the choice of bones and the button that writes at the shown
    /// share.
    pub(in crate::ik_edit) fn fluid_tween_ui(&mut self, ui: &mut egui::Ui, palette: &Palette) {
        ui.strong(aurora_i18n::tr!("anim-fluid-tween"))
            .on_hover_text(aurora_i18n::tr!("anim-fluid-tween-tip"));
        // read first: the choice of bones decides what is available
        widgets::checkbox(
            ui,
            palette,
            &mut self.clip.fluid.tween_all,
            aurora_i18n::tr!("anim-fluid-tween-all"),
        )
        .on_hover_text(aurora_i18n::tr!("anim-fluid-tween-all-tip"));
        let available = self.fluid_can_tween();
        let mut percent = (self.clip.fluid.tween * 100.0).round();
        let slider = ui
            .add_enabled(
                available,
                egui::Slider::new(&mut percent, 0.0..=100.0).fixed_decimals(0).suffix(" %"),
            )
            .on_hover_text(aurora_i18n::tr!("anim-fluid-tween-slider-tip"))
            .on_disabled_hover_text(aurora_i18n::tr!("anim-fluid-tween-unavailable"));
        self.clip.fluid.tween_drag_started |= slider.drag_started();
        if slider.changed() {
            self.clip.fluid.tween = (percent / 100.0).clamp(0.0, 1.0);
            // one undo step for a drag, one for a typed or clicked value
            let checkpoint = std::mem::take(&mut self.clip.fluid.tween_drag_started) || !slider.dragged();
            self.fluid_tween(checkpoint);
        }
        if !slider.dragged() && !slider.drag_started() {
            self.clip.fluid.tween_drag_started = false;
        }
        if widgets::action_button_if(
            ui,
            palette,
            "keyframes-filled",
            aurora_i18n::tr!("anim-fluid-tween-add"),
            widgets::ActionKind::Flat,
            egui::vec2(0.0, ui.spacing().interact_size.y),
            available,
        )
        .on_hover_text(aurora_i18n::tr!("anim-fluid-tween-tip"))
        .on_disabled_hover_text(aurora_i18n::tr!("anim-fluid-tween-unavailable"))
        .clicked()
        {
            self.fluid_tween(true);
        }
    }

    /// The frames the seamless loop would copy from and to, when it can run.
    pub(super) fn fluid_seamless_frames(&self) -> Option<(u32, u32)> {
        if self.clip.waiting_source() {
            return None;
        }
        let document = self.clip.document.as_ref()?;
        let last_key_only = self.clip.timeline_looping && self.clip.timeline_loop_last_key;
        document
            .can_loop_seamless()
            .then(|| document.seamless_frames(last_key_only))
            .flatten()
    }

    /// What the seamless loop's button says under the pointer: the two
    /// frames it works on (`fluid_seamless_frames`), or why it cannot.
    pub(super) fn fluid_seamless_tip(frames: Option<(u32, u32)>) -> String {
        match frames {
            Some((from, to)) => aurora_i18n::tr!("anim-fluid-seamless-tip", from = from, to = to).to_string(),
            None => aurora_i18n::tr!("anim-fluid-seamless-unavailable").to_string(),
        }
    }

    /// Loop seamless was pressed: done at once, unless keys of the loop's
    /// end would get another value, which is asked first.
    pub(super) fn fluid_seamless_request(&mut self) {
        let Some((from, to)) = self.fluid_seamless_frames() else { return };
        let replaced = self
            .clip
            .document
            .as_ref()
            .map_or(0, |document| document.seamless_replaced(from, to));
        if replaced > 0 {
            self.clip.fluid.seamless_ask = Some(SeamlessAsk { from, to, replaced });
        } else {
            self.fluid_make_seamless(from, to);
        }
    }

    /// One undo step for the whole loop.
    fn fluid_make_seamless(&mut self, from: u32, to: u32) {
        self.clip.checkpoint();
        let Some(document) = self.clip.document.as_mut() else { return };
        Arc::make_mut(document).make_loop_seamless(from, to);
        self.clip.changed();
        // the avatar shows the clip again, not a pose staged over the keys
        self.clip_seek(self.clip.frame);
        self.clip.message = Some(aurora_i18n::tr!("anim-fluid-seamless-done", from = from, to = to).to_string());
    }

    /// The question before keys are replaced; Escape or a click beside it
    /// leaves the animation as it is.
    pub(super) fn fluid_seamless_confirm_ui(&mut self, ctx: &egui::Context, palette: &Palette) {
        let Some(ask) = self.clip.fluid.seamless_ask else { return };
        let (mut cancel, mut replace) = (false, false);
        let response = widgets::Modal::new(egui::Id::unique("anim-fluid-seamless-confirm")).show(ctx, |ui| {
            ui.set_width(380.0);
            ui.label(
                egui::RichText::new(aurora_i18n::tr!("anim-fluid-seamless"))
                    .size(17.0)
                    .color(palette.ink),
            );
            ui.add_space(8.0);
            ui.label(aurora_i18n::tr!(
                "anim-fluid-seamless-confirm",
                count = ask.replaced,
                from = ask.from,
                to = ask.to
            ));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                cancel = ui.button(aurora_i18n::tr!("common-cancel")).clicked();
                replace = widgets::action_button(
                    ui,
                    palette,
                    "infinity",
                    aurora_i18n::tr!("anim-fluid-seamless-replace"),
                    widgets::ActionKind::Primary,
                    egui::vec2(0.0, 26.0),
                )
                .clicked();
            });
        });
        if replace {
            self.clip.fluid.seamless_ask = None;
            // the clip may have changed under the question (an undo by key)
            if self.fluid_seamless_frames() == Some((ask.from, ask.to)) {
                self.fluid_make_seamless(ask.from, ask.to);
            }
        } else if cancel || response.should_close() {
            self.clip.fluid.seamless_ask = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::avatar::AvatarLibrary;
    use aurora_assets::anim::JointMotion;

    /// A clip with one track of the head: rotation keys at `rotations`
    /// (frame, turn around Z in radians), position keys at `positions`.
    fn head_clip(rig: &Rig, rotations: &[(u32, f32)], positions: &[(u32, Vec3)]) -> Document {
        let head = rig.names["mHead"];
        let mut document = Document::new();
        document.tracks.push(document::Track {
            bone: head,
            enabled: true,
            authored: true,
            base_position: rig.local_pos[head],
            motion: JointMotion {
                joint_name: "mHead".into(),
                priority: -1,
                rot_keys: rotations
                    .iter()
                    .map(|(frame, angle)| RotKey {
                        time: *frame as f32 / document::FPS,
                        rotation: Quat::from_rotation_z(*angle),
                    })
                    .collect(),
                pos_keys: positions
                    .iter()
                    .map(|(frame, position)| PosKey {
                        time: *frame as f32 / document::FPS,
                        position: *position,
                    })
                    .collect(),
            },
            interpolation: Interpolation::Linear,
            curve: document::Curve::default(),
        });
        document
    }

    /// The same rotation, whichever of its two signs each has. A dot
    /// product, not an angle: `acos` near 1 magnifies rounding.
    fn same_turn(a: Quat, b: Quat) -> bool {
        a.dot(b).abs() > 0.99999
    }

    fn angle_at(document: &Document, frame: u32) -> Option<f32> {
        let key = document.tracks[0]
            .motion
            .rot_keys
            .iter()
            .find(|key| document::key_on_frame(key.time, frame, document.fps))?;
        Some(key.rotation.to_euler(EulerRot::ZYX).0)
    }

    #[test]
    fn the_fluid_controls_use_icons_the_viewer_carries() {
        for icon in ["ghost-3-filled", "route", "keyframes-filled", "infinity"] {
            assert!(crate::ui::icons::embedded(icon), "{icon}");
        }
    }

    #[test]
    fn ghost_frames_stay_in_the_clip_and_come_nearest_first() {
        assert_eq!(ghost_frames(30, 0, 60, 3, 5), (vec![25, 20, 15], vec![35, 40, 45]));
        // the clip's start and end cut them off
        assert_eq!(ghost_frames(4, 0, 12, 3, 5), (vec![], vec![9]));
        assert_eq!(ghost_frames(10, 10, 20, 2, 5), (vec![], vec![15, 20]));
        // a step of 0 from a hand-edited file is one frame
        assert_eq!(ghost_frames(5, 0, 9, 1, 0), (vec![4], vec![6]));
        // the playhead outside the range shows only what is inside it
        assert_eq!(ghost_frames(70, 0, 60, 2, 10), (vec![60, 50], vec![]));
    }

    #[test]
    fn a_trail_spans_the_window_inside_the_clip() {
        assert_eq!(trail_span(30, 0, 60, 10), 20..=40);
        assert_eq!(trail_span(3, 0, 60, 10), 0..=13);
        assert_eq!(trail_span(55, 10, 60, 10), 45..=60);
        assert!(trail_span(80, 0, 60, 5).is_empty());
    }

    #[test]
    fn ghosts_fade_with_their_distance_in_time() {
        assert!(ghost_strength(0) > ghost_strength(1) && ghost_strength(1) > ghost_strength(2));
        assert_eq!(ghost_strength(2), ghost_strength(7));
    }

    #[test]
    fn hand_edited_settings_are_brought_into_range() {
        let config = Config {
            ghost_count: 40,
            ghost_step: 0,
            trail_frames: 5_000,
            ..Config::default()
        }
        .sanitized();
        assert_eq!((config.ghost_count, config.ghost_step, config.trail_frames), (3, 1, 60));
        let defaults = Config::default();
        assert!(!defaults.ghosts && !defaults.trail && defaults.smooth_new_keys);
        assert_eq!(defaults.clone().sanitized(), defaults);
    }

    #[test]
    fn an_in_between_blends_the_key_before_and_the_key_after() {
        let lib = AvatarLibrary::load();
        let rig = &lib.rig;
        let head = rig.names["mHead"];
        let (a, b) = (Vec3::new(0.0, 0.0, 0.1), Vec3::new(0.2, 0.0, 0.3));
        let mut document = head_clip(rig, &[(0, 0.0), (40, 0.8)], &[(0, a), (40, b)]);
        assert!(document.can_tween(10, Some(&[head])));
        assert_eq!(document.tween_keys(10, Some(&[head]), 0.5), 2);
        // half way by value, wherever the frame is between the two keys
        assert!((angle_at(&document, 10).unwrap() - 0.4).abs() < 1e-4);
        let position = document.tracks[0].motion.pos_keys[1].clone();
        assert!((position.time - 10.0 / document::FPS).abs() < 1e-6);
        assert!(position.position.distance(a.lerp(b, 0.5)) < 1e-6);
        // set again over its own key: still between 0 and 40, not 0 and 10
        assert_eq!(document.tween_keys(10, Some(&[head]), 0.25), 2);
        assert!((angle_at(&document, 10).unwrap() - 0.2).abs() < 1e-4);
        assert_eq!(document.tracks[0].motion.rot_keys.len(), 3);
        // 0 and 1 are the neighbours themselves
        document.tween_keys(10, Some(&[head]), 0.0);
        assert!(angle_at(&document, 10).unwrap().abs() < 1e-4);
        document.tween_keys(10, Some(&[head]), 1.0);
        assert!((angle_at(&document, 10).unwrap() - 0.8).abs() < 1e-4);
    }

    #[test]
    fn an_in_between_needs_a_key_on_both_sides() {
        let lib = AvatarLibrary::load();
        let rig = &lib.rig;
        let head = rig.names["mHead"];
        let mut document = head_clip(rig, &[(10, 0.0), (40, 0.8)], &[]);
        for frame in [0, 10, 40, 50] {
            assert!(!document.can_tween(frame, Some(&[head])), "frame {frame}");
            assert_eq!(document.tween_keys(frame, Some(&[head]), 0.5), 0);
        }
        assert_eq!(document.tracks[0].motion.rot_keys.len(), 2);
        // another bone, or no bone
        assert!(!document.can_tween(20, Some(&[rig.pelvis])));
        assert!(!document.can_tween(20, Some(&[])));
        // every keyed bone: the user's enabled tracks only
        assert!(document.can_tween(20, None));
        document.tracks[0].enabled = false;
        assert!(!document.can_tween(20, None));
        document.tracks[0].enabled = true;
        document.tracks[0].authored = false;
        assert!(!document.can_tween(20, None));
    }

    #[test]
    fn an_in_between_turns_the_short_way() {
        let lib = AvatarLibrary::load();
        let rig = &lib.rig;
        let head = rig.names["mHead"];
        let mut document = head_clip(rig, &[(0, 0.0), (20, 0.6)], &[]);
        // the same rotation with the opposite sign: still 0.3 at half way
        document.tracks[0].motion.rot_keys[1].rotation = -document.tracks[0].motion.rot_keys[1].rotation;
        document.tween_keys(10, Some(&[head]), 0.5);
        let key = document.tracks[0].motion.rot_keys[1].clone();
        assert!(same_turn(key.rotation, Quat::from_rotation_z(0.3)));
        assert!((key.rotation.length() - 1.0).abs() < 1e-5);
    }

    #[test]
    fn a_seamless_loop_copies_the_loop_start_to_the_loop_end() {
        let lib = AvatarLibrary::load();
        let rig = &lib.rig;
        let offset = Vec3::new(0.0, 0.0, 0.2);
        let mut document = head_clip(rig, &[(0, 0.3), (30, 0.9)], &[(0, Vec3::ZERO), (30, offset)]);
        document.range(0, 60);
        assert_eq!(document.seamless_frames(false), Some((0, 60)));
        // nothing at frame 60 yet: no question
        assert_eq!(document.seamless_replaced(0, 60), 0);
        assert_eq!(document.make_loop_seamless(0, 60), 2);
        assert!((angle_at(&document, 60).unwrap() - 0.3).abs() < 1e-4);
        assert!((angle_at(&document, 30).unwrap() - 0.9).abs() < 1e-4, "the keys between stay");
        let last = document.tracks[0].motion.pos_keys.last().unwrap();
        assert!(last.position.distance(Vec3::ZERO) < 1e-6 && (last.time - 2.0).abs() < 1e-6);
        // done twice it changes nothing and asks nothing
        assert_eq!(document.seamless_replaced(0, 60), 0);
        let keys = document.tracks[0].motion.rot_keys.len();
        document.make_loop_seamless(0, 60);
        assert_eq!(document.tracks[0].motion.rot_keys.len(), keys);
        // the exported clip starts and ends on the same pose
        let animation = document.animation().unwrap();
        let joint = &animation.joints[0];
        let (first, end) = (joint.rot_keys.first().unwrap(), joint.rot_keys.last().unwrap());
        assert!(same_turn(first.rotation, end.rotation));
    }

    #[test]
    fn a_seamless_loop_counts_the_keys_it_would_replace() {
        let lib = AvatarLibrary::load();
        let rig = &lib.rig;
        let mut document = head_clip(rig, &[(0, 0.3), (60, 0.9)], &[(0, Vec3::ZERO), (60, Vec3::ZERO)]);
        document.range(0, 60);
        // the rotation at 60 differs, the position there already matches
        assert_eq!(document.seamless_replaced(0, 60), 1);
        document.make_loop_seamless(0, 60);
        assert_eq!(document.seamless_replaced(0, 60), 0);
        assert_eq!(document.tracks[0].motion.rot_keys.len(), 2);
    }

    #[test]
    fn a_seamless_loop_follows_the_loop_points_and_the_last_key() {
        let lib = AvatarLibrary::load();
        let rig = &lib.rig;
        let mut document = head_clip(rig, &[(0, 0.0), (15, 0.5), (45, 0.9)], &[]);
        document.range(0, 90);
        document.meta.loop_in = 0.5;
        document.meta.loop_out = 2.0;
        assert_eq!(document.seamless_frames(false), Some((15, 60)));
        // the loop previewed to the last key closes on that key
        assert_eq!(document.seamless_frames(true), Some((15, 45)));
        assert_eq!(document.seamless_replaced(15, 45), 1);
        // a clip that starts later: loop times count from its start
        document.range(30, 90);
        document.meta.loop_in = 0.0;
        document.meta.loop_out = 2.0;
        assert_eq!(document.seamless_frames(false), Some((30, 90)));
        // no loop to close
        document.meta.loop_out = 0.0;
        assert_eq!(document.seamless_frames(false), None);
        document.meta.loop_out = f32::NAN;
        assert_eq!(document.seamless_frames(false), None);
        // only the user's tracks count
        assert!(document.can_loop_seamless());
        document.tracks[0].authored = false;
        assert!(!document.can_loop_seamless());
        assert_eq!(document.make_loop_seamless(30, 90), 0);
    }

    #[test]
    fn new_keys_are_smooth_only_on_tracks_without_keys_of_the_user() {
        let lib = AvatarLibrary::load();
        let rig = &lib.rig;
        let head = rig.names["mHead"];
        // an imported clip keeps its interpolation
        let mut imported = head_clip(rig, &[(0, 0.0), (30, 0.5)], &[]);
        imported.set_new_tracks(Interpolation::Smooth);
        assert_eq!(imported.tracks[0].interpolation, Interpolation::Linear);
        assert_eq!(imported.new_tracks, Interpolation::Smooth);
        // a draft's hidden rest track follows the setting, both ways
        let mut draft = head_clip(rig, &[(0, 0.0)], &[]);
        draft.tracks[0].authored = false;
        draft.set_new_tracks(Interpolation::Smooth);
        assert_eq!(draft.tracks[0].interpolation, Interpolation::Smooth);
        draft.set_new_tracks(Interpolation::Linear);
        assert_eq!(draft.tracks[0].interpolation, Interpolation::Linear);
        // a track the first key creates starts with it; upstream's default
        // without the setting
        assert_eq!(Document::new().new_tracks, Interpolation::Linear);
        let frame = Frame {
            model: Mat4::IDENTITY,
            joints: rig.world_with(&rig.local_rot, Vec3::ZERO, &rig.local_pos, &rig.scale),
            at: Instant::now(),
        };
        let mut document = Document::new();
        document.set_new_tracks(Interpolation::Smooth);
        document.record(rig, &frame, 0, &[head], &[]).unwrap();
        assert_eq!(document.tracks[0].interpolation, Interpolation::Smooth);
        let mut document = Document::new();
        document.record(rig, &frame, 0, &[head], &[]).unwrap();
        assert_eq!(document.tracks[0].interpolation, Interpolation::Linear);
        // nothing of it is written in a project
        let mut smooth = Document::new();
        smooth.set_new_tracks(Interpolation::Smooth);
        assert_eq!(smooth.project_json().unwrap(), Document::new().project_json().unwrap());
    }

    #[test]
    fn the_settings_wait_to_be_read_before_they_apply() {
        let mut editor = Editor::default();
        assert_eq!(editor.clip.fluid.new_tracks(), None);
        let mut saved = Config {
            smooth_new_keys: false,
            ghost_count: 9,
            ..Config::default()
        };
        // read once, brought into range, and the correction saved
        assert!(editor.sync_anim_fluid_settings(&mut saved));
        assert_eq!(saved.ghost_count, 3);
        assert_eq!(editor.clip.fluid.new_tracks(), Some(Interpolation::Linear));
        assert!(!editor.sync_anim_fluid_settings(&mut saved));
        // a change made in the editor is written back
        editor.clip.fluid.config.ghosts = true;
        assert!(editor.sync_anim_fluid_settings(&mut saved));
        assert!(saved.ghosts);
    }

    #[test]
    fn the_pose_of_a_frame_follows_the_tracks_and_rests_elsewhere() {
        let lib = AvatarLibrary::load();
        let rig = &lib.rig;
        let head = rig.names["mHead"];
        let lift = Vec3::new(0.0, 0.0, 0.25);
        let mut document = head_clip(rig, &[(0, 0.0), (30, 0.8)], &[]);
        document.tracks.push(document::Track {
            bone: rig.pelvis,
            enabled: true,
            authored: true,
            base_position: Vec3::ZERO,
            motion: JointMotion {
                joint_name: "mPelvis".into(),
                priority: -1,
                rot_keys: Vec::new(),
                pos_keys: vec![PosKey { time: 0.0, position: lift }],
            },
            interpolation: Interpolation::Linear,
            curve: document::Curve::default(),
        });
        let (rotations, positions) = document.local_pose_at(rig, 0.5, &rig.local_pos);
        assert!(same_turn(rotations[head], Quat::from_rotation_z(0.4)));
        // a pelvis key is an offset from the pelvis' rest place
        assert!(positions[rig.pelvis].distance(rig.local_pos[rig.pelvis] + lift) < 1e-6);
        let torso = rig.names["mTorso"];
        assert_eq!(rotations[torso], rig.local_rot[torso]);
        assert_eq!(positions[torso], rig.local_pos[torso]);
        // a disabled track is out of the preview, and out of the ghosts
        document.tracks[0].enabled = false;
        let (rotations, _) = document.local_pose_at(rig, 0.5, &rig.local_pos);
        assert_eq!(rotations[head], rig.local_rot[head]);
        // the guides sampled on the rest skeleton: a ghost each side, a
        // trail with its keyed frames marked
        document.tracks[0].enabled = true;
        document.range(0, 30);
        let frame = Frame {
            model: Mat4::IDENTITY,
            joints: rig.world_with(&rig.local_rot, Vec3::ZERO, &rig.local_pos, &rig.scale),
            at: Instant::now(),
        };
        let key = GuideKey {
            document: 0,
            revision: 0,
            frame: 15,
            ghosts: Some((1, 5)),
            trail: Some(15),
            trail_bones: vec![head],
        };
        let guides = sample_guides(&document, rig, &frame, key).unwrap();
        assert_eq!((guides.before.len(), guides.after.len()), (1, 1));
        assert_eq!(guides.before[0].len(), rig.len());
        let trail = &guides.trails[0];
        assert_eq!(trail.len(), 31);
        let keyed: Vec<u32> = trail.iter().filter(|point| point.keyed).map(|point| point.frame).collect();
        assert_eq!(keyed, [0, 30]);
    }
}

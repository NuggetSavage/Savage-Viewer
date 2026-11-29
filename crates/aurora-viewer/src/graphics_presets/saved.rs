//! Named quality snapshots, following LLPresetsManager::savePreset/loadPreset
//! (indra/newview/llpresetsmanager.cpp). Only an explicit set of rendering
//! controls is stored: never account data, environment, hardware selection,
//! frame pacing or other preferences. Savage Viewer adds the photo filters
//! (`Look`). The library lives in settings.json.

use crate::settings::Settings;

macro_rules! quality_fields {
    ($($field:ident: $ty:ty),+ $(,)?) => {
        #[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
        #[serde(default)]
        pub struct Saved {
            pub quality: super::Values,
            $(pub $field: $ty,)+
            /// Savage Viewer's own: the photo filters the profile was saved
            /// with (`Look`). None in a profile saved before it held them:
            /// applying that one leaves the filters as they are.
            pub look: Option<Look>,
        }

        impl Default for Saved {
            fn default() -> Self {
                // (what a profile's missing fields read as: no look)
                Self { look: None, ..Self::read(&Settings::default()) }
            }
        }

        impl Saved {
            #[allow(clippy::clone_on_copy)] // The allowlist mixes scalar and structured settings.
            pub fn read(s: &Settings) -> Self {
                Self { quality: super::Values::read(s), $($field: s.$field.clone(),)+ look: Some(Look::read(s)) }
            }

            #[allow(clippy::clone_on_copy)]
            fn write(&self, s: &mut Settings) {
                self.quality.write(s);
                $(s.$field = self.$field.clone();)+
                if let Some(look) = &self.look {
                    look.write(s);
                }
            }
        }
    };
}

quality_fields! {
    max_attachment_area: f32,
    avatar_physics: bool,
    shadows: bool,
    exposure: f32,
    water_effects: crate::settings::WaterEffectsSettings,
    specular_aa: bool,
    colored_sky_ambient: bool,
    tonemapper: u8,
    tonemap_mix: f32,
    dof: crate::dof::Settings,
    occlusion_culling: bool,
    // FSR's mode and sharpening, with the anti-aliasing of `quality`: the
    // levels never choose FSR, a saved profile can
    fsr_quality: u8,
    fsr_sharpness: u32,
    // Savage Viewer's own: the shadows' resolution and distance set by hand
    // over the quality's step (0 in a profile from before them: the step's)
    shadow_resolution: u32,
    shadow_distance: f32,
    // Savage Viewer's own: the picture's colour (neutral in a profile from
    // before them)
    vibrance: f32,
    saturation: f32,
}

/// The photo filters a profile holds, so that loading it brings the whole
/// look back as a Black Dragon preset does: the stack of looks, the
/// settings of each, and whether they stay on the world view. LUT layers
/// are held by the name of their file, as the settings hold them.
#[derive(Debug, Clone, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Look {
    /// `snapshot::Settings::looks_always`.
    pub always: bool,
    /// `snapshot::Settings::looks`.
    pub layers: Vec<crate::snapshot::looks::Layer>,
    /// `snapshot::Settings::look_settings`, for the looks of `layers`.
    pub settings: std::collections::BTreeMap<String, Vec<f32>>,
}

impl Look {
    fn read(s: &Settings) -> Self {
        Self {
            always: s.snapshot.looks_always,
            layers: s.snapshot.looks.clone(),
            settings: s
                .snapshot
                .look_settings
                .iter()
                .filter(|(id, _)| s.snapshot.looks.iter().any(|layer| &layer.id == *id))
                .map(|(id, values)| (id.clone(), values.clone()))
                .collect(),
        }
    }

    /// The settings of the looks left out of the stack stay as they are;
    /// a look of the stack saved without settings goes back to its own
    /// (no entry). The stack is held to what the looks window allows, as a
    /// camera preset's is (camera::presets).
    fn write(&self, s: &mut Settings) {
        s.snapshot.looks_always = self.always;
        let mut layers = self.layers.clone();
        layers.truncate(crate::snapshot::looks::MAX_LAYERS);
        for layer in &mut layers {
            layer.strength = layer.strength.min(100);
            match self.settings.get(&layer.id) {
                Some(values) => s.snapshot.look_settings.insert(layer.id.clone(), values.clone()),
                None => s.snapshot.look_settings.remove(&layer.id),
            };
        }
        s.snapshot.looks = layers;
    }
}

impl Saved {
    /// (Savage Viewer) Lays a preset read from another viewer's file
    /// (`savage_presets`) over the profile: only what the file holds, each
    /// value brought into the range of its control here. A switch the file
    /// turns on takes this viewer's usual level when it was off (shadows and
    /// ambient occlusion have levels here, a switch there).
    pub fn take(&mut self, m: &savage_presets::Mapped) {
        use crate::settings::{SHADOW_DISTANCE, SHADOW_RESOLUTION};
        let q = &mut self.quality;
        let put = |slot: &mut f32, v: Option<f32>| {
            if let Some(v) = v.filter(|v| v.is_finite() && *v >= 0.0) {
                *slot = v;
            }
        };
        put(&mut q.draw_distance, m.draw_distance);
        put(&mut q.lod_factor, m.lod_factor);
        put(&mut q.tree_lod_factor, m.tree_lod_factor);
        put(&mut q.avatar_physics_detail, m.avatar_physics_detail);
        if let Some(v) = m.max_avatars {
            q.max_avatars = v;
        }
        if let Some(v) = m.max_complexity {
            q.max_complexity = v;
        }
        if let Some(v) = m.max_particles {
            q.max_particles = v;
        }
        match m.shadows {
            Some(false) => q.shadow_quality = 0,
            Some(true) if q.shadow_quality == 0 => q.shadow_quality = 2,
            _ => {}
        }
        if let Some(on) = m.projector_shadows {
            q.projector_shadows = on;
        }
        match m.ambient_occlusion {
            Some(false) => q.ssao = 0,
            Some(true) if q.ssao == 0 => q.ssao = 2,
            _ => {}
        }
        if let Some(on) = m.ssr {
            q.ssr = on;
        }
        if let Some(on) = m.glow {
            q.glow = on;
        }
        if let Some(on) = m.anisotropic {
            q.anisotropy = if on { 16 } else { 1 };
        }
        self.shadows = q.shadow_quality > 0;
        if let Some(v) = m.shadow_resolution {
            self.shadow_resolution = v.clamp(*SHADOW_RESOLUTION.start(), *SHADOW_RESOLUTION.end());
        }
        if let Some(v) = m.shadow_distance.filter(|v| v.is_finite()) {
            self.shadow_distance = v.clamp(*SHADOW_DISTANCE.start(), *SHADOW_DISTANCE.end());
        }
        if let Some(on) = m.avatar_physics {
            self.avatar_physics = on;
        }
        if let Some(on) = m.depth_of_field {
            self.dof.enabled = on;
        }
        // CameraFNumber 1..64, CameraFocalLength 1..1000, CameraFieldOfView
        // 10..200 (`dof::Settings`)
        if let Some(v) = m.f_number.filter(|v| v.is_finite()) {
            self.dof.f_number = v.clamp(1.0, 64.0);
        }
        if let Some(v) = m.focal_length.filter(|v| v.is_finite()) {
            self.dof.focal_length = v.clamp(1.0, 1000.0);
        }
        if let Some(v) = m.reference_fov.filter(|v| v.is_finite()) {
            self.dof.reference_fov = v.clamp(10.0, 200.0);
        }
    }

    /// Whether the profile is what `s` would save now. A profile from
    /// before the looks were held says nothing of them: they do not count.
    pub fn same_as(&self, s: &Settings) -> bool {
        let mut now = Self::capture(s);
        if self.look.is_none() {
            now.look = None;
        }
        *self == now
    }

    /// Photo quality temporarily raises rendering controls. Save the user's
    /// controls, just as Settings::save does, rather than those temporary ones.
    pub fn capture(s: &Settings) -> Self {
        // (Savage Viewer) the user's own values, as the settings file
        // gets them (`Settings::to_saved`): not the ones the photo quality,
        // the progressive loading or Autotune hold for the moment. Upstream
        // put back the photo quality's only.
        Self::read(&s.to_saved())
    }

    pub fn apply(&self, s: &mut Settings) {
        // Treat persisted values as external data. Sanitize in an isolated
        // settings object, then copy only our allowlist into the live one.
        let mut quality = Settings::default();
        self.write(&mut quality);
        quality.shadows = quality.shadow_quality > 0;
        let mut clean = Self::read(&quality.sanitized());
        if self.look.is_none() {
            clean.look = None;
        }
        clean.write(s);
        crate::settings::autotune::Hold::chosen(s);
    }
}

/// Names are labels, never file paths. Keep them compact and single-line.
pub fn valid_name(name: &str) -> bool {
    let name = name.trim();
    !name.is_empty() && name.chars().count() <= 64 && !name.chars().any(char::is_control)
}

/// Selection is an identity, not a comparison: identical profiles stay distinct.
pub fn selected(s: &Settings) -> Option<&str> {
    s.graphics_saved_active
        .as_deref()
        .filter(|name| s.graphics_saved.contains_key(*name))
}

pub fn select(s: &mut Settings, name: &str) -> bool {
    let Some(saved) = s.graphics_saved.get(name).cloned() else {
        return false;
    };
    saved.apply(s);
    s.graphics_saved_active = Some(name.to_owned());
    true
}

pub fn save_selected(s: &mut Settings) -> bool {
    let Some(name) = selected(s).map(str::to_owned) else {
        return false;
    };
    s.graphics_saved.insert(name, Saved::capture(s));
    true
}

/// (Savage Viewer) Applies a preset read from another viewer's file, the
/// way a saved profile is applied (`Saved::apply`: the values are cleaned
/// like any outside data). The photo filters stay as they are: such a file
/// holds none. No saved profile is the selected one afterwards; Save as…
/// keeps the result as a profile of this viewer.
pub fn apply_foreign(s: &mut Settings, m: &savage_presets::Mapped) {
    let mut saved = Saved::capture(s);
    saved.take(m);
    saved.look = None;
    saved.apply(s);
    s.graphics_saved_active = None;
}

pub fn choices(s: &Settings) -> Vec<(String, bool)> {
    let selected = selected(s);
    s.graphics_saved
        .keys()
        .map(|name| (name.clone(), selected == Some(name.as_str())))
        .collect()
}

pub fn demo(s: &mut Settings) {
    use super::Preset;
    let mut sample = Settings::default();
    Preset::Potato.apply(&mut sample);
    // (no look: the demo's profiles leave its filters alone)
    let read = |sample: &Settings| Saved {
        look: None,
        ..Saved::read(sample)
    };
    s.graphics_saved.insert("My fast profile".into(), read(&sample));
    Preset::High.apply(&mut sample);
    sample.draw_distance = 160.0;
    let photo = read(&sample);
    s.graphics_saved.insert("My photo profile".into(), photo.clone());
    s.graphics_saved.insert("My photo profile (copy)".into(), photo);
    select(s, "My photo profile");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graphics_presets::Preset;

    #[test]
    fn graphics_saved_roundtrip_restores_quality_without_other_preferences() {
        let mut s = Settings::default();
        Preset::Deluxe.apply(&mut s);
        s.draw_distance = 224.0;
        s.dof.enabled = true;
        s.water_effects.enabled = true;
        let saved = Saved::capture(&s);
        s.graphics_saved.insert("Photo / nuit 🌙".into(), saved.clone());
        let json = serde_json::to_string(&s).expect("serialize settings");
        let mut loaded: Settings = serde_json::from_str(&json).expect("load settings");
        Preset::Potato.apply(&mut loaded);
        loaded.fps_cap = false;
        loaded.fps_limit = 144;
        loaded.vsync = false;
        loaded.background_fps_limit = 7;
        loaded.time_of_day = 2;
        loaded.ui_scale = 1.5;
        loaded.graphics_saved["Photo / nuit 🌙"].clone().apply(&mut loaded);
        assert_eq!(Saved::read(&loaded), saved);
        assert_eq!((loaded.fps_cap, loaded.fps_limit, loaded.vsync), (false, 144, false));
        assert_eq!((loaded.background_fps_limit, loaded.time_of_day, loaded.ui_scale), (7, 2, 1.5));
        let snapshot = serde_json::to_value(&saved).expect("serialize quality snapshot");
        for unrelated in ["username", "camera", "time_of_day", "fps_cap", "ui_scale", "graphics_saved"] {
            assert!(snapshot.get(unrelated).is_none(), "profile excludes {unrelated}");
        }
        select(&mut loaded, "Photo / nuit 🌙");
        assert_eq!(choices(&loaded), vec![("Photo / nuit 🌙".into(), true)]);
        loaded.draw_distance += 1.0;
        assert!(choices(&loaded)[0].1, "editing keeps the selected identity");
        assert_eq!(loaded.graphics_saved.len(), 1);
        loaded.reset_keeping_account();
        assert_eq!(loaded.graphics_saved.len(), 1, "resetting preferences keeps the saved library");
        assert!(selected(&loaded).is_none(), "resetting preferences clears the selected identity");
    }

    #[test]
    fn graphics_saved_selection_distinguishes_identical_profiles_and_save_updates_only_the_selected_name() {
        let mut s = Settings::default();
        let original = Saved::capture(&s);
        s.graphics_saved.insert("Test".into(), original.clone());
        s.graphics_saved.insert("Test 2".into(), original.clone());
        assert!(
            choices(&s).iter().all(|(_, active)| !active),
            "equal values do not select a profile"
        );
        assert!(!save_selected(&mut s), "no implicit overwrite target");
        for name in ["Test", "Test 2", "Test"] {
            assert!(select(&mut s, name));
            assert_eq!(choices(&s).iter().filter(|(_, active)| *active).count(), 1);
            assert_eq!(selected(&s), Some(name));
        }
        s.draw_distance = 224.0;
        assert_eq!(selected(&s), Some("Test"));
        assert!(save_selected(&mut s));
        assert_eq!(s.graphics_saved["Test"].quality.draw_distance, 224.0);
        assert_eq!(s.graphics_saved["Test 2"], original);
        let json = serde_json::to_string(&s).expect("serialize selected identity");
        let mut restored: Settings = serde_json::from_str(&json).expect("restore selected identity");
        assert_eq!(selected(&restored), Some("Test"));
        assert!(!select(&mut restored, "Missing"));
        assert_eq!(selected(&restored), Some("Test"));
        Preset::High.apply(&mut restored);
        assert!(selected(&restored).is_none(), "choosing a built-in level leaves the saved profile");
        restored.graphics_saved_active = Some("Missing".into());
        assert!(restored.sanitized().graphics_saved_active.is_none());
    }

    #[test]
    fn graphics_saved_sanitizes_external_values_and_supports_older_entries() {
        let mut saved: Saved = serde_json::from_str("{}").expect("partial saved quality");
        saved.quality.draw_distance = crate::settings::DRAW_DISTANCE_MAX;
        let mut s = Settings::default();
        saved.apply(&mut s);
        assert_eq!(s.draw_distance, crate::settings::DRAW_DISTANCE_MAX);
        saved.quality.draw_distance = 99_999.0;
        saved.quality.shadow_quality = 255;
        saved.quality.antialiasing = 255;
        saved.dof.f_number = f32::NAN;
        saved.apply(&mut s);
        assert_eq!(s.draw_distance, crate::settings::DRAW_DISTANCE_MAX);
        assert!(s.shadow_quality <= 4);
        assert!(s.antialiasing <= 7);
        assert!(s.dof.f_number.is_finite());
        assert_eq!(s.graphics_saved.len(), 0);
        assert!(valid_name(" Photo / nuit 🌙 "));
        assert!(!valid_name("  "));
        assert!(!valid_name("two\nlines"));
        assert!(!valid_name(&"a".repeat(65)));
    }

    #[test]
    fn graphics_saved_keeps_the_fsr_mode_and_older_entries_take_the_defaults() {
        let mut s = Settings {
            antialiasing: 7,
            fsr_quality: 3,
            fsr_sharpness: 25,
            ..Settings::default()
        };
        let saved = Saved::capture(&s);
        let json = serde_json::to_value(&saved).expect("serialize the profile");
        s.antialiasing = 6;
        s.fsr_quality = 0;
        s.fsr_sharpness = 100;
        saved.apply(&mut s);
        assert_eq!((s.antialiasing, s.fsr_quality, s.fsr_sharpness), (7, 3, 25));
        let mut old = json;
        let fields = old.as_object_mut().expect("profile object");
        fields.remove("fsr_quality");
        fields.remove("fsr_sharpness");
        let old: Saved = serde_json::from_value(old).expect("profile saved before FSR");
        old.apply(&mut s);
        let d = Settings::default();
        assert_eq!(
            (s.antialiasing, s.fsr_quality, s.fsr_sharpness),
            (7, d.fsr_quality, d.fsr_sharpness)
        );
        let mut bad: Saved = serde_json::from_str("{}").expect("partial profile");
        bad.fsr_quality = 200;
        bad.fsr_sharpness = 9_999;
        bad.apply(&mut s);
        assert!(s.fsr_quality <= 4 && s.fsr_sharpness <= 100);
    }

    /// LLPresetsManager saves RenderGlow with a graphics preset
    /// (app_settings/graphic_preset_controls.xml) and loading it puts it back,
    /// where a level leaves it alone (#2388).
    #[test]
    fn graphics_saved_restores_the_glow_it_was_saved_with() {
        let mut s = Settings::default();
        Preset::High.apply(&mut s);
        s.glow = false;
        s.graphics_saved.insert("No glow".into(), Saved::capture(&s));
        s.glow = true;
        s.graphics_saved.insert("Glow".into(), Saved::capture(&s));
        assert!(select(&mut s, "No glow"));
        assert!(!s.glow);
        Preset::Deluxe.apply(&mut s);
        assert!(!s.glow, "a level after the profile keeps its glow");
        assert!(select(&mut s, "Glow"));
        assert!(s.glow);
    }

    #[test]
    fn graphics_saved_captures_user_quality_while_photo_boost_is_active() {
        let mut s = Settings::default();
        Preset::Low.apply(&mut s);
        let user = Saved::read(&s);
        s.photo_held = Some(crate::snapshot::quality::boost(&mut s));
        assert_ne!(Saved::read(&s), user);
        assert_eq!(Saved::capture(&s), user);
        s.graphics_saved.insert("My quality".into(), user);
        s.graphics_saved_active = Some("My quality".into());
        assert!(choices(&s)[0].1);
    }

    #[test]
    fn graphics_saved_profiles_hold_the_photo_filters_and_older_ones_leave_them_alone() {
        use crate::snapshot::looks::Layer;
        let layer = |id: &str| Layer {
            id: id.into(),
            ..Layer::default()
        };
        let mut s = Settings::default();
        s.snapshot.looks = vec![layer("sepia")];
        s.snapshot.looks_always = true;
        s.snapshot.look_settings.insert("sepia".into(), vec![0.4]);
        s.snapshot.look_settings.insert("unused".into(), vec![0.9]);
        let saved = Saved::capture(&s);
        let look = saved.look.clone().expect("a new profile holds the look");
        assert!(look.always);
        assert_eq!(look.layers, vec![layer("sepia")]);
        assert_eq!(look.settings.keys().collect::<Vec<_>>(), ["sepia"], "only the stack's looks");
        assert!(saved.same_as(&s));

        // loading it brings the filters back, and keeps the other looks' settings
        let mut other = Settings::default();
        other.snapshot.looks = vec![layer("noir")];
        other.snapshot.look_settings.insert("noir".into(), vec![0.2]);
        saved.apply(&mut other);
        assert_eq!(other.snapshot.looks, vec![layer("sepia")]);
        assert!(other.snapshot.looks_always);
        assert_eq!(other.snapshot.look_settings["sepia"], vec![0.4]);
        assert_eq!(other.snapshot.look_settings["noir"], vec![0.2]);
        assert!(saved.same_as(&other));
        other.snapshot.looks_always = false;
        assert!(!saved.same_as(&other), "a changed filter marks the profile modified");

        // a profile saved before the looks were held: no look, filters untouched
        let mut json = serde_json::to_value(&saved).expect("serialize");
        json.as_object_mut().expect("object").remove("look");
        let old: Saved = serde_json::from_value(json).expect("older profile");
        assert!(old.look.is_none());
        let mut kept = Settings::default();
        kept.snapshot.looks = vec![layer("noir")];
        kept.snapshot.looks_always = true;
        old.apply(&mut kept);
        assert_eq!(kept.snapshot.looks, vec![layer("noir")]);
        assert!(kept.snapshot.looks_always);
        assert!(old.same_as(&kept), "its filters do not count as a change");

        // a look saved without settings of its own goes back to them
        let mut plain = Settings::default();
        plain.snapshot.looks = vec![layer("sepia")];
        let bare = Saved::capture(&plain);
        plain.snapshot.look_settings.insert("sepia".into(), vec![0.7]);
        assert!(!bare.same_as(&plain));
        bare.apply(&mut plain);
        assert!(!plain.snapshot.look_settings.contains_key("sepia"));
        assert!(bare.same_as(&plain));

        // a stored stack is held to what the looks window allows
        let mut wide = Saved::capture(&Settings::default());
        wide.look = Some(Look {
            layers: (0..9)
                .map(|i| Layer {
                    strength: 250,
                    ..layer(&format!("look{i}"))
                })
                .collect(),
            ..Look::default()
        });
        let mut held = Settings::default();
        wide.apply(&mut held);
        assert_eq!(held.snapshot.looks.len(), crate::snapshot::looks::MAX_LAYERS);
        assert!(held.snapshot.looks.iter().all(|l| l.strength == 100));
    }
}

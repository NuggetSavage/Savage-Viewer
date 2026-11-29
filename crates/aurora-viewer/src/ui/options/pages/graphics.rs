//! Preferences › Graphics (panel_preferences_graphics1.xml and its
//! advanced floater): the level of the whole, then quality, light, colour,
//! the sky, reflections and Aurora's water, the image (anti-aliasing,
//! transparency, FSR), the camera's depth of field, ray tracing,
//! performance and parcel visibility.

use super::super::cx::{Custom, Cx, Many, Nothing, field, fields};
use super::super::{COMBO_W, blend_order_choice, blend_precisions, preset_choice, stepped, toggle};
use egui::RichText;

/// (Savage Viewer) The Graphics tabs, in the order of their strip
/// (pages.rs `tabs`). Every place that opens, reveals or borrows a Graphics
/// tab names it here, so that a tab that moves takes them all with it.
pub mod tab {
    pub const QUALITY: usize = 0;
    pub const LIGHT: usize = 1;
    /// Exposure, the picture's colour, HDR and its tone mapping, the world
    /// filters: the switch that unlocks Exposure sits with it.
    pub const COLOR: usize = 2;
    pub const SKY: usize = 3;
    pub const REFLECTIONS: usize = 4;
    pub const IMAGE: usize = 5;
    /// The depth of field.
    pub const CAMERA: usize = 6;
    pub const RAY_TRACING: usize = 7;
    /// The frame rate, the graphics card and the overlays (formerly
    /// "Smoothness").
    pub const PERFORMANCE: usize = 8;
    /// Last: it is to leave Graphics.
    pub const PARCELS: usize = 9;
    /// How many there are (pages.rs `tabs` lists them).
    #[cfg(test)]
    pub const COUNT: usize = 10;
}

pub fn page(cx: &mut Cx, tab: usize) {
    match tab {
        tab::QUALITY => quality(cx),
        tab::LIGHT => light(cx),
        tab::COLOR => color(cx),
        // the weather's settings are all in the Aurora Weather window
        tab::SKY => environment(cx),
        tab::REFLECTIONS => reflections_and_water(cx),
        tab::IMAGE => image(cx),
        tab::CAMERA => depth_of_field(cx),
        tab::RAY_TRACING => ray_tracing(cx),
        tab::PERFORMANCE => {
            frames_per_second(cx);
            graphics_card(cx);
            overlays(cx);
        }
        tab::PARCELS => parcels(cx),
        _ => {}
    }
}

/// Graphics › Sky and environment: the environment's own settings.
fn environment(cx: &mut Cx) {
    use aurora_i18n::tr;
    cx.group(tr!("common-environment"), |cx| {
        cx.row(
            tr!("common-time-of-day"),
            tr!("ui-options-shared-environment-region-parcel-eep-day-cycle"),
            &field!(time_of_day),
            |ui, s| {
                let names = crate::ui::bars::time_of_day();
                let mut changed = false;
                egui::ComboBox::from_id_salt(ui.scope_id().with("tod"))
                    .width(COMBO_W)
                    .selected_text(names[s.time_of_day.min(crate::world::env::TIME_OF_DAY_PRESETS) as usize])
                    .show_ui(ui, |ui| {
                        for i in std::iter::once(0).chain(crate::world::env::TIME_OF_DAY_ORDER) {
                            changed |= ui.selectable_value(&mut s.time_of_day, i, names[i as usize]).changed();
                        }
                    });
                changed
            },
        );
        cx.row(
            tr!("ui-options-environment-fade"),
            tr!("ui-options-fade-duration-when-you-change-the-environment-yourself-selector"),
            &field!(env_manual_transition),
            |ui, s| {
                ui.add(
                    egui::Slider::new(&mut s.env_manual_transition, 0.0..=60.0)
                        .custom_parser(aurora_i18n::parse_number)
                        .step_by(0.5)
                        .suffix(" s")
                        .trailing_fill(true),
                )
                .changed()
            },
        );
        // the stars' sky (world/night_sky.rs)
        {
            use crate::world::night_sky::NightSky;
            cx.unfolded().choice(
                tr!("ui-options-night-sky"),
                tr!("ui-options-night-sky-help"),
                &field!(night_sky),
                &[
                    (NightSky::Real, tr!("ui-options-night-sky-real"), false),
                    (NightSky::Legacy, tr!("ui-options-night-sky-legacy"), false),
                ],
            );
            let legacy = cx.s.night_sky != NightSky::Real;
            cx.subs(legacy, night_sky_rows);
        }
        // an Aurora difference, also listed in Preferences › Aurora
        cx.experimental().toggle(
            tr!("ui-options-colored-sky-ambient"),
            tr!("ui-options-colored-sky-ambient-help"),
            &field!(colored_sky_ambient),
        );
        // an Aurora difference: the world drawn on a round planet
        cx.experimental().toggle(
            tr!("ui-options-planet-curvature"),
            tr!("ui-options-planet-curvature-help"),
            &field!(planet_curvature),
        );
        let flat = !cx.s.planet_curvature;
        cx.subs(flat, |cx| {
            cx.row(
                tr!("ui-options-planet-radius"),
                tr!("ui-options-planet-radius-help"),
                &field!(planet_radius_km),
                |ui, s| {
                    ui.add(
                        egui::Slider::new(&mut s.planet_radius_km, crate::settings::PLANET_RADIUS_KM_RANGE)
                            .logarithmic(true)
                            .step_by(1.0)
                            .custom_parser(aurora_i18n::parse_number)
                            .suffix(" km")
                            .trailing_fill(true),
                    )
                    .changed()
                },
            );
        });
        cx.toggle(
            tr!("ui-options-keep-environment"),
            tr!("ui-options-restore-the-local-environment-selected-sky-water-and-day"),
            &field!(env_persist),
        );
        // the "ignore" box of SettingsMakeNoTrans (Legacy Viewer:
        // Preferences › Notifications › Alerts)
        cx.toggle(
            tr!("ui-options-confirm-no-transfer-settings"),
            tr!("ui-options-confirm-no-transfer-settings-help"),
            &field!(confirm_no_transfer_settings),
        );
    });
}

/// The GPU the viewer draws with (#894): automatic (discrete first) or one
/// by name; the renderer opens it at startup, so the choice applies at the
/// next start. `AURORA_GPU` overrides it.
/// The real sky's rows (world/night_sky.rs): what sets its hour (first: it
/// decides whether the longitude below counts), where it is seen from, its
/// latitude and longitude (set by a preset, typed for Custom; moving one
/// makes the place Custom), the stars' brightness and the Milky Way's.
fn night_sky_rows(cx: &mut Cx) {
    use crate::world::night_sky::{GAIN_RANGE, MILKY_WAY_RANGE, SkyPlace, StarHour};
    let hours: Vec<(StarHour, &str)> = StarHour::ALL.iter().map(|h| (*h, h.label())).collect();
    cx.combo(
        aurora_i18n::tr!("ui-options-night-sky-hour"),
        aurora_i18n::tr!("ui-options-night-sky-hour-help"),
        &field!(night_sky_hour),
        &hours,
    );
    let places: Vec<(SkyPlace, &str)> = SkyPlace::ALL.iter().map(|p| (*p, p.label())).collect();
    if cx.combo(
        aurora_i18n::tr!("ui-options-night-sky-place"),
        aurora_i18n::tr!("ui-options-night-sky-place-help"),
        &field!(night_sky_place),
        &places,
    ) {
        cx.s.sync_night_sky();
    }
    cx.greyed(cx.s.night_sky_place != SkyPlace::Custom);
    if cx.slider(
        aurora_i18n::tr!("ui-options-night-sky-latitude"),
        aurora_i18n::tr!("ui-options-night-sky-latitude-help"),
        &field!(night_sky_latitude),
        -90.0..=90.0,
        "°",
    ) {
        cx.s.night_sky_place = SkyPlace::Custom;
        cx.s.sync_night_sky();
    }
    // the longitude counts with the real time only
    cx.greyed(cx.s.night_sky_place != SkyPlace::Custom || cx.s.night_sky_hour != StarHour::RealTime);
    if cx.slider(
        aurora_i18n::tr!("ui-options-night-sky-longitude"),
        aurora_i18n::tr!("ui-options-night-sky-longitude-help"),
        &field!(night_sky_longitude),
        -180.0..=180.0,
        "°",
    ) {
        cx.s.night_sky_place = SkyPlace::Custom;
        cx.s.sync_night_sky();
    }
    cx.greyed(false);
    if cx.slider(
        aurora_i18n::tr!("ui-options-night-sky-brightness"),
        aurora_i18n::tr!("ui-options-night-sky-brightness-help"),
        &field!(night_sky_gain),
        GAIN_RANGE,
        "×",
    ) {
        cx.s.sync_night_sky();
    }
    if cx.slider(
        aurora_i18n::tr!("ui-options-night-sky-milky-way"),
        aurora_i18n::tr!("ui-options-night-sky-milky-way-help"),
        &field!(night_sky_milky_way),
        MILKY_WAY_RANGE,
        "×",
    ) {
        cx.s.sync_night_sky();
    }
}

/// Ray tracing (aurora-render's rt_shadows.rs): the sun's shadows, and
/// behind their cog what else traces the scene they build. Greyed with the
/// reason on a graphics card that cannot, in a run set up for VR, and
/// without the shadows.
fn ray_tracing(cx: &mut Cx) {
    use aurora_i18n::tr;
    use aurora_render::RayTracingSupport as Support;
    cx.group(tr!("ui-options-ray-tracing"), |cx| {
        let p = cx.p;
        let card = match cx.st.ray_tracing {
            Support::Unsupported => Some(tr!("ui-options-ray-tracing-unsupported")),
            Support::Vr => Some(tr!("ui-options-ray-tracing-vr")),
            Support::Ready | Support::NotOpened => None,
        };
        if let Some(why) = card {
            cx.note(why);
        }
        let blocked = card.or((cx.s.shadow_quality == 0).then(|| tr!("ui-options-ray-tracing-needs-shadows")));
        // (on by default where the card can, in the shadow maps' place: no
        // experimental mark; the indirect light and the reflections keep it)
        cx.keywords("RT raytracing").row(
            tr!("ui-options-ray-traced-shadows"),
            tr!("ui-options-ray-traced-shadows-help"),
            &field!(ray_tracing.enabled),
            |ui, s| {
                let r = ui.add_enabled_ui(blocked.is_none(), |ui| toggle(ui, &p, &mut s.ray_tracing.enabled));
                if let Some(why) = blocked {
                    r.response.on_disabled_hover_text(why);
                }
                r.inner
            },
        );
        let off = blocked.is_some() || !cx.s.ray_tracing.enabled;
        cx.subs(off, |cx| {
            use crate::settings::{RT_QUALITY_HIGH, RT_SHADOW_LAMPS_MAX, RT_SOFTNESS_MAX, Settings};
            // (Aurora's own, as the games that trace rays have it: every
            // traced effect stays on, with fewer samples; choosing one sets
            // its lamps' count, which the slider below still moves)
            let levels = [
                (0, tr!("ui-options-preset-low"), false),
                (1, tr!("ui-options-preset-medium"), false),
                (RT_QUALITY_HIGH, tr!("ui-options-preset-high"), false),
            ];
            if cx.keywords("RT raytracing").choice(
                tr!("ui-options-rt-quality"),
                tr!("ui-options-rt-quality-help"),
                &field!(rt_quality),
                &levels,
            ) {
                let lamps = Settings::rt_lamp_quality(cx.s.rt_quality).lamps;
                cx.s.rt_shadow_lamps = u8::try_from(lamps).unwrap_or(RT_SHADOW_LAMPS_MAX).clamp(1, RT_SHADOW_LAMPS_MAX);
            }
            // (Aurora's own: the Legacy Viewer's maps blur by a kernel,
            // RenderShadowBlurSize, a debug setting)
            cx.slider(
                tr!("ui-options-rt-sun-softness"),
                tr!("ui-options-rt-sun-softness-help"),
                &field!(rt_sun_softness),
                0.0..=RT_SOFTNESS_MAX,
                "×",
            );
            cx.toggle(
                tr!("ui-options-ray-traced-lights"),
                tr!("ui-options-ray-traced-lights-help"),
                &field!(ray_tracing.lights),
            );
            cx.greyed(!cx.s.ray_tracing.lights);
            cx.slider(
                tr!("ui-options-rt-lamp-softness"),
                tr!("ui-options-rt-lamp-softness-help"),
                &field!(rt_lamp_softness),
                0.0..=RT_SOFTNESS_MAX,
                "×",
            );
            cx.slider(
                tr!("ui-options-rt-shadow-lamps"),
                tr!("ui-options-rt-shadow-lamps-help"),
                &field!(rt_shadow_lamps),
                1..=RT_SHADOW_LAMPS_MAX,
                "",
            );
            cx.greyed(false);
            cx.experimental().toggle(
                tr!("ui-options-ray-traced-indirect"),
                tr!("ui-options-ray-traced-indirect-help"),
                &field!(ray_tracing.indirect),
            );
            // (Aurora's own, under the traced indirect light it completes)
            cx.greyed(!cx.s.ray_tracing.indirect);
            cx.experimental()
                .toggle(tr!("ui-options-gi-probes"), tr!("ui-options-gi-probes-help"), &field!(rt_gi_probes));
            cx.greyed(false);
            let ssr = cx.s.ssr;
            cx.experimental().row(
                tr!("ui-options-ray-traced-reflections"),
                tr!("ui-options-ray-traced-reflections-help"),
                &field!(ray_tracing.reflections),
                |ui, s| {
                    let r = ui.add_enabled_ui(ssr, |ui| toggle(ui, &p, &mut s.ray_tracing.reflections));
                    r.response.on_disabled_hover_text(tr!("ui-options-ray-tracing-needs-ssr"));
                    r.inner
                },
            );
        });
    });
}

fn graphics_card(cx: &mut Cx) {
    use aurora_i18n::tr;
    cx.group(tr!("ui-options-graphics-card"), |cx| {
        // why the dedicated card may not be the one drawing, the startup
        // log's notice in words a user can act on
        use aurora_render::adapter_choice::Notice;
        match cx.st.gpu_notice {
            Some(Notice::NoDiscrete) => cx.note(tr!("ui-options-graphics-card-no-discrete")),
            Some(Notice::DiscreteCannotPresent) => cx.note(tr!("ui-options-graphics-card-cannot-present")),
            None => {}
        }
        let in_use = tr!("ui-options-graphics-card-in-use", name = cx.st.gpu_in_use.clone());
        let hint = format!("{} {in_use}", tr!("ui-options-graphics-card-help"));
        cx.row_with(
            tr!("ui-options-graphics-card-choice"),
            &hint,
            &field!(gpu_adapter),
            |ui, s, st, _| {
                super::super::named_combo(
                    ui,
                    "gpu_adapter",
                    &mut s.gpu_adapter,
                    &st.gpus,
                    COMBO_W,
                    tr!("ui-options-graphics-card-automatic"),
                    false,
                )
                .0
            },
        );
    });
}

/// Other programs' overlays (OBS's game capture, Steam, RivaTuner, Epic…): their Vulkan layers
/// are kept out at startup unless allowed (`aurora_render::vulkan_layers`),
/// so the choice applies at the next start. `AURORA_VULKAN_LAYERS=keep`
/// loads them all.
fn overlays(cx: &mut Cx) {
    use aurora_i18n::tr;
    cx.group(tr!("ui-options-overlays"), |cx| {
        cx.toggle(
            tr!("ui-options-allow-overlays"),
            tr!("ui-options-allow-overlays-help"),
            &field!(allow_overlays),
        );
    });
}

fn frames_per_second(cx: &mut Cx) {
    use aurora_i18n::tr;
    cx.group(tr!("ui-options-frames-per-second"), |cx| {
        // FSR's mode sets the world's size in their place
        let fsr = cx.s.antialiasing == 7;
        cx.greyed(fsr);
        cx.toggle(
            tr!("ui-options-render-scale-auto"),
            tr!("ui-options-render-scale-auto-help"),
            &field!(render_scale_auto),
        );
        // While the world matches the display, the slider shows the
        // percentage the display gives, greyed: not a choice of the user,
        // so neither modified nor reset by this row.
        let scale = Custom {
            path: "render_scale_percent",
            modified: |s: &crate::settings::Settings, d: &crate::settings::Settings| {
                !s.render_scale_auto && s.render_scale_percent != d.render_scale_percent
            },
            reset: |s: &mut crate::settings::Settings, d: &crate::settings::Settings| {
                if !s.render_scale_auto {
                    s.render_scale_percent = d.render_scale_percent;
                }
            },
        };
        cx.greyed(fsr || cx.s.render_scale_auto);
        cx.row(
            tr!("ui-options-render-scale"),
            tr!("ui-options-render-scale-help"),
            &scale,
            |ui, s| super::super::slider(ui, &mut s.render_scale_percent, 50..=100, "%"),
        );
        cx.greyed(false);
        // across, its switch in line with those of the limits below
        cx.wide().toggle(
            tr!("ui-options-vertical-synchronization"),
            tr!("ui-options-synchronizes-frames-with-the-monitor-refresh-rate-no-tearing"),
            &field!(vsync),
        );
        cx.wide().toggle(
            tr!("ui-options-borderless-fullscreen"),
            tr!("ui-options-borderless-fullscreen-help"),
            &field!(window_fullscreen),
        );
        // the limits show under their switches: the value is what the
        // switch is turned on for
        cx.unfolded().toggle(
            tr!("extra-limit-frame-rate"),
            tr!("ui-options-caps-frames-per-second-less-heat-and-noise-enabled"),
            &field!(fps_cap),
        );
        let off = !cx.s.fps_cap;
        cx.subs(off, |cx| {
            cx.slider(tr!("ui-options-frame-limit"), "", &field!(fps_limit), 10..=360, tr!("status-fps"));
        });
        cx.unfolded().toggle(
            tr!("ui-options-limit-when-unfocused"),
            tr!("ui-options-when-the-window-is-not-in-the-foreground-the"),
            &field!(background_fps_cap),
        );
        let off = !cx.s.background_fps_cap;
        cx.subs(off, |cx| {
            cx.slider(
                tr!("ui-options-frame-limit-unfocused"),
                "",
                &field!(background_fps_limit),
                1..=120,
                tr!("status-fps"),
            );
        });
        cx.unfolded().toggle(
            tr!("ui-options-pause-when-card-busy"),
            tr!("ui-options-pause-when-card-busy-tip"),
            &field!(background_gpu_pause),
        );
        cx.unfolded().toggle(
            tr!("ui-options-gpu-recovery"),
            tr!("ui-options-gpu-recovery-tip"),
            &field!(gpu_recovery),
        );
        cx.unfolded().toggle(
            tr!("ui-options-gaming-mode-leave-on-focus"),
            tr!("ui-options-gaming-mode-leave-on-focus-tip"),
            &field!(gaming_mode_leave_on_focus),
        );
    });
}

fn parcels(cx: &mut Cx) {
    use aurora_i18n::tr;
    cx.group(tr!("parcel-visibility-filter"), |cx| {
        cx.combo(
            tr!("parcel-visibility-mode"),
            tr!("parcel-visibility-help"),
            &field!(parcel_visibility.mode),
            &[
                (crate::world::parcel_visibility::Mode::Off, tr!("common-disabled")),
                (crate::world::parcel_visibility::Mode::Always, tr!("parcel-visibility-always")),
                (crate::world::parcel_visibility::Mode::Listed, tr!("parcel-visibility-listed")),
                (crate::world::parcel_visibility::Mode::ExceptListed, tr!("parcel-visibility-except")),
            ],
        );
        cx.toggle(
            tr!("parcel-visibility-same-owner"),
            tr!("parcel-visibility-same-owner-help"),
            &field!(parcel_visibility.same_owner),
        );
        cx.toggle(
            tr!("parcel-visibility-same-group"),
            tr!("parcel-visibility-same-group-help"),
            &field!(parcel_visibility.same_group),
        );
    });
    cx.group(tr!("parcel-visibility-parcels"), |cx| {
        parcel_list(
            cx,
            tr!("parcel-visibility-parcels"),
            tr!("parcel-visibility-parcels-help"),
            &field!(parcel_visibility.parcels),
            false,
        );
    });
    cx.group(tr!("parcel-visibility-always-visible"), |cx| {
        parcel_list(
            cx,
            tr!("parcel-visibility-always-visible"),
            tr!("parcel-visibility-always-visible-help"),
            &field!(parcel_visibility.always_visible),
            true,
        );
    });
    cx.group(tr!("parcel-environment-title"), parcel_environments);
}

/// (Savage Viewer) The Quality tab's groups, which fold (`Cx::folding_group`),
/// by their key in `Settings::preferences_open_groups`; the first is the
/// one open by default.
pub const QUALITY_GROUPS: [&str; 5] = [
    "graphics.quality.level",
    "graphics.quality.world",
    "graphics.quality.textures",
    "graphics.quality.avatars",
    "graphics.quality.photo",
];

/// Graphics › Quality. (Savage Viewer) In five groups that fold, each
/// closed one saying what it is for; a row's settings below it, shown at
/// once and greyed while it is off. The rows are those of before.
fn quality(cx: &mut Cx) {
    use aurora_i18n::tr;
    cx.folding_group(
        QUALITY_GROUPS[0],
        tr!("ui-options-level-and-profiles"),
        tr!("ui-options-level-and-profiles-purpose"),
        |cx| {
            let p = cx.p;
            // (the segmented control has no hover of its own per level:
            // the row's names the five)
            cx.wide().keywords(tr!("ui-options-preset-custom")).row_with(
                tr!("ui-options-preset-level"),
                tr!("ui-options-preset-level-tip"),
                // a level writes the page's settings: they are the rows below
                &Nothing,
                |ui, s, st, _| preset_choice(ui, &p, s, st.ray_tracing),
            );
            cx.note(tr!("ui-options-preset-level-note"));
            cx.below()
                .row_with(tr!("graphics-saved-title"), tr!("graphics-saved-help"), &Nothing, |ui, s, st, _| {
                    super::super::saved_graphics::controls(ui, &p, s, st)
                });
        },
    );
    cx.folding_group(
        QUALITY_GROUPS[1],
        tr!("ui-options-world-detail"),
        tr!("ui-options-world-detail-purpose"),
        world_detail,
    );
    cx.folding_group(
        QUALITY_GROUPS[2],
        tr!("common-textures"),
        tr!("ui-options-textures-purpose"),
        textures,
    );
    cx.folding_group(
        QUALITY_GROUPS[3],
        tr!("ui-options-avatars"),
        tr!("ui-options-avatars-purpose"),
        avatars,
    );
    // the photo window's own switch, also here: a PC that crashes as soon
    // as the window opens with it on can still turn it off
    cx.folding_group(QUALITY_GROUPS[4], tr!("photo-title"), tr!("ui-options-photo-purpose"), |cx| {
        cx.unfolded()
            .toggle(tr!("photo-quality"), tr!("photo-quality-hint"), &field!(snapshot.quality));
        let off = !cx.s.snapshot.quality;
        cx.subs(off, |cx| {
            cx.toggle(
                tr!("photo-quality-off-after-crash"),
                tr!("photo-quality-off-after-crash-help"),
                &field!(snapshot.quality_off_after_crash),
            );
        });
        // Savage Viewer's own: the photo's looks kept on the world view
        cx.toggle(
            tr!("photo-looks-always"),
            tr!("photo-looks-always-hint"),
            &field!(snapshot.looks_always),
        );
    });
}

/// Graphics › Quality › World detail: how far and how sharp the world loads.
fn world_detail(cx: &mut Cx) {
    use aurora_i18n::tr;
    let p = cx.p;
    cx.unfolded().row(
        tr!("common-draw-distance"),
        tr!("ui-options-objects-beyond-this-distance-are-not-drawn-96-m"),
        &field!(draw_distance),
        |ui, s| {
            let changed = super::super::slider(
                ui,
                &mut s.draw_distance,
                crate::settings::DRAW_DISTANCE_MIN..=crate::settings::DRAW_DISTANCE_MAX,
                " m",
            );
            // (Savage Viewer) the value held down for the moment by the
            // progressive loading (settings/draw_stepping.rs), and the
            // user's it climbs back to; moving the slider ends the steps
            if let Some(steps) = s.draw_stepping {
                let note = tr!(
                    "ui-options-draw-distance-loading",
                    step = format!("{:.0}", s.draw_distance),
                    user = format!("{:.0}", steps.user)
                );
                ui.label(RichText::new(note).size(11.5).color(p.muted));
                ui.ctx().request_repaint_after(std::time::Duration::from_secs(1));
            }
            changed
        },
    );
    cx.subs(false, |cx| {
        // FSRenderFarClipStepping; its interval in Debug Settings (clean menus)
        cx.keywords("FSRenderFarClipStepping progressive stepping").toggle(
            tr!("ui-options-progressive-loading"),
            tr!("ui-options-draw-distance-stepping-hint"),
            &field!(draw_distance_stepping),
        );
    });
    cx.row(
        tr!("ui-options-level-of-detail-lod"),
        tr!("ui-options-lod-factor-for-sl-objects-and-meshes-2-by"),
        &field!(lod_factor),
        |ui, s| {
            ui.add(
                egui::Slider::new(&mut s.lod_factor, 0.5..=4.0)
                    .custom_parser(aurora_i18n::parse_number)
                    .step_by(0.125)
                    .trailing_fill(true),
            )
            .changed()
        },
    );
    cx.unfolded().row(
        tr!("common-particles"),
        tr!("ui-options-maximum-particles-0-disabled"),
        &field!(max_particles),
        |ui, s| {
            ui.add(
                egui::Slider::new(&mut s.max_particles, 0..=8192)
                    .custom_parser(aurora_i18n::parse_number)
                    .step_by(256.0)
                    .trailing_fill(true),
            )
            .changed()
        },
    );
    let off = cx.s.max_particles == 0;
    cx.subs(off, |cx| {
        // RenderAttachedParticles (panel_preferences_graphics1.xml)
        cx.keywords("RenderAttachedParticles").toggle(
            tr!("ui-options-attached-particles"),
            tr!("ui-options-attached-particles-hint"),
            &field!(attached_particles),
        );
    });
    // TreeMeshDetail (panel_preferences_graphics1.xml). From 0, where the
    // Legacy slider starts at 0.125: 0 turns trees and grass off, as the
    // Potato level and Debug Settings do (the human's decision,
    // 2026-11-07)
    cx.keywords("RenderTreeLODFactor LOD").row(
        tr!("ui-options-trees"),
        tr!("ui-options-trees-hint"),
        &field!(tree_lod_factor),
        |ui, s| {
            ui.add(
                egui::Slider::new(&mut s.tree_lod_factor, 0.0..=1.0)
                    .custom_parser(aurora_i18n::parse_number)
                    .step_by(0.125)
                    .trailing_fill(true),
            )
            .changed()
        },
    );
    cx.toggle(
        tr!("ui-options-occlusion"),
        tr!("ui-options-objects-hidden-behind-others-walls-floors-are-not-drawn"),
        &field!(occlusion_culling),
    );
}

/// Graphics › Quality › Textures: how sharp they look and the memory they
/// may use.
fn textures(cx: &mut Cx) {
    use aurora_i18n::tr;
    // RenderMaxTextureResolution (panel_preferences_graphics1.xml,
    // FSRestrictMaxTexturePixels): 512, 1024 or 2048 pixels
    let names: Vec<(u32, String)> = crate::settings::MAX_TEXTURE_RESOLUTIONS
        .into_iter()
        .map(|v| (v, tr!("ui-options-texture-resolution-pixels", size = v.to_string())))
        .collect();
    let choices: Vec<(u32, &str)> = names.iter().map(|(v, l)| (*v, l.as_str())).collect();
    cx.combo(
        tr!("ui-options-maximum-texture-resolution"),
        tr!("ui-options-world-textures-load-no-larger-more-fit-before-blurring"),
        &field!(max_texture_resolution),
        &choices,
    );
    cx.unfolded().toggle(
        tr!("ui-options-auto-texture-memory"),
        tr!("ui-options-based-on-detected-video-memory"),
        &field!(texture_budget_auto),
    );
    // (Savage Viewer) under its switch, greyed while the memory is chosen
    // for you
    let auto = cx.s.texture_budget_auto;
    cx.subs(auto, |cx| {
        if cx.s.texture_budget_auto {
            let (vram, shared, integrated) = cx.st.vram;
            let budget = crate::settings::auto_texture_budget(vram, shared, integrated);
            let gpu = match vram {
                Some(v) if !integrated => tr!("ui-options-mb-of-video-memory-detected", value0 = format!("{}", v)),
                _ if integrated => tr!("ui-options-integrated-graphics").to_owned(),
                _ => tr!("ui-options-video-memory-not-detected").to_owned(),
            };
            let p = cx.p;
            cx.row(tr!("ui-options-texture-memory"), &gpu, &field!(texture_budget_mb), |ui, _| {
                ui.label(RichText::new(tr!("status-budget-mb", budget = format!("{}", budget))).color(p.ink));
                false
            });
        } else {
            cx.row(
                tr!("ui-options-texture-memory"),
                tr!("ui-options-video-memory-the-textures-may-use"),
                &field!(texture_budget_mb),
                |ui, s| {
                    ui.add(
                        egui::Slider::new(&mut s.texture_budget_mb, 256..=32768)
                            .custom_parser(aurora_i18n::parse_number)
                            .logarithmic(true)
                            .suffix(tr!("memory-mb-suffix"))
                            .trailing_fill(true),
                    )
                    .changed()
                },
            );
        }
    });
    let label = |v: u16| {
        if v <= 1 {
            tr!("common-disabled").to_owned()
        } else {
            format!("{v}×")
        }
    };
    let names: Vec<(u16, String)> = [1u16, 2, 4, 8, 16].into_iter().map(|v| (v, label(v))).collect();
    let choices: Vec<(u16, &str)> = names.iter().map(|(v, l)| (*v, l.as_str())).collect();
    cx.combo(
        tr!("ui-options-anisotropic-filtering"),
        tr!("ui-options-sharp-textures-viewed-at-an-angle"),
        &field!(anisotropy),
        &choices,
    );
}

/// Graphics › Quality › Avatars: how many draw in full, and how.
fn avatars(cx: &mut Cx) {
    use aurora_i18n::tr;
    cx.slider(
        tr!("ui-options-fully-rendered-avatars"),
        tr!("ui-options-nearest-avatars-are-fully-rendered-others-use-impostors-periodically"),
        &field!(max_avatars),
        1..=100,
        "",
    );
    cx.unfolded().row(
        tr!("ui-options-maximum-avatar-complexity"),
        tr!("ui-options-above-this-limit-the-avatar-appears-as-a-gray"),
        &field!(max_complexity),
        |ui, s| {
            use crate::scene::complexity::slider;
            let mut pos = slider::from_limit(s.max_complexity);
            let text = |v: f64| {
                let limit = slider::to_limit(v.round() as u32);
                if limit == 0 {
                    tr!("ui-options-unlimited").to_owned()
                } else {
                    format!("{} k", limit / 1000)
                }
            };
            let r = ui.add(
                egui::Slider::new(&mut pos, 1..=slider::OFF)
                    .custom_parser(aurora_i18n::parse_number)
                    .custom_formatter(move |v, _| text(v))
                    .trailing_fill(true),
            );
            if r.changed() {
                s.max_complexity = slider::to_limit(pos);
            }
            r.changed()
        },
    );
    // the worn surface counts with a complexity limit only (an unlimited
    // complexity turns it off too, as in the Legacy Viewer)
    let unlimited = cx.s.max_complexity == 0;
    cx.subs(unlimited, |cx| {
        cx.row(
            tr!("ui-options-maximum-worn-surface-area"),
            tr!("ui-options-above-this-limit-the-avatar-also-appears-as-a"),
            &field!(max_attachment_area),
            |ui, s| {
                ui.add(
                    egui::Slider::new(&mut s.max_attachment_area, 0.0..=10_000.0)
                        .custom_parser(aurora_i18n::parse_number)
                        .logarithmic(true)
                        .step_by(10.0)
                        .custom_formatter(|v, _| {
                            if v < 1.0 {
                                tr!("ui-options-unlimited").to_owned()
                            } else {
                                format!("{v:.0} m²")
                            }
                        })
                        .trailing_fill(true),
                )
                .changed()
            },
        );
        // (not greyed without a limit: "Friends only" hides the others
        // whatever the limit, scene/complexity.rs `too_complex`)
        cx.live(true).stepped(
            tr!("ui-options-limit-applied"),
            tr!("ui-options-always-fully-render-friends-or-fully-render-only-friends"),
            &field!(complexity_mode),
            &[
                tr!("ui-options-to-everyone"),
                tr!("ui-options-except-friends"),
                tr!("ui-options-friends-only"),
            ],
        );
    });
    cx.stepped(
        tr!("ui-options-loading-avatars"),
        tr!("ui-options-particle-cloud-until-the-avatar-and-its-attachments-load"),
        &field!(loading_avatars),
        &[tr!("ui-options-cloud-bar"), tr!("ui-options-bar-only"), tr!("common-nothing")],
    );
    cx.unfolded().toggle(
        tr!("ui-options-avatar-physics"),
        tr!("ui-options-avatar-physics-help"),
        &field!(avatar_physics),
    );
    let off = !cx.s.avatar_physics;
    cx.subs(off, |cx| {
        cx.row(
            tr!("ui-options-avatar-physics-detail"),
            tr!("ui-options-avatar-physics-detail-help"),
            &field!(avatar_physics_detail),
            |ui, s| {
                ui.add(
                    egui::Slider::new(&mut s.avatar_physics_detail, 0.0..=1.0)
                        .custom_parser(aurora_i18n::parse_number)
                        .step_by(0.05)
                        .fixed_decimals(2)
                        .trailing_fill(true),
                )
                .changed()
            },
        );
    });
    cx.toggle(
        tr!("ui-options-avatar-cache"),
        tr!("ui-options-avatar-cache-help"),
        &field!(avatar_cache),
    );
    // ShowMyComplexityChanges: a debug setting only in the Legacy
    // Viewer, a row here next to the limits it is about
    cx.slider(
        tr!("ui-options-complexity-notices"),
        tr!("ui-options-complexity-notices-help"),
        &field!(complexity_notice_seconds),
        0..=60,
        " s",
    );
}

fn light(cx: &mut Cx) {
    use aurora_i18n::tr;
    cx.group(tr!("ui-options-local-lights"), |cx| {
        // the Legacy Viewer's "Max. nearby lights" (RenderLocalLightCount),
        // up to the 64 the renderer holds (Settings::local_light_count)
        cx.slider(
            tr!("ui-options-max-nearby-lights"),
            tr!("ui-options-max-nearby-lights-help"),
            &field!(local_light_count),
            0..=crate::scene::lights::MAX_LIGHTS as u32,
            "",
        );
        cx.toggle(
            tr!("ui-options-others-attached-lights"),
            tr!("ui-options-others-attached-lights-help"),
            &field!(others_attached_lights),
        );
    });
    shadows(cx);
    corner_shading(cx);
    // (Savage Viewer) the exposure and the picture's colour moved to the
    // Color tab, beside the HDR switch that unlocks Exposure
    cx.group(tr!("ui-options-glow-and-bloom"), |cx| {
        cx.toggle(
            tr!("ui-options-glow"),
            tr!("ui-options-glow-around-glowing-faces-as-in-firestorm"),
            &field!(glow),
        );
        cx.experimental()
            .toggle(tr!("ui-options-bloom"), tr!("ui-options-bloom-help"), &field!(bloom));
        let off = !cx.s.bloom;
        cx.subs(off, |cx| {
            cx.row(
                tr!("ui-options-bloom-strength"),
                tr!("ui-options-bloom-strength-help"),
                &field!(bloom_strength),
                |ui, s| {
                    ui.add(
                        egui::Slider::new(&mut s.bloom_strength, 0.05..=1.0)
                            .custom_parser(aurora_i18n::parse_number)
                            .step_by(0.05)
                            .trailing_fill(true),
                    )
                    .changed()
                },
            );
        });
    });
}

/// (Savage Viewer) The Shadows group of the Light tab. The quality's step
/// (Disabled, Low to Ultra) is no longer a row: it only ever set the
/// sharpness and the distance (`Settings::shadow_params_of`), so a switch
/// and the two sliders say the same, the sliders showing the step's values
/// until one is set by hand (`Settings::shadow_shown`). The graphics levels
/// and the photo window still write the step.
fn shadows(cx: &mut Cx) {
    use aurora_i18n::tr;
    use aurora_render::RayTracingSupport as Support;
    cx.group(tr!("ui-options-shadows"), |cx| {
        let p = cx.p;
        // the switch is the step being off or not; `shadows` follows it
        // (`OptionsUi::after_reset` too). Its reset is the default's step,
        // with the values the sliders kept
        let switch = Custom {
            path: "shadows",
            modified: |s: &crate::settings::Settings, d: &crate::settings::Settings| (s.shadow_quality > 0) != (d.shadow_quality > 0),
            reset: |s: &mut crate::settings::Settings, d: &crate::settings::Settings| {
                if (s.shadow_quality > 0) != (d.shadow_quality > 0) {
                    s.set_shadows(d.shadow_quality > 0);
                }
            },
        };
        // (the step keeps its place among the page's settings: Phototools
        // and the search find the switch by it)
        let step = Custom {
            path: "shadow_quality",
            modified: |_: &crate::settings::Settings, _: &crate::settings::Settings| false,
            reset: |_: &mut crate::settings::Settings, _: &crate::settings::Settings| {},
        };
        cx.row(
            tr!("ui-options-shadows"),
            tr!("ui-options-shadows-switch-help"),
            &Many(&[&switch, &step]),
            |ui, s| {
                let mut on = s.shadow_quality > 0;
                let changed = toggle(ui, &p, &mut on);
                if changed {
                    s.set_shadows(on);
                }
                s.shadows = s.shadow_quality > 0;
                changed
            },
        );
        let off = cx.s.shadow_quality == 0;
        cx.subs(off, |cx| {
            // after Black Dragon's RenderShadowResolution and
            // RenderShadowDistance. Modified is what the slider shows, not
            // whether it was set by hand: the step behind it has no row
            let sharpness = Custom {
                path: "shadow_resolution",
                modified: |s: &crate::settings::Settings, d: &crate::settings::Settings| s.shadow_shown().0 != d.shadow_shown().0,
                reset: |s: &mut crate::settings::Settings, d: &crate::settings::Settings| {
                    s.shadow_resolution = 0;
                    if s.shadow_shown().0 != d.shadow_shown().0 {
                        s.shadow_resolution = d.shadow_shown().0;
                    }
                },
            };
            cx.keywords("Black Dragon RenderShadowResolution resolution").row(
                tr!("ui-options-shadow-sharpness"),
                tr!("ui-options-shadow-sharpness-help"),
                &sharpness,
                |ui, s| {
                    // the shadows follow the slider along the drag, like
                    // Exposure. Every value builds a new shadow atlas
                    // (hundreds of MiB at the top), so a drag hands one over
                    // at most every SHADOW_DRAG_STEP seconds, and the value
                    // let go is always applied
                    const SHADOW_DRAG_STEP: f64 = 0.12;
                    let id = egui::Id::unique("savage_shadow_resolution_drag");
                    let held: Option<(u32, f64)> = ui.data(|d| d.get_temp(id));
                    let mut value = held.map_or(s.shadow_shown().0, |(v, _)| v);
                    let resp = ui.add(
                        egui::Slider::new(&mut value, crate::settings::SHADOW_RESOLUTION)
                            .step_by(64.0)
                            .custom_parser(aurora_i18n::parse_number)
                            .trailing_fill(true),
                    );
                    let differs = value != s.shadow_shown().0;
                    if resp.dragged() {
                        let now = ui.input(|i| i.time);
                        let last = held.map_or(f64::NEG_INFINITY, |(_, at)| at);
                        let due = differs && now - last >= SHADOW_DRAG_STEP;
                        ui.data_mut(|d| d.insert_temp(id, (value, if due { now } else { last })));
                        if due {
                            s.shadow_resolution = value;
                        } else if differs {
                            // a pointer held still sends no event: come back
                            // for the value it stopped on
                            ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(SHADOW_DRAG_STEP));
                        }
                        return due;
                    }
                    ui.data_mut(|d| d.remove_temp::<(u32, f64)>(id));
                    let changed = (held.is_some() || resp.changed()) && differs;
                    if changed {
                        s.shadow_resolution = value;
                    }
                    changed
                },
            );
            let distance = Custom {
                path: "shadow_distance",
                modified: |s: &crate::settings::Settings, d: &crate::settings::Settings| s.shadow_shown().1 != d.shadow_shown().1,
                reset: |s: &mut crate::settings::Settings, d: &crate::settings::Settings| {
                    s.shadow_distance = 0.0;
                    if s.shadow_shown().1 != d.shadow_shown().1 {
                        s.shadow_distance = d.shadow_shown().1;
                    }
                },
            };
            cx.keywords("Black Dragon RenderShadowDistance").row(
                tr!("ui-options-shadow-reach"),
                tr!("ui-options-shadow-reach-help"),
                &distance,
                |ui, s| {
                    let mut value = s.shadow_shown().1;
                    let changed = ui
                        .add(
                            egui::Slider::new(&mut value, crate::settings::SHADOW_DISTANCE)
                                .step_by(1.0)
                                .suffix(" m")
                                .custom_parser(aurora_i18n::parse_number)
                                .trailing_fill(true),
                        )
                        .changed();
                    if changed {
                        s.shadow_distance = value;
                    }
                    changed
                },
            );
        });
        // what follows shapes the shadows: greyed without them
        cx.greyed(off);
        cx.keywords("intensity").row(
            tr!("ui-options-shadow-darkness"),
            tr!("ui-options-shadow-darkness-help"),
            &field!(shadow_intensity),
            |ui, s| {
                ui.add(
                    egui::Slider::new(&mut s.shadow_intensity, 0.0..=1.0)
                        .custom_parser(aurora_i18n::parse_number)
                        .fixed_decimals(2)
                        .step_by(0.05)
                        .trailing_fill(true),
                )
                .changed()
            },
        );
        // the sky's fill light (common.wgsl `ambient_fill`), with or without
        // shadows: after Black Dragon's ambient sliders, as one value
        cx.greyed(false);
        cx.keywords("fill sky ambient").row(
            tr!("ui-options-ambient-light"),
            tr!("ui-options-ambient-light-help"),
            &field!(ambient_light),
            |ui, s| {
                ui.add(
                    egui::Slider::new(&mut s.ambient_light, crate::settings::AMBIENT_LIGHT_RANGE)
                        .custom_parser(aurora_i18n::parse_number)
                        .fixed_decimals(2)
                        .step_by(0.05)
                        .trailing_fill(true),
                )
                .changed()
            },
        );
        cx.greyed(off);
        cx.experimental().toggle(
            tr!("ui-options-soft-shadows"),
            tr!("ui-options-soft-shadows-help"),
            &field!(soft_shadows),
        );
        // the size of the light acts with the soft shadows only
        let soft = cx.s.soft_shadows;
        cx.subs(off || !soft, |cx| {
            cx.row(
                tr!("ui-options-shadow-soft-size"),
                tr!("ui-options-shadow-soft-size-help"),
                &field!(shadow_softness),
                |ui, s| {
                    let row = ui.add_enabled_ui(soft, |ui| {
                        // the slider leaves room for the stop's button
                        let label = tr!("ui-options-shadow-real-sun");
                        let text = ui
                            .painter()
                            .layout_no_wrap(label.to_owned(), egui::TextStyle::Button.resolve(ui.style()), p.ink)
                            .size()
                            .x;
                        let button = text + 2.0 * ui.spacing().button_padding.x + ui.spacing().item_spacing.x;
                        ui.spacing_mut().slider_width = (ui.spacing().slider_width - button).max(48.0);
                        let mut changed = ui
                            .add(
                                egui::Slider::new(&mut s.shadow_softness, 0.0..=crate::settings::SHADOW_SOFTNESS_MAX)
                                    .custom_parser(aurora_i18n::parse_number)
                                    .fixed_decimals(2)
                                    .step_by(0.05)
                                    .trailing_fill(true),
                            )
                            .changed();
                        // the real sun's softness is no step of the slider
                        // (0.23 between 0.20 and 0.25): its own stop
                        if crate::ui::widgets::flat_button(ui, &p, label)
                            .on_hover_text(tr!("ui-options-shadow-real-sun-help"))
                            .clicked()
                            && s.shadow_softness != crate::settings::SHADOW_SOFTNESS_REAL_SUN
                        {
                            s.shadow_softness = crate::settings::SHADOW_SOFTNESS_REAL_SUN;
                            changed = true;
                        }
                        changed
                    });
                    row.response.on_disabled_hover_text(tr!("ui-options-shadow-softness-needs-soft"));
                    row.inner
                },
            );
        });
        cx.toggle(
            tr!("ui-options-contact-shadows"),
            tr!("ui-options-contact-shadows-help"),
            &field!(contact_shadows),
        );
        cx.toggle(
            tr!("ui-options-projector-shadows"),
            tr!("ui-options-projector-shadows-help"),
            &field!(projector_shadows),
        );
        let projectors = cx.s.projector_shadows;
        cx.subs(off || !projectors, |cx| {
            cx.row(
                tr!("ui-options-projector-shadow-count"),
                tr!("ui-options-projector-shadow-count-help"),
                &field!(projector_shadow_limit),
                |ui, s| {
                    ui.add_enabled(
                        projectors,
                        egui::Slider::new(
                            &mut s.projector_shadow_limit,
                            1..=aurora_render::projector_shadows::MAX_PROJECTOR_SHADOWS as u8,
                        )
                        .trailing_fill(true),
                    )
                    .changed()
                },
            );
        });
        // the traced shadows of the sun take the shadow map's place where
        // the card traces them (Graphics › Ray tracing): the sharpness then
        // only shows where the map is still read
        let traced = !off && cx.s.ray_tracing.enabled && !matches!(cx.st.ray_tracing, Support::Unsupported | Support::Vr);
        if traced {
            cx.note(tr!("ui-options-shadows-traced-note"));
        }
    });
}

/// (Savage Viewer) "Corner shading", the ambient occlusion of the Light
/// tab. One Strength slider stands for Disabled / Low / High: 0 is the
/// occlusion off (`Settings::ssao` 0, its targets let go as Disabled did),
/// anything else scales the method's own strength, and Reach its radius
/// (aurora-render gtao.rs `Tune`; 1 draws what was drawn before them). The
/// level `ssao` stays what the graphics levels, the photo window and the
/// saved profiles read: off or on, and the Legacy method's samples, which
/// Quality chooses under that method.
fn corner_shading(cx: &mut Cx) {
    use crate::settings::{AO_REACH_RANGE, AO_TUNE_RANGE, Settings, ao_strength_set, ao_strength_shown};
    use aurora_i18n::tr;
    cx.group(tr!("ui-options-corner-shading"), |cx| {
        let p = cx.p;
        let on_off = Custom {
            path: "ssao",
            modified: |s: &Settings, d: &Settings| (s.ssao > 0) != (d.ssao > 0),
            reset: |s: &mut Settings, d: &Settings| {
                if (s.ssao > 0) != (d.ssao > 0) {
                    s.ssao = d.ssao;
                }
            },
        };
        cx.keywords("ambient occlusion AO SSAO").row(
            tr!("ui-options-ao-strength"),
            tr!("ui-options-ao-strength-help"),
            &Many(&[&on_off, &field!(ao_strength)]),
            |ui, s| {
                let mut shown = ao_strength_shown(s.ssao, s.ao_strength);
                let changed = ui
                    .add(
                        egui::Slider::new(&mut shown, 0.0..=*AO_TUNE_RANGE.end())
                            .custom_parser(aurora_i18n::parse_number)
                            .fixed_decimals(2)
                            .step_by(0.05)
                            .trailing_fill(true),
                    )
                    .changed();
                if changed {
                    (s.ssao, s.ao_strength) = ao_strength_set(s.ssao, s.ao_strength, shown);
                }
                changed
            },
        );
        // the rest tunes an occlusion that is drawn
        let off = cx.s.ssao == 0;
        cx.greyed(off);
        cx.keywords("ambient occlusion AO radius").row(
            tr!("ui-options-ao-reach"),
            tr!("ui-options-ao-reach-help"),
            &field!(ao_reach),
            |ui, s| {
                ui.add(
                    egui::Slider::new(&mut s.ao_reach, AO_REACH_RANGE)
                        .custom_parser(aurora_i18n::parse_number)
                        .fixed_decimals(2)
                        .step_by(0.05)
                        .trailing_fill(true),
                )
                .changed()
            },
        );
        let gtao = cx.s.ao_method == 1;
        let gtao_levels = [
            tr!("ui-options-low"),
            tr!("common-medium"),
            tr!("ui-options-high"),
            tr!("ui-options-ultra"),
        ];
        // the Legacy method's two levels: 8 and 16 samples (`ssao` 1 and 2)
        let legacy_levels = [tr!("ui-options-low"), tr!("ui-options-high")];
        // one row for the method shown: GTAO's quality, or the Legacy
        // method's samples (the level `ssao` while it is on)
        let quality = Custom {
            path: "gtao_quality",
            modified: |s: &Settings, d: &Settings| {
                if s.ao_method == 1 {
                    s.gtao_quality != d.gtao_quality
                } else {
                    s.ssao > 0 && s.ssao != d.ssao.max(1)
                }
            },
            reset: |s: &mut Settings, d: &Settings| {
                s.gtao_quality = d.gtao_quality;
                if s.ssao > 0 {
                    s.ssao = d.ssao.max(1);
                }
            },
        };
        cx.keywords(&gtao_levels.join(" ")).keywords("ambient occlusion AO GTAO").row(
            tr!("ui-options-ao-quality"),
            tr!("ui-options-ao-quality-help"),
            &quality,
            |ui, s| {
                if s.ao_method == 1 {
                    return stepped(ui, &p, &mut s.gtao_quality, &gtao_levels);
                }
                let mut level = s.ssao.clamp(1, 2) - 1;
                let changed = stepped(ui, &p, &mut level, &legacy_levels) && s.ssao > 0;
                if changed {
                    s.ssao = level + 1;
                }
                changed
            },
        );
        cx.keywords("ambient occlusion AO").combo(
            tr!("ui-options-ao-kind"),
            tr!("ui-options-ao-kind-help"),
            &field!(ao_method),
            &[(1, "GTAO"), (0, tr!("ui-options-ao-legacy"))],
        );
        cx.keywords("GTAO SSIL bounce").experimental().row(
            tr!("ui-options-screen-indirect"),
            tr!("ui-options-screen-indirect-help"),
            &field!(screen_indirect_light),
            |ui, s| ui.add_enabled_ui(gtao, |ui| toggle(ui, &p, &mut s.screen_indirect_light)).inner,
        );
        let on = gtao && cx.s.screen_indirect_light;
        cx.subs(off || !on, |cx| {
            cx.row(
                tr!("ui-options-screen-indirect-amount"),
                tr!("ui-options-screen-indirect-amount-help"),
                &field!(screen_indirect_intensity),
                |ui, s| {
                    ui.add_enabled_ui(on, |ui| {
                        ui.add(
                            egui::Slider::new(&mut s.screen_indirect_intensity, 0.0..=4.0)
                                .custom_parser(aurora_i18n::parse_number)
                                .step_by(0.1)
                                .trailing_fill(true),
                        )
                        .changed()
                    })
                    .inner
                },
            );
        });
    });
}

fn reflections_and_water(cx: &mut Cx) {
    use aurora_i18n::tr;
    cx.group(tr!("ui-options-reflections"), |cx| {
        let levels = [
            tr!("ui-options-disabled-3"),
            tr!("ui-options-low-14"),
            tr!("ui-options-medium-12"),
            tr!("ui-options-high-34"),
            tr!("ui-options-ultra-full"),
        ];
        cx.stepped(
            tr!("ui-options-water-reflections"),
            tr!("ui-options-planar-scene-reflection-high-and-ultra-are-costly"),
            &field!(water_reflections),
            &levels,
        );
        cx.stepped(
            tr!("ui-options-mirrors"),
            tr!("ui-options-sl-mirror-probes-render-resolution-low-by-default"),
            &field!(mirrors),
            &levels,
        );
        cx.toggle(
            tr!("ui-options-screen-space-reflections-ssr"),
            tr!("ui-options-shiny-surfaces-expensive-disabled-by-default"),
            &field!(ssr),
        );
        // (Aurora's own: the Legacy Viewer keeps its deferred normals in 16
        // bits whatever is drawn, LLPipeline::addDeferredAttachments; here
        // Automatic keeps them so for the traced reflections, which show
        // the steps of 8, and the user decides otherwise)
        cx.subs(!cx.s.ssr, |cx| {
            use crate::settings::{NORMAL_PRECISION_AUTO, NORMAL_PRECISION_HIGH, NORMAL_PRECISION_STANDARD};
            cx.keywords("normals G-buffer 8-bit 16-bit banding").choice(
                tr!("ui-options-normal-precision"),
                tr!("ui-options-normal-precision-help"),
                &field!(normal_precision),
                &[
                    (NORMAL_PRECISION_AUTO, tr!("ui-options-normal-precision-automatic"), false),
                    (NORMAL_PRECISION_STANDARD, tr!("ui-options-normal-precision-standard"), false),
                    (NORMAL_PRECISION_HIGH, tr!("ui-options-normal-precision-high"), false),
                ],
            );
        });
        cx.stepped(
            tr!("common-reflection-probes"),
            tr!("ui-options-what-shiny-surfaces-reflect-as-in-firestorm"),
            &field!(reflection_probes),
            &[
                tr!("ui-options-sky-only"),
                tr!("ui-options-manual"),
                tr!("ui-options-manual-terrain"),
                tr!("ui-options-entire-scene"),
            ],
        );
        cx.row(
            tr!("ui-options-probe-count"),
            tr!("ui-options-active-probes-around-you-video-memory"),
            &field!(probe_count),
            |ui, s| {
                ui.add(
                    egui::Slider::new(&mut s.probe_count, 8..=256)
                        .custom_parser(aurora_i18n::parse_number)
                        .step_by(8.0)
                        .trailing_fill(true),
                )
                .changed()
            },
        );
        cx.row(
            tr!("ui-options-probe-range"),
            tr!("ui-options-probe-range-help"),
            &field!(probe_range),
            |ui, s| {
                ui.add(
                    egui::Slider::new(
                        &mut s.probe_range,
                        crate::settings::PROBE_RANGE_MIN..=crate::settings::DRAW_DISTANCE_MAX,
                    )
                    .custom_parser(aurora_i18n::parse_number)
                    .step_by(16.0)
                    .suffix(" m")
                    .trailing_fill(true),
                )
                .changed()
            },
        );
    });
    // Aurora's own water effects, experimental and off by default
    cx.group(tr!("ui-options-aurora-water"), |cx| {
        cx.experimental().toggle(
            tr!("water-effects-enabled"),
            tr!("water-effects-help"),
            &field!(water_effects.enabled),
        );
        let off = !cx.s.water_effects.enabled;
        cx.subs(off, |cx| {
            cx.stepped(
                tr!("water-effects-quality"),
                tr!("water-effects-quality-help"),
                &field!(water_effects.quality),
                &[
                    tr!("ui-options-low"),
                    tr!("water-effects-medium"),
                    tr!("ui-options-high"),
                    tr!("ui-options-ultra"),
                ],
            );
            cx.toggle(tr!("water-effects-waves"), "", &field!(water_effects.waves));
            cx.toggle(tr!("water-effects-absorption"), "", &field!(water_effects.absorption));
            cx.toggle(tr!("water-effects-fresnel"), "", &field!(water_effects.fresnel));
            cx.toggle(tr!("water-effects-shore"), "", &field!(water_effects.shore_foam));
            cx.toggle(tr!("water-effects-wet-ground"), "", &field!(water_effects.wet_ground));
            cx.toggle(tr!("water-effects-contact"), "", &field!(water_effects.contact_foam));
            cx.toggle(tr!("water-effects-crests"), "", &field!(water_effects.crest_foam));
            cx.toggle(tr!("water-effects-interactions"), "", &field!(water_effects.interactions));
            cx.toggle(tr!("water-effects-caustics"), "", &field!(water_effects.caustics));
            cx.toggle(tr!("water-effects-splashes"), "", &field!(water_effects.splashes));
            cx.toggle(tr!("water-effects-bubbles"), "", &field!(water_effects.bubbles));
        });
    });
}

/// (Savage Viewer) Graphics › Color: the picture's brightness and colour,
/// then HDR and Emissive with what it unlocks under it, then the world
/// filters. Exposure was on Light and the switch that unlocks it on Image;
/// they sit together here. The rows are those of before, moved.
fn color(cx: &mut Cx) {
    use aurora_i18n::tr;
    cx.group(tr!("ui-options-brightness-and-color"), |cx| {
        // greyed without HDR, as RenderExposure in the Legacy Viewer
        // (LLFloaterPreference::refreshEnabledState)
        let hdr = cx.s.hdr_emissive;
        cx.row(
            tr!("ui-options-exposure"),
            tr!("ui-options-exposure-help"),
            &field!(exposure),
            |ui, s| {
                let r = ui.add_enabled_ui(hdr, |ui| {
                    ui.add(
                        egui::Slider::new(&mut s.exposure, 0.25..=4.0)
                            .custom_parser(aurora_i18n::parse_number)
                            .logarithmic(true)
                            .trailing_fill(true),
                    )
                    .changed()
                });
                r.response.on_disabled_hover_text(tr!("ui-options-needs-hdr-emissive"));
                r.inner
            },
        );
        // (Savage Viewer) "Lock brightness": the automatic exposure held
        // where it is, the viewfinder's AE-L kept everywhere (its key, L,
        // is a shortcut of the viewer). Greyed without HDR, like Exposure:
        // there is no automatic exposure to hold then. The value held is
        // the renderer's to give (`App::exposure_lock_frame`): a lock
        // turned on here starts without one.
        let p = cx.p;
        cx.keywords("AE-L exposure auto L").row(
            tr!("light-lock-brightness"),
            tr!("light-lock-brightness-help"),
            &fields!(exposure_lock, exposure_lock_value),
            |ui, s| {
                let r = ui.add_enabled_ui(hdr, |ui| toggle(ui, &p, &mut s.exposure_lock));
                r.response.on_disabled_hover_text(tr!("ui-options-needs-hdr-emissive"));
                if r.inner {
                    s.exposure_lock_value = 0.0;
                }
                r.inner
            },
        );
        // Savage Viewer's own, after Black Dragon's RenderGlobalLightStrength
        cx.keywords("sun moon Black Dragon RenderGlobalLightStrength").row(
            tr!("ui-options-light-strength"),
            tr!("ui-options-light-strength-help"),
            &field!(light_strength),
            |ui, s| {
                ui.add(
                    egui::Slider::new(&mut s.light_strength, crate::settings::LIGHT_STRENGTH_RANGE)
                        .custom_parser(aurora_i18n::parse_number)
                        .logarithmic(true)
                        .trailing_fill(true),
                )
                .changed()
            },
        );
        // Savage Viewer's own: the picture's colour, drawn last (post.wgsl)
        cx.keywords("colour color vivid").row(
            tr!("ui-options-vibrance"),
            tr!("ui-options-vibrance-help"),
            &field!(vibrance),
            |ui, s| {
                ui.add(
                    egui::Slider::new(&mut s.vibrance, crate::settings::VIBRANCE_RANGE)
                        .custom_parser(aurora_i18n::parse_number)
                        .step_by(0.01)
                        .trailing_fill(true),
                )
                .changed()
            },
        );
        cx.keywords("colour color gray grey black white").row(
            tr!("ui-options-saturation"),
            tr!("ui-options-saturation-help"),
            &field!(saturation),
            |ui, s| {
                ui.add(
                    egui::Slider::new(&mut s.saturation, crate::settings::SATURATION_RANGE)
                        .custom_parser(aurora_i18n::parse_number)
                        .step_by(0.01)
                        .trailing_fill(true),
                )
                .changed()
            },
        );
    });
    hdr_and_tone_mapping(cx);
    world_look(cx);
}

fn image(cx: &mut Cx) {
    use aurora_i18n::tr;
    cx.group(tr!("ui-options-anti-aliasing"), |cx| {
        cx.combo(
            tr!("ui-options-anti-aliasing"),
            tr!("ui-options-msaa-sharp-but-costly-fxaa-lightweight-smaa-lightweight-and"),
            &field!(antialiasing),
            &[
                (0, tr!("common-none")),
                (1, "FXAA"),
                (2, "MSAA 2×"),
                (3, "MSAA 4×"),
                (4, "MSAA 8×"),
                (5, "TAA"),
                (6, "SMAA"),
                (7, "FSR 3.1"),
            ],
        );
        cx.toggle(
            tr!("ui-options-specular-aa"),
            tr!("ui-options-specular-aa-help"),
            &field!(specular_aa),
        );
    });
    // the order of the blended faces (scene/blend_order.rs), beyond the
    // Legacy Viewer's sort
    cx.group(tr!("ui-options-transparency"), |cx| {
        let p = cx.p;
        // the search finds the row by its methods and the exact order's
        // precisions
        let mut words = vec![
            tr!("ui-options-blend-order-standard"),
            tr!("ui-options-blend-order-exact"),
            tr!("ui-options-blend-order-stochastic"),
        ];
        words.extend(blend_precisions().map(|(_, label)| label));
        cx.wide().keywords(&words.join(" ")).row(
            tr!("ui-options-blend-order"),
            tr!("ui-options-blend-order-help"),
            &field!(blend_order),
            |ui, s| blend_order_choice(ui, &p, &mut s.blend_order),
        );
    });
    // FSR's own settings (aurora_render fsr.rs), greyed under another
    // anti-aliasing
    cx.group(tr!("ui-options-fsr"), |cx| {
        cx.note(tr!("ui-options-fsr-note"));
        cx.greyed(cx.s.antialiasing != 7);
        cx.combo(
            tr!("ui-options-fsr-quality"),
            tr!("ui-options-fsr-quality-help"),
            &field!(fsr_quality),
            &[
                (0, tr!("ui-options-fsr-native-aa")),
                (1, tr!("ui-options-fsr-quality-mode")),
                (2, tr!("ui-options-fsr-balanced")),
                (3, tr!("ui-options-fsr-performance")),
                (4, tr!("ui-options-fsr-ultra-performance")),
            ],
        );
        cx.slider(
            tr!("ui-options-fsr-sharpness"),
            tr!("ui-options-fsr-sharpness-help"),
            &field!(fsr_sharpness),
            0..=100,
            "%",
        );
    });
}

/// HDR and Emissive (RenderDisableVintageMode) and what it unlocks: the
/// tone mapping, its mix and the sharpening.
fn hdr_and_tone_mapping(cx: &mut Cx) {
    use aurora_i18n::tr;
    cx.group(tr!("ui-options-hdr-and-tone-mapping"), |cx| {
        // "HDR and Emissive" (RenderDisableVintageMode): off, the tone
        // mapping, its mix and the sharpening are greyed, as in
        // LLFloaterPreference::refreshEnabledState
        // (Savage Viewer) what it unlocks shows under it, greyed while it
        // is off, instead of beside it
        cx.keywords("HDR Emissive Vintage").unfolded().toggle(
            tr!("ui-options-hdr-emissive"),
            tr!("ui-options-hdr-emissive-help"),
            &field!(hdr_emissive),
        );
        let hdr = cx.s.hdr_emissive;
        // a classic sky is not tone mapped (no_post): the choice would
        // change nothing
        let mapped = cx.st.sky_tone_mapped && hdr;
        let why = if hdr {
            tr!("ui-options-tone-mapping-classic-sky")
        } else {
            tr!("ui-options-needs-hdr-emissive")
        };
        cx.subs(!hdr, |cx| {
            cx.keywords("ACES Khronos PBR Neutral").row(
                tr!("ui-options-tone-mapping"),
                tr!("ui-options-tone-mapping-help"),
                &field!(tonemapper),
                |ui, s| {
                    let mut changed = false;
                    ui.add_enabled_ui(mapped, |ui| {
                        changed = super::super::combo(ui, &mut s.tonemapper, &[(0, tr!("ui-options-khronos-pbr-neutral")), (1, "ACES")]);
                    })
                    .response
                    .on_disabled_hover_text(why);
                    changed
                },
            );
            cx.row(
                tr!("ui-options-tone-mapping-mix"),
                tr!("ui-options-tone-mapping-mix-help"),
                &field!(tonemap_mix),
                |ui, s| {
                    let r = ui.add_enabled_ui(mapped, |ui| {
                        ui.add(
                            egui::Slider::new(&mut s.tonemap_mix, 0.0..=1.0)
                                .custom_parser(aurora_i18n::parse_number)
                                .step_by(0.1)
                                .fixed_decimals(1)
                                .trailing_fill(true),
                        )
                        .changed()
                    });
                    r.response.on_disabled_hover_text(why);
                    r.inner
                },
            );
            cx.row(
                tr!("ui-options-sharpness"),
                tr!("ui-options-enhances-fine-details-amd-cas-0-4-as-in"),
                &field!(sharpen),
                |ui, s| {
                    // FSR's RCAS takes its place: both on top of each other
                    // turn FSR's faint sub-pixel pattern into a visible one
                    let fsr = s.antialiasing == 7;
                    let r = ui.add_enabled_ui(hdr && !fsr, |ui| {
                        ui.add(
                            egui::Slider::new(&mut s.sharpen, 0.0..=1.0)
                                .custom_parser(aurora_i18n::parse_number)
                                .step_by(0.05)
                                .trailing_fill(true),
                        )
                        .changed()
                    });
                    r.response.on_disabled_hover_text(if fsr {
                        tr!("ui-options-sharpness-off-with-fsr")
                    } else {
                        tr!("ui-options-needs-hdr-emissive")
                    });
                    r.inner
                },
            );
        });
    });
}

/// The world's own filters (`snapshot::looks::WorldLook`): switched on here,
/// chosen in their window (`ui/world_look.rs`). Aurora's own.
fn world_look(cx: &mut Cx) {
    use aurora_i18n::tr;
    cx.group(tr!("ui-options-world-look"), |cx| {
        cx.keywords("LUT look filter colour grading").toggle(
            tr!("ui-options-world-look-on"),
            tr!("ui-options-world-look-on-help"),
            &field!(world_look.on),
        );
        let p = cx.p;
        cx.row_with(
            tr!("ui-options-world-look-choose"),
            tr!("ui-options-world-look-choose-help"),
            &Nothing,
            |ui, _, _, r| {
                use crate::ui::widgets::{ActionKind, action_button};
                if action_button(
                    ui,
                    &p,
                    "color-filter",
                    tr!("ui-options-world-look-open"),
                    ActionKind::Flat,
                    egui::Vec2::new(0.0, 24.0),
                )
                .clicked()
                {
                    r.open_world_look = true;
                }
                false
            },
        );
    });
}

/// Depth of field (panel_preferences_graphics1.xml, "DOF panel":
/// RenderDepthOfField, RenderDepthOfFieldInEditMode,
/// FSFocusPointFollowsPointer, CameraFNumber, CameraFocalLength,
/// CameraFieldOfView, CameraFocusTransitionTime, CameraDoFResScale, with
/// Phototools' CameraMaxCoF and focus lock).
fn depth_of_field(cx: &mut Cx) {
    use crate::dof::FocusMode;
    use aurora_i18n::tr;
    /// A slider whose steps grow with its value (f-numbers, focal lengths).
    fn log_slider(
        ui: &mut egui::Ui,
        v: &mut f32,
        range: std::ops::RangeInclusive<f32>,
        prefix: &str,
        suffix: &str,
        decimals: usize,
    ) -> bool {
        ui.add(
            egui::Slider::new(v, range)
                .logarithmic(true)
                .prefix(prefix)
                .suffix(suffix)
                .fixed_decimals(decimals)
                .custom_parser(aurora_i18n::parse_number)
                .trailing_fill(true),
        )
        .changed()
    }
    fn plain_slider(ui: &mut egui::Ui, v: &mut f32, range: std::ops::RangeInclusive<f32>, suffix: &str, decimals: usize) -> bool {
        ui.add(
            egui::Slider::new(v, range)
                .suffix(suffix)
                .fixed_decimals(decimals)
                .custom_parser(aurora_i18n::parse_number)
                .trailing_fill(true),
        )
        .changed()
    }
    cx.group(tr!("ui-options-dof"), |cx| {
        cx.toggle(
            tr!("ui-options-dof-enable"),
            tr!("ui-options-dof-enable-help"),
            &field!(dof.enabled),
        );
        let off = !cx.s.dof.enabled;
        cx.subs(off, |cx| {
            cx.toggle(tr!("ui-options-dof-edit"), tr!("ui-options-dof-edit-help"), &field!(dof.in_edit));
            cx.choice(
                tr!("ui-options-dof-focus"),
                tr!("ui-options-dof-focus-help"),
                &field!(dof.focus),
                &[
                    (FocusMode::Camera, tr!("ui-options-dof-focus-camera"), true),
                    (FocusMode::Pointer, tr!("ui-options-dof-focus-pointer"), true),
                    (FocusMode::Click, tr!("ui-options-dof-focus-click"), true),
                    (FocusMode::Locked, tr!("ui-options-dof-focus-locked"), true),
                ],
            );
            cx.toggle(
                tr!("ui-options-dof-show-focus-point"),
                tr!("ui-options-dof-show-focus-point-help"),
                &field!(dof.show_focus_point),
            );
            cx.row(
                tr!("ui-options-dof-aperture"),
                tr!("ui-options-dof-aperture-help"),
                &field!(dof.f_number),
                |ui, s| log_slider(ui, &mut s.dof.f_number, 1.0..=64.0, "f/", "", 1),
            );
            cx.row(
                tr!("ui-options-dof-focal-length"),
                tr!("ui-options-dof-focal-length-help"),
                &field!(dof.focal_length),
                |ui, s| log_slider(ui, &mut s.dof.focal_length, 1.0..=1000.0, "", " mm", 0),
            );
            cx.row(
                tr!("ui-options-dof-reference-fov"),
                tr!("ui-options-dof-reference-fov-help"),
                &field!(dof.reference_fov),
                |ui, s| plain_slider(ui, &mut s.dof.reference_fov, 10.0..=200.0, "°", 0),
            );
            cx.row(
                tr!("ui-options-dof-max-blur"),
                tr!("ui-options-dof-max-blur-help"),
                &field!(dof.max_coc),
                |ui, s| plain_slider(ui, &mut s.dof.max_coc, 1.0..=64.0, " px", 0),
            );
            cx.row(
                tr!("ui-options-dof-transition"),
                tr!("ui-options-dof-transition-help"),
                &field!(dof.transition),
                |ui, s| plain_slider(ui, &mut s.dof.transition, 0.1..=10.0, " s", 2),
            );
            cx.row(
                tr!("ui-options-dof-quality"),
                tr!("ui-options-dof-quality-help"),
                &field!(dof.quality),
                |ui, s| plain_slider(ui, &mut s.dof.quality, 0.25..=1.0, "", 2),
            );
        });
    });
}

/// The environments saved for parcels (`world/parcel_env.rs`), set from the
/// Environment window and the inventory: this list only removes them. They
/// are the account's on this grid, in its own file, not settings: the app
/// lists them in `OptionsUi::parcel_environments` and removes them.
fn parcel_environments(cx: &mut Cx) {
    use aurora_i18n::tr;
    let p = cx.p;
    cx.section_body().row_with(
        tr!("parcel-environment-title"),
        tr!("parcel-environment-help"),
        &Nothing,
        |ui, _, st, r| {
            ui.vertical(|ui| {
                let entries = &st.parcel_environments;
                if entries.is_empty() {
                    ui.label(RichText::new(tr!("parcel-environment-empty")).color(p.muted));
                    return;
                }
                let remove = parcel_rows(ui, &p, "parcel_environments", entries, |e| {
                    ((e.region, e.local_id), &e.name, &e.region_name)
                });
                if let Some(e) = remove.and_then(|i| entries.get(i)) {
                    r.forget_parcel_environment = Some((e.region, e.local_id));
                }
                if ui.button(tr!("parcel-environment-remove-all")).clicked() {
                    st.confirm_remove_parcel_environments = true;
                }
            });
            false
        },
    );
}

/// Scope and rendering exceptions use the same saved identities and list controls.
fn parcel_list(
    cx: &mut Cx,
    label: &str,
    hint: &str,
    field: &super::super::cx::F<Vec<crate::world::parcel_visibility::Entry>>,
    selected: bool,
) {
    use aurora_i18n::tr;
    let p = cx.p;
    let get = field.get_mut;
    cx.section_body().row_with(label, hint, field, |ui, s, st, _| {
        let entries = get(s);
        let mut changed = false;
        ui.vertical(|ui| {
            ui.horizontal_wrapped(|ui| {
                for (entry, label) in std::iter::once((st.current_parcel.as_ref(), tr!("parcel-visibility-add")))
                    .chain(selected.then_some((st.selected_parcel.as_ref(), tr!("parcel-visibility-add-selected"))))
                {
                    let listed = entry.is_some_and(|p| entries.iter().any(|saved| saved.same_parcel(p)));
                    let response = ui.add_enabled(entry.is_some() && !listed, egui::Button::new(label));
                    if let Some(parcel) = entry {
                        let response = response.on_hover_text(format!("{} — {}", parcel.name, parcel.region_name));
                        if response.clicked() {
                            entries.push(parcel.clone());
                            changed = true;
                        }
                    }
                }
            });
            if entries.is_empty() {
                ui.label(RichText::new(tr!("parcel-visibility-empty")).color(p.muted));
                return;
            }

            let remove = parcel_rows(ui, &p, field.path, entries, |e| ((e.region, e.local_id), &e.name, &e.region_name));
            if let Some(i) = remove {
                entries.remove(i);
                changed = true;
            }
        });
        changed
    });
}

/// The rows of a saved parcel list: the parcel's name over its region, and a
/// remove button. Returns the index of the row whose button was clicked.
/// Shared by the scope and rendering exceptions (`parcel_list`) and the
/// parcels' saved environments (`parcel_environments`).
fn parcel_rows<'a, T, K: egui::AsIdSalt>(
    ui: &mut egui::Ui,
    p: &crate::theme::Palette,
    salt: impl egui::AsIdSalt,
    entries: &'a [T],
    row: impl Fn(&'a T) -> (K, &'a str, &'a str),
) -> Option<usize> {
    use crate::ui::widgets;
    use aurora_i18n::tr;
    let mut remove = None;
    egui::ScrollArea::vertical()
        .id_salt(salt)
        .max_height(180.0)
        // Cx measures controls from a short first-frame placeholder.
        // Let the list establish its height, then shrink to its content.
        .min_scrolled_height(180.0)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            for (i, entry) in entries.iter().enumerate() {
                let (key, name, region) = row(entry);
                ui.push_id(key, |ui| {
                    ui.horizontal_top(|ui| {
                        let width = (ui.available_width() - 20.0 - ui.spacing().item_spacing.x).max(1.0);
                        ui.allocate_ui_with_layout(egui::vec2(width, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                            ui.set_min_width(width);
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.add(egui::Label::new(RichText::new(name).strong()).wrap());
                            ui.add(egui::Label::new(RichText::new(region).size(12.0).color(p.muted)).wrap());
                        });
                        if widgets::icon_button(ui, p, "trash-filled", tr!("common-remove"), true) {
                            remove = Some(i);
                        }
                    });
                });
            }
        });
    remove
}

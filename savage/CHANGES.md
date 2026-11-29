# Savage Viewer: what differs from upstream

This fork tracks Aurora Viewer. `main` is an untouched copy of upstream;
every change of ours is on `savage` and is listed here, newest first, so a
merge of upstream knows what to keep. Upstream's `TASKS.md` is left alone:
it is rewritten daily there and any line of ours would conflict.

## 2026-11-29: the Graphics tabs, the Quality tab's groups, fuller profiles

Preferences > Graphics, after the owner's report (the settings felt all
over the place). Layout, labels and what a profile holds only: no setting
changes its value, default or behaviour, no row is gone, and old settings
files and profiles load as before.

- **Tabs** (`ui/options/pages/graphics.rs` `tab`, which every place that
  names a Graphics tab now goes through: Phototools' rows, the demo's
  rows, Accessibility's and Confirmations' borrowed rows, the tests):
  Quality, Light, **Color** (new), Sky and environment, Reflections and
  water, Image, **Camera** (new), Ray tracing, **Performance** (was
  Smoothness), Parcels last.
  - Color: Exposure, Lock brightness, Light strength, Vibrance and
    Saturation (from Light), then HDR and Emissive with the tone mapping,
    its mix and the sharpening under it, greyed while it is off (from
    Image), then the world filters (from Image). Exposure sat on Light
    while the switch that unlocks it was on Image. Glow and Bloom stay on
    Light, in a "Glow and bloom" group. Exposure has a description now.
  - Camera: the depth of field, from Image.
  - `AURORA_DEMO_OPTIONS=graphics/<n>`: the numbers follow the new order
    (Reflections and water 4, Parcels 9; docs/TESTING.md updated).
- **Quality tab**: five groups that fold on a click of their title
  (`Cx::folding_group`): Level and profiles, World detail, Textures,
  Avatars, Photo. A closed one says what it is for; the first alone is
  open at first, and the ones left open are kept in
  `Settings::preferences_open_groups` (a layout choice: no row, not reset
  with the page). Only the page folds: the search, the modified view,
  the counts, the resets and Phototools go through every row, and a row
  asked for ("Go to", a link, a demo) opens its group.
  - A switch's own settings show under it, greyed while it is off,
    instead of behind a cog: Progressive loading under Draw distance,
    Attached particles under Particles, Texture memory under Auto texture
    memory (greyed while it is on), the worn surface and Limit applied
    under Maximum complexity (Limit applied stays live: Friends only hides
    the others whatever the limit), Physics detail under Avatar physics,
    Turn off after a crash under Photo quality.
  - "Progressive draw distance" is now "Progressive loading"; while it
    holds the draw distance down, the row says "Loading in: 64 of 256 m"
    (`Settings::draw_stepping`).
  - The Graphics level's hover names what each level does, and a line
    under it says which tabs it changes and what it keeps (checked against
    `graphics_presets.rs`).
- **Profiles** (`graphics_presets/saved.rs` `Rest`, an `Option` like
  `Look` and `Light`: a profile saved before it leaves these as they
  are): worn particles, the complexity rule, loading avatars, progressive
  loading, the avatar cache, the complexity notices, the texture memory
  (auto and size), the photo quality and its crash switch, the others'
  worn lights, the probes' range, the normals' precision, the world
  filters (on, stack, settings), and the ray tracing's quality, softness,
  lamps and probes. Kept out: the time of day and the sky, the graphics
  card, the overlays, the borderless full screen, the Performance tab's
  frame pacing and the parcels' lists.
  - **Differs from upstream:** a profile loaded while the photo quality
    raises the graphics is laid over the user's own values and the boost
    let go (`Saved::apply`); the photo window raises the new values again
    at its next frame, within the video memory. Upstream wrote the
    profile over the raised values, so raised and own values mixed.
- **Profile bar** under every Graphics tab (`saved_graphics::bar`): the
  profile in use, "(modified)" once the settings differ from it, the list
  to switch, Save and Save as…; the manager (delete, presets folder) stays
  in Quality's first group. One editor and one set of confirmations for
  both.

## 2026-11-29: the Light tab: lock brightness, corner shading, shadows

Preferences > Graphics > Light, after the owner's report (the picture
brightens when the camera moves; ambient occlusion Low and High look the
same). None has an equivalent in the Legacy Viewer; every new value is a
local setting, nothing is written where the grid keeps it. At their
defaults the picture is drawn as before (below, "Same picture").

- **Lock brightness** (`Settings::exposure_lock`, `exposure_lock_value`):
  the automatic exposure held where it is, in the world view, the photos
  and the films. A switch after Exposure, greyed without HDR and Emissive
  like it, and the shortcut **L** (`keybinds::Action::LockBrightness`,
  Photo section, rebindable; a file whose user already uses L keeps their
  key, `KeyBindings::sanitized`). It is the viewfinder's AE-L: upstream
  held it in the viewfinder only and let it go on leaving; here the
  viewfinder's button and L set the setting (`App::set_exposure_lock`,
  `app/snapshot.rs`; `app/viewfinder.rs` no longer clears it).
  - The renderer could only hold the current exposure. It now takes the
    one to hold (`FrameParams::exposure_fixed`; `exposure.rs`
    `hold_params`, `shaders/exposure.wgsl`: a speed of -2 writes the value
    into the state) and gives back the one it holds for a lock without a
    value (`RenderStats::auto_exposure`, one read back when the lock is
    turned on, none after). `App::exposure_lock_frame` saves it, so a
    restart and a saved profile draw the same brightness.
  - A hold on the very first frame used to hold an exposure of 0;
    `Exposure::encode` now lets the first update run free unless the lock
    carries its value.
  - **Stricter than upstream:** not applied while RLVa locks the
    environment (`settings::frame_exposure_lock`): an exposure kept from a
    darker place would brighten the sky that was forced.
- **Corner shading** (the ambient occlusion's group):
  - Strength (`Settings::ao_strength`) replaces Disabled / Low / High: 0
    is the occlusion off (`ssao` 0, its targets released as before),
    above it the method's own strength is scaled; Reach
    (`Settings::ao_reach`) scales its radius. aurora-render `gtao.rs`
    `Tune`: GTAO's final value power 2.2 and effect radius 0.7285 m, the
    Legacy pass's factor 0.3 and scales 500 / 200, each times the setting;
    the Legacy method's share in the shading follows
    (`common.wgsl` `normal_map_occlusion`).
  - `ssao` keeps its meaning for the graphics levels, the photo window,
    the photo quality and the profiles: 0 off, 1 and 2 the Legacy
    method's samples. Quality shows GTAO's four levels, or Low / High
    under the Legacy method (which write `ssao` 1 / 2). Under GTAO the
    renderer only ever read `ssao > 0`: that is why Low and High looked
    the same.
- **Shadows:**
  - the quality step's row is gone from the tab (it only set the
    sharpness and the distance): a Shadows switch
    (`Settings::set_shadows`), Sharpness and Distance, which show the
    step's values until set by hand (`Settings::shadow_shown`). Turning
    the switch off keeps the two values drawn as set by hand, so that on
    again draws the same. The levels, the photo window and Phototools'
    photo control still use the step; Phototools' saved row is the switch
    (`ui/options/phototools.rs`).
  - Darkness is the former Shadow intensity. Ambient light
    (`Settings::ambient_light`, 0 to 2) scales the sky's fill light on
    the surfaces: `common.wgsl` `ambient_fill`, applied to the ambient
    term of `shade_pbr` (the hemisphere's or the probes') and to
    `ll_atmos_core`'s `amblit` (classic skies). Not the sky drawn, the
    haze, the reflections, the water, the particles nor the HUD. At most
    1 while RLVa locks the environment (`frame_ambient_light`), as the
    light strength.
  - Softness has a "Real sun" button (0.23, which the slider's steps of
    0.05 do not reach); a note says when the sun's shadows are ray traced.
- **Uniforms:** `FrameU` / `Frame` gain `tune` at the end (fill light,
  occlusion strength and reach, each minus one so that a frame left at
  zero draws as before): 14 704 bytes both sides, checked with naga and a
  compile-time size assertion (removed after the check).
- **Saved profiles** (`graphics_presets/saved.rs` `Light`): darkness,
  ambient light, the shading's strength and reach, the lock and its
  exposure. A profile from before them holds no `Light` and leaves the
  current values alone. No graphics level writes any of them.
- **Labels:** new keys in `en`, `fr`, `ja`; the keys of the renamed rows
  are removed from every catalogue (18 in en / fr / ja).
- **Same picture at the defaults:** strength, reach and ambient light are
  1, which multiplies the former constants by exactly 1 (`gtao.rs` and
  `renderer.rs` tests assert the values to the bit); the lock is off and
  sends the parameters of before (`exposure.rs` test).
- **Known limits:**
  - Ambient light does not scale the light the traced indirect light or
    the screen indirect light bounce, nor the water and the weather.
  - The value of the lock is read back a few frames after it is turned
    on; a profile saved in between holds the lock without its value and
    locks at whatever the exposure is when it is loaded.
  - L says "Brightness locked" while RLVa locks the environment too,
    though the lock only applies once RLVa lets go.
  - With the GTAO method the photo window's own Low / High still draw the
    same (it sets `ssao`); its control is unchanged.
  - No performance colour on Sharpness: there is no such helper yet.
- **Files:** aurora-render `exposure.rs`, `shaders/exposure.wgsl`,
  `gtao.rs`, `renderer.rs`, `shaders/common.wgsl`, `types.rs`, `lib.rs`,
  `main_thread.rs`; aurora-viewer `settings.rs`, `app.rs`,
  `app/snapshot.rs`, `app/viewfinder.rs`, `keybinds.rs`,
  `graphics_presets/saved.rs`, `ui/options/pages/graphics.rs`,
  `ui/options/phototools.rs`, `ui/options.rs`; `aurora-i18n/locales`;
  `README.md`.
- **Not verified here:** the viewer was not run. `common.wgsl` (with
  `water_spectrum`, `object` and `env`) and `exposure.wgsl` validate with
  naga; clippy is clean on the viewer; the renderer's tests type-check and
  the label tests pass. The viewer's tests could not be built or
  type-checked on the 8 GB workspace: the new ones in `settings.rs`,
  `graphics_presets/saved.rs` and the changed ones in
  `ui/options/phototools.rs` have not been run anywhere, nor
  `theme_guard`.

## 2026-11-29: fluid motion in the animation editor

Five additions to the native animation editor (IK Edit and Avatar Studio
share it), guide: `docs/ANIMATION_CREATION.md`, "Fluid motion". None has an
equivalent upstream or in the Legacy Viewer.

- **`ik_edit/clip/fluid.rs`** (new, ours alone): `Config` (the saved
  choices), `State`, the pure rules and their tests, the drawing and the
  controls.
  - Ghost poses and motion trail: `sample_guides` evaluates the clip's
    local pose (`Document::local_pose_at`) on the displayed avatar's own
    joint positions and scales, in model space, only when the document, its
    revision, the playhead, the selection or the settings change
    (`GuideKey`); `Editor::fluid_overlay` projects and paints them in the
    editor's `ik-skeleton` layer, under the skeleton. No extra avatar is
    rendered. Earlier ghosts are dashed, later ones solid.
  - In-between: `Document::tween_keys` / `can_tween`,
    `Editor::fluid_tween` (through `State::checkpoint`, one undo step per
    slider drag or button press).
  - Seamless loop: `Document::seamless_frames` / `seamless_replaced` /
    `make_loop_seamless`, `Editor::fluid_seamless_request`, and the
    question in a `widgets::Modal` when keys would change.
  - New keys are smooth: `Document::new_tracks` (not saved in projects) and
    `Document::set_new_tracks`, applied by `clip::State::tick` once the
    settings are read; without settings (the tests) tracks stay Linear as
    upstream.
- **Hooks in upstream files**, each marked `(Savage Viewer)`:
  - `ik_edit.rs`: `fluid_overlay` before `draw_segments`; the re-export
    `AnimFluidConfig`.
  - `ik_edit/clip.rs`: `mod fluid`, `State::fluid`, the sync in `tick`.
  - `ik_edit/clip/document.rs`: the field `new_tracks` (Linear in the three
    constructors, read by `record_keying` for a new track); `author`,
    `upsert_key`, `has_key_on`, `frame_time` and the trait `Timed` are now
    `pub(super)`. Nothing else of it changed.
  - `ik_edit/clip/ui.rs`: Display page (`fluid_display_ui`), Tracks page
    (`fluid_smooth_ui`), Clip page (the seamless button), the question in
    `clip_window_ui`.
  - `ik_edit/clip/timeline.rs`: Edit group (in-between), View group (the
    two switches), File menu (seamless loop).
  - `ik_edit/pose.rs` `clip_bone_ui`: `fluid_tween_ui`.
  - `settings.rs`: `Settings::anim_fluid`; `app.rs`:
    `sync_anim_fluid_settings` beside the poser's.
  - `ui/icons.rs` and `assets/icons/tabler/`: `ghost-3` (filled),
    `keyframes` (filled), `infinity` (outline), copied from
    `assets/tabler-icons/`.
  - Catalogues: the `anim-fluid-*` keys in `en`, `fr` and `ja`.
- **Shared places and permissions:** ghosts, trails and the settings never
  leave the viewer; the in-between and the seamless loop write standard
  rotation and position keys; no import, export or permission check was
  touched.
- **Not verified:** nothing was run in a viewer, and the viewer's test
  executable was not built here (the tests of `fluid.rs` are written, not
  run). To look at first: the ghosts' fit on a shaped avatar and with the
  pelvis keyed; the size of exported files now that new tracks are Smooth
  (sampled up to 60 Hz).

## 2026-11-25: vibrance and saturation of the picture

- `post.wgsl` `color_grade`, in `fs_post` after the glow: on the
  display-encoded colour, away from or towards its own gray; vibrance
  weighs by how little saturated the colour is. `PostParams` / `PostU`
  gain `grade` (112 bytes both sides since upstream's `cutout_key`; the shader was validated with the
  project's naga).
- `FrameParams::vibrance` / `saturation`, from `Settings::vibrance` /
  `saturation` (held in range by `sanitized`), neutral while RLVa locks
  the environment (`frame_color`), like the looks kept on the world view.
- Saved profiles hold both (`saved.rs`); no level writes them.
- No equivalent in the Legacy Viewer's post chain.

## 2026-11-25: the viewfinder's Hidden display hides the poser and Personal lighting

- `app.rs`, the full-frame branch of `Screen::World`: with
  `Display::Hidden` the poser (`ik_editor.show`) and Personal lighting are
  not drawn; `IkEditor::hidden_frame` drops the pointer and any drag so
  the camera is free. The pose is applied apart (`pose_layers`) and stays.
  Upstream keeps both windows over the viewfinder in every display (#1389);
  this is the fork's choice for the display whose purpose is a clean view.

## 2026-11-23: a photo of the screen, for a shader injector's effects

- **Why:** GShade and ReShade draw on the presented swapchain image; the
  viewer's photo is drawn apart and a presented image cannot be read
  back. The only picture with the effects is the one on the desktop.
- **`snapshot/screen.rs`:** `grab` (Windows, GDI `BitBlt` of the window's
  client area from the screen), `crop_to` (the centered part with the
  photo's proportions, which is where the viewfinder's frame and
  `Camera::photo_proj` put it).
- **`App::photo_take`** arms it when `snapshot.screen_shader` is on (disk,
  no chosen path, no freeze frame); `app.rs` clears the interface's shapes
  while it waits; `App::photo_screen_grab` reads the screen after 6 frames
  and 250 ms, gives up after 3 s or when the viewer is not in front, and
  waits for a paused 3D view. It counts as a photo in progress.
- **Stricter or looser than the viewer's photo:** no asset or permission
  is involved; RLVa's overlays are renderer effects and stay on the
  picture. "Interface on the photo" is ignored (always off), HUDs and
  filters are as the screen shows them.
- **Not verified:** the Windows code was not compiled before GitHub's
  build; exclusive fullscreen, HDR screens.

## 2026-11-23: the log says when the surface refuses its image

- `aurora-render/src/present.rs` `note_refused`, called from the
  `Outdated | Lost` branch of `Renderer::render`: one warning a second at
  most, with the count, the kind and the configured size. Diagnosis only:
  a shader injector's log showed about 7.5 swapchain creations a second
  for 97 s and for 13 s, same extent and present mode each time, while a
  photo window was open; by the call sites, only this branch configures
  the surface without a size or vsync change. The cause is not known.

## 2026-11-23: the viewer updates itself from the fork's releases

- **New crate `savage-update`:** what a release of the fork is (tag
  `v<major>.<minor>.<patch>`, assets `savage-viewer-<version>.exe` and its
  `.sha256`, both under this repository's release downloads), whether it
  is newer than the running version, the hash file's parsing, and
  `install`, the swap of the exe (running version kept in `versions/`,
  running exe moved aside, new one renamed into place, rollback).
- **`crates/aurora-viewer/src/savage_update.rs`:** the check at start, the
  download beside the exe (size and SHA-256 checked), the install off the
  frame thread, the Version panel's state. Windows, release build, exe
  named `savage-viewer.exe` only. Signing in waits for a download; the new
  exe is started at the end of `App::shutdown`, after the settings are
  written.
- **Why not upstream's updater:** it replaces the whole folder and refuses
  one holding other files; this folder holds a shader injector's files and
  the kept versions. Upstream's stays off (`UPSTREAM_FEED`).
- **Trust:** HTTPS to GitHub and the fork's account. The hash comes from
  the same release as the exe: it catches a damaged file, not a release
  published by someone else. The exe is not signed.
- **Limit:** an exe downloaded by hand from the Releases page keeps its
  versioned name and does not update itself; rename it `savage-viewer.exe`.
- `savage-release.yml`: the version check refuses numbers with a leading
  zero (the viewer would not see such a release).

## 2026-11-23: version 0.4.2 (releases built by GitHub)

- `.github/workflows/savage-release.yml`: on a push to `savage` that
  changes `savage/VERSION`, builds the Windows exe in release mode, tags
  `v<version>` and publishes `savage-viewer-<version>.exe` with its
  SHA-256. Not run before this push: the first run is its test.

## 2026-11-22: version 0.4.1 (no upstream Discord and website buttons)

- `links.rs`: `UPSTREAM_LINKS` (`cfg!(test)`), read by `ui/login/chrome.rs`
  and `ui/about.rs`. Not reviewed by a second agent (three guarded lines).

## 2026-11-17: version 0.4.0 (a file a profile)

- `savage-presets`: `file_stem(name)`, the file name of a preset (percent
  encoding, Windows device names), the inverse of `display_name`. 1 test.
- `graphics_presets/foreign.rs`: `Kind` (own `.json`, other `.xml`),
  `profile_path`, `write_profile` (temporary file then rename),
  `save_profile`, `read_profile`, `remove_profile`, `export_missing`.
- `ui/options/saved_graphics.rs`: Save, Save as…, Replace write the file;
  Delete removes it; a `.json` of the folder that is no profile is listed
  and becomes one; a profile whose file holds other values is listed as
  changed and loads only when chosen (review: reading the file on every
  choice let a stale file undo a Save). Names are matched without their
  case, as a Windows folder does. The tests get a folder each.
- The settings keep their copy of every profile (`graphics_saved`): no
  migration, an older build still reads them.
- Checked: clippy without the test code. The test configuration could not
  be compiled this time (the workspace ran out of memory). Not seen on
  screen.

## 2026-11-17: version 0.3.0 (preset files of other viewers)

- New crate `crates/savage-presets`: `read(text)` gives the values of a
  Black Dragon preset (one `<llsd>` name/value document a setting) or a
  Legacy Viewer one (a map of name to `Value`), with the names taken and
  left out; `display_name` decodes Black Dragon's file names. 6 unit tests,
  run on real Black Dragon preset files (15 of 96 settings taken from
  one).
- `graphics_presets/foreign.rs`: the folder `<settings>/graphics-presets`,
  its list and reader; read only.
- `graphics_presets/saved.rs`: `Saved::take` and `apply_foreign` (through
  `Saved::apply`, which cleans the values).
- `ui/options/saved_graphics.rs`: the files in the profiles list, the
  result line, the folder button.
- Not seen on screen. Scales: the setting names are the Legacy Viewer's
  and this viewer's values follow them; `RenderShadowResolution` (array)
  and `RenderShadowFarClip` are from an installed Black Dragon and are not
  in its current source, so their meaning is taken from their names and
  values. `RenderGlobalLightStrength` is left out on purpose: the presets
  pair it with an exposure this viewer does not read.

## 2026-11-17: version 0.2.2 (Shift + E roll, camera pad in Essential, row descriptions)

- `snapshot/viewfinder.rs` `roll_key`: Shift + E is -1. `app/viewfinder.rs`:
  Shift + Q and Shift + E reach `roll_key` even when a shortcut has the bare
  key (E is Jump).
- `ui/viewfinder.rs`: the camera pad shows in every display but Hidden
  (upstream: Full only).
- `ui/options/cx.rs` `draw_row`: the hint's hover area is the whole row
  (upstream: the label).

## 2026-11-16: version 0.2.1 (shadow resolution follows the drag)

- `ui/options/pages/graphics.rs`: the Shadow resolution slider hands its
  value over along the drag, at most every 0.12 s (`SHADOW_DRAG_STEP`), and
  always on release. 0.2.0 applied it on release only. Not seen on screen.

## 2026-11-16: version 0.2.0 (shadow sliders, roll keys, sky buttons, no bug button, versions)

- **Versions:** `savage/VERSION` holds the number of the code (0.2.0).
  `savage/savage-build.ps1` puts the Git tag `v<number>` on the commit
  that last changed that file, in the owner's folder only (this
  workspace may not push tags to the fork), and `aurora-version` reads
  the tag, so the title bar and About show the number. The file changes
  in the last commit of a version. The plain-language list of changes,
  with the commit of each version, is `savage/CHANGELOG.md`. The build
  keeps a copy of every viewer built in `savage-viewer-app\versions\`.
- **Updates:** the viewer never follows upstream's release feed
  (`updater::UPSTREAM_FEED`), which a numbered version would otherwise
  have switched on (`checks_enabled`).
- **Bug reports:** the interface no longer offers "Report a bug"
  (`links::BUG_REPORTS`, false outside the tests): the top bar's button and
  its switches, the Help menu's line, the login screen's button. The
  crash window's own link is unchanged.
- **Shadows by hand:** `Settings::shadow_resolution` (1024 to 6144) and
  `shadow_distance` (16 to 256 m, as far as the scene keeps shadow casters) ride over the shadow quality's step
  (`settings::shadow_fine`; 0 follows the step). Preferences > Graphics >
  Light, under Shadow quality. Choosing a quality step or a graphics level
  puts the step's values back; saved profiles keep them. After Black
  Dragon's RenderShadowResolution and RenderShadowDistance, by their
  names and ranges on its Display page only: not matched to its code.
- **Roll keys in photo mode:** Q rolls the camera to the left, Shift + Q
  to the right, a degree a press and on while held, 0 puts it straight
  (`snapshot::viewfinder::roll_key`). E rolls to the right only when no
  shortcut has it (it is Jump by default). Q no longer opens the quick
  menu: Tab does.
- **Personal lighting** has "Load a sky..." (the environment picker) and
  "Edit and save..." (the sky editor on the sky shown, with the rights of
  its source, as World > New sky does).
- **Removed:** the "Black Dragon look" button of 2026-11-10 (not a
  measured match). Light strength stays.
- **Not verified here:** linted with the whole viewer and the catalogue
  tests pass; the viewer's own tests were not run, nothing was seen on
  screen, the build script was not run (no PowerShell here).

## 2026-11-13: profiles hold the photo filters, a clean hidden display, the sun dome

- **Saved graphics profiles hold the look:** a profile now keeps the photo
  filters with it (`graphics_presets::saved::Look`: the stack of looks,
  the settings of the looks in it, and "Keep on in the world"), next to
  what upstream already kept (quality, exposure, tone mapping, depth of
  field, water effects, FSR). A profile saved before this holds no look:
  loading it leaves the filters alone and they never mark it modified
  (`Saved::same_as`). LUT layers are held by file name, as in the
  settings; the sky is not part of a profile.
- **Photo display, key I** (`ui/viewfinder.rs`), different from upstream on
  purpose: Essential also puts the lens and aperture controls away;
  Hidden no longer draws the darkened margins outside the photo's
  proportions, the frame or the manual focus scale, and its "Show the
  interface" button shows only with the pointer in the bottom right
  corner. Still drawn there: the focus point while focusing, messages,
  the last photo's card, the before/after line when compare is on. A
  message says for 2.5 s how it comes back, each time photo mode opens
  hidden. In Essential the bottom bar's dials stay; only the ring above
  them and the camera pad go.
- **Personal lighting** has the sky editor's dome to place the sun and the
  moon by hand, above their azimuth and elevation sliders
  (`ui/environment.rs`, `env_editor::sky_dome`).
- **Not verified here:** linted with the whole viewer; the viewer's tests
  (the new profile test included) were not run, nothing was seen on
  screen.

## 2026-11-10: Savage in every label, the SVG icon, the Black Dragon controls

- **Name:** the messages of the three catalogues say Savage where they
  said Aurora (feature names included: the Savage bridge, the Savage
  style, the Savage page of Preferences, the updater, crash and bug
  texts, the offline demo), and so do the crash window, the memory
  monitor, the Dev Toolbox report header and the log's first line. Kept
  on purpose, because they name real things: the About line that credits
  Aurora Viewer (the licence asks for it), the "Aurora Team" name tag
  (upstream's developers), the inventory folders `#Aurora` and
  `Aurora Library`, the Blender add-on "Aurora LiveMesh" and its panel,
  the bundled model "Aurora 3D", links, `aurora.log`, the `aurora-viewer`
  command in the help and the `AURORA_*` variables.
- **Guard:** `the_viewer_is_named_savage_viewer` fails on any "Aurora" in
  a message outside those keys and real names.
- **Known mismatch:** the update, wiki and privacy texts say Savage while
  the feed, the wiki and the policy they open are upstream's.
- **Reports:** "Report a bug", the crash window and the GitHub button go to
  this fork (`NuggetSavage/savage-viewer`), never to upstream
  (`links.rs`, `bug_report/github.rs`, `crash/github.rs`). The in-viewer
  direct send still uses upstream's GitHub App identifier and is expected
  to fail on this repository; the browser route works once the fork has
  its issues turned on (they are off: the links lead nowhere until then).
- **Icon:** `assets/branding/savage.ico`, `savage-logo.png`,
  `savage-logo.svg`, `savage-logo-white.svg`, `savage-logo-black.svg`
  (an original "SVG" letter mark, letters from Poppins Bold, OFL). The
  program icon (`build.rs`), the window and notification logo
  (`app.rs`, `LOGO_PNG`) and the top bar's brand mark (`ui/icons.rs`)
  use them. Upstream's files stay in the folder, unused by the viewer.
- **Program file:** `savage/savage-build.ps1` copies the build as
  `savage-viewer.exe` and removes the previous copy named
  `aurora-viewer.exe` from the viewer folder. Cargo's package and the
  build output keep upstream's name. The link-handler repair knows both
  file names (`url_scheme.rs`).
- **Light strength:** `Settings::light_strength` (0.25 to 10, 1 by
  default; Preferences > Graphics > Light > Exposure and glow) multiplies
  the sun or moon colour a frame is lit with (`app.rs`, `sun_color`).
  After Black Dragon's RenderGlobalLightStrength; saved with the graphics
  profiles (`graphics_presets::Effects::light_strength`, 1 for a profile
  written before it). Like the glow it belongs to no level: choosing a
  level keeps it, and it never turns a level into Custom. Held at 1 or
  less while RLVa locks the environment (`frame_light_strength`).
- **Black Dragon look:** a button (Preferences > Graphics > Quality) that
  turns on the finest sun and projector shadows, the contact shadows,
  SSR, HDR, glow, bloom, sharpening at 0.4 and a light strength of 2
  (`graphics_presets::black_dragon_look`). The 2 is a starting value,
  not a measured match.
- **Not done:** a shadow softness slider (the penumbra is a constant of
  `shaders/common.wgsl`), glow width and warmth, an import of Black
  Dragon's preset files, the settings folder and credential names, the
  inventory folder's name, Cargo's crate names.
- **Not verified here:** type-checked and linted with the whole viewer;
  the catalogue tests pass; the viewer's own tests were not run (this
  workspace cannot build them) and nothing was seen on screen.

## 2026-11-09: the name shown is Savage Viewer

- **What:** the window title, the login, loading and About screens, the
  quit and exit prompts, the error titles, the auto-response texts sent to
  other residents, Windows' notification name, the "open with" name and
  the program file's details (ProductName, FileDescription) say Savage
  Viewer. The About line reads "a third-party viewer based on Aurora
  Viewer, not provided or supported by Linden Lab".
- **Files:** the three catalogues of `crates/aurora-i18n/locales/`,
  `ui/about.rs`, `ui/login.rs`, `ui/login/carousel.rs`, `ui/loading.rs`,
  `system_notify.rs`, `url_scheme.rs`, `crates/aurora-viewer/build.rs`.
- **Guard:** `the_viewer_is_named_savage_viewer`
  (`crates/aurora-i18n/tests/catalogs.rs`) fails if a message names
  upstream's viewer outside the list kept on purpose.
- **Still upstream's, on purpose:** the offline demo, the crash and bug
  reports and the updates (upstream's services), the team name tag, the
  wiki and privacy links, `NOTICE.md` and the licence. Feature names that
  say "Aurora" alone (the Aurora bridge, the Aurora style) are unchanged.
- **Not changed:** the program file's name (`aurora-viewer.exe`: the
  owner's build script and her GShade setup point at it), the logo and the
  icon, the settings folder, the photo folder, the names of the saved
  logins in the system's credential store (renaming them would drop the
  saved logins), the log's first line, the two user agents.
- **Not verified here:** type-checked and linted with the whole viewer;
  the catalogue tests pass (10 of 10); not run, not seen on screen, and
  not reviewed by a second reader.

## 2026-11-09: the looks kept on the world view

- **What:** a switch, "Keep on in the world" (photo window > Filters, and
  Preferences > Graphics > Photo). On, the active looks (filters and LUTs)
  stay drawn over the world view once the photo window is closed. Off by
  default. Since the merge of 2026-11-26 (0.5.0) the photo window's switch
  is drawn in `ui/snapshot.rs` (upstream's looks editor is shared with the
  Director and its own World filters window, `world_look`), and the World
  filters give way while this switch draws looks
  (`App::photo_looks_kept_on_world`).
- **Why it differs:** upstream draws the looks on the photo window's live
  view only (`App::live_look` returned `None` with the window closed).
- **Files:** `crates/aurora-viewer/src/snapshot/looks.rs` (`Live`, `live`,
  `world_placement`), `snapshot/mod.rs` (`Settings::looks_always`),
  `app/snapshot.rs` (`live_look`), `ui/looks_editor.rs`,
  `ui/options/pages/graphics.rs`, the three catalogues of
  `crates/aurora-i18n/locales/` (`photo-looks-always`,
  `photo-looks-always-hint`).
- **Rules kept:** the photo window, open, behaves as before; nothing is
  drawn on the login or loading screens; an empty stack costs nothing; the
  renderer crate is unchanged.
- **Stricter than upstream:** the world goes without its looks while RLVa
  locks the environment (@setenv, `world.eep.rlva_locked`), so a look
  cannot lighten a forced dark sky for as long as it stays on. The photo
  window's own live view is as upstream.
- **Placement:** the look is laid as a photo filling the window, in the
  pixels of the photo that would be taken now (`world_placement`'s
  `density`), on the image the world is really drawn on (`drawn_scale`:
  RLVa's or the paused scene's divisor, FSR, the render scale). Upstream's
  photo-window path still places its look in window pixels whatever the
  render scale; that is upstream's and is left alone.
- **Known limits (independent review, 2026-11-09):**
  - translucent ("glass") window backgrounds show the filtered world behind
    them; text, icons, name tags and worn HUDs are not filtered;
  - a depth look with the depth of field off focuses on what is at the
    centre of the view each frame, so it can pulse as the camera pans;
  - a broken or deleted .cube file is dropped from the world look without
    a message until the photo window is next opened;
  - more than four different LUT layers upload a table every frame;
  - VR was not looked at.
- **Not verified here:** the viewer was not run (it needs Windows and a
  graphics card), and its test binary cannot be built on the 8 GB
  workspace used. The rule functions' tests were run on their source
  extracted by script; `looks_stay_in_the_photo_window_by_default` and
  `theme_guard` have not been run anywhere. The owner's test on the grid
  is the validation.

## 2026-11-09: the viewer's own channel

- **What:** `aurora_net::login::CHANNEL` is `Savage Viewer` (upstream:
  `Aurora Viewer`). It is sent at login, with currency quotes and in the
  viewer statistics.
- **Why it differs:** the Policy on Third-Party Viewers wants one
  identifier per viewer, never shared with another.
- **Files:** `crates/aurora-net/src/login.rs`, `currency.rs` (its test).
- **Not changed yet:** the window title, the logo, the icon, the settings
  folder and the credential store's name still say Aurora Viewer, as do
  the HTTP user agent (`aurora_version::user_agent`) and the media user
  agent (`media/mod.rs`).
- **Version:** the fork has no `v*` tag, so a build reports
  `0.0.0+<commits>.g<commit>`. Tags are for the branding step.

## 2026-11-09: three libraries updated

- `ctutils` 0.4.8, `pulldown-cmark` 0.13.6, `rustls-webpki` 0.103.16
  (`Cargo.lock` only), for RUSTSEC-2026-0385, -0433 and -0382.

## 2026-11-09: the owner's setup and build scripts

- `savage/Savage-Setup.cmd`, `savage/savage-setup.ps1`,
  `savage/Savage-Update-and-Build.cmd`, `savage/savage-build.ps1`.

## The stand's weight shift is a setting, off by default

- **What:** `Settings::stand_weight_shift` (Preferences > Avatars > Feet,
  "Shift weight while standing"), read in `app/stand_fidget.rs`.
- **Why it differs:** upstream ports the Legacy Viewer's fidget, always on
  without an AO. The owner saw the change of stand every 8 to 20 s as a
  jerk and wants a still avatar for posing. Stricter than the Legacy
  Viewer, never looser: nothing is sent that it would not send.

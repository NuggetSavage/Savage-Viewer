# Savage Viewer: what changed, version by version

The newest version is at the top. The number is shown in the viewer's title
bar and in About. Each version below names its commit on GitHub (branch
`savage`), which is the exact code of that version, and the build keeps a
copy of each viewer in `C:\dev\savage-viewer-app\versions`.

## 0.8.0 (2026-11-29)

Commit: the one titled "Version 0.8.0" on GitHub.

Changed (Preferences > Graphics)
- The tabs are now: Quality, Light, Color, Sky and environment,
  Reflections and water, Image, Camera, Ray tracing, Performance, Parcels.
  - Color (new): Exposure, Lock brightness, Light strength, Vibrance and
    Saturation; HDR and Emissive with Tone mapping, Tone mapping mix and
    Sharpness under it, greyed while it is off; World filters. Exposure
    and the switch that unlocks it are now on the same tab.
  - Camera (new): depth of field.
  - Performance: the tab that was called Smoothness.
  - Light keeps Glow and Bloom in their own group.
- The Quality tab is five groups that fold: Level and profiles, World
  detail, Textures, Avatars, Photo. A closed group says what it is for,
  and the viewer remembers which ones you left open. Rows that belong to
  another sit under it. Search and the modified view show every row.
- Draw distance says "Loading in: 64 of 256 m" while the progressive
  loading holds it down. "Draw distance stepping" is now "Progressive
  loading".
- The Graphics level row describes each level when you hover it.

Added
- A profile bar under every Graphics tab: the profile's name with
  "(modified)", a list to switch, Save and Save as. The full manager
  stays on the Quality tab.
- Saved graphics profiles also hold: attached particles, the complexity
  limit's mode, loading avatars, progressive loading, the avatar cache,
  complexity notices, texture memory, Photo quality, other avatars' worn
  lights, probe range, reflection precision, World filters, and the ray
  tracing quality, softness, lamp count and light probes. A profile saved
  before leaves those as they are when loaded.

Not saved in a profile: frame rate limits and vertical sync, the graphics
card, overlays, the sky and time of day, the parcels lists.

No setting changes its value or default.

Built by a second agent and checked by the first. Not yet seen working on
a PC; the viewer tests it changed could not be run here.

## 0.7.0 (2026-11-29)

Commit: the one titled "Version 0.7.0" on GitHub.

Added (Preferences > Graphics > Light)
- Lock brightness: keeps the picture as bright as it is now when the
  camera moves, instead of brightening or darkening by itself. A switch
  after Exposure, and the L key anywhere (rebindable in Shortcuts). It
  stays on after photo mode and after a restart, and is saved in a
  graphics profile. Needs HDR and Emissive, like Exposure.
- Corner shading (ambient occlusion) is one group: Strength (0 is off),
  Reach, Quality, Method. Strength and Reach are new; before, Low and High
  looked the same with the GTAO method.
- Ambient light: lower for deeper shadows, higher for a flatter light.
- A "Real sun" button beside shadow Softness.

Changed
- The Shadows group: one Shadows switch with Sharpness (was Shadow
  resolution) and Distance behind its cog, Darkness (was Shadow
  intensity), Soft shadows, Contact shadows, Projector shadows. The
  Disabled / Low / Medium / High / Ultra step is gone from the tab; the
  graphics levels still set Sharpness and Distance.
- Saved graphics profiles also hold Darkness, Ambient light, the corner
  shading's Strength and Reach, and Lock brightness. A profile saved
  before leaves those as they are when loaded.

With nothing changed, the picture is the same as in 0.6.0.

Known limits
- Ambient light does not change light bounced by the experimental
  indirect light, nor water, particles or weather.
- In the photo window, its own ambient occlusion Low and High still look
  the same with GTAO.

Built by a second agent and checked by the first. Not yet seen working on
a PC; the new viewer tests were written but could not be run here.

## 0.6.0 (2026-11-29)

Commit: the one titled "Version 0.6.0" on GitHub.

Added (animation editor, in Avatar Studio and in the world)
- Ghost poses: faint copies of the pose a few frames before (dashed) and
  after (solid) the current frame. Display page > Motion guides, or the
  ghost button in the timeline's View group. Off by default.
- In-between: a slider that adds a key between the key before and the key
  after. Bone page, or the keyframes button in the timeline's Edit group.
- Motion trail: the path the selected bone travels around the current
  frame, with a tick per frame and a larger mark at each key. Display
  page, or the route button in the timeline. Off by default.
- Make loop seamless: copies the pose of the loop's start to its end, so
  the animation repeats without a pop. Clip page, under Loop, or the
  timeline's File menu. Asks first when it would replace a key.
- New keys are smooth: a new bone track starts with Smooth motion instead
  of straight lines. Tracks page. On by default; animations you open or
  import are not changed.
- "Shift weight while standing" (Preferences > Avatars > Feet), off by
  default. Since 0.5.0, with the built-in animation overrider off, the
  avatar changed stand every 8 to 20 seconds, which looked like a jerk.
  Switch it on to get that back.

Known limits
- Smooth tracks are saved with many more keys than straight ones, so a
  long animation with many bones makes a larger file. Whether a very long
  one still uploads has not been tried.
- An in-between on a hand or foot moved with its handle needs "All keyed
  bones": the handle keys the whole arm or leg.

Built by a second agent and checked by the first. Not yet seen working on
a PC; the new tests were written but could not be run here.

## 0.5.2 (2026-11-28)

Commit: the one titled "Version 0.5.2" on GitHub.

Fixed
- The Shadow resolution and Shadow distance sliders work again. Since
  0.5.0 the viewer drew the shadow quality step's values whatever the
  sliders said. The photo window's own shadow quality still applies while
  that window is open.
- A graphics profile saved while the viewer holds some values for the
  moment (photo quality, progressive loading, Autotune) stores your own
  values, not the temporary ones.
- "Show the L$ balance" is back in the right-click menu of your profile
  picture, last, under its own divider. The status options stay.

Not yet seen working on a PC.

## 0.5.1 (2026-11-27)

Commit: the one titled "Version 0.5.1" on GitHub.

Fixed
- Rain after updating. 0.5.0 turned the new weather on (rain at full
  strength, with wind) for every settings file from before it. An update
  no longer does, and a file 0.5.0 left exactly that way is put back to
  off once. Weather you changed yourself is kept.
- The viewer no longer counts as "in the background" while it is the
  window in front on the desktop but something else holds the keyboard,
  such as the menu of GShade or ReShade. In the background it limits
  itself to 15 frames a second. The log now says when this happens.

Not yet seen working on a PC. Whether the second fix is the whole cause of
the slow GShade menu is not proven: the log line will tell.

## 0.5.0 (2026-11-26)

Commit: the one titled "Version 0.5.0" on GitHub.

Added
- Everything Aurora Viewer added between 2026-11-09 and 2026-11-26 (759 of
  its changes, merged in). The main ones:
  - The Director: place the camera frame by frame (keyframes on a
    timeline), play the track back, and film it or render it off line, up
    to 4K. A PNG picture sequence needs nothing extra; MP4 and MOV need
    ffmpeg, which the Director offers to download.
  - 360 degree snapshots.
  - World filters: Aurora's own window to keep filters on the world view.
  - Ray tracing (Deluxe level, where the card can), planet curvature,
    saving a parcel's environment, automatic graphics tuning.
  - More interface languages.
- All of Savage Viewer's own changes are kept: the update button, Screen
  shader photos, the Hidden display, Vibrance and Saturation, Light
  strength, the name.

Changed
- "Keep on in the world" and Aurora's new World filters window do the same
  job. While "Keep on in the world" is on with a filter in it, it wins and
  the World filters wait.
- A photo taken from a photo window dragged outside the viewer is the
  viewer's own photo, without the Screen shader.
- The update button now goes through the proxy set in Preferences.
- The languages Aurora added show its About line in English.

Not yet seen working on a PC. This is the largest change so far: 2,048
files. The previous version stays in `versions` if this one misbehaves.

## 0.4.7 (2026-11-25)

Commit: the one titled "Version 0.4.7" on GitHub.

Added
- Two sliders in Preferences > Graphics, under Exposure and glow:
  - Vibrance (-1 to 1, 0 changes nothing): makes dull colours stronger and
    leaves vivid ones mostly alone.
  - Saturation (0 to 2, 1 changes nothing): makes every colour stronger or
    weaker; 0 is black and white.
- Both are on your photos too (any size), are saved in your saved graphics
  profiles, and are not changed by the Potato to Deluxe levels. They add to
  whatever a GShade preset does.

Not yet seen working on a PC.

## 0.4.6 (2026-11-25)

Commit: the one titled "Version 0.4.6" on GitHub.

Changed
- Photo mode, the I key's third press (everything hidden): the poser
  window and the Personal lighting window are now hidden too, open or
  minimized, and so are the poser's joint markers. The pose and the light
  stay as they are. Press I again to bring them back.

Not yet seen working on a PC.

## 0.4.5 (2026-11-23)

Commit: the one titled "Version 0.4.5" on GitHub.

Added
- "Screen shader" for photos: with it on, a photo taken to disk is what the
  screen shows, with the GShade (or ReShade) effects on it. Turn it on in
  photo mode's quick menu (Tab, the "Screen shader" tile) or in the photo
  window under File. Off by default.
- How it differs from a normal photo: it is the size of the viewer's
  window, not 4K or 8K; the interface disappears for about a quarter of a
  second while it is taken; the viewer has to be the window in front. A
  freeze frame and "Save as" stay without the effects.

Not yet seen working on a PC.

## 0.4.4 (2026-11-23)

Commit: the one titled "Version 0.4.4" on GitHub.

Changed
- Nothing you can see. The viewer now writes a line in its log each time
  it has to rebuild its screen output because Windows refused the next
  picture. This is to find the cause of the flicker with a GShade shader
  on in photo mode: GShade's log showed the viewer rebuilding its output
  about 7 times a second during the flicker, and the viewer's log said
  nothing about it.
- First version meant to arrive through the Update button.

## 0.4.3 (2026-11-23)

Commit: the one titled "Version 0.4.3" on GitHub.

Added
- An Update button on the login screen, in the Version box. When a newer
  Savage Viewer is published on the fork's GitHub Releases page, the box
  shows it and the button downloads it, checks the file, replaces
  `savage-viewer.exe` and restarts the viewer. Nothing else in the folder
  is touched (the shader files, your presets and your settings stay as
  they are), and the version you were running is kept in the `versions`
  folder.
- "Check for updates" in the same box now asks the Savage Viewer releases.
- While an update downloads, Log in waits: the viewer restarts when the
  update is done.

Not yet seen working on a PC: the first real update (from 0.4.3 to the
version after it) is the test.

## 0.4.2 (2026-11-23)

Commit: the one titled "Version 0.4.2" on GitHub.

Changed
- Nothing in the viewer itself. This is the first version built and
  published by GitHub (Releases page of the fork), the first step toward
  the Update button.

## 0.4.1 (2026-11-22)

Commit: the one titled "Version 0.4.1" on GitHub.

Removed
- The Discord and Website buttons on the login screen, and the Website
  button in About. They opened Aurora Viewer's Discord and site, not
  Savage Viewer's. The GitHub button stays: it opens your own fork.

## 0.4.0 (2026-11-17)

Commit: the one titled "Version 0.4.0" on GitHub.

Added
- Savage Viewer's own graphics presets are now files, the way Black
  Dragon's are. Every saved graphics profile is one file in the presets
  folder (Preferences > Graphics > Saved graphics profiles > folder button).
  - Save and Save as… write the file. Deleting a profile deletes its file
    (the viewer asks first).
  - Copy a file out of the folder to share a preset or back it up.
  - Put a Savage preset file into the folder and it shows in the list under
    "Preset files in the presets folder". Choosing it adds it to your
    profiles and applies it.
  - Replace a profile's file with a newer copy and the list shows it as
    "Name (file changed)". Choosing that loads the file into the profile.
    A file never replaces a profile on its own.
  - Two names that differ only by capitals ("Night", "night") are the same
    preset, because Windows keeps them as one file.
  - The profiles you already had get their file the first time you open
    Preferences > Graphics.
- A preset holds everything a saved profile holds: all the quality
  settings, shadow resolution and distance, light strength, exposure, tone
  mapping, depth of field, water effects, and your photo filters.

## 0.3.0 (2026-11-17)

Commit: the one titled "Version 0.3.0" on GitHub.

Added
- Black Dragon and Firestorm graphics presets load in Savage Viewer.
  Preferences > Graphics > Saved graphics profiles has a folder button: it
  opens the presets folder. Put preset files (.xml) there and they show in
  the profiles list under "Preset files from other viewers". Choosing one
  applies every setting Savage Viewer has a control for and says how many
  it applied and how many it has no control for yet (hover the line for
  their names). Savage Viewer only reads these files. "Save as…" keeps the
  result as your own profile.
- What a preset sets today: draw distance, object and tree detail, avatar
  limit and complexity, particle count, shadows on/off, projector shadows,
  shadow resolution and distance, ambient occlusion on/off, screen
  reflections, glow on/off, depth of field on/off and its lens values,
  texture filtering, avatar physics.
- Light strength is not taken from a preset yet, on purpose: Black Dragon
  presets pair a high light strength with their own exposure setting, which
  Savage Viewer cannot read yet. Taking one without the other would burn the
  picture out. Set Light strength by hand for now.
- Not set yet (no control in Savage Viewer): glow strength, warmth and
  width, ambient occlusion size and strength, reflection resolution and
  brightness, shadow softness, tone curve and colour grading, vignette,
  godrays, motion blur, lens flare and the other fine settings.

## 0.2.2 (2026-11-17)

Commit: the one titled "Version 0.2.2" on GitHub.

Added
- Photo mode: Shift + E rolls the camera the opposite way from Shift + Q.
  It works even though E alone is the Jump key.

Changed
- Photo mode: the camera pad (gamepad button on the right bar) now stays
  on screen in the Essential display. The Hidden display still hides it.
- Preferences: a setting's description now shows when the pointer rests
  anywhere on its row, including the slider or switch, not only on the label.

## 0.2.1 (2026-11-16)

Commit: the one titled "Version 0.2.1" on GitHub.

Changed
- Shadow resolution: the shadows now follow the slider while you drag it,
  like Exposure, instead of waiting until you let go. To keep the drag
  smooth, the shadow map is rebuilt about 8 times a second while dragging.

## 0.2.0 (2026-11-16)

Commit: the one titled "Version 0.2.0" on GitHub (it sets `savage/VERSION`).

New
- Shadow resolution (1024 to 6144) and Shadow distance (16 to 256 m)
  sliders, under Shadow quality (Preferences > Graphics > Light). They
  fine tune what the quality step sets, and they are saved with graphics
  profiles. Resolution applies when you let the slider go.
- Photo mode: Q rolls the camera left, Shift + Q rolls it right, 0 puts it
  straight. Hold the key to keep rolling.
- Personal lighting: "Load a sky..." and "Edit and save..." buttons. The
  second opens the sky editor on the sky you see, where Save as asks for a
  name, and closes Personal lighting. The buttons are not shown when
  Personal lighting is opened inside photo mode.
- The title bar shows a version number (0.2.0) instead of a build code.
  A build made from later, not yet numbered changes reads 0.2.0+N.g<code>.
- The build keeps a copy of every version, to go back without rebuilding.

Changed
- Photo mode: Q no longer opens the photo settings menu. Tab does.
- Choosing a Shadow quality step or a graphics level resets the two new
  shadow sliders to that step's values.

Removed
- The "Report a bug" buttons (top bar, Help menu, login screen). The
  crash window still has its own report link, which leads nowhere.
- The "Black Dragon look" button. It was not a true match for Black
  Dragon. Light strength stays.
- The check for Aurora's updates, which this viewer must not follow.

Known limits
- E does not roll the camera, because E is Jump. It will if you unbind it.
- Not seen on screen before release: built and reviewed from the code only.

## 0.1.0 (code of 2026-11-13, built 2026-11-15)

Commit: `b700889`. Its title bar reads 0.0.0+1564.gb700889b2: it was built
before versions had numbers.

- Saved graphics profiles also keep your photo filters and the "Keep on
  in the world" switch.
- Photo mode, key I: the third press gives a clean screen (no dark side
  bands, no frame). The "Show the interface" button appears only when the
  pointer is in the bottom right corner.
- Personal lighting: a dome to place the sun and the moon by hand.

## Earlier builds (no version number)

- 2026-11-10: every menu and label says Savage instead of Aurora; the SVG
  icon; the program file is `savage-viewer.exe`; Light strength slider.
- 2026-11-09: the viewer identifies itself to Second Life as "Savage
  Viewer"; "Keep on in the world" for photo filters; the visible name is
  Savage Viewer.

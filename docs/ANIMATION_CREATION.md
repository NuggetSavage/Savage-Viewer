# Create native animations

Open **Build > IK Edit > Animations**, then **Create an animation**. The
creation mode uses the same skeleton, move/rotation tools,
world/local gizmo, Ctrl rotation, symmetry and hand/foot IK handles.
The Animation editor has its own window: the animation's name with the
drafts beside it (the list shows every draft at a fixed place, the open one
ticked), then four pages:

- **Bone**: a clickable skeleton to pick a bone, then the selected bone's
  IK/FK mode, position and rotation, its track's interpolation and priority,
  and the resets. The constraint switch and strength, orientation, contact
  point, limb constraints, world/local gizmo space and symmetry are in its
  folded **Advanced** section.
- **Tracks**: **New keys are smooth**, then every keyed bone with its
  switch, priority and interpolation.
- **Clip**: range, FPS and the playback settings, with **Make loop
  seamless**.
- **Display**: the motion guides (ghost poses, motion trail), then which
  bone groups show their handles.

The Bone page also holds the **In-between** slider. These five aids are
described in [Fluid motion](#fluid-motion).

Playback, scrubbing and key navigation are in the timeline window, which
opens with the editor; once closed, **Timeline** in the editor reopens it.
**Return to IK Edit** goes back to the IK Edit pose and its limb switches
(it is not offered when the editor was opened from Avatar Studio).

## The timeline window

One toolbar sits above the tracks and stays in place while they scroll:

- **Transport**: rewind (Home), previous key, play/pause (Space), next key
  and loop. The loop range (full timeline or last keyframe) shows while
  looping.
- **Tools**: Move or Rotate (R switches between them, and the choice stays
  from joint to joint), **IK** or **FK** for the selected bone (IK moves
  its chain, FK edits the joint alone), **Mirror** for symmetric edits, and the
  hand/foot limb handles.
- **Keying**: **Key** records the selected bone (K); auto-key shows its step
  while it is on.
- **Edit**: undo, redo, copy and paste (the frame's pose, or the picked keys
  when several are picked), add an in-between key, delete the picked keys or
  the selected bone's key (Delete).
- **View**: zoom out, zoom in, fit, then the ghost poses and the motion
  trail on or off. Ctrl+wheel zooms around the frame under the
  pointer, Shift+wheel pans, the plain wheel scrolls the bone list.
- **File**: import an animation, open or save an editor project (Ctrl+S),
  **Save .anim**, **Export .bvh**, **Make loop seamless**, and delete every
  key of the current frame.

The shortcuts belong to the timeline while its window is shown. A shortcut with
nothing to do keeps its usual action in the viewer: Ctrl+Z with nothing to
undo, Ctrl+Y with nothing to redo, Ctrl+V with no copied pose, Delete when the
selected bone has no key on the frame, K with no bone selected, Ctrl+A with no
key shown, Esc with no key picked, Ctrl+S while a file action is under way. With the timeline window closed, every key is the
viewer's again. A press the timeline acts on is not also given to the build
tools, so Delete or Ctrl+Z never changes a selected object at the same time.

The frame ruler shares the lanes' scale: click or drag it to scrub. Left and
Right step one frame, and keep stepping while held. Keys are diamonds on each
bone's lane: drag one to move it, click an empty spot to go to that frame. A
key belongs to the frame it is drawn on, including keys of imported animations
that fall between frames; moving or re-recording such a key snaps it to the
frame. Copy pose takes the keyed bones only, so pasting never keys the bones
you did not touch.

Several keys can be picked at once. A click picks one key, Ctrl (Cmd) + click
adds it or takes it out, Shift + click adds it, and Shift or Ctrl + drag draws
a box over the lanes: it can start on a key, between two rows or under the
last one. Ctrl+A picks every shown key; Esc, a right-click over the lanes or a
click on an empty spot drops them. Picked keys are teal, and the status line
counts them. Dragging one of them moves them all by the same number of frames
(the move stops at frame 0 and grows the range past the end), Delete removes
them all, and with several keys picked Ctrl+C copies the keys themselves and
Ctrl+V pastes them at the playhead with their spacing. Each of these is one
undo step. Moving keys leaves the playhead where it is.

## Work in Avatar Studio

Open **Avatar Studio** from its toolbar button or the Build menu, then choose
**Animate** in the Studio controls. This opens the same native animation
editor over the Studio avatar; the existing orbit, pan, focus and zoom controls
remain available. A left drag turns around the avatar and, up or down, tilts
the view to see it from above or from below (never from under the stage's
floor); **Reset** returns to the default view. Create an animation or resume the current draft in the
Animations tab. Pose with the existing bone handles, then use **Key this bone**,
**Key changes**, **Key full pose**, or auto-key to record the edit. Auto-key
records when you finish moving a bone, then advances the playhead by the chosen
step (0.5 seconds by default) so you can edit the next pose without selecting a
new time first. Adjust the step beside the toggle, or turn auto-key off for
manual key placement. The timeline is a movable, edge-resizable window that
opens at the lower right beside the editor when the workspace allows it and
remembers its position and size. Its track list
scrolls independently when an animation has more bones than fit in the window.
Close it from the title bar and reopen it with **Timeline** in the Studio
controls. The timeline provides scrubbing, playback, loop preview, undo/redo,
copy/paste and key deletion. Choose whether
preview looping covers the full timeline or stops at the last key in an enabled
authored track; the animation's exported loop setting remains on the Clip
page. Bone markers and manipulators hide during playback and return when
you pause, leaving a clean preview without changing the Display visibility
settings.
The local avatar's nameplate is hidden while Animate is active. **Hover Height**
in the Studio toolbar moves only the displayed avatar in 1 cm increments; it
does not change the animation or world position: bone positions, IK targets
and recorded pelvis keys are read without the lift. Its fixed-width toolbar button
and wrapped, padded slider panel stay in place while the value changes.
Zoom and pan there to work on closely spaced keys in a long clip, or choose
**Fit** to see the full range. Use **Save editor project** to preserve an
editable draft; **Save .anim** and **Prepare upload** produce the native clip,
and **Export .bvh** writes it for Blender and the other BVH tools.
When **mPelvis** is selected in the Animation Editor, **Root height** on the
Bone page adjusts
its vertical translation relative to the avatar's rest position. Key the
takeoff, apex and landing at separate times to create a jump; the pelvis
translation carries the avatar's skeleton in preview and in the exported
animation. It does not move the avatar's simulator position. The selected
bone's Avatar Frame values stay stable while paused and refresh on selection,
scrubbing or playback, instead of tracking unrelated live idle motion.
In animation mode, the Bone page exposes rotation and position only because native
Second Life animation files cannot store joint scale. Entering the editor
temporarily switches a scale-mode Poser to rotation and restores the selected
Poser tool when you return to posing.
The Poser settings' **Posing sensitivity** control scales the Poser's move,
rotation and scale gizmos as well as its trackball. Its default of 0.5 keeps
the existing drag response; lower it for smaller changes per drag, and the
choice is saved with the other Poser settings. It is the Poser's setting only:
in the animation editor, in IK Edit and on the virtual bones a handle follows
the pointer one to one. Holding Shift while dragging a handle makes the move
or the turn ten times finer, in the Poser and in the animation editor.

## Record keys

The initial frame records the rest skeleton with your IK Edit goals solved on
it. An animation is built from there: what plays on the avatar is not part of
it, and while creating, the avatar shows the rest skeleton and your keys. Manual
joint edits made in IK Edit stay there; pose them here. Choose a
frame in the timeline, pick a bone, pose the avatar, then record it:

- **Key this bone** records the selected joint. When its IK chain is being
  edited, the affected ancestors are recorded too; symmetry includes the
  edited counterpart.
- **Key changes** records the joints affected by the staged pose edits.
- **Key full pose** records the real skeletal joints in the displayed pose.

Recording is applied after the pose has been evaluated. The temporary pose
correction is removed when its new sampled keys are ready, so influence
weights are baked once. Other unrecorded pose edits remain staged. Seeking
or playing clears these temporary corrections and displays the keyed clip.
Key navigation and deletion are in the timeline window.

A key belongs to the frame the timeline shows it on, even when an imported
`.anim`/`.bvh` file or a change of FPS left it between two frames: deleting,
dragging or recording at that frame acts on it, and a moved or re-recorded
key lands on the frame's exact time, one key per frame. **Copy pose** copies
the authored, enabled tracks only, so pasting a pose never adds an untouched
bone to the exported animation; deleting a frame's keys leaves the hidden
rest-pose baseline of a fresh draft in place.

## Pick a bone

The Bone page's skeleton is drawn from the avatar's own rest skeleton, seen
from the front (its left side on the right, marked R and L). Choose **Body**
for the pelvis, spine, neck, head, arms and legs, **Hands** for the finger
joints of both hands (seen from above, each hand in its own half) or
**Face** for the face joints and eyes. Hover a joint to enlarge it and see
its name, click it to select the bone; the selected bone is teal and a
violet ring marks the bones keyed at the current frame. Picking a bone of a
hidden group shows that group's handles.

Several joints can be edited together: Shift or Ctrl + click on a joint (its
handle or its bone on the avatar, its dot in the skeleton, its row in Tracks)
adds it to the selected joint, or takes it out; a plain click selects one
joint again. The joints added are ringed in teal and get the selected joint's
change on top of their own pose (the same turn in their own frame, the same
offset for a move), and **Key this bone** keys them with it. The Bone page
says how many follow, with **Only this one** to drop them.

In the Avatar Studio timeline, zoom in around the current frame to place or
move closely spaced keys, pan across long clips, and use **Fit** to return to
the full animation range. A vertical playhead line crosses every bone track,
and playback follows it while zoomed in. Hover a key marker to highlight it,
see its frame number, and get a grab cursor; the cursor changes while dragging.

Rotations are native local quaternions. Pelvis translations are relative to
the avatar root. Other joint positions are included when a direct edit
changes them; ordinary rotation keys retain the avatar's joint positions.
The authoring grid is **30 fps**, from frame 0 to 1800 (60 seconds). Native
files contain continuous key times rather than an original frame rate.
Position channels must stay within the native format's -5 to +5 metre range
per axis. An invalid capture reports an error without writing a partial key.

## Set priorities and playback

**Tracks** enables each track and sets its priority independently; the Bone
page sets the selected bone's priority and interpolation too.
`-1` inherits the global animation priority. Disabling a track excludes it
from preview/export while keeping its keys in the draft. Turning off the final
track shows the rest skeleton; exporting still requires an active track with
keys.

Fresh drafts seed the rest skeleton for an isolated preview, but those baseline
tracks are not exported until you key or otherwise edit them. This keeps a
single-joint animation, such as a wave, from locking every untouched joint.
Imported animation tracks remain authored and export as before.

**Clip** contains:

- Start/end frames and the resulting exported duration. Trimming retains
  outside keys in the draft, samples both new boundaries, and rebases the
  exported file to time zero.
- Global priority, loop enable, loop start/end, ease-in and ease-out.
- Native hand pose and expression.

Loop times are seconds relative to the exported start. The creation preview
shows exact keyed frames; the ordinary import preview displays final
playback easing, hand pose and expression. The existing native codec writes
the file and validates the complete result before saving or preparing import.

## Fluid motion

Five aids help a motion flow from key to key. The ghost poses, the motion
trail and their settings are drawn on your screen only and kept with the
viewer's settings: nothing of them is in the animation. The in-between and
the seamless loop write ordinary keys, like the Key button, and a saved
`.anim` or `.bvh` holds nothing else.

### Ghost poses

**Display > Ghost poses** (or the ghost button of the timeline's View group)
draws the skeleton of the frames before and after the playhead over the
avatar, so that the change from pose to pose shows without scrubbing. The
earlier frames are dashed, the later frames solid, each in its own color, and
a ghost is fainter the farther it is in time. **Ghosts each side** sets how
many (1 to 3), **Frames apart** the frames from one ghost to the next (1 to
30). Ghosts stay inside the clip's range, show the bone groups the Display
page shows, and hide with the handles during playback. Off by default.

### Motion trail

**Display > Motion trail** (or the path button of the timeline's View group)
draws the path the selected bone's joint travels around the playhead: a
small dot at each frame, a ringed dot at each frame where the bone has a
key. Dots close together are slow, dots far apart are fast; a corner in the
path is a change of direction to smooth out. **Frames each side** sets the
length (2 to 60). The joints selected with the bone (Shift or Ctrl + click)
get a trail too, and **Hands and feet too** adds both wrists and both
ankles, up to eight trails. Off by default.

### In-between

With a key before and a key after the playhead on the selected bone, the
Bone page's **In-between** slider writes a key at the playhead between the
two: 0 % is the key before, 100 % the key after, 50 % (the default) half
way. The rotation takes the shortest turn, the position the straight line;
the bone's interpolation does not change the result. Moving the slider
writes the key as it goes, in one undo step for the whole drag; **Add
in-between key**, and the same button in the timeline's Edit group, write it
at the share shown. **All keyed bones** does it on every enabled bone that
has keys instead of the selected bone and the joints selected with it: use
it for an arm or a leg moved by its hand or foot handle, whose pose is keyed
on several bones. A bone with keys on one side only is left alone; with no bone that can take
one, the controls are greyed out and say why. Poses moved but not keyed are
dropped, as when a key is deleted.

### Make loop seamless

A loop pops when its last pose differs from its first. **Make loop
seamless** (Clip page, and the timeline's File menu) gives every bone you
keyed, at the loop's end, the pose it has at the loop's start, in one undo
step. The two frames are the Clip page's **Loop start** and **Loop end**;
when the timeline's loop preview stops at the last key, the loop closes on
that key instead. The button's hover text names both frames before you
press. If the end frame already has keys that differ, the viewer asks
before replacing them; otherwise it acts at once. Bones never keyed, and
the loop switch itself, are not changed: turn **Loop** on in Clip for the
animation to repeat in-world. In couple mode it works on the person being
edited: run it once for each.

### New keys are smooth

**Tracks > New keys are smooth** (on by default, kept with the viewer's
settings) starts every bone you key from then on with the **Smooth**
interpolation, which eases in and out of each key, instead of **Linear**.
It only chooses the starting value: a bone that already has keys of yours,
an imported animation and an opened project keep their interpolation, and
each bone can still be changed on the Bone and Tracks pages. Smooth tracks
are exported as described in [Save or import](#save-or-import): sampled up
to 60 times a second, so a long clip with many smooth bones makes a larger
file than the same clip in Linear.

## Reuse an IK pose and keep drafts

Return to IK Edit to adjust its goals. In Animations, choose the destination
**Frame (.anim)** and **Capture current IK pose** to add the IK Edit goals,
solved on the rest skeleton, to the current draft. This bakes the real
skeletal pose.

Creating another animation, or opening a file, retains the previous draft in
the draft selector. Up to sixteen drafts remain available during the viewer
session, including after closing/reopening IK Edit. With all sixteen in use,
Create, Import and Open project are greyed out: a draft is never dropped to
make room for another. Opening a file needs no draft, so Import and Open
project also work before the first animation is created. Save `.anim` files to keep exported clips
before leaving the viewer. Outside trimmed keys and disabled tracks remain
in the session draft; an exported file contains the selected active clip.
Editable `.auroraanim` projects preserve the full timeline and keys, use a
64 MiB file-size limit, and reject an oversized save rather than writing a
project that cannot be reopened. Projects and `.anim` files are written to a
temporary file beside the target and renamed over it, so a failed save leaves
the previous file whole.
Opening `.anim`, `.bvh` or `.auroraanim` files reads at most 64 MiB before
decoding, matching the parser limits.

## Save or import

**Save .anim** opens a native file dialog and writes the validated file.
Stepped tracks use adjacent native time buckets at each change so exported
playback holds the pose and changes at the same point as the editor preview.
Smooth and Bézier tracks are sampled at up to 60 Hz, independently of the
timeline FPS, while authored key times are retained. The exporter reduces its
extra samples only when needed to fit the native per-joint key limit. This
keeps low-FPS timelines from flattening eased motion in the exported animation.
The editor's BVH import rejects files containing joints that are not mapped
to the current avatar rig, avoiding a partial animation; the general BVH
importer keeps its existing behavior. Project files with unknown or duplicate
bone tracks are rejected instead of opening an ambiguous draft.
Zero-duration native pose clips open as one editable timeline frame.
Values a native file may hold but the editor has no control for are brought
into its ranges when the file opens: a base priority of -1 becomes 0, a joint
priority above 6 becomes 6, and hand pose 14 becomes the first hand pose. The
joint constraints of an imported `.anim` are not kept: the editor's export
writes none.
**Export .bvh** writes the same clip as a BVH file on the avatar's rest
skeleton, with the rest pose as its first, reference frame: it opens in Blender
(File > Import > Motion Capture) and imports back here to the same motion. A
BVH file has no place for priorities, loop points, ease, hand pose or
expression: they stay in the `.anim` and the project only.
**Prepare .anim import** opens Aurora's existing animation import inspector
with the same native bytes. Review its preview, destination, name and
permissions, then use the normal upload action. Preparing the inspector does
not start an upload or payment. The pose editor closes for this review and
its drafts stay available through Animations.

Encoding, preview binding, file dialogs and disk writes use background jobs.
Grid upload and playback of the resulting inventory animation are validated
by the human in Second Life.

## Animate a couple

A couple animation (a hug, a dance for two) is two animations in Second Life,
one per avatar, started together by the furniture or the script that places
both people. The **Couple animation** section of the Clip page animates both
in one timeline:

1. Your avatar is Person A. Pick Person B among the residents nearby: **Ask**
   sends them the same request as the Poser's, and once they accept, **Use as
   B** starts couple mode. Only you see the pose. Alone, **Mirror yourself**
   takes a copy of your own avatar as Person B, with what you wear (not your
   HUDs): only you see it, and it goes when couple mode ends. Person B starts
   from their rest pose, with your animation's range, rate and settings, and
   is edited first. The range, rate, loop and ease you set on one person
   carry over to the other.
2. The editor works on one person at a time, with every tool. The timeline
   lists A's lanes, then B's, each under their name: A in violet, B in amber.
   The person set aside keeps showing their keys at the playhead; a click on
   their name or one of their lanes edits them, as does **Edit Person A / B**
   on the Clip page. The other person's joints show as dots in their
   colour: a click on one edits them with that joint picked. Each person has
   their own undo.
3. **Move Person B** on the Clip page places B beside you on screen only:
   forward, left and up in metres from your facing, and a turn. **Face to
   face** stands B half a metre in front of you, facing you; **Reset place**
   puts them back. Their animation does not change; the placement note
   follows where you put them. Avatar Studio's Hover lifts both people; in
   its menu, **Person B** gives B a hover of their own (**You** sets yours).
4. **Save .anim** and **Export .bvh** write both people in the folder you
   choose: `<name> A`, `<name> B` and `<name> placement.txt`, which gives B's
   position and turn from A, for the sit targets. **Prepare .anim import**
   uploads the person being edited.

A request reaches Person B only if they wear the Aurora bridge, stand in
your region, and their posing privacy allows you (Friends by default): the
Clip page says when your own bridge is not ready.

If Person B teleports away or logs off, they stay drawn as they were and can
still be posed until couple mode ends. If they withdraw their consent, couple
mode ends. **End couple mode** returns to Person A alone; B's animation stays
among the drafts.

## Offline validation

`AURORA_DEMO_IK_EDIT=clip` creates head rotation and pelvis position keys at
frames 0, 30 and 60, then displays frame 15 on the Bone page, the head
selected in the picker. `clip-frame` displays frame 45;
`clip-priority` shows the per-bone priorities on Tracks;
`clip-settings` displays loop/ease metadata on Clip; `clip-crop` trims frames 15–45;
`clip-import` prepares the ordinary native import inspector without uploading;
`clip-release` closes at frame 720 (capture 800 to check restoration).

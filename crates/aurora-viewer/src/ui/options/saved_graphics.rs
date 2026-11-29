//! Named graphics controls shared with the FPS hover list: the manager of
//! Graphics › Quality and (Savage Viewer) the profile bar under every
//! Graphics tab, one editor and one set of confirmations for both.

use super::{OptionsResult, OptionsUi};
use crate::graphics_presets::foreign;
use crate::graphics_presets::saved::{self, Saved, valid_name};
use crate::settings::Settings;
use crate::theme::Palette;
use crate::ui::widgets;
use aurora_i18n::tr;
use egui::{RichText, Vec2};

#[derive(Default)]
pub(super) struct Editor {
    name: String,
    focus_name: bool,
    pending: Option<Pending>,
    /// (Savage Viewer) The preset files of the presets folder, read again
    /// every `FOREIGN_RESCAN` while the page shows.
    foreign: Vec<foreign::Entry>,
    foreign_read: Option<std::time::Instant>,
    /// The profiles saved before the folder existed have their file.
    exported: bool,
    /// The profiles whose file holds something else than the profile (a
    /// newer copy put there by hand, or a file a Save could not write):
    /// listed apart, so that loading the file is the user's choice and
    /// never replaces a profile on its own.
    file_differs: Vec<String>,
    /// What the last preset file chosen gave.
    report: Option<Report>,
}

/// How often the presets folder is listed again: a file dropped there shows
/// without closing Preferences.
const FOREIGN_RESCAN: std::time::Duration = std::time::Duration::from_secs(2);

/// The most names the result line's tooltip lists.
const LEFT_OUT_SHOWN: usize = 40;

/// The outcome of choosing a preset file.
struct Report {
    name: String,
    /// The settings applied and the names of those left out; None when the
    /// file was no preset.
    read: Option<(usize, Vec<String>)>,
}

enum Pending {
    Save(Box<Saved>),
    Replace(String, Box<Saved>),
    Delete(String),
}

impl Editor {
    fn request_save_as(&mut self, s: &Settings) {
        self.name.clear();
        self.focus_name = true;
        self.pending = Some(Pending::Save(Box::new(Saved::capture(s))));
    }
}

/// Keep the bin on the same right edge for short, long and translated names.
/// Its hitbox is separate from the profile selection, so deletion never loads it.
fn profile_row(ui: &mut egui::Ui, p: &Palette, name: &str, active: bool) -> egui::InnerResponse<(bool, bool)> {
    ui.push_id(("graphics_profile", name), |ui| {
        ui.horizontal(|ui| {
            let width = (ui.available_width() - 20.0 - ui.spacing().item_spacing.x).max(1.0);
            let load = ui
                .add_sized(
                    Vec2::new(width, 20.0),
                    egui::Button::selectable(active, ()).left_text(name).truncate(),
                )
                .on_hover_text(name)
                .clicked();
            let delete = widgets::icon_button(ui, p, "trash-filled", tr!("common-delete"), true);
            (load, delete)
        })
    })
    .inner
}

pub(super) fn controls(ui: &mut egui::Ui, p: &Palette, s: &mut Settings, st: &mut OptionsUi) -> bool {
    ui.vertical(|ui| {
        let changed = profiles(ui, p, s, st);
        report(ui, &st.saved_graphics);
        changed
    })
    .inner
}

/// (Savage Viewer) What the last preset file chosen gave, under the list:
/// how many settings it set, and on hover the ones this viewer has no
/// control for.
fn report(ui: &mut egui::Ui, editor: &Editor) {
    let Some(report) = &editor.report else {
        return;
    };
    match &report.read {
        Some((taken, left_out)) => {
            let text = tr!(
                "graphics-foreign-loaded",
                name = report.name.clone(),
                taken = *taken,
                left = left_out.len()
            );
            let line = ui.label(RichText::new(text).small());
            if !left_out.is_empty() {
                // a whole settings file leaves hundreds out: the first ones
                let shown = left_out
                    .iter()
                    .take(LEFT_OUT_SHOWN)
                    .map(String::as_str)
                    .collect::<Vec<_>>()
                    .join(", ");
                let more = left_out.len().saturating_sub(LEFT_OUT_SHOWN);
                line.on_hover_text(if more == 0 {
                    tr!("graphics-foreign-left-tip", names = shown)
                } else {
                    tr!("graphics-foreign-left-more-tip", names = shown, more = more)
                });
            }
        }
        None => {
            ui.label(RichText::new(tr!("graphics-foreign-not-preset", name = report.name.clone())).small());
        }
    }
}

fn profiles(ui: &mut egui::Ui, p: &Palette, s: &mut Settings, st: &mut OptionsUi) -> bool {
    let mut changed = false;
    let editor = &mut st.saved_graphics;
    if !editor.exported {
        foreign::export_missing(&s.graphics_saved);
        editor.exported = true;
    }
    if editor.foreign_read.is_none_or(|at| at.elapsed() >= FOREIGN_RESCAN) {
        editor.foreign = foreign::list(&foreign::dir());
        editor.foreign_read = Some(std::time::Instant::now());
        editor.file_differs = editor
            .foreign
            .iter()
            .filter(|e| e.kind == foreign::Kind::Own)
            .filter_map(|e| {
                let (name, profile) = s.graphics_saved.get_key_value(&e.name)?;
                (foreign::read_profile(&e.path)? != *profile).then(|| name.clone())
            })
            .collect();
    }
    let current = saved::choices(s);
    let selected = saved::selected(s).map(str::to_owned);
    let label = current_label(s);
    ui.horizontal(|ui| {
        let actions_width = save_buttons_width(ui);
        // (Savage Viewer) and the presets folder's button, 20 points
        let actions_width = actions_width + 20.0 + ui.spacing().item_spacing.x;
        let list_width = (ui.available_width() - actions_width).clamp(64.0, 260.0);
        let mut demo_list = false;
        // Capture the production popup and name dialog without native pointer
        // automation. These two states are confined to offline demo runs.
        if std::env::var_os("AURORA_DEMO").is_some() && ui.ctx().cumulative_frame_nr_for(egui::ViewportId::ROOT) >= 300 {
            let mode = std::env::var("AURORA_DEMO_OPTIONS").unwrap_or_default();
            let id = egui::Id::unique("graphics_profile_demo_opened");
            if mode == "graphics:profiles-list" {
                demo_list = true;
            } else if mode == "graphics:save-profile" && !ui.ctx().data(|d| d.get_temp::<bool>(id)).unwrap_or(false) {
                editor.request_save_as(s);
                ui.ctx().data_mut(|d| d.insert_temp(id, true));
            }
        }
        let list = egui::ComboBox::from_id_salt("saved_graphics")
            .width(list_width)
            .truncate()
            .selected_text(label)
            .show_ui(ui, |ui| {
                for (name, active) in &current {
                    let (load, delete) = profile_row(ui, p, name, *active).inner;
                    if load {
                        changed |= saved::select(s, name);
                        editor.report = None;
                        ui.close();
                    }
                    if delete {
                        editor.pending = Some(Pending::Delete(name.clone()));
                        ui.close();
                    }
                }
                if current.is_empty() {
                    ui.label(tr!("graphics-saved-empty"));
                }
                // (Savage Viewer) the files of the presets folder that are
                // no profile yet: this viewer's own, copied there by hand,
                // and the other viewers'
                let files: Vec<&foreign::Entry> = editor
                    .foreign
                    .iter()
                    .filter(|e| {
                        // by the name as a Windows folder holds it: "night"
                        // is the file of the profile "Night"
                        let taken = || s.graphics_saved.keys().any(|k| k.to_lowercase() == e.name.to_lowercase());
                        e.kind == foreign::Kind::Other || (valid_name(&e.name) && !taken())
                    })
                    .collect();
                if !files.is_empty() || !editor.file_differs.is_empty() {
                    widgets::divider(ui, p);
                    ui.label(RichText::new(tr!("graphics-foreign-heading")).small());
                }
                // a profile whose file was changed outside the viewer
                let mut reload = None;
                for name in &editor.file_differs {
                    let row = ui
                        .selectable_label(false, tr!("graphics-file-changed", name = name.clone()))
                        .on_hover_text(tr!("graphics-file-changed-tip"));
                    if row.clicked() {
                        reload = Some(name.clone());
                        ui.close();
                    }
                }
                if let Some(name) = reload {
                    editor.report = match foreign::read_profile(&foreign::profile_path(&foreign::dir(), &name)) {
                        Some(profile) => {
                            s.graphics_saved.insert(name.clone(), profile);
                            changed |= saved::select(s, &name);
                            None
                        }
                        None => Some(Report { name, read: None }),
                    };
                    editor.foreign_read = None;
                }
                let mut chosen = None;
                for entry in files {
                    let tip = match entry.kind {
                        foreign::Kind::Own => tr!("graphics-file-row-tip"),
                        foreign::Kind::Other => tr!("graphics-foreign-row-tip"),
                    };
                    if ui.selectable_label(false, entry.name.as_str()).on_hover_text(tip).clicked() {
                        chosen = Some(entry.clone());
                        ui.close();
                    }
                }
                match chosen {
                    Some(entry) if entry.kind == foreign::Kind::Own => {
                        // a file of this viewer becomes a profile
                        editor.report = match foreign::read_profile(&entry.path) {
                            Some(profile) => {
                                s.graphics_saved.insert(entry.name.clone(), profile);
                                changed |= saved::select(s, &entry.name);
                                editor.foreign_read = None;
                                None
                            }
                            None => Some(Report {
                                name: entry.name,
                                read: None,
                            }),
                        };
                    }
                    Some(entry) => {
                        let read = foreign::load(&entry.path).map(|preset| {
                            saved::apply_foreign(s, &preset.mapped);
                            changed = true;
                            (preset.taken.len(), preset.left_out)
                        });
                        editor.report = Some(Report { name: entry.name, read });
                    }
                    None => {}
                }
            });
        if demo_list {
            // Use the response's real popup ID, including ComboBox's salt.
            egui::Popup::open_id(ui.ctx(), egui::Popup::default_response_id(&list.response));
        }
        changed |= save_buttons(ui, s, editor, selected.is_some());
        if widgets::icon_button(ui, p, "folder-filled", tr!("graphics-foreign-folder-tip"), true) {
            foreign::open_dir();
            editor.foreign_read = None;
        }
    });
    changed
}

/// The name shown for the settings: the selected profile's, marked
/// "(modified)" when the settings differ from it, or Custom.
fn current_label(s: &Settings) -> String {
    match saved::selected(s) {
        Some(name) if !s.graphics_saved[name].same_as(s) => tr!("graphics-saved-modified", name = name.to_owned()),
        Some(name) => name.to_owned(),
        None => tr!("ui-options-preset-custom").to_owned(),
    }
}

/// The room Save and Save as… take, their spacing included.
fn save_buttons_width(ui: &egui::Ui) -> f32 {
    [tr!("common-save"), tr!("graphics-saved-save-as")]
        .into_iter()
        .map(|label| {
            ui.painter()
                .layout_no_wrap(
                    label.to_owned(),
                    egui::TextStyle::Button.resolve(ui.style()),
                    ui.visuals().text_color(),
                )
                .size()
                .x
                + ui.spacing().button_padding.x * 2.0
                + ui.spacing().item_spacing.x
        })
        .sum()
}

/// Save (the selected profile, and its file) and Save as… (a name asked
/// in `confirm`).
fn save_buttons(ui: &mut egui::Ui, s: &mut Settings, editor: &mut Editor, selected: bool) -> bool {
    let mut changed = false;
    if ui.add_enabled(selected, egui::Button::new(tr!("common-save"))).clicked() {
        changed |= saved::save_selected(s);
        editor.report = None;
        if let Some((name, profile)) = saved::selected(s).and_then(|name| s.graphics_saved.get_key_value(name)) {
            foreign::save_profile(name, profile);
        }
        editor.foreign_read = None;
    }
    if ui.button(tr!("graphics-saved-save-as")).clicked() {
        editor.request_save_as(s);
    }
    changed
}

/// (Savage Viewer) The profile bar under every Graphics tab: the profile in
/// use, "(modified)" once the settings differ from it, the list to switch to
/// another, Save and Save as…. Deleting, the presets folder and its files
/// stay with the manager of Graphics › Quality.
pub(super) fn bar(ui: &mut egui::Ui, p: &Palette, s: &mut Settings, st: &mut OptionsUi) -> bool {
    let mut changed = false;
    let editor = &mut st.saved_graphics;
    let current = saved::choices(s);
    let selected = saved::selected(s).is_some();
    let label = current_label(s);
    let help = tr!("graphics-profile-bar-help");
    ui.label(RichText::new(tr!("graphics-profile-bar")).color(p.muted))
        .on_hover_text(help);
    let list_width = (ui.available_width() - save_buttons_width(ui)).clamp(64.0, 260.0);
    egui::ComboBox::from_id_salt("saved_graphics_bar")
        .width(list_width)
        .truncate()
        .selected_text(label)
        .show_ui(ui, |ui| {
            for (name, active) in &current {
                let row = ui
                    .add(egui::Button::selectable(*active, name.as_str()).truncate())
                    .on_hover_text(name);
                if row.clicked() {
                    changed |= saved::select(s, name);
                    editor.report = None;
                    ui.close();
                }
            }
            if current.is_empty() {
                ui.label(tr!("graphics-saved-empty"));
            }
        })
        .response
        .on_hover_text(help);
    changed |= save_buttons(ui, s, editor, selected);
    changed
}

pub(super) fn confirm(ctx: &egui::Context, p: &Palette, s: &mut Settings, st: &mut OptionsUi, r: &mut OptionsResult, open: bool) {
    let editor = &mut st.saved_graphics;
    if !open {
        editor.pending = None;
    }
    let Some(pending) = &editor.pending else {
        return;
    };
    let (name, title, action) = match pending {
        Pending::Save(_) => ("", tr!("graphics-saved-save"), tr!("common-save")),
        Pending::Replace(name, _) => (name.as_str(), tr!("graphics-saved-replace"), tr!("common-save")),
        Pending::Delete(name) => (name.as_str(), tr!("graphics-saved-delete"), tr!("common-delete")),
    };
    let saving = matches!(pending, Pending::Save(_));
    let deleting = matches!(pending, Pending::Delete(_));
    let mut confirmed = false;
    let mut cancelled = false;
    let modal = widgets::Modal::new(egui::Id::unique("graphics_saved_confirm")).show(ctx, |ui| {
        ui.set_width(340.0);
        ui.label(RichText::new(title).strong());
        if saving {
            let input = ui.add(
                egui::TextEdit::singleline(&mut editor.name)
                    .id(egui::Id::unique("graphics_saved_name"))
                    .hint_text(tr!("graphics-saved-name"))
                    .char_limit(64)
                    .desired_width(ui.available_width()),
            );
            if editor.focus_name {
                input.request_focus();
                editor.focus_name = false;
            }
            if input.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                confirmed = valid_name(&editor.name);
                if !confirmed {
                    input.request_focus();
                }
            }
        } else {
            ui.label(name);
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let clicked = if deleting {
                widgets::action_button(ui, p, "trash-filled", action, widgets::ActionKind::Danger, Vec2::new(100.0, 26.0)).clicked()
            } else {
                ui.add_enabled_ui(!saving || valid_name(&editor.name), |ui| {
                    widgets::primary_button_sized(ui, p, action, Vec2::new(100.0, 26.0)).clicked()
                })
                .inner
            };
            confirmed |= clicked;
            cancelled = ui.button(tr!("common-cancel")).clicked();
        });
    });
    if confirmed {
        match editor.pending.take() {
            Some(Pending::Save(values)) => {
                let name = editor.name.trim().to_owned();
                // (Savage Viewer) a name that differs by its case only is
                // the same file in a Windows folder: the same profile
                let existing = s.graphics_saved.keys().find(|k| k.to_lowercase() == name.to_lowercase()).cloned();
                if let Some(existing) = existing {
                    editor.pending = Some(Pending::Replace(existing, values));
                    return;
                }
                foreign::save_profile(&name, &values);
                s.graphics_saved.insert(name.clone(), *values);
                s.graphics_saved_active = Some(name);
            }
            Some(Pending::Replace(name, values)) => {
                foreign::save_profile(&name, &values);
                s.graphics_saved.insert(name.clone(), *values);
                s.graphics_saved_active = Some(name);
            }
            Some(Pending::Delete(name)) => {
                foreign::remove_profile(&name);
                s.graphics_saved.remove(&name);
                if s.graphics_saved_active.as_ref() == Some(&name) {
                    s.graphics_saved_active = None;
                }
                editor.name.clear();
            }
            None => return,
        }
        editor.foreign_read = None;
        r.changed = true;
    } else if cancelled || modal.should_close() {
        editor.pending = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::widgets::elide_tests::{Frames, Text};

    fn click(pos: egui::Pos2, down: bool) -> egui::Event {
        egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: down,
            modifiers: Default::default(),
        }
    }

    fn frame(frames: &mut Frames, s: &mut Settings, st: &mut OptionsUi, events: Vec<egui::Event>) -> Vec<Text> {
        let p = crate::theme::Theme::default().palette();
        frames.run(events, |ui| {
            controls(ui, &p, s, st);
            confirm(ui.ctx(), &p, s, st, &mut OptionsResult::default(), true);
        })
    }

    fn button(frames: &mut Frames, s: &mut Settings, st: &mut OptionsUi, label: &str) {
        let mut texts = Vec::new();
        for _ in 0..3 {
            texts = frame(frames, s, st, vec![]);
        }
        // The confirmation comes after the editor and may repeat Save/Delete.
        let pos = texts.iter().rfind(|t| t.source == label).expect("button is painted").rect.center();
        frame(frames, s, st, vec![egui::Event::PointerMoved(pos)]);
        frame(frames, s, st, vec![click(pos, true)]);
        frame(frames, s, st, vec![click(pos, false)]);
    }

    #[test]
    fn graphics_saved_save_updates_the_selection_while_save_as_requests_a_name_and_confirms_duplicates() {
        let mut frames = Frames::new();
        let mut s = Settings::default();
        let mut st = OptionsUi::default();
        frame(&mut frames, &mut s, &mut st, vec![]);
        let input = egui::Id::unique("graphics_saved_name");
        assert!(frames.ctx.read_response(input).is_none(), "no permanent name field");
        button(&mut frames, &mut s, &mut st, tr!("graphics-saved-save-as"));
        assert!(matches!(st.saved_graphics.pending, Some(Pending::Save(_))));
        assert!(frames.ctx.memory(|m| m.has_focus(input)), "the dialog is ready for typing");
        assert!(s.graphics_saved.is_empty());
        button(&mut frames, &mut s, &mut st, tr!("common-cancel"));
        assert!(s.graphics_saved.is_empty(), "cancelling the name prompt saves nothing");
        button(&mut frames, &mut s, &mut st, tr!("graphics-saved-save-as"));
        frame(&mut frames, &mut s, &mut st, vec![egui::Event::Text("Night".into())]);
        frame(
            &mut frames,
            &mut s,
            &mut st,
            vec![egui::Event::Key {
                key: egui::Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Default::default(),
            }],
        );
        frame(
            &mut frames,
            &mut s,
            &mut st,
            vec![egui::Event::Key {
                key: egui::Key::Enter,
                physical_key: None,
                pressed: false,
                repeat: false,
                modifiers: Default::default(),
            }],
        );
        assert_eq!(s.graphics_saved.len(), 1);
        assert_eq!(saved::selected(&s), Some("Night"));
        s.draw_distance = 192.0;
        let texts = frame(&mut frames, &mut s, &mut st, vec![]);
        assert!(
            texts.iter().any(|t| t.source == tr!("graphics-saved-modified", name = "Night")),
            "the selected name is marked modified"
        );
        button(&mut frames, &mut s, &mut st, tr!("common-save"));
        assert!(
            st.saved_graphics.pending.is_none(),
            "Save updates the selected profile without a name prompt"
        );
        assert_eq!(s.graphics_saved["Night"].quality.draw_distance, 192.0);
        let original = s.graphics_saved["Night"].clone();
        s.draw_distance = 224.0;
        button(&mut frames, &mut s, &mut st, tr!("graphics-saved-save-as"));
        assert!(st.saved_graphics.name.is_empty(), "Save as asks for a new name");
        frame(&mut frames, &mut s, &mut st, vec![egui::Event::Text("Night".into())]);
        button(&mut frames, &mut s, &mut st, tr!("common-save"));
        assert!(matches!(st.saved_graphics.pending, Some(Pending::Replace(_, _))));
        assert_eq!(s.graphics_saved["Night"], original);
        button(&mut frames, &mut s, &mut st, tr!("common-cancel"));
        assert_eq!(s.graphics_saved["Night"], original);
        button(&mut frames, &mut s, &mut st, tr!("graphics-saved-save-as"));
        frame(&mut frames, &mut s, &mut st, vec![egui::Event::Text("Night".into())]);
        button(&mut frames, &mut s, &mut st, tr!("common-save"));
        button(&mut frames, &mut s, &mut st, tr!("common-save"));
        assert_eq!(s.graphics_saved["Night"].quality.draw_distance, 224.0);
    }

    #[test]
    fn graphics_saved_bins_share_the_right_edge_and_do_not_select_their_rows() {
        let mut frames = Frames::new();
        let p = crate::theme::Theme::default().palette();
        let names = ["Day".to_owned(), "W".repeat(64)];
        let mut rects = [egui::Rect::NOTHING; 2];
        let mut actions = [(false, false); 2];
        let mut body = |ui: &mut egui::Ui| {
            ui.set_width(320.0);
            for (i, name) in names.iter().enumerate() {
                let row = profile_row(ui, &p, name, false);
                rects[i] = row.response.rect;
                actions[i] = row.inner;
            }
        };
        frames.run(vec![], &mut body);
        frames.run(vec![], &mut body);
        assert_eq!(rects[0].right(), rects[1].right(), "long names cannot push the bin out");
        let pos = egui::pos2(rects[1].right() - 10.0, rects[1].center().y);
        let mut body = |ui: &mut egui::Ui| {
            ui.set_width(320.0);
            for (i, name) in names.iter().enumerate() {
                actions[i] = profile_row(ui, &p, name, false).inner;
            }
        };
        frames.run(vec![egui::Event::PointerMoved(pos)], &mut body);
        frames.run(vec![click(pos, true)], &mut body);
        frames.run(vec![click(pos, false)], &mut body);
        assert_eq!(actions, [(false, false), (false, true)], "the bin click never selects a profile");
    }

    fn bin(frames: &mut Frames, s: &mut Settings, st: &mut OptionsUi, name: &str) {
        let texts = frame(frames, s, st, vec![]);
        let popup = frames
            .ctx
            .memory(|m| {
                m.areas()
                    .visible_layer_ids()
                    .into_iter()
                    .find_map(|layer| (layer.order == egui::Order::Foreground).then(|| m.area_rect(layer.id)).flatten())
            })
            .expect("open profile list");
        let y = texts
            .iter()
            .find(|t| t.source == name && popup.contains(t.rect.center()))
            .expect("profile in the dropdown, not its selected label")
            .rect
            .center()
            .y;
        let pos = egui::pos2(popup.right() - 14.0, y);
        frame(frames, s, st, vec![egui::Event::PointerMoved(pos)]);
        frame(frames, s, st, vec![click(pos, true)]);
        frame(frames, s, st, vec![click(pos, false)]);
    }

    #[test]
    fn graphics_saved_dropdown_loads_rows_and_confirms_the_clicked_profiles_deletion() {
        let mut frames = Frames::new();
        let mut s = Settings::default();
        let day = Saved::capture(&s);
        let mut night = day.clone();
        night.quality.draw_distance = 224.0;
        s.graphics_saved.insert("Day".into(), day);
        s.graphics_saved.insert("Night".into(), night.clone());
        let mut st = OptionsUi::default();
        button(&mut frames, &mut s, &mut st, tr!("ui-options-preset-custom"));
        button(&mut frames, &mut s, &mut st, "Night");
        assert_eq!(Saved::capture(&s), night, "selecting a row still loads it");
        button(&mut frames, &mut s, &mut st, "Night");
        bin(&mut frames, &mut s, &mut st, "Day");
        assert!(matches!(&st.saved_graphics.pending, Some(Pending::Delete(name)) if name == "Day"));
        assert_eq!(Saved::capture(&s), night, "deleting another row never loads it");
        assert_eq!(s.graphics_saved.len(), 2);
        button(&mut frames, &mut s, &mut st, tr!("common-cancel"));
        assert_eq!(s.graphics_saved.len(), 2);
        button(&mut frames, &mut s, &mut st, "Night");
        bin(&mut frames, &mut s, &mut st, "Day");
        button(&mut frames, &mut s, &mut st, tr!("common-delete"));
        assert!(!s.graphics_saved.contains_key("Day"));
        assert!(s.graphics_saved.contains_key("Night"));
        assert_eq!(Saved::capture(&s), night);
        assert_eq!(saved::selected(&s), Some("Night"), "deleting another profile keeps the selection");
        button(&mut frames, &mut s, &mut st, "Night");
        bin(&mut frames, &mut s, &mut st, "Night");
        button(&mut frames, &mut s, &mut st, tr!("common-delete"));
        assert!(saved::selected(&s).is_none(), "deleting the selected profile clears its identity");
    }

    /// (Savage Viewer) The bar under the Graphics tabs names the profile in
    /// use, marks it modified once a setting moves, and Save keeps the
    /// change in it, as the manager's Save does.
    #[test]
    fn the_profile_bar_names_the_profile_and_saves_it() {
        let p = crate::theme::Theme::default().palette();
        let run = |frames: &mut Frames, s: &mut Settings, st: &mut OptionsUi, events: Vec<egui::Event>| {
            frames.run(events, |ui| {
                ui.set_width(700.0);
                ui.horizontal(|ui| {
                    bar(ui, &p, s, st);
                });
                confirm(ui.ctx(), &p, s, st, &mut OptionsResult::default(), true);
            })
        };
        let mut frames = Frames::new();
        let mut s = Settings::default();
        let mut st = OptionsUi::default();
        s.graphics_saved.insert("Night".into(), Saved::capture(&s));
        assert!(saved::select(&mut s, "Night"));
        let mut texts = Vec::new();
        for _ in 0..3 {
            texts = run(&mut frames, &mut s, &mut st, vec![]);
        }
        assert!(texts.iter().any(|t| t.source == "Night"), "the profile in use");
        s.draw_distance = 200.0;
        for _ in 0..2 {
            texts = run(&mut frames, &mut s, &mut st, vec![]);
        }
        assert!(
            texts.iter().any(|t| t.source == tr!("graphics-saved-modified", name = "Night")),
            "marked modified"
        );
        let save = texts.iter().find(|t| t.source == tr!("common-save")).expect("Save").rect.center();
        run(&mut frames, &mut s, &mut st, vec![egui::Event::PointerMoved(save)]);
        run(&mut frames, &mut s, &mut st, vec![click(save, true)]);
        run(&mut frames, &mut s, &mut st, vec![click(save, false)]);
        assert_eq!(s.graphics_saved["Night"].quality.draw_distance, 200.0);
        assert_eq!(saved::selected(&s), Some("Night"));
    }
}

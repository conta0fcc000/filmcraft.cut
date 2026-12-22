//! The fixed, minimal layout (`Simple` workspace): a slim header and a
//! tool strip above the docked panels, in place of the Premiere-style
//! header and workspace switcher.
//!
//! Nothing here edits the project: the header switches mode and
//! appearance, the strip imports through `file.import` and brings a
//! panel to the front of its dock group with `show_panel`, and the
//! panels below keep drawing through the same dock area as every
//! other workspace. Switching to another workspace restores its
//! header and layout; switching back restores this one.

use std::cell::RefCell;

use craft::menu::MenuBarUi;
use craft::ui::contract::BodyCx;
use craft::ui::shell::{Title, TitleBar, TitleCentre};
use egui::{Color32, RichText, vec2};

use crate::FilmcraftApp;
use crate::dock::{self, PanelKind};
use crate::state::Mode;

/// The teal of the Export button and the selected strip category.
const CUT_TEAL: Color32 = Color32::from_rgb(0, 191, 191);
/// The fill of a selected tool-strip category.
const CUT_TEAL_DARK: Color32 = Color32::from_rgb(0, 84, 84);

/// Whether the app is showing the fixed minimal layout.
pub fn is_simple(app: &FilmcraftApp) -> bool {
    dock::is_cut_workspace(&app.ui.workspace)
}

/// The header of the Simple layout: wordmark and menu on the left, the
/// project name centred, appearance, Share and a teal Export on the
/// right. The window's caption buttons are the title bar's.
pub fn header(app: &mut FilmcraftApp, ui: &mut egui::Ui, _cx: &mut BodyCx<'_>) {
    let title = Title::new(app.document_title());
    let project_open = app.project_open();
    let home = app.ui.mode == Mode::Home;
    let show_menu_bar = app.ui.show_menu_bar;
    let app = RefCell::new(app);
    let bar = TitleBar::new().title_when_native().title_centre(TitleCentre::Gap).popups_below().show_titled(
        ui,
        title,
        |ui, _| {
            let mut guard = app.borrow_mut();
            let app: &mut FilmcraftApp = &mut guard;
            ui.label(RichText::new("FilmCraft").strong().size(16.0).color(CUT_TEAL));
            if ui.button(tl!("Menu")).clicked() {
                app.ui.show_menu_bar = !show_menu_bar;
            }
            if show_menu_bar {
                MenuBarUi::new(&app.menu_bar).show(ui);
            }
            if !home && ui.button(tl!("Home")).clicked() {
                app.ui.mode = Mode::Home;
            }
        },
        |ui, _| {
            let mut guard = app.borrow_mut();
            let app: &mut FilmcraftApp = &mut guard;
            let ctx = ui.ctx().clone();
            let appearance = match app.theme.shown().mode {
                Some(craft::theme::ModeChoice::Light) => tl!("Light"),
                Some(craft::theme::ModeChoice::System) => tl!("Sync with system"),
                _ => tl!("Dark"),
            };
            if ui.button(appearance).clicked() {
                crate::panels::settings::cycle_appearance(app, &ctx);
            }
            if ui.button(tl!("Share")).clicked() {
                // Sharing goes through Export; say so instead of pretending.
                app.ui.status = tl!("Use Export to share your project.").into();
            }
            let export = egui::Button::new(RichText::new(tl!("Export")).color(Color32::WHITE))
                .fill(CUT_TEAL)
                .min_size(vec2(96.0, 28.0));
            if ui.add(export).clicked() && project_open {
                app.set_mode(Mode::Export);
            }
        },
    );
    if bar.close_requested {
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
    }
}

/// One tool-strip category: its label and the panel it brings forward.
/// Transitions and Filters live in the Effects panel and Captions in
/// the Text panel, so those categories open those panels.
const CATEGORIES: [(&str, PanelKind); 9] = [
    ("Media", PanelKind::Project),
    ("Audio", PanelKind::AudioTrackMixer),
    ("Text", PanelKind::Text),
    ("Stickers", PanelKind::EssentialGraphics),
    ("Effects", PanelKind::Effects),
    ("Transitions", PanelKind::Effects),
    ("Captions", PanelKind::Text),
    ("Filters", PanelKind::Effects),
    ("Adjust", PanelKind::Properties),
];

/// The translated label of a tool-strip category (`tl!` takes literals).
fn category_label(label: &str) -> &str {
    match label {
        "Media" => tl!("Media"),
        "Audio" => tl!("Audio"),
        "Text" => tl!("Text"),
        "Stickers" => tl!("Stickers"),
        "Effects" => tl!("Effects"),
        "Transitions" => tl!("Transitions"),
        "Captions" => tl!("Captions"),
        "Filters" => tl!("Filters"),
        "Adjust" => tl!("Adjust"),
        _ => label,
    }
}

/// The tool strip above the dock area in the Simple layout: Import
/// (the `file.import` picker) and one button per category, the
/// category of the focused panel lit. Drawn only in Edit mode.
pub fn tool_strip(app: &mut FilmcraftApp, ui: &mut egui::Ui, rect: egui::Rect) {
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).id_salt("filmcraft-cut-strip"));
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    let focused = app.ui.focused;
    child.horizontal(|ui| {
        ui.add_space(8.0);
        if ui.button(tl!("Import")).clicked() {
            let ctx = ui.ctx().clone();
            let _ = crate::menus::invoke(app, &ctx, "file.import", serde_json::json!({}));
        }
        ui.separator();
        for (label, panel) in CATEGORIES {
            let selected = focused == panel;
            let button = egui::Button::new(RichText::new(category_label(label)).color(if selected { Color32::WHITE } else { Color32::LIGHT_GRAY }))
                .min_size(vec2(72.0, 32.0));
            let button = if selected { button.fill(CUT_TEAL_DARK) } else { button };
            if ui.add(button).clicked() {
                app.show_panel(panel);
            }
        }
    });
}

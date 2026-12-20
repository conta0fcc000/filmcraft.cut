//! CapCut-inspired category navigation embedded in the left creator-library panel group.
//! Each category still selects FilmCraft's existing native panel; no editing engine is duplicated.

use craft::behavior::IconId;
use craft::theme::{ControlSize, TypeRole, Variant};
use craft::ui::buttons::{ActiveLook, Arrangement, Button, ToggleButton};
use craft::ui::contract::{Bind, Props as _, Show as _};
use craft::ui::primitives::IconSpec;

use crate::FilmcraftApp;
use crate::dock::PanelKind;
use crate::state::{CreatorCategory, Mode};

use egui::{Rect, UiBuilder, pos2, vec2};

const CREATOR_CATEGORY_BAR_HEIGHT: f32 = 58.0;

impl CreatorCategory {
    fn label(self) -> String {
        match self {
            Self::Media => tl!("Media").to_string(),
            Self::Audio => tl!("Audio").to_string(),
            Self::Text => tl!("Text").to_string(),
            Self::Stickers => tl!("Stickers").to_string(),
            Self::Effects => tl!("Effects").to_string(),
            Self::Transitions => tl!("Transitions").to_string(),
            Self::Captions => tl!("Captions").to_string(),
            Self::Filters => tl!("Filters").to_string(),
            Self::Adjustments => tl!("Adjustments").to_string(),
            Self::Templates => tl!("Templates").to_string(),
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Self::Media => "image",
            Self::Audio => "music",
            Self::Text => "text--font",
            Self::Stickers => "stamp",
            Self::Effects => "magic-wand",
            Self::Transitions => "arrows--horizontal",
            Self::Captions => "closed-caption",
            Self::Filters => "filter",
            Self::Adjustments => "settings--adjust",
            Self::Templates => "template",
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::Media => "media",
            Self::Audio => "audio",
            Self::Text => "text",
            Self::Stickers => "stickers",
            Self::Effects => "effects",
            Self::Transitions => "transitions",
            Self::Captions => "captions",
            Self::Filters => "filters",
            Self::Adjustments => "adjustments",
            Self::Templates => "templates",
        }
    }

    fn panel(self) -> PanelKind {
        match self {
            Self::Media => PanelKind::Project,
            Self::Audio => PanelKind::MediaBrowser,
            Self::Text => PanelKind::EssentialGraphics,
            Self::Captions => PanelKind::Text,
            Self::Stickers | Self::Templates => PanelKind::EssentialGraphics,
            Self::Effects | Self::Transitions | Self::Filters => PanelKind::Effects,
            Self::Adjustments => PanelKind::LumetriColor,
        }
    }

    const ALL: [Self; 10] = [
        Self::Media,
        Self::Audio,
        Self::Text,
        Self::Stickers,
        Self::Effects,
        Self::Transitions,
        Self::Captions,
        Self::Filters,
        Self::Adjustments,
        Self::Templates,
    ];
}

pub(crate) fn is_library_panel(app: &FilmcraftApp, panel: PanelKind) -> bool {
    app.ui.mode == Mode::Edit
        && app.ui.workspace == "Editing"
        && matches!(
            panel,
            PanelKind::Project
                | PanelKind::MediaBrowser
                | PanelKind::Libraries
                | PanelKind::EssentialSound
                | PanelKind::AudioTrackMixer
                | PanelKind::AudioClipMixer
                | PanelKind::Text
                | PanelKind::Script
                | PanelKind::TextToSpeech
                | PanelKind::EssentialGraphics
                | PanelKind::Effects
                | PanelKind::Markers
                | PanelKind::History
                | PanelKind::LumetriColor
                | PanelKind::LumetriScopes
        )
}

fn category_for_panel(app: &FilmcraftApp, panel: PanelKind) -> Option<CreatorCategory> {
    use CreatorCategory::*;

    match panel {
        PanelKind::Project | PanelKind::Libraries | PanelKind::Markers | PanelKind::History => Some(Media),
        PanelKind::MediaBrowser => Some(if app.ui.creator_category == Audio { Audio } else { Media }),
        PanelKind::EssentialSound | PanelKind::AudioTrackMixer | PanelKind::AudioClipMixer => Some(Audio),
        PanelKind::EssentialGraphics => match app.ui.gfx_templates.category.as_str() {
            "Titles" => Some(Text),
            "Stickers" => Some(Stickers),
            _ => Some(Templates),
        },
        PanelKind::Effects => {
            let filters = app.ui.lumetri_grid_folder.is_some()
                || app.ui.expanded_fx.iter().any(|folder| folder == filmcraft_project::vtransition::COLOR_PRESETS_FOLDER_KEY);
            if filters {
                Some(Filters)
            } else if app.ui.expanded_fx.iter().any(|folder| folder.starts_with("Video Transitions")) {
                Some(Transitions)
            } else {
                Some(Effects)
            }
        }
        PanelKind::Text | PanelKind::Script | PanelKind::TextToSpeech => Some(Captions),
        PanelKind::LumetriColor | PanelKind::LumetriScopes => Some(Adjustments),
        _ => None,
    }
}

fn set_media_file_types(app: &mut FilmcraftApp, ctx: &egui::Context, file_types: &str) {
    if app.session.prefs.media_browser.file_types != file_types
        && let Err(error) = crate::menus::invoke(app, ctx, "mediaBrowser.settings", serde_json::json!({"fileTypes": file_types}))
    {
        app.ui.status = error;
    }
}

fn choose_category(app: &mut FilmcraftApp, ctx: &egui::Context, category: CreatorCategory) {
    use CreatorCategory::*;

    if app.ui.creator_category != category {
        app.ui.gfx_templates.selected = None;
    }
    app.ui.creator_category = category;
    match category {
        Media => {
            set_media_file_types(app, ctx, "all");
            app.ui.lumetri_grid_folder = None;
        }
        Audio => {
            set_media_file_types(app, ctx, "audio");
            app.ui.essential_sound_tab = "Browse".into();
            app.ui.lumetri_grid_folder = None;
        }
        Text => {
            app.ui.gfx_templates.tab = "browse".into();
            app.ui.gfx_templates.category = "Titles".into();
            app.ui.lumetri_grid_folder = None;
        }
        Stickers => {
            app.ui.gfx_templates.tab = "browse".into();
            app.ui.gfx_templates.category = "Stickers".into();
            app.ui.lumetri_grid_folder = None;
        }
        Effects => {
            app.ui.effects_search.clear();
            app.ui.expanded_fx = vec!["Video Effects".into()];
            app.ui.lumetri_grid_folder = None;
        }
        Transitions => {
            app.ui.effects_search.clear();
            app.ui.expanded_fx = vec!["Video Transitions".into(), "Video Transitions/Dissolve".into()];
            app.ui.lumetri_grid_folder = None;
        }
        Captions => {
            app.ui.text_tab = "Captions".into();
            app.ui.lumetri_grid_folder = None;
        }
        Filters => {
            app.ui.effects_search.clear();
            let folder = filmcraft_project::vtransition::COLOR_PRESETS_FOLDER_KEY;
            let first = filmcraft_render::lumetri_presets::FOLDERS[0];
            app.ui.expanded_fx = vec![folder.into(), format!("{folder}/{first}")];
            app.ui.lumetri_grid_folder = Some(first.into());
        }
        Adjustments => {
            app.ui.lumetri_grid_folder = None;
        }
        Templates => {
            app.ui.gfx_templates.tab = "browse".into();
            app.ui.gfx_templates.category.clear();
            app.ui.lumetri_grid_folder = None;
        }
    }
    app.show_panel(category.panel());
}

/// Draws the creator-category buttons in their own full-height row above the library content.
pub(crate) fn show_category_bar(app: &mut FilmcraftApp, ui: &mut egui::Ui, panel: PanelKind) {
    if let Some(category) = category_for_panel(app, panel) {
        app.ui.creator_category = category;
    }

    let active = app.ui.creator_category;
    let mut chosen = None;
    // This navigation row lives in the panel body, not the dock's compact title strip.
    // Its dedicated height keeps both the icon and its caption fully visible at every scale.
    ui.set_min_height(CREATOR_CATEGORY_BAR_HEIGHT);
    egui::ScrollArea::horizontal()
        .id_salt("creator-library-category-scroll")
        .auto_shrink([false, false])
        .max_height(CREATOR_CATEGORY_BAR_HEIGHT)
        .show(
        ui,
        |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 1.0;
                for category in CreatorCategory::ALL {
                    let button = ToggleButton::new(category.label(), Bind::given(active == category))
                        .size(ControlSize::Sm)
                        .icon(IconSpec::svg(IconId::new(category.icon())))
                        .arrangement(Arrangement::Stacked)
                        .role(TypeRole::Caption)
                        .variant(Variant::GHOST)
                        .active_look(ActiveLook::Ink)
                        .automation_key(format!("creator.category.{}", category.key()));
                    if button.show(ui).edit.response.clicked() {
                        chosen = Some(category);
                    }
                }
            });
        },
    );

    if let Some(category) = chosen {
        let ctx = ui.ctx().clone();
        choose_category(app, &ctx, category);
    }
}

/// Draw the functional body of the selected native creator panel. The category row occupies a
/// dedicated strip at the top, and the native panel content starts below it.
pub(crate) fn show(app: &mut FilmcraftApp, ui: &mut egui::Ui, panel: PanelKind, rect: Rect) {
    if let Some(category) = category_for_panel(app, panel) {
        app.ui.creator_category = category;
    }

    let body_rect = rect;
    let category_height = CREATOR_CATEGORY_BAR_HEIGHT.min(body_rect.height().max(0.0));
    let category_rect = Rect::from_min_size(body_rect.min, vec2(body_rect.width(), category_height));
    let mut category_ui = ui.new_child(UiBuilder::new().max_rect(category_rect).id_salt(("creator-category-bar", panel.id())));
    category_ui.set_clip_rect(category_rect.intersect(ui.clip_rect()));
    show_category_bar(app, &mut category_ui, panel);

    // Reserve the category row before laying out the actual panel, including its Media and
    // Audio side rails. Nothing in the panel body may paint over the icons or captions.
    let panel_body_rect = Rect::from_min_max(pos2(body_rect.min.x, category_rect.max.y), body_rect.max);
    let content_rect = match app.ui.creator_category {
        CreatorCategory::Media => {
            let rail_width = (panel_body_rect.width() * 0.24).clamp(120.0, 148.0).min(panel_body_rect.width() * 0.35);
            let rail_rect = Rect::from_min_size(panel_body_rect.min, vec2(rail_width, panel_body_rect.height()));
            draw_project_rail(app, ui, panel, rail_rect);
            Rect::from_min_max(pos2(rail_rect.right(), panel_body_rect.top()), panel_body_rect.max)
        }
        CreatorCategory::Audio => {
            let rail_width = (panel_body_rect.width() * 0.24).clamp(120.0, 148.0).min(panel_body_rect.width() * 0.35);
            let rail_rect = Rect::from_min_size(panel_body_rect.min, vec2(rail_width, panel_body_rect.height()));
            draw_audio_rail(app, ui, panel, rail_rect);
            Rect::from_min_max(pos2(rail_rect.right(), panel_body_rect.top()), panel_body_rect.max)
        }
        // Text, Effects, Transitions, Filters and Adjustments already have category-native tabs,
        // folders or browser controls, so they use the full panel area below the category row.
        _ => panel_body_rect,
    };

    let mut content = ui.new_child(UiBuilder::new().max_rect(content_rect).id_salt(("creator-library-content", panel.id())));
    content.set_clip_rect(content_rect.intersect(ui.clip_rect()));
    super::show_native(app, &mut content, panel, content_rect);
}

/// The Media side rail mirrors the functional part of CapCut's project navigation. Commands that
/// FilmCraft does not implement yet (online AI creation, cloud spaces or subproject modes) are omitted.
fn draw_project_rail(app: &mut FilmcraftApp, ui: &mut egui::Ui, panel: PanelKind, rect: Rect) {
    let ctx = ui.ctx().clone();
    let mut rail = ui.new_child(UiBuilder::new().max_rect(rect).id_salt("creator-project-side-rail"));
    rail.set_clip_rect(rect.intersect(ui.clip_rect()));
    rail.painter().rect_filled(rect, egui::CornerRadius::ZERO, ui.visuals().extreme_bg_color);
    rail.painter().line_segment([rect.right_top(), rect.right_bottom()], ui.visuals().widgets.noninteractive.bg_stroke);

    rail.vertical(|ui| {
        ui.add_space(8.0);
        let import = Button::new(tl!("Import").to_string()).automation_key("creator.import").show(ui);
        if import.clicks > 0
            && let Err(error) = crate::menus::invoke(app, &ctx, "file.import", serde_json::json!({}))
        {
            app.ui.status = error;
        }

        ui.add_space(8.0);
        ui.label(egui::RichText::new(tl!("Project").to_string()).small().weak());
        ui.add_space(3.0);

        let destinations = [
            ("media", tl!("Media").to_string(), PanelKind::Project),
            ("mediaBrowser", tl!("Media Browser").to_string(), PanelKind::MediaBrowser),
            ("libraries", tl!("Libraries").to_string(), PanelKind::Libraries),
            ("markers", tl!("Markers").to_string(), PanelKind::Markers),
            ("history", tl!("History").to_string(), PanelKind::History),
        ];
        for (key, label, destination) in destinations {
            let selected = panel == destination;
            if ToggleButton::new(label, Bind::given(selected)).automation_key(format!("creator.media.{key}")).show(ui).edit.response.clicked() {
                if destination == PanelKind::MediaBrowser {
                    set_media_file_types(app, &ctx, "all");
                }
                app.show_panel(destination);
            }
        }
    });
}

/// The Audio side rail exposes the existing file-type browser and native Essential Sound
/// preset/editor panel. It does not pretend FilmCraft has a bundled stock-music service.
fn draw_audio_rail(app: &mut FilmcraftApp, ui: &mut egui::Ui, panel: PanelKind, rect: Rect) {
    let ctx = ui.ctx().clone();
    let mut rail = ui.new_child(UiBuilder::new().max_rect(rect).id_salt("creator-audio-side-rail"));
    rail.set_clip_rect(rect.intersect(ui.clip_rect()));
    rail.painter().rect_filled(rect, egui::CornerRadius::ZERO, ui.visuals().extreme_bg_color);
    rail.painter().line_segment([rect.right_top(), rect.right_bottom()], ui.visuals().widgets.noninteractive.bg_stroke);

    rail.vertical(|ui| {
        ui.add_space(8.0);
        ui.label(egui::RichText::new(tl!("Audio").to_string()).small().weak());
        ui.add_space(3.0);
        for (key, label, destination) in
            [("audioFiles", tl!("Audio Files").to_string(), PanelKind::MediaBrowser), ("soundTools", tl!("Sound Tools").to_string(), PanelKind::EssentialSound)]
        {
            let selected = panel == destination;
            if ToggleButton::new(label, Bind::given(selected)).automation_key(format!("creator.audio.{key}")).show(ui).edit.response.clicked() {
                if destination == PanelKind::MediaBrowser {
                    set_media_file_types(app, &ctx, "audio");
                } else {
                    app.ui.essential_sound_tab = "Browse".into();
                }
                app.show_panel(destination);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use CreatorCategory::*;

    #[test]
    fn audio_category_uses_the_real_audio_file_filter_and_keeps_sound_tools_available() {
        let ctx = egui::Context::default();
        crate::framework::install_headless(&ctx);
        let mut app = FilmcraftApp::new(filmcraft_engine::Session::default(), &ctx);

        choose_category(&mut app, &ctx, Audio);
        assert_eq!(app.ui.creator_category, Audio);
        assert_eq!(app.session.prefs.media_browser.file_types, "audio");
        assert!(app.ui.dock.contains(&PanelKind::MediaBrowser));
        assert_eq!(category_for_panel(&app, PanelKind::MediaBrowser), Some(Audio));

        app.show_panel(PanelKind::EssentialSound);
        assert_eq!(category_for_panel(&app, PanelKind::EssentialSound), Some(Audio));

        choose_category(&mut app, &ctx, Media);
        assert_eq!(app.session.prefs.media_browser.file_types, "all");
        assert!(app.ui.dock.contains(&PanelKind::Project));
    }

    #[test]
    fn creator_categories_configure_their_existing_native_content() {
        let ctx = egui::Context::default();
        crate::framework::install_headless(&ctx);
        let mut app = FilmcraftApp::new(filmcraft_engine::Session::default(), &ctx);

        for category in CreatorCategory::ALL {
            choose_category(&mut app, &ctx, category);
            assert_eq!(app.ui.creator_category, category, "{category:?} remains selected");
            assert!(app.ui.dock.contains(&category.panel()), "{category:?} opens its native panel");

            match category {
                Media => assert_eq!(app.session.prefs.media_browser.file_types, "all"),
                Audio => assert_eq!(app.session.prefs.media_browser.file_types, "audio"),
                Text => {
                    assert_eq!(app.ui.gfx_templates.tab, "browse");
                    assert_eq!(app.ui.gfx_templates.category, "Titles");
                }
                Stickers => {
                    assert_eq!(app.ui.gfx_templates.tab, "browse");
                    assert_eq!(app.ui.gfx_templates.category, "Stickers");
                }
                Effects => assert_eq!(app.ui.expanded_fx, ["Video Effects"]),
                Transitions => assert!(app.ui.expanded_fx.iter().any(|folder| folder == "Video Transitions/Dissolve")),
                Captions => assert_eq!(app.ui.text_tab, "Captions"),
                Filters => {
                    assert!(app.ui.lumetri_grid_folder.is_some());
                    assert!(app.ui.expanded_fx.iter().any(|folder| folder == filmcraft_project::vtransition::COLOR_PRESETS_FOLDER_KEY));
                }
                Adjustments => assert!(app.ui.lumetri_grid_folder.is_none()),
                Templates => {
                    assert_eq!(app.ui.gfx_templates.tab, "browse");
                    assert!(app.ui.gfx_templates.category.is_empty());
                }
            }
        }
    }

    #[test]
    fn every_creator_category_routes_to_an_existing_native_panel() {
        for category in CreatorCategory::ALL {
            assert!(PanelKind::ALL.contains(&category.panel()), "{category:?}");
        }
        assert_eq!(Media.panel(), PanelKind::Project);
        assert_eq!(Audio.panel(), PanelKind::MediaBrowser);
        assert_eq!(Text.panel(), PanelKind::EssentialGraphics);
        assert_eq!(Stickers.panel(), PanelKind::EssentialGraphics);
        assert_eq!(Effects.panel(), PanelKind::Effects);
        assert_eq!(Transitions.panel(), PanelKind::Effects);
        assert_eq!(Captions.panel(), PanelKind::Text);
        assert_eq!(Filters.panel(), PanelKind::Effects);
        assert_eq!(Adjustments.panel(), PanelKind::LumetriColor);
    }
}
